#!/usr/bin/env bats

load helpers

setup() {
    setup_stubs
    setup_root
}

@test "first run changes things and second run changes nothing (SC-004)" {
    run_install
    [ "$status" -eq 0 ] || { echo "$output"; false; }
    [[ "$output" == *"[CHANGED]"* ]]

    new_backup_dir
    run_install
    [ "$status" -eq 0 ] || { echo "$output"; false; }
    [[ "$output" != *"[CHANGED]"* ]] || { echo "$output"; false; }
    [[ "$output" == *"Không có thay đổi."* ]]
}

@test "samba: global block, include last, old [polym] share untouched (FR-052)" {
    before="$(sed -n '/^\[polym\]/,$p' "$POLYM_ROOT/etc/samba/smb.conf")"
    run_install
    [ "$status" -eq 0 ] || { echo "$output"; false; }
    conf="$POLYM_ROOT/etc/samba/smb.conf"
    grep -q "map to guest = never" "$conf"
    grep -q "wide links = no" "$conf"
    last_bind="$(grep 'bind interfaces only' "$conf" | tail -n1 | tr -d ' ')"
    [ "$last_bind" = "bindinterfacesonly=no" ]
    [ "$(tail -n1 "$conf")" = "include = /etc/samba/polym.conf" ]
    block_line="$(grep -n 'BEGIN polym global' "$conf" | cut -d: -f1)"
    share_line="$(grep -n '^\[polym\]' "$conf" | cut -d: -f1)"
    [ "$block_line" -lt "$share_line" ]
    after="$(sed -n '/^\[polym\]/,$p' "$conf" | grep -v '^include = ')"
    [ "$before" = "$after" ]
    grep -q "path = /disk/polym/share" "$POLYM_ROOT/etc/samba/polym.conf"
}

@test "samba password is created once and never rotated by reruns" {
    run_install
    [ "$status" -eq 0 ]
    pw1="$(cat "$POLYM_ROOT/etc/polym/smb-password")"
    new_backup_dir
    run_install
    [ "$status" -eq 0 ]
    [ "$(cat "$POLYM_ROOT/etc/polym/smb-password")" = "$pw1" ]
    [ "$(wc -l <"$STUB_STATE/smbpasswd.count")" -eq 1 ]
    [ "${#pw1}" -eq 24 ]
}

@test "rollback restores original files byte for byte and removes created ones" {
    smb_sha="$(sha "$POLYM_ROOT/etc/samba/smb.conf")"
    tr_sha="$(sha "$POLYM_ROOT/home/junnio/netbird/traefik-dynamic.yaml")"
    tr_inode="$(ls -i "$POLYM_ROOT/home/junnio/netbird/traefik-dynamic.yaml" | awk '{print $1}')"
    run_install
    [ "$status" -eq 0 ]
    backup="${POLYM_BACKUP_DIR#"$POLYM_ROOT"}"
    [ -f "$POLYM_ROOT/etc/samba/polym.conf" ]

    run bash "$SERVER_DIR/install.sh" --rollback "$backup"
    [ "$status" -eq 0 ] || { echo "$output"; false; }
    [ "$(sha "$POLYM_ROOT/etc/samba/smb.conf")" = "$smb_sha" ]
    [ "$(sha "$POLYM_ROOT/home/junnio/netbird/traefik-dynamic.yaml")" = "$tr_sha" ]
    [ "$(ls -i "$POLYM_ROOT/home/junnio/netbird/traefik-dynamic.yaml" | awk '{print $1}')" = "$tr_inode" ]
    [ ! -e "$POLYM_ROOT/etc/samba/polym.conf" ]
    [ ! -e "$POLYM_ROOT/etc/nftables.d/polym.nft" ]
}

@test "rollback refuses a tampered backup" {
    run_install
    [ "$status" -eq 0 ]
    backup="$POLYM_BACKUP_DIR"
    echo tampered >>"$backup/files/etc/samba/smb.conf"
    run bash "$SERVER_DIR/install.sh" --rollback "${backup#"$POLYM_ROOT"}"
    [ "$status" -eq 2 ]
}

@test "traefik block edited by hand blocks the run; --force-traefik rewrites it" {
    run_install
    [ "$status" -eq 0 ]
    yaml="$POLYM_ROOT/home/junnio/netbird/traefik-dynamic.yaml"
    sed -i 's/priority: 200/priority: 300/' "$yaml"
    edited="$(sha "$yaml")"

    new_backup_dir
    run_install
    [ "$status" -eq 1 ]
    [[ "$output" == *"--force-traefik"* ]]
    [[ "$output" == *"priority: 300"* ]]
    [ "$(sha "$yaml")" = "$edited" ]

    new_backup_dir
    run_install --force-traefik
    [ "$status" -eq 0 ] || { echo "$output"; false; }
    grep -q "priority: 200" "$yaml"
    grep -q "pp-v2" "$yaml"
}

