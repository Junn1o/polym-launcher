CREATE TABLE recovery (
    user_id    TEXT NOT NULL,
    email      TEXT NOT NULL,
    device_id  TEXT NOT NULL CHECK (length(device_id) = 36),
    key_hash   TEXT NOT NULL,
    created_at TEXT NOT NULL,
    PRIMARY KEY (user_id, device_id)
);

CREATE INDEX recovery_email ON recovery (email COLLATE NOCASE);

CREATE TABLE pending_seen (
    user_id       TEXT PRIMARY KEY,
    first_seen_at TEXT NOT NULL
);

CREATE TABLE audit (
    id             INTEGER PRIMARY KEY,
    at             TEXT NOT NULL,
    action         TEXT NOT NULL CHECK (action IN (
        'approve', 'password_reset_private', 'password_reset_onboard',
        'recovery_enroll', 'recovery_revoke', 'peer_rename', 'smb_rotate'
    )),
    target_user_id TEXT,
    source_ip      TEXT,
    result         TEXT NOT NULL
);

CREATE INDEX audit_at ON audit (at);
