//! The places a provider says bear a mark: what the cases ask of
//! the reading, laid before it is built, so each of them fails on
//! a program never asked.

#[cfg(test)]
mod tests;

/// One place a provider's program says bears a mark.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Marked {
    /// The name its node says for itself.
    pub machine: String,
    /// Where it is, in its provider's own words.
    pub place: String,
    /// Whether it rents its disks and no cores.
    pub stopped: bool,
    /// The second it last stopped, where it is stopped and the
    /// program says when.
    pub stopped_since: Option<i64>,
}

/// Asks `program` which places bear `mark`, for `asker`.
///
/// # Errors
///
/// Always, yet: no program is asked.
#[expect(
    clippy::unused_async,
    reason = "the ask it stands in for waits on a program"
)]
pub async fn marked(program: &str, mark: &str, asker: &str) -> Result<Vec<Marked>, String> {
    Err(format!(
        "{program} isn't asked the places that bear {mark} for {asker} yet"
    ))
}

/// The places `program` wrote as `text`, a JSON line each.
///
/// # Errors
///
/// Always, yet: no line is read.
pub(super) fn read(program: &str, text: &str) -> Result<Vec<Marked>, String> {
    Err(format!(
        "{program} wrote {} bytes that nothing reads yet",
        text.len()
    ))
}
