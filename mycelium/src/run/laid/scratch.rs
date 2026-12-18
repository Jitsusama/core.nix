//! The scratch a stranger's run that is laid begins in, as the node
//! that laid it keeps whose it is. A stranger's run begins in a
//! scratch its machine's node makes for it alone and takes away as
//! the run ends ([`crate::run::stranger`]). A laid run goes on past
//! the one line its laying is answered with, and past its node
//! starting again, so the node writes the scratch's path beside the
//! run's record as it lays it ([`keep`]), and a scratch so written
//! is its run's for as long as that run runs ([`held`]): its holder
//! holds the run's lock, or it is being laid.
//!
//! Both the path and the lock stand in the folder the node keeps
//! its laid runs in, which its account alone opens. Nothing the
//! run's own account can reach says a scratch is held, so a
//! stranger's code keeps none past its holder and lets none go. A
//! lock goes with the process that took it, so the scratch of a
//! holder that ended, or was killed whole, is one the node lets go
//! the next time it looks. No holder takes a scratch away: the
//! node does, as the account that wrote there where its own hand
//! is refused.

use std::os::unix::ffi::OsStrExt as _;
use std::path::Path;
use std::{fs, io};

/// The kind of file a laid run's scratch is written in, beside its
/// record.
pub(super) const KIND: &str = "scratch";

/// Writes beside the record of the run `letters` name, in `kept`,
/// that it begins in `scratch`.
///
/// # Errors
///
/// When the folder can't be written.
pub(super) fn keep(kept: &Path, letters: &str, scratch: &Path) -> io::Result<()> {
    fs::write(
        super::file(kept, letters, KIND),
        scratch.as_os_str().as_bytes(),
    )
}

/// Whether a laid run kept in `kept` that runs began in `scratch`.
#[must_use]
pub fn held(kept: &Path, scratch: &Path) -> bool {
    let begun_there = |letters: &str| {
        let said = fs::read(super::file(kept, letters, KIND));
        said.is_ok_and(|said| said == scratch.as_os_str().as_bytes())
    };
    let mut all = super::all(kept).into_iter();
    all.any(|(letters, _, runs)| runs && begun_there(&letters))
}
