#!/usr/bin/env bash
# Idempotent server setup for Polym (contracts/server-install.md). Backs up every file it touches.
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
TEMPLATES="$SCRIPT_DIR/templates"
INSTALL_CMD="$0"

usage() {
    cat <<'EOF'
Usage: sudo ./server/install.sh [--dry-run] [--skip-traefik] [--skip-firewall] [--force-traefik]
                                [--cleanup-days N] [--inbox-days M] [--bin-dir DIR]
                                [--rollback <backup-dir>]
EOF
}

DRY_RUN=0
SKIP_TRAEFIK=0
SKIP_FIREWALL=0
FORCE_TRAEFIK=0
ROLLBACK_DIR=""
CLEANUP_DAYS_SET=""
INBOX_DAYS_SET=""
BIN_DIR="${POLYM_BIN_DIR:-$SCRIPT_DIR/bin}"

valid_days() { [[ "$1" =~ ^[0-9]+$ ]] && [ "$1" -ge 1 ] && [ "$1" -le 365 ]; }

while [ "$#" -gt 0 ]; do
    case "$1" in
        --dry-run) DRY_RUN=1 ;;
        --skip-traefik) SKIP_TRAEFIK=1 ;;
        --skip-firewall) SKIP_FIREWALL=1 ;;
        --force-traefik) FORCE_TRAEFIK=1 ;;
        --cleanup-days) shift; CLEANUP_DAYS_SET="${1:-}"; valid_days "$CLEANUP_DAYS_SET" || { usage; exit 2; } ;;
        --inbox-days) shift; INBOX_DAYS_SET="${1:-}"; valid_days "$INBOX_DAYS_SET" || { usage; exit 2; } ;;
        --bin-dir) shift; BIN_DIR="${1:-}" ;;
        --rollback) shift; ROLLBACK_DIR="${1:-}"; [ -n "$ROLLBACK_DIR" ] || { usage; exit 2; } ;;
        -h | --help) usage; exit 0 ;;
        *) usage; exit 2 ;;
    esac
    shift
done
export DRY_RUN FORCE_TRAEFIK CLEANUP_DAYS_SET INBOX_DAYS_SET

# shellcheck source=server/lib/common.sh
. "$SCRIPT_DIR/lib/common.sh"
# shellcheck source=server/lib/preflight.sh
. "$SCRIPT_DIR/lib/preflight.sh"
# shellcheck source=server/lib/users_dirs.sh
. "$SCRIPT_DIR/lib/users_dirs.sh"
# shellcheck source=server/lib/gateway.sh
. "$SCRIPT_DIR/lib/gateway.sh"
# shellcheck source=server/lib/samba.sh
. "$SCRIPT_DIR/lib/samba.sh"
# shellcheck source=server/lib/firewall.sh
. "$SCRIPT_DIR/lib/firewall.sh"
# shellcheck source=server/lib/traefik.sh
. "$SCRIPT_DIR/lib/traefik.sh"
# shellcheck source=server/lib/cron.sh
. "$SCRIPT_DIR/lib/cron.sh"

DOMAIN="${POLYM_DOMAIN:-vpn.junnio.online}"
NETBIRD_DIR="${POLYM_NETBIRD_DIR:-/home/junnio/netbird}"
TRAEFIK_DYNAMIC="$(p "${POLYM_TRAEFIK_DYNAMIC:-$NETBIRD_DIR/traefik-dynamic.yaml}")"
TRAEFIK_CONTAINER="${POLYM_TRAEFIK_CONTAINER:-netbird-traefik}"
NETBIRD_CONTAINER="${POLYM_NETBIRD_CONTAINER:-netbird-server}"
DOCKER_NETWORK="${POLYM_DOCKER_NETWORK:-netbird_netbird}"
ONBOARD_ADDR="${POLYM_ONBOARD_ADDR:-172.30.0.1:8091}"
PROXY_NET="${POLYM_PROXY_NET:-172.30.0.0/24}"
PRIVATE_PORT="${POLYM_PRIVATE_PORT:-7000}"
DISK="${POLYM_DISK:-/disk/polym}"
VPN_IF="${POLYM_VPN_IF:-wt0}"

trap cleanup_tmp EXIT

if [ -n "$ROLLBACK_DIR" ]; then
    do_rollback "$ROLLBACK_DIR"
    exit 0
fi

preflight

step_users
step_dirs
step_gateway
step_wrapper
# Firewall first: smbd listens on every interface and relies on nftables to stay off the LAN.
if [ "$SKIP_FIREWALL" = 1 ]; then skip "firewall (--skip-firewall)"; else step_firewall; fi
step_samba
if [ "$SKIP_TRAEFIK" = 1 ]; then skip "Traefik (--skip-traefik)"; else step_traefik; fi
step_cron
step_verify

finalize_backup
if [ -s "$BACKUP_DIR/manifest" ]; then
    info "Backup: ${BACKUP_DIR#"$ROOT"}"
    info "Rollback: sudo $INSTALL_CMD --rollback ${BACKUP_DIR#"$ROOT"}"
else
    rm -rf "$BACKUP_DIR"
    info "Không có thay đổi."
fi
