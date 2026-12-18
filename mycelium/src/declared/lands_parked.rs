//! Whether a machine's launcher lands a carried session parked, as
//! the machine declares it, read by itself, so a shape this build
//! can't read spoils nothing else declared.

use super::Declared;

/// A stand-in that reads none, so the cases of
/// `tests/lands_parked.rs` fail until the word is read.
#[must_use]
pub fn lands_parked(_there: Option<&Declared>) -> bool {
    false
}
