//! What a machine's name may be wherever a file or a word names one,
//! so nothing else its writer might put there is ever said or taken.

/// The most bytes a machine's name holds.
pub const MOST_NAME_BYTES: usize = 64;

/// Whether `name` could be a machine's: letters, digits, dashes, dots
/// and underscores, up to [`MOST_NAME_BYTES`] of them.
#[must_use]
pub fn names_a_machine(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= MOST_NAME_BYTES
        && name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.'))
}
