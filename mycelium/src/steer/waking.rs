//! Waking a parked session by its holder's wake file.

use std::path::Path;
use std::{fs, io};

/// Wakes the session whose wake file is `file`, for the steer left for
/// `address`: its holder reads the file once it appears and removes it.
///
/// # Errors
///
/// When the file can't be written.
pub fn wake(file: &Path, address: &str) -> io::Result<()> {
    let said = serde_json::json!({ "steered": address, "at": super::named_now() });
    fs::write(file, format!("{said}\n"))
}
