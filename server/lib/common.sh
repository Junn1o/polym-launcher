# shellcheck shell=bash
# Shared helpers for server/install.sh. Every path goes through p() so tests can run under POLYM_ROOT.

ROOT="${POLYM_ROOT:-}"
DRY_RUN="${DRY_RUN:-0}"
TS="$(date +%Y%m%d-%H%M%S)"
BACKUP_DIR="${POLYM_BACKUP_DIR:-$ROOT/var/backups/polym/$TS}"
INSTALL_CMD="${INSTALL_CMD:-./server/install.sh}"

p() { printf '%s%s' "$ROOT" "$1"; }

say() { printf '%-10s %s\n' "$1" "$2"; }
ok() { say "[OK]" "$*"; }
skip() { say "[SKIP]" "$* (đã đúng)"; }
changed() { say "[CHANGED]" "$*"; }
warn() { say "[WARN]" "$*" >&2; }
info() { say "" "$*"; }

fail() {
    say "[FAIL]" "$*"
    finalize_backup
    if [ -s "$BACKUP_DIR/manifest" ]; then
        printf 'Rollback: sudo %s --rollback %s\n' "$INSTALL_CMD" "${BACKUP_DIR#"$ROOT"}"
    fi
    exit 1
}

die_prereq() {
    say "[FAIL]" "$1"
    [ -n "${2:-}" ] && printf '           Hướng dẫn: %s\n' "$2"
    exit 2
}

TMP_DIR="$(mktemp -d)"
tmpfile() { mktemp -p "$TMP_DIR"; }
cleanup_tmp() { rm -rf "$TMP_DIR"; }

backup_file() {
    local f="$1" rel="${1#"$ROOT"}"
    mkdir -p "$BACKUP_DIR"
    touch "$BACKUP_DIR/manifest"
    if grep -qE "^(present|absent) ${rel}\$" "$BACKUP_DIR/manifest"; then
        return 0
    fi
    if [ -e "$f" ]; then
        mkdir -p "$BACKUP_DIR/files$(dirname "$rel")"
        cp -a "$f" "$BACKUP_DIR/files$rel"
        printf 'present %s\n' "$rel" >>"$BACKUP_DIR/manifest"
    else
        printf 'absent %s\n' "$rel" >>"$BACKUP_DIR/manifest"
    fi
}

# Writes src over dest in place (keeps the inode, needed for the Traefik single-file bind mount).
# Returns 0 when dest changed, 1 when it already matched.
install_file() {
    local src="$1" dest="$2" mode="$3" owner="$4" group="$5"
    if [ -f "$dest" ] && cmp -s "$src" "$dest"; then
        if [ "$DRY_RUN" != 1 ]; then
            chmod "$mode" "$dest"
            chown "$owner:$group" "$dest"
        fi
        return 1
    fi
    if [ "$DRY_RUN" = 1 ]; then
        say "[DRY-RUN]" "sẽ ghi $dest"
        return 0
    fi
    backup_file "$dest"
    mkdir -p "$(dirname "$dest")"
    if [ -e "$dest" ] && [ ! -x "$dest" ]; then
        # In place, so files bind-mounted into containers (Traefik dynamic config) keep their inode.
        cat "$src" >"$dest" || fail "không ghi được $dest"
    else
        # Rename over a running binary instead of writing into it (ETXTBSY).
        if ! { cp "$src" "$dest.polym-new" && mv -f "$dest.polym-new" "$dest"; }; then
            fail "không ghi được $dest"
        fi
    fi
    chmod "$mode" "$dest"
    chown "$owner:$group" "$dest"
    return 0
}

# render TEMPLATE OUT KEY=VALUE... replaces __KEY__ placeholders.
render() {
    local tpl="$1" out="$2" kv key val
    shift 2
    cp "$tpl" "$out"
    for kv in "$@"; do
        key="${kv%%=*}"
        val="${kv#*=}"
        val="${val//\\/\\\\}"
        val="${val//|/\\|}"
        val="${val//&/\\&}"
        sed -i "s|__${key}__|${val}|g" "$out"
    done
}

set_toml_key() {
    local f="$1" k="$2" v="$3"
    if grep -qE "^${k}[[:space:]]*=" "$f"; then
        sed -i -E "s|^${k}[[:space:]]*=.*|${k} = \"${v}\"|" "$f"
    else
        printf '%s = "%s"\n' "$k" "$v" >>"$f"
    fi
}

ensure_owner_mode() {
    local f="$1" owner="$2" group="$3" mode="$4" label="$5" cur
    cur="$(stat -c '%U:%G %a' "$f" 2>/dev/null || true)"
    if [ "$cur" = "$owner:$group $mode" ]; then
        skip "$label"
        return 1
    fi
    if [ "$DRY_RUN" = 1 ]; then
        say "[DRY-RUN]" "sẽ đổi quyền $f thành $owner:$group $mode"
        return 0
    fi
    chown "$owner:$group" "$f"
    chmod "$mode" "$f"
    changed "$label"
    return 0
}

finalize_backup() {
    [ -s "$BACKUP_DIR/manifest" ] || return 0
    if [ -d "$BACKUP_DIR/files" ]; then
        (cd "$BACKUP_DIR/files" && find . -type f -print0 | sort -z | xargs -0 -r sha256sum) >"$BACKUP_DIR/SHA256SUMS"
    else
        : >"$BACKUP_DIR/SHA256SUMS"
    fi
    cat >"$BACKUP_DIR/rollback.sh" <<'EOF'
#!/usr/bin/env bash
set -euo pipefail
ROOT="${POLYM_ROOT:-}"
B="$(cd "$(dirname "$0")" && pwd)"
while read -r state rel; do
    case "$state" in
        present)
            mkdir -p "$ROOT$(dirname "$rel")"
            if [ -e "$ROOT$rel" ] && [ ! -x "$ROOT$rel" ]; then
                cat "$B/files$rel" >"$ROOT$rel"
                chmod --reference="$B/files$rel" "$ROOT$rel"
                chown --reference="$B/files$rel" "$ROOT$rel"
            else
                cp -a "$B/files$rel" "$ROOT$rel.polym-new"
                mv -f "$ROOT$rel.polym-new" "$ROOT$rel"
            fi
            ;;
        absent)
            rm -f "$ROOT$rel"
            ;;
    esac
done <"$B/manifest"
systemctl daemon-reload || true
if [ ! -f "$ROOT/etc/nftables.d/polym.nft" ]; then
    nft delete table inet polym 2>/dev/null || true
    systemctl disable --now polym-nft.service 2>/dev/null || true
fi
if [ ! -f "$ROOT/etc/systemd/system/polym-gateway.service" ]; then
    systemctl disable --now polym-gateway.service 2>/dev/null || true
else
    systemctl try-restart polym-gateway.service || true
fi
systemctl try-restart smbd.service || true
echo "Đã khôi phục từ $B"
EOF
    chmod 0755 "$BACKUP_DIR/rollback.sh"
}

do_rollback() {
    local dir="$1"
    dir="$ROOT${dir#"$ROOT"}"
    if [ ! -f "$dir/manifest" ] || [ ! -x "$dir/rollback.sh" ]; then
        die_prereq "không thấy bản backup hợp lệ ở $dir"
    fi
    if [ -s "$dir/SHA256SUMS" ]; then
        (cd "$dir/files" && sha256sum --quiet -c ../SHA256SUMS) || die_prereq "bản backup bị thay đổi (SHA256 không khớp)"
    fi
    POLYM_ROOT="$ROOT" "$dir/rollback.sh"
}
