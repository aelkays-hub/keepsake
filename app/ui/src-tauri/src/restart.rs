//! Restarting the app by itself, to finish restoring a backup (ADR-088).
//!
//! Tauri's own restart does not work here: on Windows everything the app
//! starts is in a job that ends with it (`close_helpers_with_app`), the
//! restarted app too. This one is started outside the job, at exit. It then
//! waits until the old process is gone, so the two never have the library
//! or the WebView2 folder open together: it reads its standard input, whose
//! other end the old process holds and never closes, until the end.

use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};

/// Set for a process that was started by [`at_exit`].
const WAIT: &str = "KEEPSAKE_WAIT_FOR_EXIT";

static WANTED: AtomicBool = AtomicBool::new(false);

/// Exit, and start again.
pub fn request(app: &tauri::AppHandle) {
    WANTED.store(true, Ordering::SeqCst);
    app.exit(0);
}

/// The last thing before the process ends. When it cannot start, the user
/// opens Keepsake again; nothing is lost.
pub fn at_exit() {
    if !WANTED.load(Ordering::SeqCst) {
        return;
    }
    let started = std::env::current_exe().and_then(|exe| {
        let mut cmd = Command::new(exe);
        cmd.env(WAIT, "1").stdin(Stdio::piped());
        keepsake_core::external::outlive_app(&mut cmd);
        cmd.spawn()
    });
    match started {
        // Kept open until this process is gone: that is the signal.
        Ok(child) => std::mem::forget(child),
        Err(e) => tracing::warn!("Keepsake could not restart by itself: {e}"),
    }
}

/// At start-up, before anything is opened: wait for the process this one
/// replaces.
pub fn wait_for_old() {
    if std::env::var_os(WAIT).is_none() {
        return;
    }
    std::env::remove_var(WAIT);
    let _ = std::io::copy(&mut std::io::stdin().lock(), &mut std::io::sink());
    // The old one's WebView2 processes end just after it.
    std::thread::sleep(std::time::Duration::from_millis(500));
}
