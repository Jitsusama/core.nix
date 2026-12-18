//! The words a bulk stream is refused in. Each names the machine that
//! refuses first and ends on a way, and each stays under [`MOST`]
//! characters whatever names fill it: a name longer than its bound is
//! said by its two ends ([`short`]), so a refusal is one line a
//! person reads whole where a carry quotes it.

use super::{CHUNK, PART_PAST, SERVED_MOST, WHOLE_PAST};

/// A refusal is shorter than this many characters.
pub const MOST: usize = 240;

/// The most of a machine's name a refusal says.
pub(super) const MACHINE: usize = 36;

/// The most of a part's file name a refusal says: a session's id of
/// 36 letters, as pi gives them, with `.scratch.`, three digits and
/// `.tar`.
pub(super) const FILE: usize = 52;

/// The most of a quest's id a refusal says.
const QUEST: usize = 24;

/// The most of an error's own words a refusal says.
pub(super) const WHY: usize = 60;

/// `name`, or its two ends about `..` where it is longer than `most`
/// characters, `most` characters in all.
#[must_use]
pub fn short(name: &str, most: usize) -> String {
    let letters: Vec<char> = name.chars().collect();
    if letters.len() <= most {
        return name.to_owned();
    }
    let kept = most.saturating_sub(2);
    let head = kept.div_ceil(2);
    let first: String = letters[..head].iter().collect();
    let last: String = letters[letters.len() - (kept - head)..].iter().collect();
    format!("{first}..{last}")
}

/// What the words a line that is no line of a stream is refused in
/// hold ([`no_line`]), whatever machine says them: a node from before
/// a fetch answers one so, which is how the end that asked it knows.
pub const NO_SUCH_LINE: &str = "reads no line of a bulk stream in that";

/// The most of a machine's name a sentence that says two machines
/// twice beside a session's id says.
const FOUR_NAMES: usize = 23;

/// The most of a session's id a refusal says.
pub(super) const SESSION: usize = 40;

/// What the landing end `here` says of a line that is no line of a
/// bulk stream, or none in its place.
#[must_use]
pub fn no_line(here: &str) -> String {
    let here = short(here, MACHINE);
    format!(
        "{here} {NO_SUCH_LINE}: a part or a chunk, one line of JSON under 1024 bytes; send a \
         part's line first"
    )
}

/// What `here` says of a fetch `from` asked of `session`'s parts
/// that no carry it made marked as going to `from`: the same
/// whatever is unlike, so it tells the asker nothing of what is
/// held.
#[must_use]
pub fn no_carry_going(here: &str, from: &str, session: &str) -> String {
    let (here, from, session) = (
        short(here, FOUR_NAMES),
        short(from, FOUR_NAMES),
        short(session, SESSION),
    );
    format!(
        "{here} holds no done file of its own naming parts of {session} for a carry going to \
         {from}; carry it to {from} from {here} and fetch again"
    )
}

/// What `here` says of a part no done file it holds from `from`
/// names so: the same whatever is unlike, so it tells a sender
/// nothing of what is held.
#[must_use]
pub fn no_done_file(here: &str, from: &str, file: &str) -> String {
    let (here, from, file) = (
        short(here, MACHINE),
        short(from, MACHINE),
        short(file, FILE),
    );
    format!(
        "{here} holds no done file from {from} naming {file} with those bytes and sums; carry \
         again once its handover has crossed"
    )
}

/// The most of the file of a pass's part a refusal says: a session's
/// id of 36 letters with `.ahead.`, two numbers of two digits and
/// `.tar`, which keeps the sentence under its bound.
const FILE_AHEAD: usize = 52;

/// What `here` says of a part of a pass ahead that no ahead file it
/// holds from `from` names so, at that pass: the same whatever is
/// unlike, as of a carry's part ([`no_done_file`]).
#[must_use]
pub fn no_ahead_file(here: &str, from: &str, file: &str) -> String {
    let (here, from, file) = (
        short(here, MACHINE),
        short(from, MACHINE),
        short(file, FILE_AHEAD),
    );
    format!(
        "{here} holds no ahead file from {from} naming {file} with those bytes and sums; send \
         that pass again once its ahead file has crossed"
    )
}

/// What `here` says of a file an act handed, sent by `from`, that no
/// session of its hypha wrote it awaits from there
/// ([`super::awaited`]): the same whatever is unlike.
#[must_use]
pub fn not_awaited(here: &str, from: &str, file: &str) -> String {
    let (here, from, file) = (
        short(here, MACHINE),
        short(from, FOUR_NAMES),
        short(file, FILE),
    );
    format!(
        "{here} takes no {file} from {from}: no session of that hypha awaits it; say it is \
         awaited, in the hypha's scratch, and ask the act again"
    )
}

