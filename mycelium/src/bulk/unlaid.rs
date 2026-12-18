//! The words a node asks no lay in, where it is told a session's
//! parts all landed ([`crate::wire::Request::BulkLanded`]), the
//! lines its log says of a lay it asked, and the line the landing
//! end says where its node didn't take that word. Each refusal
//! names its machine first, ends on a way and stays under
//! [`super::refusals::MOST`] characters whatever names fill it.
//! None of them fails a stream: the session's own turn lays what no
//! node asked the lay of, and what a lay it asked left unlaid.

use super::refusals::{MACHINE, SESSION, short};
use super::whole::Whole;

/// What `here`'s node says of a word whose `quest`, `session` or
/// `from` is no plain name.
#[must_use]
pub fn no_landing_said(here: &str) -> String {
    let here = short(here, MACHINE);
    format!(
        "{here}'s node reads no landing in that: `quest`, `session` and `from` are each a plain \
         name of 64 bytes at most; the session's own turn lays its scratch"
    )
}

/// What `here`'s node says where it shares no hyphae.
#[must_use]
pub fn shares_none(here: &str) -> String {
    let here = short(here, MACHINE);
    format!(
        "{here}'s node shares no hyphae, so it keeps no scratch a part could have landed in; \
         ask the node of the machine the parts landed on"
    )
}

/// What `here`'s node says where it holds no done file of `session`
/// from `from` whose every part lies whole ([`super::whole::landed`]):
/// a part still crossing, or a lay that has taken its parts away.
#[must_use]
pub fn not_whole(here: &str, from: &str, session: &str) -> String {
    let (here, from, session) = (
        short(here, MACHINE),
        short(from, MACHINE),
        short(session, SESSION),
    );
    format!(
        "{here} holds no done file from {from} with every part of {session} landed, so its \
         node asks no lay; the session's own turn lays its scratch"
    )
}

/// The line a node says as it takes the lay of `session`'s scratch in
/// hand, `whole` as it read it from `from`, to end within `life`
/// seconds.
#[must_use]
pub fn asks(session: &str, from: &str, whole: &Whole, life: u64) -> String {
    let (parts, bytes) = (whole.parts, whole.bytes);
    format!(
        "every part of {session}'s scratch landed from {from}, {parts} parts of {bytes} bytes, \
         so this node asks its lay without waiting on a turn of the session's, to end within \
         {life} s"
    )
}

/// The line a node says once the lay of `session`'s scratch is the
/// laid run `name`.
#[must_use]
pub fn laid_as(session: &str, name: &str) -> String {
    format!("the lay of {session}'s scratch is the laid run {name}")
}

/// The line a node says where it asked no lay of `session`'s scratch
/// after all, and `why`.
#[must_use]
pub fn unasked(session: &str, why: &str) -> String {
    format!("the lay of {session}'s scratch wasn't asked, so the session's own turn lays it: {why}")
}

/// Why `here`'s node asks no lay of a session's scratch where the
/// lay would run strictly fenced, which writes no scratch, so the
/// run could only fail: `read` where the start of the session's
/// arrival was read and it, the session's claim or what it was seen
/// in says strict, and not where the node's book keeps no agent's
/// start of the arrival and nothing it lists says a looser fence.
#[must_use]
pub fn strict(here: &str, read: bool) -> String {
    let here = short(here, MACHINE);
    if read {
        format!(
            "{here} holds its session strictly fenced, by its arrival's start, its claim or \
             what it was seen in, and a run so fenced can't write a scratch"
        )
    } else {
        format!(
            "{here}'s book keeps no agent's start of its arrival and its node lists the \
             session in no looser fence, and a strictly fenced run can't write a scratch"
        )
    }
}

/// How the laid run that lays a session's scratch stands once its
/// end was waited for, as the node that asked it reads its record
/// and the folder its parts landed in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum End {
    /// It ended with this code, a signal's said as 128 and its
    /// number. The harness's lay ends 0 where it laid, had laid or
    /// holds no arrival of that session, 75 where a part had yet to
    /// land, 1 where it laid in part or kept no record of it, and 64
    /// where it was asked wrongly.
    Code(i32),
    /// It ended 0 and this many of its parts, one at the least,
    /// still lie where they landed. A lay takes a part away as it
    /// lays it and keeps one it couldn't lay whole or take away,
    /// and a harness from before a lay said how it went ends 0
    /// whatever it did, so the count is said and nothing read by
    /// it of who lays them.
    Left(u64),
    /// Its machine ended it as its life of this many seconds passed.
    ByLife(u64),
    /// It runs still, past its life of this many seconds.
    Runs(u64),
    /// It ended and nothing kept how.
    NotKept,
}

/// The most bytes of a lay's last line a node's log says.
const LAST_MOST: usize = 240;

/// The line a node says of the lay of `session`'s scratch, the laid
/// run `name`, once it stands as `end` says, with the `last` line it
/// said where it said one.
#[must_use]
pub fn ended(session: &str, name: &str, end: End, last: Option<&str>) -> String {
    let own = "so the session's own turn lays";
    let said = match end {
        End::Code(0) => "ended 0: laid, or laid already".to_owned(),
        End::Code(75) => {
            format!("ended 75: not every part had landed as it read them, {own} it")
        }
        End::Code(1) => format!(
            "ended 1: not laid whole, or laid with its record unwritten, {own} what is left"
        ),
        End::Code(64) => format!("ended 64: asked wrongly, {own} it"),
        End::Code(other) => {
            format!("ended {other}, which this node reads nothing by, {own} it")
        }
        End::Left(parts) => {
            format!("ended 0 with {parts} of its parts still lying where they landed")
        }
        End::ByLife(life) => format!("was ended by its life of {life} s, {own} what is left"),
        End::Runs(life) => format!(
            "still runs past its life of {life} s, so this node says no more of it and the \
             session's own turn lays what is left"
        ),
        End::NotKept => format!("ended, and nothing kept how, {own} what is left"),
    };
    let last = last.map_or_else(String::new, |last| {
        let mut cut = last.len().min(LAST_MOST);
        while !last.is_char_boundary(cut) {
            cut -= 1;
        }
        format!("; it said last: \"{}\"", last[..cut].escape_debug())
    });
    format!("the lay of {session}'s scratch, {name}, {said}{last}")
}

/// The line the landing end says where every part of `session`
/// landed from `from` and its machine's node didn't take the word of
/// it, `why` as the node or its socket said: a node from before the
/// word, one that refused it, or none there.
#[must_use]
pub fn untaken(session: &str, from: &str, why: &str) -> String {
    format!(
        "{session}'s parts from {from} all landed, and this machine's node didn't take the word \
         of it, so the session's own turn lays its scratch: {why}"
    )
}
