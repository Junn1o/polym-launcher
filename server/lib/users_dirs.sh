# shellcheck shell=bash
# Steps 2-3: system users/groups, Samba account, share directories.

ensure_group() {
    if getent group "$1" >/dev/null; then
        skip "group $1"
    elif [ "$DRY_RUN" = 1 ]; then
        say "[DRY-RUN]" "sẽ tạo group $1"
    else
        groupadd --system "$1"
        changed "group $1"
    fi
}

ensure_system_user() {
    local user="$1" group="$2"
    if getent passwd "$user" >/dev/null; then
        skip "user $user"
    elif [ "$DRY_RUN" = 1 ]; then
        say "[DRY-RUN]" "sẽ tạo user $user"
    else
        useradd --system --no-create-home --home-dir /nonexistent --shell /usr/sbin/nologin --gid "$group" "$user"
        changed "user $user"
    fi
}

random_password() {
    local raw
    raw="$(head -c 1024 /dev/urandom | LC_ALL=C tr -dc 'A-Za-z0-9')"
    printf '%s' "${raw:0:24}"
}

step_users() {
    ensure_group polym
    ensure_group polym-gw
    ensure_group polym-admins
    ensure_system_user polym polym
    ensure_system_user polym-gw polym-gw

    local pwfile
    pwfile="$(p /etc/polym/smb-password)"
    mkdir -p "$(p /etc/polym)"
    if pdbedit -L -u polym >/dev/null 2>&1 && [ -s "$pwfile" ]; then
        skip "tài khoản Samba polym (mật khẩu giữ nguyên)"
    elif [ "$DRY_RUN" = 1 ]; then
        say "[DRY-RUN]" "sẽ tạo tài khoản Samba polym"
    else
        local pw
        if [ -s "$pwfile" ]; then
            pw="$(cat "$pwfile")"
        else
            pw="$(random_password)"
            backup_file "$pwfile"
            (umask 077 && printf '%s\n' "$pw" >"$pwfile")
        fi
        printf '%s\n%s\n' "$pw" "$pw" | smbpasswd -a -s polym >/dev/null
        pw=""
        changed "tài khoản Samba polym"
    fi
    if [ -f "$pwfile" ]; then
        ensure_owner_mode "$pwfile" root polym-gw 640 "quyền $pwfile" || true
    fi
}

ensure_dir() {
    local d="$1" owner="$2" group="$3" mode="$4" cur
    if [ ! -d "$d" ]; then
        if [ "$DRY_RUN" = 1 ]; then
            say "[DRY-RUN]" "sẽ tạo $d"
            return
        fi
        mkdir -p "$d"
        chown "$owner:$group" "$d"
        chmod "$mode" "$d"
        changed "thư mục $d"
        return
    fi
    cur="$(stat -c '%U:%G %a' "$d")"
    if [ "$cur" = "$owner:$group $mode" ]; then
        skip "thư mục $d"
    elif [ "$DRY_RUN" = 1 ]; then
        say "[DRY-RUN]" "sẽ đổi quyền $d"
    else
        chown "$owner:$group" "$d"
        chmod "$mode" "$d"
        changed "quyền thư mục $d"
    fi
}

step_dirs() {
    local disk
    # shellcheck disable=SC2153 # DISK is set by install.sh
    disk="$(p "$DISK")"
    ensure_dir "$disk" root root 755
    ensure_dir "$disk/share" polym polym 2775
    ensure_dir "$disk/share/_inbox" polym polym 2775
    ensure_dir "$disk/release" root polym-admins 2775
    ensure_dir "$disk/release/launcher" root polym-admins 2775
    ensure_dir "$disk/tool" root polym-admins 2775
    ensure_dir "$(p /var/lib/polym)" polym-gw polym-gw 750
}
