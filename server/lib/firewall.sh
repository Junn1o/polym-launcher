# shellcheck shell=bash
# Step 7: nftables table inet polym (FR-054, research R10).

step_firewall() {
    local tmp dest svc changed_any=0
    tmp="$(tmpfile)"
    render "$TEMPLATES/polym.nft" "$tmp" \
        "ONBOARD_PORT=${ONBOARD_ADDR##*:}" "PROXY_NET=$PROXY_NET" "PRIVATE_PORT=$PRIVATE_PORT" "VPN_IF=$VPN_IF"
    nft -c -f "$tmp" >/dev/null || fail "polym.nft không hợp lệ (nft -c)"

    dest="$(p /etc/nftables.d/polym.nft)"
    if install_file "$tmp" "$dest" 0644 root root; then
        changed "/etc/nftables.d/polym.nft"
        changed_any=1
    else
        skip "/etc/nftables.d/polym.nft"
    fi
    svc="$(p /etc/systemd/system/polym-nft.service)"
    if install_file "$TEMPLATES/polym-nft.service" "$svc" 0644 root root; then
        changed "polym-nft.service"
        changed_any=1
    else
        skip "polym-nft.service"
    fi

    [ "$DRY_RUN" = 1 ] && return 0
    systemctl daemon-reload
    systemctl enable polym-nft.service >/dev/null 2>&1 || true
    if [ "$changed_any" = 1 ] || ! nft list table inet polym >/dev/null 2>&1; then
        systemctl restart polym-nft.service
    fi
    nft list table inet polym >/dev/null 2>&1 || fail "bảng nftables inet polym chưa được nạp"
    ok "firewall: inet polym đã nạp"
}
