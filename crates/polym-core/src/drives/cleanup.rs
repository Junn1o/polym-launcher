use crate::drives::reconcile::is_ours;
use crate::drives::{DriveConfig, DriveKind, DriveOs, LetterState};

// FR-018, run by the uninstaller: removes the drives, credential, zone entry and labels the launcher added.
// Every step is tried even if an earlier one fails, and nothing outside the launcher's own is touched.
pub fn cleanup(os: &dyn DriveOs, config: &dyn DriveConfig) {
    let Some(ip) = config.server_ip() else { return };
    let letters = config.letters();
    for kind in DriveKind::ALL {
        let letter = letters.get(kind);
        if let LetterState::Network { remote, .. } = os.letter_state(letter)
            && is_ours(&remote, &[ip])
            && let Err(code) = os.unmap(letter)
        {
            tracing::warn!(%letter, win32 = code, "gỡ cài đặt: không gỡ được ổ");
        }
        os.clear_label(ip, kind.share());
    }
    if let Err(code) = os.delete_credential(ip) {
        tracing::warn!(win32 = code, "gỡ cài đặt: không xoá được thông tin đăng nhập ổ mạng");
    }
    if let Err(code) = os.clear_zone() {
        tracing::warn!(win32 = code, "gỡ cài đặt: không xoá được mục vùng Intranet");
    }
}
