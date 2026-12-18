//! What a machine's name may be where a take's word names an agents'
//! machine or a reading's sentence draws a name, the two that ask it, so
//! nothing else that might stand there is ever taken or said. A
//! take's word is held to it as it is asked at a socket and again as
//! it is read back from the file a node keeps it in, which another
//! hand may have laid.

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
