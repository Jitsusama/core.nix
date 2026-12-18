//! The words the end that dialled a bulk stream gives a part up in,
//! sending or fetching: what a carry reads as the part's refusal
//! where this end, and no word of the far one, ended it; and the
//! words a node refuses a send, or an ask after one, in. Each ends
//! on a way and stays under [`super::refusals::MOST`] characters
//! whatever names fill it, as the landing end's own do.

use super::refusals::{FILE, MACHINE, SESSION, WHY, short};
use super::sends::IN_HAND_MOST;
use super::{CHUNK_TRIES, ENDED_MOST};

/// The most of a machine's name a sentence that says it twice beside
/// a part's file says.
const TWICE: usize = 28;

/// The most of a provider's program's file name a sentence says.
const PROGRAM: usize = 14;

/// The most of an error's own words a sentence that says its
/// machine twice says: a system's longest plain refusal whole.
const WHY_BESIDE: usize = 34;

/// The most of a machine's name such a sentence says.
const TWICE_BESIDE: usize = 26;

/// What is said where `to`'s node refused the ask as words no key
/// may say: it is from before the bulk ask.
#[must_use]
pub fn old_node(to: &str) -> String {
    let to = short(to, MACHINE);
    format!(
        "{to}'s node is from before the bulk ask, so no part crosses to it; update {to}'s \
         node and carry again"
    )
}

/// What is said where the only way kept to `to` is the name the
/// node's start gives, which no key proves.
#[must_use]
pub fn unproved(to: &str) -> String {
    let to = short(to, TWICE);
    format!(
        "{to} is reached only by the name this node's start gives, which no key proves, so no \
         bulk stream is dialled to it; link {to} by a way passed on or a line of the SSH file \
         and carry again"
    )
}

/// What is said where the way kept to `to` is the provider's program
/// `program`, which ended with `code` and nothing of a stream said.
/// It says what was seen, since a program with no word for a stream
/// and a far node that can't land one end alike, and tells nobody to
/// change a program that is its provider's.
#[must_use]
pub fn by_program(to: &str, program: &str, code: u8) -> String {
    let (to, program) = (short(to, TWICE), short(program, PROGRAM));
    format!(
        "{to} is reached by {program}, which ended with code {code} before any of a bulk \
         stream crossed, as a program with no word for one or a node down or older would; \
         carry again, or to a machine linked over SSH"
    )
}

/// What is said where the way kept to `to` is a provider's program
/// over which its machine has yet to say a name, so nothing holds
/// the place it reaches to a machine.
#[must_use]
pub fn unnamed(to: &str) -> String {
    let to = short(to, MACHINE);
    format!(
        "{to} is reached by a provider's program its machine has said no name over yet, so \
         no bulk stream is dialled to it; carry again once {to}'s link stands"
    )
}

/// What is said where `to`'s node refused a fetch as no line of a
/// stream: it is from before a fetch.
#[must_use]
pub fn old_fetch_node(to: &str) -> String {
    let to = short(to, MACHINE);
    format!(
        "{to}'s node is from before a bulk fetch, so no part is fetched from it; carry it by \
         a machine both reach, or again once {to}'s node is updated"
    )
}

/// What `here` says where it holds no done file from `to` that names
/// the parts of `session`, so it knows of none to fetch.
#[must_use]
pub fn no_parts_held(here: &str, to: &str, session: &str) -> String {
    let (here, to, session) = (
        short(here, MACHINE),
        short(to, MACHINE),
        short(session, SESSION),
    );
    format!(
        "{here} holds no done file from {to} naming parts of {session}; carry again once its \
         handover has crossed"
    )
}

/// What is said where the node keeps no way to `to` at all.
#[must_use]
pub fn no_way(to: &str) -> String {
    let to = short(to, MACHINE);
    format!("this node keeps no way to {to}, so no part crosses; link {to} and carry again")
}

/// What `here` says where it holds no done file of its own that
/// names the parts of `session`.
#[must_use]
pub fn no_parts_said(here: &str, session: &str) -> String {
    let (here, session) = (short(here, MACHINE), short(session, SESSION));
    format!(
        "{here} holds no done file of its own that names parts of {session}; carry again, so \
         its session writes one"
    )
}

/// What `here`'s node says of an ask that names no quest, session and
/// machine as a bulk stream's line names them.
#[must_use]
pub fn no_send_said(here: &str) -> String {
    let here = short(here, MACHINE);
    format!(
        "{here}'s node reads no send in that: `quest`, `session` and `to` are each a plain \
         name of 64 bytes at most; ask again with the three as the carry names them"
    )
}