@test "rerun refreshes only the managed IP keys in gateway.toml (research R20)" {
    run_install
    [ "$status" -eq 0 ]
    conf="$POLYM_ROOT/etc/polym/gateway.toml"
    sed -i 's|^release_dir = .*|release_dir = "/srv/custom-release"|' "$conf"

    export STUB_WT0_IP=100.89.253.111 STUB_TRAEFIK_IP=172.30.0.11
    rm -f "$STUB_STATE/smbd-listening"
    new_backup_dir
    run_install
    [ "$status" -eq 0 ] || { echo "$output"; false; }
    grep -qx 'private_listen = "100.89.253.111:7000"' "$conf"
    grep -qx 'server_wt0_ip = "100.89.253.111"' "$conf"
    grep -qx 'trusted_proxy = "172.30.0.11"' "$conf"
    grep -qx 'release_dir = "/srv/custom-release"' "$conf"
    grep -q "systemctl restart polym-gateway.service" "$STUB_STATE/calls.log"
}

@test "cleanup thresholds are written to /etc/default/polym-cleanup" {
    run_install --cleanup-days 5 --inbox-days 40
    [ "$status" -eq 0 ]
    grep -qx "CLEANUP_DAYS=5" "$POLYM_ROOT/etc/default/polym-cleanup"
    grep -qx "INBOX_DAYS=40" "$POLYM_ROOT/etc/default/polym-cleanup"

    new_backup_dir
    run_install
    [ "$status" -eq 0 ]
    grep -qx "CLEANUP_DAYS=5" "$POLYM_ROOT/etc/default/polym-cleanup"
}

@test "missing PAT stops with exit 2 and guidance (FR-057)" {
    rm "$POLYM_ROOT/etc/polym/pat"
    run_install
    [ "$status" -eq 2 ]
    [[ "$output" == *"/etc/polym/pat"* ]]
}

@test "unsupported NetBird version stops with exit 2" {
    export STUB_NB_VERSION=0.99.0
    run_install
    [ "$status" -eq 2 ]
    [[ "$output" == *"0.99.0"* ]]
}

@test "dry run changes nothing" {
    smb_sha="$(sha "$POLYM_ROOT/etc/samba/smb.conf")"
    run_install --dry-run
    [ "$status" -eq 0 ] || { echo "$output"; false; }
    [[ "$output" == *"[DRY-RUN]"* ]]
    [ "$(sha "$POLYM_ROOT/etc/samba/smb.conf")" = "$smb_sha" ]
    [ ! -e "$POLYM_ROOT/etc/samba/polym.conf" ]
    [ ! -e "$POLYM_ROOT/etc/polym/gateway.toml" ]
}

@test "PAT never appears in output or process arguments" {
    run_install
    [ "$status" -eq 0 ]
    [[ "$output" != *"nbp_fake_pat"* ]]
    ! grep -q "nbp_fake_pat" "$STUB_STATE/calls.log"
}

@test "a new gateway binary replaces the installed one by rename, not in place" {
    run_install
    [ "$status" -eq 0 ]
    dest="$POLYM_ROOT/usr/local/bin/polym-gateway"
    old_inode="$(ls -i "$dest" | awk '{print $1}')"
    printf '#!/bin/sh\necho v2\n' >"$POLYM_BIN_DIR/polym-gateway"
    new_backup_dir
    run_install
    [ "$status" -eq 0 ] || { echo "$output"; false; }
    cmp -s "$POLYM_BIN_DIR/polym-gateway" "$dest"
    [ "$(ls -i "$dest" | awk '{print $1}')" != "$old_inode" ]
    [ ! -e "$dest.polym-new" ]
}

@test "gateway unit sets nothing that silently turns NoNewPrivileges on (R18)" {
    unit="$SERVER_DIR/templates/polym-gateway.service"
    grep -qx "NoNewPrivileges=no" "$unit"
    for key in SystemCallFilter SystemCallArchitectures RestrictAddressFamilies RestrictNamespaces PrivateDevices \
        ProtectKernelTunables ProtectKernelModules ProtectKernelLogs ProtectClock MemoryDenyWriteExecute \
        RestrictRealtime RestrictSUIDSGID DynamicUser LockPersonality; do
        ! grep -q "^$key=" "$unit" || { echo "$key bật NoNewPrivileges ngầm"; false; }
    done
}
