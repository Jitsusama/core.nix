//! How lately the person must have written to whoever asks an act,
//! where its machine declares that (`typed_within_s`): the seconds a
//! row may name, what one in no shape held, and what refuses an
//! asker the declaring node saw no such line to.
//!
//! An act that opens a page before the person, or posts in their
//! name, would run for any session its node answers. A row that
//! says this key runs only for the session they are speaking with:
//! one the node of the machine that declares the act itself
//! saw them write to, at most that many seconds ago on its own
//! clock. What that node holds as such a line, and that it holds it
//! in memory alone, is its own to say (`node/acted/typed_within.rs`); this
//! judges the seconds and says each refusal.
//!
//! The seconds end early as the person goes away, where the machine
//! that declares the act marks that ([`while_here`]): an act that
//! does something before them does it before no empty desk, and one
//! refused so is kept nowhere, so nothing runs at their return.
//!
//! A refusal ends on what its asker does now and never on a command
//! for the person: a session can't make them write, so it tells
//! their steward what the act would have done, or asks again once
//! they have written to it.
//!
//! A row may say the most runs one such line lets its session too
//! (`most_a_line`, `most_a_line.rs`), and the ask past them is
//! refused here as the others are ([`spent`]).

use std::num::NonZeroU32;
use std::time::Duration;

use jiff::Timestamp;
use serde::{Deserialize, Deserializer};

use super::apart;

/// The seconds an act's row declares the person's line to its asker
/// may be old by (`typed_within_s`), where it says the key: a whole
/// number from one to the most 32 bits hold. A row that leaves the
/// key out names none, which serde's `default` gives without asking
/// this.
///
/// # Errors
///
/// When what the key holds is anything else. Its row is then no act
/// ([`super::declared`]), and never an act run for an asker the
/// person didn't write to.
pub(super) fn declared<'de, D: Deserializer<'de>>(said: D) -> Result<Option<NonZeroU32>, D::Error> {
    NonZeroU32::deserialize(said).map(Some)
}

/// What a row's `typed_within_s` holds where that is no whole number
/// of seconds from one to the most 32 bits hold, cut
/// ([`apart::cut`]), for the line the node's log keeps of a row left
/// unread for it and for what its asker is told. None where the row
/// leaves the key out or holds such a number.
pub(super) fn unread(row: &serde_json::Value) -> Option<String> {
    let held = row.get("typed_within_s")?;
    if NonZeroU32::deserialize(held).is_ok() {
        return None;
    }
    Some(apart::cut(held.to_string()))
}

/// How a refusal for no line of the person's to `address` ends:
/// what its asker does now first, the person last.
fn ends(address: &str) -> String {
    format!("Tell their steward what it would do, or ask once they write to {address} from there")
}

/// What refuses the act `name` on `machine` to an asker no session
/// is taken as the one the person wrote to: a strictly fenced one,
/// which reads what is not the person's.
#[must_use]
pub fn refuses_strict(machine: &str, name: &str) -> String {
    format!(
        "{machine} runs {name} only for a session the person sent a line to, and no \
         strictly fenced session is taken as one, so nothing is run: ask it from a session \
         fenced looser than strict"
    )
}

/// What refuses the act `name` on `machine` to an ask that names no
/// session: one a link carried with no address, or with one in no
/// address's shape, and an agent's no session was proved for.
#[must_use]
pub fn refuses_unnamed(machine: &str, name: &str) -> String {
    format!(
        "{machine} runs {name} only for a session the person sent a line to, and its node \
         was told no session's address for this ask, so nothing is run: ask it from a \
         session's own tools"
    )
}

/// What refuses the act `name` on `machine` to the session at
/// `address` while the machine's mark says the person went away,
/// `gone` ago, and its node saw no line of theirs to that session
/// since: what its asker does now is say so, since nothing is kept
/// to run at their return, and ask again once they write.
#[must_use]
pub fn refuses_away(machine: &str, name: &str, address: &str, gone: Duration) -> String {
    format!(
        "{machine} runs {name} only while the person is at it: they went away {} s ago. \
         Nothing is run, now or at their return: say so in your reply, and ask again once \
         they write to {address} from there",
        gone.as_secs()
    )
}

