# shellcheck shell=bash
SERVER_DIR="$(cd "$BATS_TEST_DIRNAME/.." && pwd)"

STUBBED=(getent groupadd useradd pdbedit smbpasswd chown stat systemctl ss testparm visudo nft netbird ip docker curl)

setup_stubs() {
    export STUB_REAL_PATH="$PATH"
    export STUB_STATE="$BATS_TEST_TMPDIR/state"
    STUB_BIN="$BATS_TEST_TMPDIR/stubbin"
    mkdir -p "$STUB_STATE" "$STUB_BIN"
    local c
    for c in "${STUBBED[@]}"; do
        cp "$SERVER_DIR/tests/stubs/_stub" "$STUB_BIN/$c"
        chmod +x "$STUB_BIN/$c"
    done
    export PATH="$STUB_BIN:$PATH"
}

setup_root() {
    export POLYM_ROOT="$BATS_TEST_TMPDIR/root"
    export POLYM_SKIP_ROOT_CHECK=1
    export POLYM_BIN_DIR="$BATS_TEST_TMPDIR/bin"
    export POLYM_BACKUP_DIR="$POLYM_ROOT/var/backups/polym/run-$RANDOM$RANDOM"
    mkdir -p "$POLYM_ROOT/etc/polym" "$POLYM_ROOT/etc/samba" "$POLYM_ROOT/home/junnio/netbird" "$POLYM_BIN_DIR"
    printf 'ID=debian\nVERSION_ID="12"\n' >"$POLYM_ROOT/etc/os-release"
    printf 'nbp_fake_pat\n' >"$POLYM_ROOT/etc/polym/pat"
    chmod 0600 "$POLYM_ROOT/etc/polym/pat"
    cat >"$POLYM_ROOT/etc/samba/smb.conf" <<'EOF'
[global]
   workgroup = WORKGROUP
   interfaces = lo wt0
   bind interfaces only = yes
   map to guest = Bad User
   wide links = Yes

[polym]
   path = /srv/polym-share
   valid users = @polym-admins
   read only = no
EOF
    cat >"$POLYM_ROOT/home/junnio/netbird/traefik-dynamic.yaml" <<'EOF'
tcp:
  serversTransports:
    pp-v2:
      proxyProtocol:
        version: 2
EOF
    local b
    for b in polym-gateway polym-admin; do
        printf '#!/bin/sh\necho %s\n' "$b" >"$POLYM_BIN_DIR/$b"
        chmod +x "$POLYM_BIN_DIR/$b"
    done
}

run_install() {
    run bash "$SERVER_DIR/install.sh" "$@"
}

new_backup_dir() {
    export POLYM_BACKUP_DIR="$POLYM_ROOT/var/backups/polym/run-$RANDOM$RANDOM"
}

sha() { sha256sum "$1" | awk '{print $1}'; }
