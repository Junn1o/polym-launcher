#!/usr/bin/env bats

load helpers

setup() {
    setup_stubs
    WRAPPER="$SERVER_DIR/sbin/polym-nb-passwd"
}

@test "valid email runs the admin CLI with the password on stdin only" {
    run bash -c "printf 'S3cret!Pass\n' | '$WRAPPER' an@cty.vn"
    [ "$status" -eq 0 ] || { echo "$output"; false; }
    [ "$(cat "$STUB_STATE/docker-exec.args")" = \
        "exec -i netbird-server /go/bin/netbird-server --config /etc/netbird/config.yaml admin user change-password --email an@cty.vn --password-file -" ]
    [ "$(cat "$STUB_STATE/docker-exec.stdin")" = "S3cret!Pass" ]
    ! grep -q "S3cret" "$STUB_STATE/calls.log"
}

@test "invalid emails are rejected before docker is called" {
    for bad in "a@b" "x;rm -rf /@a.vn" "a b@c.vn" "" "an@cty" "an@@cty.vn"; do
        run bash -c "printf 'pw\n' | '$WRAPPER' '$bad'"
        [ "$status" -eq 2 ] || { echo "accepted: $bad"; false; }
    done
    [ ! -e "$STUB_STATE/docker-exec.args" ]
}

@test "wrong argument count is rejected" {
    run bash -c "printf 'pw\n' | '$WRAPPER'"
    [ "$status" -eq 2 ]
    run bash -c "printf 'pw\n' | '$WRAPPER' a@b.vn extra"
    [ "$status" -eq 2 ]
    [ ! -e "$STUB_STATE/docker-exec.args" ]
}

@test "over-long email is rejected" {
    long="$(printf 'a%.0s' $(seq 1 250))@cty.vn"
    run bash -c "printf 'pw\n' | '$WRAPPER' '$long'"
    [ "$status" -eq 2 ]
}
