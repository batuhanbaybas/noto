//! Hiding the button for a while, without turning it off. A button parked over
//! another app's control gets in the way, so the user can tuck it away with a
//! right click; it comes back by itself after a short while.

use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use tauri::{AppHandle, Manager};

use super::error::FabError;
use super::store;
use super::window::{self, LABEL};

/// How long the button stays hidden before it returns on its own.
const SNOOZE: Duration = Duration::from_secs(60);

/// Counts hide requests so an old timer cannot reveal a newer hide.
#[derive(Default)]
pub struct Snooze(AtomicU64);

/// Hides the button now and brings it back after `SNOOZE`.
pub fn hide(app: &AppHandle) -> Result<(), FabError> {
    let Some(window) = app.get_webview_window(LABEL) else {
        return Ok(());
    };
    super::tip::hide(app);
    window.hide()?;
    super::status::notify(app);
    let ticket = app.state::<Snooze>().0.fetch_add(1, Ordering::SeqCst) + 1;
    let app = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(SNOOZE);
        if app.state::<Snooze>().0.load(Ordering::SeqCst) == ticket {
            let _ = reveal(&app);
        }
    });
    Ok(())
}

/// Shows the button again, unless the user turned it off in the meantime.
pub fn reveal(app: &AppHandle) -> Result<(), FabError> {
    app.state::<Snooze>().0.fetch_add(1, Ordering::SeqCst);
    if store::is_enabled(app) {
        window::open(app)?;
    }
    super::status::notify(app);
    Ok(())
}