/// What `here` says of a file an act handed that holds `bytes`,
/// more than the `most` it is awaited at.
#[must_use]
pub fn past_awaited(here: &str, file: &str, bytes: u64, most: u64) -> String {
    let (here, file) = (short(here, MACHINE), short(file, FILE));
    format!(
        "{here} takes no {file}: it holds {bytes} bytes and is awaited at {most} at the \
         most; await more and ask the act again"
    )
}

/// What `here` says before a session's first part where its disk,
/// `used` of `size` bytes used, would pass [`WHOLE_PAST`] hundredths
/// with `sum` bytes of parts and `part` bytes more.
#[must_use]
pub fn disk_first(here: &str, (used, size): (u64, u64), (sum, part): (u64, u64)) -> String {
    let here = short(here, MACHINE);
    let percent = percent(used, size);
    let within = hundredths(size, WHOLE_PAST);
    let need = (u128::from(used) + u128::from(sum) + u128::from(part)).saturating_sub(within);
    format!(
        "{here}'s disk is {percent}% used, and {sum} bytes of parts and one part more would \
         take it past {WHOLE_PAST}%; free {need} bytes there or carry to another machine"
    )
}

/// What `here` says at a part where laying `left` bytes more of
/// `file` would take its disk, `used` of `size` bytes used, past
/// [`PART_PAST`] hundredths.
#[must_use]
pub fn disk_each(here: &str, file: &str, (used, size): (u64, u64), left: u64) -> String {
    let (here, file) = (short(here, MACHINE), short(file, FILE));
    let percent = percent(used, size);
    format!(
        "{here}'s disk would pass {PART_PAST}% used by laying {file}: it is {percent}% used \
         with {left} bytes to come; free space there and send again from what is staged"
    )
}

/// What `here` says where a piece of its bulk folder for `quest` is
/// a link.
#[must_use]
pub fn a_link(here: &str, quest: &str) -> String {
    let (here, quest) = (short(here, MACHINE), short(quest, QUEST));
    format!(
        "{here} lays no part of {quest}: a piece of its bulk folder there is a link; take the \
         link away on {here} and send again"
    )
}

/// What `here` says where its bulk folder for `quest` is no real
/// folder owned as it expects.
#[must_use]
pub fn not_owned(here: &str, quest: &str) -> String {
    let (here, quest) = (short(here, MACHINE), short(quest, QUEST));
    format!(
        "{here} lays no part of {quest}: its bulk folder there is no folder of the account \
         and group it expects; see its owner, group and mode on {here} and send again"
    )
}

/// What `here` says where it lands as many streams as it may.
#[must_use]
pub fn all_taken(here: &str) -> String {
    let here = short(here, MACHINE);
    format!(
        "{here} serves {SERVED_MOST} bulk streams at once and all are taken; dial again in a \
         minute"
    )
}

/// What `here` says where it lands a stream from `from` already.
#[must_use]
pub fn one_a_pair(here: &str, from: &str) -> String {
    let (here, from) = (short(here, MACHINE), short(from, MACHINE));
    format!("{here} already takes a bulk stream from {from}; send again once that one ends")
}

/// What `here` says of a chunk of `file` that starts elsewhere than
/// `staged`, or holds more than a chunk may.
#[must_use]
pub fn not_there(here: &str, file: &str, staged: u64) -> String {
    let (here, file) = (short(here, MACHINE), short(file, FILE));
    format!(
        "{here} holds {file} staged to byte {staged} and takes a chunk of {CHUNK} bytes at \
         most that starts there; send from there"
    )
}

/// What `here` says where `file`, whole, hashes to another sum than
/// its done file names.
#[must_use]
pub fn another_sum(here: &str, file: &str) -> String {
    let (here, file) = (short(here, MACHINE), short(file, FILE));
    format!(
        "{here} dropped what it staged of {file}: whole on its disk it hashes to another sum \
         than its done file names; send it again from its start"
    )
}

/// What `here` says where it couldn't write `file`, with `why` as
/// its system says it.
#[must_use]
pub fn unwritten(here: &str, file: &str, why: &str) -> String {
    let (here, file, why) = (short(here, MACHINE), short(file, FILE), short(why, WHY));
    format!(
        "{here} couldn't write {file} ({why}); see its bulk folder and send again, which \
         goes on from what is staged"
    )
}

/// `used` of `size` in whole hundredths, rounded down; a disk of no
/// size is full.
fn percent(used: u64, size: u64) -> u128 {
    if size == 0 {
        return 100;
    }
    u128::from(used) * 100 / u128::from(size)
}

/// How many bytes `past` hundredths of `size` are.
pub(super) fn hundredths(size: u64, past: u64) -> u128 {
    u128::from(size) * u128::from(past) / 100
}
