//! What a hold's record says its viewers draw, as one that isn't its
//! holder reads it. A terminal about to join reads it to know whether
//! its holder takes such names at all, since a holder that doesn't
//! know their frame stops reading the terminal that sent it.

use std::ffi::OsStr;
use std::path::Path;

use serde::Deserialize;

use super::Held;
use crate::hosted_attach::viewer;

/// What a hold's record says of what its viewers draw.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Kept {
    /// Nothing, its record bearing no such key: its holder reads no
    /// such names, and takes their frame as one it doesn't know.
    Unsaid,
    /// The names every terminal joined to it now said its viewer
    /// draws; none where no terminal is joined or one of them said
    /// none.
    Names(Vec<String>),
}

/// What the record at `record` says its hold's viewers draw, read as
/// [`super::recorded`] reads it. None where that reads no hold there,
/// or where the names break the shape a viewer's list has
/// ([`viewer::named`]): only a holder's own word is taken, and a
/// holder writes no other.
#[must_use]
pub fn kept(record: &Path) -> Option<Kept> {
    #[derive(Deserialize)]
    struct Said {
        #[serde(flatten)]
        _held: Held,
        viewers_say: Option<Vec<String>>,
    }
    let (said, _) = super::read_whole(record)?;
    let Said { viewers_say, .. } = serde_json::from_slice(&said).ok()?;
    let Some(names) = viewers_say else {
        return Some(Kept::Unsaid);
    };
    // Read as the list a terminal says them in, so a name that holds
    // a comma, or none at all, is no list a holder wrote.
    viewer::named(Some(OsStr::new(&names.join(","))))
        .ok()
        .filter(|shaped| *shaped == names)
        .map(Kept::Names)
}
