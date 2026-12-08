//! What a wake says to its session. The words change when what a session
//! may do with a wake changes, where idle.rs changes with when one is
//! due, so they are kept apart from it.

use super::Quiet;
use crate::ANSWERS_GO;

/// What a wake asks of a session no orchestrator leads, in place of
/// telling it to take its work up: its person may drive it by hand, and
/// no one else would hear what it then did.
pub(super) const UNLED_ASKS: &str = "No orchestrator is named for this session, so cadence \
                                     asks it itself, a day idle: what does its work wait on? \
                                     If on nothing, take it up; if on the person who drives \
                                     this session, say so and leave it to them: cadence asks \
                                     again a week on.";

/// What that wake says in place of who hears at two hours.
pub(super) const UNLED_HEARS: &str = "No one else hears of this session idle: what it does \
                                      with this is all that moves it.";

/// How much of a next step a wake quotes back to its session.
const QUOTED: usize = 160;

/// What a wake says of how its answer is read: a session rests by its
/// quest's priority or its own park marker, which the harness's park
/// workflow writes once it is idle (see `rests` and `Quiet::from`); a
/// question it asked, while unanswered, holds its wake (`Quiet::from`'s
/// `unasked`), and one its listing marks detached, or whose quest a live
/// session on another machine carries on a sidequest beneath it, is
/// spared its wake (`detached`, `tell::set_aside`), each still told of at
/// two hours; so a park said only in words rests nothing. On 3 December
/// VJYPRD, its seat moved to another session, answered "parked" in
/// words, its quest still driving with it attached, and was woken again.
const RESTS_BY: &str = "Cadence rests a session by its quest's priority or by the session's \
                        own park, which the harness makes once it is idle. A question it asked \
                        holds its wake while unanswered, and one its session listing marks \
                        detached, or whose quest a live session on another machine carries \
                        on a sidequest beneath it, is spared a wake";

/// The same, whole: to one an orchestrator leads (`led`) it adds that the
/// orchestrator still hears of a spared one, which no one does of one
/// no orchestrator leads.
pub(super) fn read_by(led: bool) -> String {
    let hears = led.then_some(", though its orchestrator still hears of each at two hours");
    let hears = hears.unwrap_or_default();
    format!(
        "{RESTS_BY}{hears}. An answer's words change none of these, so a park said only in \
         words rests nothing."
    )
}

/// What a wake says to `s`, idle so many `minutes` in the way `how`
/// says, of its step `next`, or of its quest where it names none, ending
/// with who `hears` of it next. One no orchestrator leads, with none to
/// hear, is asked what its work waits on (`UNLED_ASKS`).
pub(super) fn wake_words(
    s: &Quiet,
    next: &str,
    minutes: i64,
    how: &str,
    hears: Option<&str>,
) -> String {
    let (h, m) = (minutes / 60, minutes % 60);
    let led = hears.is_some();
    let read_by = read_by(led);
    let hears = hears.unwrap_or(UNLED_HEARS);
    // Its person is someone it waits on too, and was just spoken of.
    let whom = if led { "someone" } else { "someone else" };
    if next.is_empty() {
        let open = if led {
            "Take up its next piece now, and focus".to_owned()
        } else {
            format!("{UNLED_ASKS} Where it has a next piece, focus")
        };
        format!(
            "{address}: this session has sat idle {h} h {m:02} min on {quest}, naming no \
             next step: {how}. {open} a plan whose next \
             item says it, so it can be woken to it. If it waits on {whom}, ask them \
             with a question, or run `quest park` with a note saying on whom or on what, \
             which rests the quest for every session on it; if its work is done, `quest \
             conclude` it, or `quest park` with a note if closing it is another's; if \
             its work moved to another session, `quest session-detach` this one. {read_by} \
             Answer this with re, saying which. \
             {ANSWERS_GO} {hears}",
            address = s.address,
            quest = quoted(s.quest.as_deref().unwrap_or("its quest")),
        )
    } else {
        let open = if led { "Take it up now." } else { UNLED_ASKS };
        format!(
            "{address}: this session has sat idle {h} h {m:02} min with a next step of \
             its own, \"{next}\": {how}. {open} If it waits on {whom}, ask \
             them with a question, or run `quest park` with a note saying on whom, which \
             rests the quest for every session on it; if it waits on work it runs in \
             the background, say when it ends and leave the quest moving; if it is \
             another's, hand it to them by name. \
             {read_by} Answer this with re, saying which. \
             {ANSWERS_GO} {hears}",
            address = s.address,
            next = quoted(next),
        )
    }
}

/// A next step as a wake quotes it: its first `QUOTED` characters, since
/// it is the session's own words, sent back to it under cadence's name.
fn quoted(next: &str) -> String {
    let mut quoted: String = next.chars().take(QUOTED).collect();
    if quoted.len() < next.len() {
        quoted.push_str("...");
    }
    quoted
}
