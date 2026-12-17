//! A laid run's holder: the process that starts the run's words,
//! keeps what they say and writes how they ended.

use std::io;
use std::path::Path;

/// What a holder's one line opens with once it holds its run.
pub const HELD: &str = "held ";

/// What a holder's one line opens with where its run didn't start.
pub const FAILED: &str = "failed: ";

/// Holds the run whose record lies at `path`, starting `words`.
///
/// # Errors
///
/// When the record isn't one a node laid.
pub async fn hold(
    path: &Path,
    _words: &[String],
    _says: impl FnOnce(Result<i64, &str>) -> io::Result<()>,
    _stopped: impl Future<Output = ()>,
) -> io::Result<()> {
    Err(io::Error::other(format!(
        "{} is held by nothing yet",
        path.display()
    )))
}