/// What `here` says where no carry of `session` is marked as going
/// to `to` for its done file as it stands.
#[must_use]
pub fn not_going(here: &str, session: &str, to: &str) -> String {
    let (here, session, to) = (
        short(here, TWICE),
        short(session, SESSION),
        short(to, TWICE),
    );
    format!(
        "{here} sends no part of {session} to {to}: no carry of it here is marked as going \
         there; carry it there, which marks it, and ask again"
    )
}

/// The most of a machine's name the sentence a pass ahead is unsent
/// in says, and of its session's id: both machines beside the
/// session.
const AHEAD_MACHINE: usize = 34;

/// As [`AHEAD_MACHINE`], of the session's id.
const AHEAD_SESSION: usize = 36;

/// What `here` says where no ahead file of `session` it holds stands
/// at the pass asked, names that pass's parts alone and is bound to
/// `to` as it stands ([`super::ahead`]): the same whatever is
/// unlike.
#[must_use]
pub fn not_bound(here: &str, session: &str, to: &str) -> String {
    let (here, session, to) = (
        short(here, AHEAD_MACHINE),
        short(session, AHEAD_SESSION),
        short(to, AHEAD_MACHINE),
    );
    format!(
        "{here} sends no pass ahead of {session} to {to}: no ahead file of it here stands at \
         that pass, bound there; send it ahead again and ask again"
    )
}

/// What `here`'s node says where it has as many sends in hand as it
/// takes.
#[must_use]
pub fn in_hand_most(here: &str) -> String {
    let here = short(here, MACHINE);
    format!(
        "{here}'s node has {IN_HAND_MOST} sends in hand, the most it takes at once; ask again \
         once one of them is over"
    )
}

/// What `here`'s node says of `file`, which an act handed, where it
/// sends a file of that name to `to` for the same hypha already.
#[must_use]
pub fn handed_in_hand(here: &str, file: &str, to: &str) -> String {
    let (here, file, to) = (short(here, MACHINE), short(file, FILE), short(to, MACHINE));
    format!(
        "{here}'s node sends {file} to {to} for that hypha already, so this one isn't sent; \
         ask the act again once that send is over"
    )
}

/// What `here` says where it couldn't count a send among what it
/// holds, with `why` as its system says it.
#[must_use]
pub fn uncounted(here: &str, why: &str) -> String {
    let (here, why) = (short(here, TWICE_BESIDE), short(why, WHY_BESIDE));
    format!(
        "{here} couldn't count a send among what it holds ({why}), so it sends nothing that \
         could be stopped under; see that folder's owner, group and mode on {here} and ask \
         again"
    )
}

/// What `here`'s node says of an ask after a send of `session` to
/// `to` that it holds none of.
#[must_use]
pub fn none_asked(here: &str, session: &str, to: &str) -> String {
    let (here, session, to) = (
        short(here, TWICE),
        short(session, SESSION),
        short(to, TWICE),
    );
    format!(
        "{here}'s node holds no send of {session} to {to}: none was asked since it started; \
         ask the send again, which goes on from what is staged"
    )
}

/// What `here`'s node says where it shares no quests, and so keeps no
/// scratch a part could lie in.
#[must_use]
pub fn shares_none(here: &str) -> String {
    let here = short(here, MACHINE);
    format!(
        "{here}'s node shares no hyphae, so it keeps no scratch to send parts of; carry from \
         a machine whose node shares them"
    )
}

/// What `here` says where `file` holds `holds` bytes on its disk and
/// its done file says `says`.
#[must_use]
pub fn another_length(here: &str, file: &str, holds: u64, says: u64) -> String {
    let (here, file) = (short(here, MACHINE), short(file, FILE));
    format!(
        "{here} holds {holds} bytes of {file} where its done file says {says}; carry again, so \
         its session packs it again"
    )
}

/// What `here` says where it couldn't read `file`, with `why` as its
/// system says it.
#[must_use]
pub fn unread(here: &str, file: &str, why: &str) -> String {
    let (here, file, why) = (short(here, MACHINE), short(file, FILE), short(why, WHY));
    format!("{here} couldn't read {file} ({why}); carry again, so its session packs it again")
}

/// What is said where the stream to `to` ended [`ENDED_MOST`] times
/// running with no more of `file` staged there.
#[must_use]
pub fn ended_often(to: &str, file: &str) -> String {
    let (to, file) = (short(to, TWICE), short(file, FILE));
    format!(
        "the bulk stream to {to} ended {ENDED_MOST} times with no more of {file} staged; see \
         that {to} is in reach and carry again, which goes on from what is staged"
    )
}

/// What is said where `to` left a chunk of `file` out by its sum
/// each of the [`CHUNK_TRIES`] times it was sent.
#[must_use]
pub fn chunk_refused(to: &str, file: &str) -> String {
    let (to, file) = (short(to, MACHINE), short(file, FILE));
    format!(
        "{to} refused a chunk of {file} {CHUNK_TRIES} times by its sum; carry again, which \
         goes on from what is staged"
    )
}
