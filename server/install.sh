#!/usr/bin/env bash
set -euo pipefail

usage() {
    cat <<'EOF'
Usage: sudo ./server/install.sh [--dry-run] [--skip-traefik] [--skip-firewall] [--force-traefik]
                                [--cleanup-days N] [--inbox-days M] [--rollback <backup-dir>]
EOF
}

usage
