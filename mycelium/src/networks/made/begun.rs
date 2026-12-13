//! When a session began, read off its id.

/// When the session of `id`, a UUID version 7, began: the milliseconds
/// since the epoch its first 48 bits hold.
pub(crate) fn begun(id: &str) -> Option<String> {
    let hex: String = id.chars().filter(|c| *c != '-').take(12).collect();
    let millis = i64::from_str_radix(&hex, 16).ok()?;
    let at = jiff::Timestamp::from_millisecond(millis).ok()?;
    Some(at.to_string())
}
