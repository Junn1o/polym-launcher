use std::io;
use std::os::windows::ffi::OsStrExt;
use std::path::Path;

use polym_core::transfer::{InboxView, Notify, OfferView, ReceiveOs};
use tauri::{AppHandle, Manager, UserAttentionType};
use tauri_plugin_notification::NotificationExt;
use windows_sys::Win32::Storage::FileSystem::{
    FILE_ATTRIBUTE_HIDDEN, GetDiskFreeSpaceExW, GetFileAttributesW, INVALID_FILE_ATTRIBUTES,
    SetFileAttributesW,
};

fn wide(p: &Path) -> Vec<u16> {
    p.as_os_str().encode_wide().chain(Some(0)).collect()
}

pub struct WinReceiveOs;

impl ReceiveOs for WinReceiveOs {
    fn free_space(&self, dir: &Path) -> io::Result<u64> {
        let mut free = 0u64;
        // SAFETY: `wide` is NUL-terminated and `free` outlives the call.
        let ok = unsafe {
            GetDiskFreeSpaceExW(wide(dir).as_ptr(), &mut free, std::ptr::null_mut(), std::ptr::null_mut())
        };
        if ok == 0 { Err(io::Error::last_os_error()) } else { Ok(free) }
    }

    fn hide(&self, dir: &Path) -> io::Result<()> {
        let w = wide(dir);
        // SAFETY: `w` is NUL-terminated.
        let attrs = unsafe { GetFileAttributesW(w.as_ptr()) };
        if attrs == INVALID_FILE_ATTRIBUTES {
            return Err(io::Error::last_os_error());
        }
        // SAFETY: as above.
        if unsafe { SetFileAttributesW(w.as_ptr(), attrs | FILE_ATTRIBUTE_HIDDEN) } == 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(())
    }
}

pub struct TauriNotify {
    pub app: AppHandle,
}

impl TauriNotify {
    fn toast(&self, title: &str, body: &str) {
        if let Err(e) = self.app.notification().builder().title(title).body(body).show() {
            tracing::warn!(error = %e, "không hiện được thông báo");
        }
    }
}

impl Notify for TauriNotify {
    // The answer needs the window: it is brought back even when the launcher only lives in the tray
    // (research R10; toasts on Windows carry no buttons).
    fn offer_arrived(&self, offer: &OfferView) {
        let app = self.app.clone();
        let _ = self.app.run_on_main_thread(move || {
            crate::show_main(&app);
            if let Some(w) = app.get_webview_window("main") {
                let _ = w.set_always_on_top(true);
                let _ = w.request_user_attention(Some(UserAttentionType::Critical));
            }
        });
        self.toast(
            &format!("{} muốn gửi bạn {} file", offer.user_name, offer.files.len()),
            "Mở Polym để chấp nhận hoặc từ chối.",
        );
    }

    fn offers_pending(&self, count: usize) {
        if count > 0 {
            return;
        }
        let app = self.app.clone();
        let _ = self.app.run_on_main_thread(move || {
            if let Some(w) = app.get_webview_window("main") {
                let _ = w.set_always_on_top(false);
            }
        });
    }

    fn received(&self, sender: &str, files: usize, _dir: &Path) {
        self.toast(&format!("Đã nhận {files} file từ {sender}"), "Mở Polym để mở thư mục.");
    }

    fn inbox(&self, inbox: &InboxView) {
        let files: usize = inbox.by_sender.iter().map(|s| s.files).sum();
        if files > 0 {
            self.toast(&format!("Bạn có {files} file trong hộp thư"), "Mở Polym để lưu về máy.");
        }
    }

    fn receiving(&self, on: bool) {
        crate::set_tray_receiving(&self.app, on);
    }
}
