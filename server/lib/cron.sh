# shellcheck shell=bash
# Step 9: share cleanup (FR-055, research R19). Step 10: final verification.

step_cron() {
    if install_file "$SCRIPT_DIR/sbin/polym-share-cleanup" "$(p /usr/local/sbin/polym-share-cleanup)" 0755 root root; then
        changed "/usr/local/sbin/polym-share-cleanup"
    else
        skip "/usr/local/sbin/polym-share-cleanup"
    fi

    local def tmp
    def="$(p /etc/default/polym-cleanup)"
    if [ ! -f "$def" ] || [ -n "${CLEANUP_DAYS_SET:-}" ] || [ -n "${INBOX_DAYS_SET:-}" ]; then
        local cur_cleanup=7 cur_inbox=30
        if [ -f "$def" ]; then
            cur_cleanup="$(sed -n -E 's/^CLEANUP_DAYS=([0-9]+).*/\1/p' "$def" | tail -n1)"
            cur_inbox="$(sed -n -E 's/^INBOX_DAYS=([0-9]+).*/\1/p' "$def" | tail -n1)"
        fi
        tmp="$(tmpfile)"
        render "$TEMPLATES/polym-cleanup.default" "$tmp" \
            "CLEANUP_DAYS=${CLEANUP_DAYS_SET:-${cur_cleanup:-7}}" "INBOX_DAYS=${INBOX_DAYS_SET:-${cur_inbox:-30}}"
        if install_file "$tmp" "$def" 0644 root root; then
            changed "/etc/default/polym-cleanup"
        else
            skip "/etc/default/polym-cleanup"
        fi
    else
        skip "/etc/default/polym-cleanup"
    fi

    if install_file "$TEMPLATES/polym-share-cleanup.cron" "$(p /etc/cron.d/polym-share-cleanup)" 0644 root root; then
        changed "/etc/cron.d/polym-share-cleanup"
    else
        skip "/etc/cron.d/polym-share-cleanup"
    fi
}

http_code() {
    curl -s -o /dev/null -w '%{http_code}' --max-time 5 "$1" || true
}

step_verify() {
    [ "$DRY_RUN" = 1 ] && return 0
    local code url
    # Through Traefik, like real clients: on the server a request from the host itself to
    # the bridge address times out, while Traefik reaches it fine.
    if [ "$SKIP_TRAEFIK" = 1 ]; then
        url="http://$ONBOARD_ADDR/polym/onboard/health"
    else
        url="https://$DOMAIN/polym/onboard/health"
    fi
    for _ in $(seq 1 10); do
        code="$(http_code "$url")"
        [ "$code" = 200 ] && break
        sleep 1
    done
    [ "$code" = 200 ] || fail "gateway onboard không trả lời ($url, mã $code)"
    ok "gateway onboard trả 200 ($url)"

    code="$(http_code "http://$WT0_IP:$PRIVATE_PORT/me")"
    case "$code" in
        000) fail "gateway private không trả lời ở http://$WT0_IP:$PRIVATE_PORT" ;;
        *) ok "gateway private trả lời (mã $code từ chính server)" ;;
    esac

    smb_listening || fail "Samba không nghe trên :445"
    ok "Samba nghe trên :445"
}
