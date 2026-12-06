# shellcheck shell=bash
# Steps 4-5: gateway binaries, config (research R20), unit, password wrapper and sudoers.

GATEWAY_RESTART=0

step_gateway() {
    local bin
    for bin in polym-gateway polym-admin; do
        [ -x "$BIN_DIR/$bin" ] || fail "không thấy $BIN_DIR/$bin (tải artifact từ CI hoặc dùng --bin-dir)"
        if install_file "$BIN_DIR/$bin" "$(p /usr/local/bin/$bin)" 0755 root root; then
            changed "/usr/local/bin/$bin"
            GATEWAY_RESTART=1
        else
            skip "/usr/local/bin/$bin"
        fi
    done

    local conf tmp
    conf="$(p /etc/polym/gateway.toml)"
    tmp="$(tmpfile)"
    if [ -f "$conf" ]; then
        cp "$conf" "$tmp"
    else
        render "$TEMPLATES/gateway.toml.example" "$tmp"
        set_toml_key "$tmp" domain "$DOMAIN"
        set_toml_key "$tmp" netbird_api "https://$DOMAIN"
        set_toml_key "$tmp" onboard_listen "$ONBOARD_ADDR"
        set_toml_key "$tmp" netbird_container "$NETBIRD_CONTAINER"
        set_toml_key "$tmp" release_dir "$DISK/release/launcher"
        set_toml_key "$tmp" tool_config "$DISK/tool/launcher.toml"
    fi
    set_toml_key "$tmp" private_listen "$WT0_IP:$PRIVATE_PORT"
    set_toml_key "$tmp" server_wt0_ip "$WT0_IP"
    set_toml_key "$tmp" trusted_proxy "$TRAEFIK_IP"
    if install_file "$tmp" "$conf" 0640 root polym-gw; then
        changed "/etc/polym/gateway.toml (IP wt0=$WT0_IP, Traefik=$TRAEFIK_IP)"
        GATEWAY_RESTART=1
    else
        skip "/etc/polym/gateway.toml"
    fi

    ensure_owner_mode "$(p /etc/polym/pat)" root polym-gw 640 "quyền /etc/polym/pat" || true

    if install_file "$TEMPLATES/polym-gateway.service" "$(p /etc/systemd/system/polym-gateway.service)" 0644 root root; then
        changed "polym-gateway.service"
        GATEWAY_RESTART=1
    else
        skip "polym-gateway.service"
    fi
}

step_wrapper() {
    if install_file "$SCRIPT_DIR/sbin/polym-nb-passwd" "$(p /usr/local/sbin/polym-nb-passwd)" 0755 root root; then
        changed "/usr/local/sbin/polym-nb-passwd"
    else
        skip "/usr/local/sbin/polym-nb-passwd"
    fi

    local dest
    dest="$(p /etc/sudoers.d/polym)"
    if [ -f "$dest" ] && cmp -s "$TEMPLATES/sudoers-polym" "$dest"; then
        skip "/etc/sudoers.d/polym"
    else
        visudo -c -q -f "$TEMPLATES/sudoers-polym" >/dev/null || fail "sudoers-polym không hợp lệ"
        if install_file "$TEMPLATES/sudoers-polym" "$dest" 0440 root root && [ "$DRY_RUN" != 1 ]; then
            changed "/etc/sudoers.d/polym"
        fi
    fi

    [ "$DRY_RUN" = 1 ] && return 0
    systemctl daemon-reload
    systemctl enable polym-gateway.service >/dev/null 2>&1 || true
    if [ "$GATEWAY_RESTART" = 1 ]; then
        systemctl restart polym-gateway.service
        changed "đã khởi động lại polym-gateway"
    elif ! systemctl is-active --quiet polym-gateway.service; then
        systemctl start polym-gateway.service
        changed "đã khởi động polym-gateway"
    else
        skip "polym-gateway đang chạy"
    fi
}
