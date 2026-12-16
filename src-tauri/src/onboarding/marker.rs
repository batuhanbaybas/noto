//! "The tutorial was handled on this device", stored as a marker file in the
//! app data directory (like the launch-at-login marker). Deliberately not a
//! schema change: an older noto refuses to open a database migrated by a newer one.

use std::path::Path;

const MARKER_FILE: &str = ".tutorial-seen";

pub fn is_seen(dir: &Path) -> bool {
    dir.join(MARKER_FILE).exists()
}

pub fn mark_seen(dir: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(dir)?;
    std::fs::write(dir.join(MARKER_FILE), b"")
}
