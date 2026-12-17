//! What a wake says to its session. The words change when what a session
//! may do with a wake changes, where idle.rs changes with when one is
//! due, so they are kept apart from it.

use super::Quiet;
use super::tell::sayable;
use crate::ANSWERS_GO;

/// What follows its session's address in every wake, so the hour counts
/// the asks made from the mesh's own messages (see `asked`).
const OPENS: &str = ": this session has sat idle ";

/// What the journal is told of a tick whose machine was too busy, after
/// `busy`, which says its load: how many sessions due an ask were
/// `held`, and whether one idle two hours was asked `through` it. A
/// tick with nobody due says nothing, as its caller sees to.
pub(super) fn held(busy: &str, held: usize, through: bool) -> String {
    let sessions = match held {
        0 => {
            return format!(
                "{busy}, and the one idle session due an ask is asked through it, idle two \
                 hours or more: none is held at this tick."
            );
        }
        1 => "1 idle session due an ask is".to_owned(),
        held => format!("{held} idle sessions due an ask are"),
    };
    let through = if through {
        "One idle two hours or more is asked through it, the longest idle."
    } else {
        "None is idle two hours yet, so none is asked through it."
    };
    format!(
        "{busy}, so {sessions} held at this tick, asked at the first tick under, or through \
         it, one a tick, once idle two hours. {through}"
    )
}

/// The address of the session `text` asks, where `text` is a wake's
/// words: they open with it, then `OPENS`. The hour reads each machine's
/// asks back so, from the messages its own disk holds, whichever
/// machine's tick said them.
#[must_use]
pub fn asked(text: &str) -> Option<&str> {
    let (address, _) = text.split_once(OPENS)?;
    sayable(address).then_some(address)
}

/// The second end of every wake: what a session with nothing to do does.
/// No act of a session's own parks it: the harness parks one that has
/// sat idle with nothing of its own out, and only where its machine's
/// park switch is on (XL4N3E 88710356, 5XWKWB 7c3e8ed5). Told to park,
/// or to rest its hypha, a session with nothing left could do neither
/// for itself, so a wake names the one thing it can.
pub(super) const OR_STOP: &str = "or, if nothing is its to do, say so in its answer and stop with \
                                  nothing left running. No act of a session's own parks it: the \
                                  harness parks one left so, where its machine's park switch is \
                                  on.";

/// How a wake to a session no orchestrator leads opens what it asks:
/// its person may drive it by hand, and no lead hears what it then did.
const UNLED_OPENS: &str = "No orchestrator is named for this session, so cadence asks it itself";

/// What that opening says of how long its session sat, true only of one
/// a person drives by hand: one no person drives is asked at
/// `WAKE_AFTER`, and the wake's opening says how long it sat.
const UNLED_SAT: &str = ", a day idle";

/// What a wake says, to a session no orchestrator leads, of waiting on
/// its person.
const UNLED_WAITS: &str = "If it waits on the person who drives this session, say so and leave \
                           it to them: cadence asks again a week on.";

/// What a wake asks of its session, its two ends: to take up its step,
/// or its next piece where it names no step (`stepless`), or to say
/// nothing is its to do and stop (`OR_STOP`). One an orchestrator leads
/// (`led`) is told so plainly. One no orchestrator leads is told first
/// that cadence asks it itself, after a day idle where a person drives
/// it `by_hand`, and last what to do if it waits on that person.
pub(super) fn asks(led: bool, by_hand: bool, stepless: bool) -> String {
    let piece = "its next piece now, and focus a plan whose next item says it, so it can be \
                 woken to it";
    match (led, stepless) {
        (true, false) => format!("Take it up now; {OR_STOP}"),
        (true, true) => format!("Take up {piece}; {OR_STOP}"),
        (false, stepless) => {
            let sat = if by_hand { UNLED_SAT } else { "" };
            let take = if stepless {
                format!("take up {piece}")
            } else {
                "take its next step now".to_owned()
            };
            format!("{UNLED_OPENS}{sat}: {take}; {OR_STOP} {UNLED_WAITS}")
        }
    }
}

/// What a wake says in place of who hears at two hours, to a session no
/// orchestrator leads whose hypha names no asker.
pub(super) const UNLED_HEARS: &str = "No one else hears of this session idle: what it does \
                                      with this is all that moves it.";

