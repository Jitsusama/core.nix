//! The words the sending end of a bulk stream gives a part up in:
//! what a carry reads as the part's refusal where it was the sender,
//! and no word of the landing end, that ended it.

/// What is said where `to`'s node refused the ask as words no key
/// may say: it is from before the bulk ask.
#[must_use]
pub fn old_node(to: &str) -> String {
    todo!("{to}'s node is from before the ask")
}

/// What is said where the only way kept to `to` is the name the
/// node's start gives, which no key proves.
#[must_use]
pub fn unproved(to: &str) -> String {
    todo!("no key proves {to}")
}

/// What is said where the way kept to `to` is a provider's program.
#[must_use]
pub fn by_program(to: &str) -> String {
    todo!("{to} is reached by a program")
}

/// What is said where the node keeps no way to `to` at all.
#[must_use]
pub fn no_way(to: &str) -> String {
    todo!("no way is kept to {to}")
}

/// What `here` says where it holds no done file of its own that
/// names the parts of `session`.
#[must_use]
pub fn no_parts_said(here: &str, session: &str) -> String {
    todo!("{here} holds no done file of {session}")
}

/// What `here` says where `file` holds `holds` bytes on its disk and
/// its done file says `says`.
#[must_use]
pub fn another_length(here: &str, file: &str, holds: u64, says: u64) -> String {
    todo!("{here} holds {holds} bytes of {file}, not {says}")
}

/// What `here` says where it couldn't read `file`, with `why` as its
/// system says it.
#[must_use]
pub fn unread(here: &str, file: &str, why: &str) -> String {
    todo!("{here} couldn't read {file}: {why}")
}

/// What is said where the stream to `to` ended
/// [`super::ENDED_MOST`] times running with no more of `file` staged
/// there.
#[must_use]
pub fn ended_often(to: &str, file: &str) -> String {
    todo!("the stream to {to} ended too often at {file}")
}

/// What is said where `to` left a chunk of `file` out by its sum
/// each of the [`super::CHUNK_TRIES`] times it was sent.
#[must_use]
pub fn chunk_refused(to: &str, file: &str) -> String {
    todo!("{to} left a chunk of {file} out too often")
}