/// Lets the act `name` on `machine` run for the session at
/// `address`, whose newest line from the person its node saw `age`
/// ago, where the machine's mark doesn't say they went away since:
/// `away_at` is when the file that says whether the person is at
/// the machine was last written, in milliseconds since 1970, where
/// it says `away`, and none where it says `here`, holds no word or
/// the node is told no file, each of which lets. A line newer than
/// the away word lets too: the word is the whole machine's, and a
/// person writing to one session is at it whatever the word still
/// says. The file's time is whole milliseconds and the line's age
/// is not, so a line counts as newer only by more than one, and a
/// tie refuses.
///
/// # Errors
///
/// Where the mark says away and the line is no newer than it, in
/// the words [`refuses_away`] says, the away word's age as `now`
/// reads it and nothing where its file's time is ahead of `now`.
pub fn while_here(
    (machine, name): (&str, &str),
    address: &str,
    age: Duration,
    away_at: Option<i64>,
    now: Timestamp,
) -> Result<(), String> {
    let Some(away_at) = away_at else {
        return Ok(());
    };
    let gone = now.as_millisecond().saturating_sub(away_at);
    let gone = Duration::from_millis(u64::try_from(gone).unwrap_or_default());
    if age.saturating_add(Duration::from_millis(1)) < gone {
        return Ok(());
    }
    Err(refuses_away(machine, name, address, gone))
}

/// When a node `started`, as a refusal says it at `now`: its time
/// of day with its Z where that is the day `now` is in, and its day
/// alone where it isn't, with its year where that is another. The
/// day is the one the Z time is in, so the two forms never disagree
/// at midnight. A day is said in fewer letters than a time, so a
/// node started on another day keeps its refusal under its length
/// at a long name.
fn begun(started: Timestamp, now: Timestamp) -> String {
    let same = |form: &str| started.strftime(form).to_string() == now.strftime(form).to_string();
    let form = match (same("%Y-%m-%d"), same("%Y")) {
        (true, _) => "%H:%M:%SZ",
        (false, true) => "%-d %b",
        (false, false) => "%-d %b %Y",
    };
    started.strftime(form).to_string()
}

/// Lets the act `name` on `machine` run for the session at
/// `address`, where the newest line its node saw the person write to
/// that session is at most `within` seconds old: `age` is how long
/// ago that node saw it, on its own clock, and nothing where it
/// holds none.
///
/// # Errors
///
/// Where it holds none, saying when the node `started`
/// ([`begun`]), since its memory is all it holds; and where the
/// newest is older than the seconds, saying by how many it is. Each
/// names the machine first and ends on what its asker does
/// ([`ends`]).
pub fn held(
    (machine, name): (&str, &str),
    within: NonZeroU32,
    address: &str,
    age: Option<Duration>,
    (started, now): (Timestamp, Timestamp),
) -> Result<(), String> {
    let only =
        format!("{machine} runs {name} only within {within} s of the person's line to {address}");
    match age {
        Some(age) if age <= Duration::from_secs(u64::from(within.get())) => Ok(()),
        Some(age) => Err(format!(
            "{only}; the newest its node saw was {} s ago. {}",
            age.as_secs(),
            ends(address)
        )),
        None => Err(format!(
            "{only}; its node, started {}, saw none. {}",
            begun(started, now),
            ends(address)
        )),
    }
}

/// What refuses the act `name` on `machine` to the session at
/// `address` once its node began it `most` times for the newest
/// line it saw the person write to that session, the most its row
/// lets a line (`most_a_line`): how often it ran for that line, and
/// what its asker does now ([`ends`]), since only the person's next
/// line to it begins the count again.
#[must_use]
pub fn spent((machine, name): (&str, &str), most: NonZeroU32, address: &str) -> String {
    let times = match most.get() {
        1 => "once".to_owned(),
        most => format!("{most} times"),
    };
    format!(
        "{machine} ran {name} {times} for the person's newest line to {address}, its most \
         a line. {}",
        ends(address)
    )
}