/// What the cell that asked for a hypha is told to do of a session on
/// it that left its ask unanswered, in place of what an orchestrator is
/// told of one it leads.
pub(super) const ASKER_TOLD: &str = "No orchestrator leads it, and its hypha's README names you \
                                     as its asker: give it its next piece, or tell it its work \
                                     is done.";

/// Who hears of a session next, as its wake ends by saying.
pub(super) enum Hears<'a> {
    /// Its orchestrator, in the words `Told::promise` gives.
    Lead(String),
    /// The cell that asked for its hypha, by its address.
    Asker(&'a str),
    /// No one.
    Nobody,
}

impl Hears<'_> {
    fn said(&self) -> String {
        match self {
            Self::Lead(promise) => promise.clone(),
            Self::Asker(asker) => format!(
                "{asker}, which asked for its hypha, hears of it if this is unanswered at two \
                 hours idle."
            ),
            Self::Nobody => UNLED_HEARS.to_owned(),
        }
    }
}

/// How much of a next step a wake quotes back to its session.
const QUOTED: usize = 160;

/// What a wake says of how its answer is read: a session rests by its
/// quest's priority or its own park marker, which the harness's park
/// workflow writes once it is idle (see `rests` and `Quiet::from`); a
/// question it asked, while unanswered, holds its wake (`Quiet::from`'s
/// `unasked`), a wait it named on its strip holds it two hours
/// (`wait_holds`), and one its listing marks detached, or whose quest a
/// live session on another machine carries on a sidequest beneath it, is
/// spared its wake (`detached`, `tell::set_aside`), each still told of at
/// two hours; so a park said only in words rests nothing. On 3 December
/// VJYPRD, its seat moved to another session, answered "parked" in
/// words, its quest still driving with it attached, and was woken again.
const RESTS_BY: &str = "Cadence rests a session by its hypha's growth or by the session's own \
                        park, which the harness makes once it is idle. A question it asked holds \
                        its wake while unanswered, a wait it names on its strip holds it two \
                        hours from that line, and one its session listing marks detached, or \
                        whose hypha a live session on another machine carries on an anastomosis \
                        beneath it, is spared a wake";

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
/// with who `hears` of it next. It asks one thing with two ends (`asks`):
/// take the step, or say nothing is its to do and stop. One no
/// orchestrator leads is asked in the words for one a person drives
/// `by_hand` or for one no person does; to one an orchestrator leads,
/// `by_hand` changes nothing.
pub(super) fn wake_words(
    s: &Quiet,
    next: &str,
    minutes: i64,
    how: &str,
    hears: &Hears<'_>,
    by_hand: bool,
) -> String {
    let (h, m) = (minutes / 60, minutes % 60);
    let led = matches!(hears, Hears::Lead(_));
    let asks = asks(led, by_hand, next.is_empty());
    let read_by = read_by(led);
    let hears = hears.said();
    // Its person is someone it waits on too, and was just spoken of.
    let whom = if led { "someone" } else { "someone else" };
    if next.is_empty() {
        format!(
            "{address}{OPENS}{h} h {m:02} min on {quest}, naming no next step: {how}. {asks} If \
             it waits on {whom}, ask them with a question, or run `hypha starve` with `priority: \
             sclerotial` and a note saying on whom or on what, which rests the hypha for every \
             session on it; if its work is done, `hypha autolyse` it, or rest it so with a note if \
             closing it is another's; if its work moved to another session, `hypha session-detach` \
             this one. {read_by} Answer this with re, saying which. {ANSWERS_GO} {hears}",
            address = s.address,
            quest = quoted(s.quest.as_deref().unwrap_or("its hypha")),
        )
    } else {
        format!(
            "{address}{OPENS}{h} h {m:02} min with a next step of its own, \"{next}\": {how}. \
             {asks} If it waits on {whom}, ask them with a question, or run `hypha starve` with \
             `priority: sclerotial` and a note saying on whom, which rests the hypha for every \
             session on it; if it waits on work it runs in the background, say when it ends and \
             leave the hypha moving; if it is another's, hand it to them by name. {read_by} \
             Answer this with re, saying which. {ANSWERS_GO} {hears}",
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
