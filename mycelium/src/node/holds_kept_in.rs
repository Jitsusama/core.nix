//! Where a node keeps the lines of its holds: the folder made for it,
//! this account's alone.

use std::path::Path;

use super::comes_back;

/// Makes `folder` the one a node keeps the lines of its holds in
/// ([`comes_back`]): the folder itself and none above it, for this
/// account alone. What it gives: a node told where to keep them
/// says as it starts whether it can.
///
/// # Errors
///
/// When the folder can't be made, or one there is no folder, is
/// another account's or is open to others, saying which.
pub fn holds_kept_in(folder: &Path) -> Result<(), String> {
    (comes_back::Kept::named(folder).made()).map_err(|error| error.to_string())
}
