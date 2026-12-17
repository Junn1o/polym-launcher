# shellcheck shell=bash
# Step 8: onboard and download routes in the Traefik dynamic file (FR-053, research R11).

TRAEFIK_BEGIN="# BEGIN polym"
TRAEFIK_END="# END polym"

extract_block() {
    awk -v b="$TRAEFIK_BEGIN" -v e="$TRAEFIK_END" '
        index($0, b) == 1 { on = 1 }
        on { print }
        on && index($0, e) == 1 { exit }
    ' "$1"
}

strip_block() {
    awk -v b="$TRAEFIK_BEGIN" -v e="$TRAEFIK_END" '
        index($0, b) == 1 { on = 1; next }
        on { if (index($0, e) == 1) on = 0; next }
        { print }
    ' "$1"
}

sha_of() { sha256sum | awk '{print $1}'; }

https_code() {
    curl -s -o /dev/null -w '%{http_code}' --max-time 10 "https://$DOMAIN$1" || true
}

traefik_checks_pass() {
    local health download api dash
    for _ in $(seq 1 15); do
        health="$(https_code /polym/onboard/health)"
        download="$(https_code /polym/download/)"
        api="$(https_code /api/users)"
        dash="$(https_code /)"
        if [ "$health" = 200 ] && [ "$download" = 200 ] && [ "$api" = 401 ] && [ "$dash" = 200 ]; then
            return 0
        fi
        sleep 2
    done
    warn "kiểm tra Traefik: health=$health download=$download /api/users=$api /=$dash (cần 200/200/401/200)"
    return 1
}

step_traefik() {
    local file hashfile new_block cur_block stored tmp
    file="$TRAEFIK_DYNAMIC"
    hashfile="$(p /var/lib/polym/traefik-block.sha256)"
    new_block="$(tmpfile)"
    render "$TEMPLATES/traefik-polym.yaml" "$new_block" "DOMAIN=$DOMAIN" "ONBOARD_ADDR=$ONBOARD_ADDR"

    cur_block="$(tmpfile)"
    extract_block "$file" >"$cur_block"

    if [ -s "$cur_block" ] && cmp -s "$cur_block" "$new_block"; then
        [ "$DRY_RUN" = 1 ] || sha_of <"$new_block" >"$hashfile"
        skip "route Traefik polym-onboard"
        return 0
    fi

    if [ -s "$cur_block" ] && [ "${FORCE_TRAEFIK:-0}" != 1 ]; then
        stored="$(cat "$hashfile" 2>/dev/null || true)"
        if [ -z "$stored" ] || [ "$(sha_of <"$cur_block")" != "$stored" ]; then
            diff -u "$cur_block" "$new_block" || true
            fail "khối polym trong $file đã bị sửa tay; xem diff ở trên rồi chạy lại với --force-traefik"
        fi
    fi

    tmp="$(tmpfile)"
    strip_block "$file" >"$tmp"
    if grep -qE '^http:' "$tmp"; then
        fail "$file đã có khối http: khác; cần gộp tay route polym-onboard"
    fi
    [ -n "$(tail -c1 "$tmp")" ] && printf '\n' >>"$tmp"
    cat "$new_block" >>"$tmp"

    if [ "$DRY_RUN" = 1 ]; then
        say "[DRY-RUN]" "sẽ ghi route polym-onboard vào $file"
        return 0
    fi
    local owner group mode
    owner="$(stat -c '%U' "$file")"
    group="$(stat -c '%G' "$file")"
    mode="$(stat -c '%a' "$file")"
    install_file "$tmp" "$file" "$mode" "$owner" "$group" || true
    sha_of <"$new_block" >"$hashfile"
    changed "route Traefik polym-onboard trong $file"

    if [ "${SKIP_TRAEFIK_CHECKS:-0}" = 1 ]; then
        return 0
    fi
    if ! traefik_checks_pass; then
        cat "$BACKUP_DIR/files${file#"$ROOT"}" >"$file"
        rm -f "$hashfile"
        fail "route mới không qua kiểm tra; đã khôi phục $file"
    fi
    ok "Traefik: onboard 200, download 200, /api/users 401, dashboard 200"
}
