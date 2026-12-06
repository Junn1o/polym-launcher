# shellcheck shell=bash
# Step 7: Polym shares, [global] hardening block, smbd ordering after NetBird (FR-051, FR-052, research R9).

GLOBAL_BEGIN="# BEGIN polym global"
GLOBAL_END="# END polym global"

NETBIRD_UNIT="netbird.service"

smb_listening() {
    ss -ltn | grep -qE '(0\.0\.0\.0|\*|\[::\]):445 '
}

# Rebuild smb.conf: drop any old polym global block, insert the fresh one at the end of [global]
# (later values win in Samba), and make sure the include line is the last line.
build_smb_conf() {
    local src="$1" block="$2" out="$3" include_line="$4"
    awk -v begin="$GLOBAL_BEGIN" -v end="$GLOBAL_END" -v blockfile="$block" -v inc="$include_line" '
        function emit_block(   line) { while ((getline line < blockfile) > 0) print line; close(blockfile); done = 1 }
        index($0, begin) { skipping = 1; next }
        skipping { if (index($0, end)) skipping = 0; next }
        $0 == inc { next }
        /^[[:space:]]*\[/ {
            if (in_global && !done) emit_block()
            in_global = ($0 ~ /^[[:space:]]*\[[Gg][Ll][Oo][Bb][Aa][Ll]\]/)
        }
        { print }
        END {
            if (!done) { if (!in_global) print "[global]"; emit_block() }
            print inc
        }
    ' "$src" >"$out"
}

step_samba() {
    local smbconf polymconf block tmp include_line changed_any=0
    smbconf="$(p /etc/samba/smb.conf)"
    polymconf="$(p /etc/samba/polym.conf)"
    include_line="include = /etc/samba/polym.conf"
    [ -f "$smbconf" ] || fail "không thấy /etc/samba/smb.conf (Samba chưa cài?)"

    tmp="$(tmpfile)"
    render "$TEMPLATES/smb-polym.conf" "$tmp" "DISK=$DISK"
    if install_file "$tmp" "$polymconf" 0644 root root; then
        changed "/etc/samba/polym.conf"
        changed_any=1
    else
        skip "/etc/samba/polym.conf"
    fi

    block="$(tmpfile)"
    render "$TEMPLATES/smb-global-block.conf" "$block" "VPN_IF=$VPN_IF"
    tmp="$(tmpfile)"
    build_smb_conf "$smbconf" "$block" "$tmp" "$include_line"
    if install_file "$tmp" "$smbconf" 0644 root root; then
        changed "/etc/samba/smb.conf ([global] polym + include)"
        changed_any=1
    else
        skip "/etc/samba/smb.conf"
    fi

    local unit="$NETBIRD_UNIT" dropin
    systemctl list-unit-files "$unit" 2>/dev/null | grep -q "^$unit" || fail "không thấy unit $unit trên host"
    dropin="$(p /etc/systemd/system/smbd.service.d/polym.conf)"
    tmp="$(tmpfile)"
    render "$TEMPLATES/smbd-after-netbird.conf" "$tmp" "NETBIRD_UNIT=$unit" "VPN_IF=$VPN_IF"
    if install_file "$tmp" "$dropin" 0644 root root; then
        changed "drop-in smbd sau $unit"
        changed_any=1
    else
        skip "drop-in smbd"
    fi

    [ "$DRY_RUN" = 1 ] && return 0
    testparm -s "$smbconf" >/dev/null 2>&1 || fail "testparm báo lỗi cấu hình Samba"
    if [ "$changed_any" = 1 ] || ! smb_listening; then
        systemctl daemon-reload
        systemctl restart smbd.service
    fi
    local i
    for i in $(seq 1 15); do
        smb_listening && break
        sleep 1
    done
    smb_listening || fail "smbd không nghe trên :445"
    ok "smbd nghe trên :445 (mọi interface, nftables giới hạn ở ${VPN_IF}/lo)"
}
