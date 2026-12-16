//! The words a bulk stream is refused in. Each names the machine that
//! refuses first and ends on a way, and each stays under [`MOST`]
//! characters whatever names fill it: a name longer than its bound is
//! said by its two ends ([`short`]), so a refusal is one line a
//! person reads whole where a carry quotes it.

/// A refusal is shorter than this many characters.
pub const MOST: usize = 240;

/// `name`, or its two ends about `..` where it is longer than `most`
/// characters, `most` characters in all.
#[must_use]
pub fn short(name: &str, most: usize) -> String {
    todo!("{name} is said in {most} characters at the most")
}

/// What the landing end `here` says of a line that is no line of a
/// bulk stream, or none in its place.
#[must_use]
pub fn no_line(here: &str) -> String {
    todo!("{here} says a line is none of a bulk stream")
}

/// What `here` says of a part no done file it holds from `from`
/// names so: the same whatever is unlike, so it tells a sender
/// nothing of what is held.
#[must_use]
pub fn no_done_file(here: &str, from: &str, file: &str) -> String {
    todo!("{here} says no done file from {from} names {file}")
}

/// What `here` says before a session's first part where its disk,
/// `used` of `size` bytes used, would pass 63 hundredths with `sum`
/// bytes of parts and `part` bytes more.
#[must_use]
pub fn disk_first(here: &str, (used, size): (u64, u64), (sum, part): (u64, u64)) -> String {
    todo!("{here} says {used} of {size} is too full for {sum} and {part}")
}

/// What `here` says at a part where laying `left` bytes more of
/// `file` would take its disk, `used` of `size` bytes used, past 70
/// hundredths.
#[must_use]
pub fn disk_each(here: &str, file: &str, (used, size): (u64, u64), left: u64) -> String {
    todo!("{here} says {used} of {size} is too full for {left} of {file}")
}

/// What `here` says where a piece of its bulk folder for `quest` is
/// a link.
#[must_use]
pub fn a_link(here: &str, quest: &str) -> String {
    todo!("{here} says a piece of {quest}'s bulk folder is a link")
}

/// What `here` says where its bulk folder for `quest` is no real
/// folder owned as it expects.
#[must_use]
pub fn not_owned(here: &str, quest: &str) -> String {
    todo!("{here} says {quest}'s bulk folder is owned as none should be")
}

/// What `here` says where it lands as many streams as it may.
#[must_use]
pub fn all_taken(here: &str) -> String {
    todo!("{here} says it lands as many streams as it may")
}

/// What `here` says where it lands a stream from `from` already.
#[must_use]
pub fn one_a_pair(here: &str, from: &str) -> String {
    todo!("{here} says it lands a stream from {from} already")
}

/// What `here` says of a chunk of `file` that starts elsewhere than
/// `staged`, or holds more than a chunk may.
#[must_use]
pub fn not_there(here: &str, file: &str, staged: u64) -> String {
    todo!("{here} says {file} is staged to {staged}")
}

/// What `here` says where `file`, whole, hashes to another sum than
/// its done file names.
#[must_use]
pub fn another_sum(here: &str, file: &str) -> String {
    todo!("{here} says {file} hashes to another sum")
}

/// What `here` says where it couldn't write `file`, with `why` as
/// its system says it.
#[must_use]
pub fn unwritten(here: &str, file: &str, why: &str) -> String {
    todo!("{here} says it couldn't write {file}: {why}")
}
