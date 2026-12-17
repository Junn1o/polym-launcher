# shellcheck shell=bash
# FR-057: stop with exit 2 and guidance when a prerequisite is missing.

SUPPORTED_NETBIRD_VERSIONS="${SUPPORTED_NETBIRD_VERSIONS:-0.84.0 0.85.0 0.85.1}"

WT0_IP=""
TRAEFIK_IP=""

wt0_ipv4() {
    ip -4 -o addr show dev "$VPN_IF" 2>/dev/null | awk '{print $4}' | cut -d/ -f1 | head -n1
}

netbird_server_version() {
    docker logs "$NETBIRD_CONTAINER" 2>&1 | grep -m1 "management server version" |
        grep -oE '[0-9]+\.[0-9]+\.[0-9]+' | head -n1
}

traefik_network_ip() {
    docker inspect -f "{{(index .NetworkSettings.Networks \"$DOCKER_NETWORK\").IPAddress}}" "$TRAEFIK_CONTAINER" 2>/dev/null
}

traefik_ip_is_static() {
    local cfg
    cfg="$(docker inspect -f "{{(index .NetworkSettings.Networks \"$DOCKER_NETWORK\").IPAMConfig}}" "$TRAEFIK_CONTAINER" 2>/dev/null || true)"
    [ -n "$cfg" ] && [ "$cfg" != "<nil>" ] && [ "$cfg" != "map[]" ]
}

pat_works() {
    local hdr code
    hdr="$(tmpfile)"
    chmod 600 "$hdr"
    printf 'Authorization: Token %s\n' "$(cat "$(p /etc/polym/pat)")" >"$hdr"
    code="$(curl -s -o /dev/null -w '%{http_code}' -H "@$hdr" "https://$DOMAIN/api/users" || true)"
    rm -f "$hdr"
    [ "$code" = 200 ]
}

preflight() {
    if [ "${POLYM_SKIP_ROOT_CHECK:-0}" != 1 ] && [ "$(id -u)" -ne 0 ]; then
        die_prereq "cần chạy bằng root" "sudo $INSTALL_CMD"
    fi

    local version_id
    # shellcheck disable=SC1090,SC1091
    version_id="$(. "$(p /etc/os-release)" 2>/dev/null && printf '%s' "${VERSION_ID:-}")"
    [ "$version_id" = 12 ] || die_prereq "chỉ hỗ trợ Debian 12 (thấy VERSION_ID=${version_id:-?})"

    [ -s "$(p /etc/polym/pat)" ] || die_prereq "thiếu /etc/polym/pat" \
        "tạo service user polym-gateway (role admin) trên dashboard, tạo PAT rồi ghi thẳng vào /etc/polym/pat (0640)"
    pat_works || die_prereq "PAT không gọi được https://$DOMAIN/api/users" \
        "kiểm tra PAT còn hạn và service user có role admin"

    netbird status 2>/dev/null | grep -q "Management: Connected" ||
        die_prereq "NetBird client trên host chưa kết nối" "chạy: netbird up"
    WT0_IP="$(wt0_ipv4)"
    [ -n "$WT0_IP" ] || die_prereq "$VPN_IF chưa có IPv4" "chờ NetBird kết nối rồi chạy lại"

    local ver
    ver="$(netbird_server_version || true)"
    [ -n "$ver" ] || die_prereq "không đọc được version $NETBIRD_CONTAINER từ log" \
        "khởi động lại container một lần để log ghi version, hoặc kiểm tra tên container"
    case " $SUPPORTED_NETBIRD_VERSIONS " in
        *" $ver "*) ;;
        *) die_prereq "NetBird $ver chưa được kiểm chứng (hỗ trợ: $SUPPORTED_NETBIRD_VERSIONS)" \
            "chạy lại các spike trong docs/spikes.md cho version mới rồi cập nhật danh sách" ;;
    esac

    [ -f "$TRAEFIK_DYNAMIC" ] || die_prereq "không thấy $TRAEFIK_DYNAMIC"
    local cmd
    cmd="$(docker inspect -f '{{join .Args " "}}' "$TRAEFIK_CONTAINER" 2>/dev/null || true)"
    case "$cmd" in
        *entrypoints.websecure*) ;;
        *) die_prereq "Traefik không có entryPoint websecure" ;;
    esac
    case "$cmd" in
        *certificatesresolvers.letsencrypt*) ;;
        *) die_prereq "Traefik không có certResolver letsencrypt" ;;
    esac

    TRAEFIK_IP="$(traefik_network_ip || true)"
    [ -n "$TRAEFIK_IP" ] || die_prereq "không lấy được IP của $TRAEFIK_CONTAINER trên $DOCKER_NETWORK"
    if ! traefik_ip_is_static; then
        warn "IP Traefik ($TRAEFIK_IP) không cố định trong compose; nếu container được tạo lại với IP khác, chạy lại script"
    fi

    ok "điều kiện tiên quyết: Debian 12, PAT, NetBird $ver, $VPN_IF=$WT0_IP, Traefik=$TRAEFIK_IP"
}
