#!/usr/bin/env bats

load helpers

setup() {
    SHARE="$BATS_TEST_TMPDIR/share"
    CONF="$BATS_TEST_TMPDIR/polym-cleanup"
    mkdir -p "$SHARE/_inbox/an/batch" "$SHARE/_inbox/binh" "$SHARE/project/old" "$SHARE/project/new"
    printf 'CLEANUP_DAYS=7\nINBOX_DAYS=30\n' >"$CONF"
    export POLYM_SHARE_DIR="$SHARE" POLYM_CLEANUP_CONF="$CONF"
}

age() { touch -d "$1 days ago" "$2"; }

@test "files outside _inbox older than CLEANUP_DAYS are removed, newer kept" {
    echo x >"$SHARE/project/old/a.txt"; age 8 "$SHARE/project/old/a.txt"
    echo x >"$SHARE/project/new/b.txt"; age 6 "$SHARE/project/new/b.txt"
    run "$SERVER_DIR/sbin/polym-share-cleanup"
    [ "$status" -eq 0 ]
    [ ! -e "$SHARE/project/old/a.txt" ]
    [ ! -d "$SHARE/project/old" ]
    [ -e "$SHARE/project/new/b.txt" ]
}

@test "_inbox uses INBOX_DAYS and keeps user folders even when empty" {
    echo x >"$SHARE/_inbox/an/batch/f8.bin"; age 8 "$SHARE/_inbox/an/batch/f8.bin"
    echo x >"$SHARE/_inbox/an/f31.bin"; age 31 "$SHARE/_inbox/an/f31.bin"
    run "$SERVER_DIR/sbin/polym-share-cleanup"
    [ "$status" -eq 0 ]
    [ -e "$SHARE/_inbox/an/batch/f8.bin" ]
    [ ! -e "$SHARE/_inbox/an/f31.bin" ]
    [ -d "$SHARE/_inbox/an" ]
    [ -d "$SHARE/_inbox/binh" ]
    [ -d "$SHARE/_inbox" ]
}

@test "thresholds come from the config file" {
    printf 'CLEANUP_DAYS=3\nINBOX_DAYS=5\n' >"$CONF"
    echo x >"$SHARE/project/new/b.txt"; age 4 "$SHARE/project/new/b.txt"
    echo x >"$SHARE/_inbox/an/f6.bin"; age 6 "$SHARE/_inbox/an/f6.bin"
    run "$SERVER_DIR/sbin/polym-share-cleanup"
    [ ! -e "$SHARE/project/new/b.txt" ]
    [ ! -e "$SHARE/_inbox/an/f6.bin" ]
}

@test "invalid thresholds fall back to defaults" {
    printf 'CLEANUP_DAYS=0\nINBOX_DAYS=abc\n' >"$CONF"
    echo x >"$SHARE/project/new/b.txt"; age 6 "$SHARE/project/new/b.txt"
    run "$SERVER_DIR/sbin/polym-share-cleanup"
    [ "$status" -eq 0 ]
    [ -e "$SHARE/project/new/b.txt" ]
}

@test "missing share directory is not an error" {
    export POLYM_SHARE_DIR="$BATS_TEST_TMPDIR/nope"
    run "$SERVER_DIR/sbin/polym-share-cleanup"
    [ "$status" -eq 0 ]
}
