//! A guarded swap whose reading is still owed, noted beside the
//! package's versions from just before `current` moves until what
//! became of the swap is kept (swap.rs).
//!
//! A run stopped once the link had moved, or one that failed there,
//! would leave the swap made with no line of it, and `pi-packages
//! status` saying the commit still waits. So the swap is noted first, as
//! the line that says it went unread, and the next run keeps that line
//! where `current` names the commit the note was for: a note whose swap
//! was never made, or was turned back, is dropped.

use std::fs;
use std::io::ErrorKind;
use std::path::PathBuf;

use crate::moves::{self, Move};
use crate::version::Place;

fn file(place: &Place) -> PathBuf {
    place.dir.join("reading-owed")
}

/// Note that the swap `unread` says is to be read.
///
/// # Errors
///
/// Says why the note couldn't be written.
pub fn owe(place: &Place, unread: &Move) -> Result<(), String> {
    let path = file(place);
    fs::write(&path, format!("{}\n", moves::line(unread)))
        .map_err(|error| format!("{}: {error}", path.display()))
}

/// The swap was read and what it came to kept: nothing is owed. A note
/// that can't be removed is kept by the next run, as a second line of a
/// swap already said.
pub fn read(place: &Place) {
    let _ = fs::remove_file(file(place));
}

/// Keep, as a swap that went unread, one a run before this noted and
/// never read.
///
/// # Errors
///
/// Says why the note couldn't be read, kept or removed.
pub fn settle(place: &Place) -> Result<(), String> {
    let path = file(place);
    let shown = |error: std::io::Error| format!("{}: {error}", path.display());
    let noted = match fs::read_to_string(&path) {
        Ok(noted) => noted,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(shown(error)),
    };
    let installed = place.current_commit();
    if let Some(unread) =
        moves::read(noted.trim()).filter(|unread| installed.as_deref() == Some(unread.to.as_str()))
    {
        moves::keep(place, &unread)?;
    }
    fs::remove_file(&path).map_err(shown)
}
