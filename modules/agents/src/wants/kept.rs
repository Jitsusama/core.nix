//! What each session asks Joel, kept at his side: the want record the
//! daemon last made of a session (wants.rs's `records`), held in a file
//! so it stands while that session is unheard, which a session moving,
//! starting again or ended is, and the node not answering makes every
//! one. Read from a session's presence alone, a question left his list
//! the moment its session's record did and came back as a new one (a
//! session's of 2026-12-15, off his list for seven minutes of a move).
//!
//! One stands until he answers it, or until its session, heard, asks
//! it no more; one he puts off stands on, said put off. His answer to
//! one whose session is unheard is kept with it and is owed that
//! session: given once it says an ask that says the same (its `sum`),
//! under whatever id or raising it comes back with, since a session
//! moved or started again counts its raisings anew. From the node
//! taking it, the ask is shown no more while its session says that
//! very raising, and is let go as its session says its presence
//! without it. Where its session is heard and asks that no more, the
//! answer was owed for good and reached nobody: one to a question is
//! handed that session as words once it has run, in reach and wanting
//! nothing of anyone, for as long as an ask stands on for a session
//! back without it. The words open with the harness's header for a
//! turn no person typed, so they are read as a program's handing on
//! and never as typed to it now. An answer to a gate is never worded,
//! words being a leave no gate checked: it stays owed the gate raised
//! again, half a day at most, and passes one gate: one its session
//! said it read is spent, and each passing to a gate raised anew is
//! said and served (`passed.rs`). Only what a record serves is kept, so
//! no line the daemon holds back and no secret's ask is in the file.
//!
//! A session may ask several things at once, its first and those
//! beside it (`also`), and each takes an answer of its own. One to a
//! thing beside the first is kept as that thing alone, under its
//! session and marked `beside`, which is never served itself. What he
//! answered is shown no more, the next thing moved up in its place
//! (`moved_up`), and each answer goes to its own want as its session
//! says that thing again, one in the node's hands at a time, ending
//! as an answer to a first does. Before, an address held one answer,
//! so what moved up was his to read and not to answer until its
//! session was back (2026-12-16).
//!
//! The line a reply ends on offers no answers, and is the commonest
//! ask there is: unheard, it is served taking his own words, so more
//! can be said to it than Put It Off. His words to one are never
//! steered as an answer, which the harness refuses for a want that
//! offered none. Where its session says the line again they go as the
//! talk they are, his words alone and dated when he gave them: the
//! harness then ends the want as a line he typed does, and counts
//! them from when he wrote them. Where it says the line no more they
//! go under the header, as an answer to a question does.
//!
//! His answer is never in the file: a program he runs may write
//! there, and an answer read from it would be handed to a session as
//! his with no press of his. It is held in this daemon's memory, and
//! handed at each change to the service manager, sealed, which hands
//! it back to the daemon it starts next (`owed`): so a start of the
//! daemon inside his login leaves an ask he answered as it was, off
//! his list and owed its session. The manager's store ends with his
//! login. Past a log-out or a reboot the daemon holds each ask and no
//! answer, and one he had answered whose session is still unheard is
//! his to answer again. That is no silent loss: the file says that
//! he answered and when, never what, so the ask comes back saying
//! when he answered it, and the journal says the loss once. An answer
//! let go, never given, while its ask stands leaves the same mark and
//! why (`let_go.rs`), and where he gave it in words the ask bears
//! them back, from memory alone (`let_words.rs`). A mark laid there
//! by another hand makes a row say he answered before, and grants
//! nothing. The page an answer in his words was pressed on is held
//! with it, in memory and in what the manager is handed, so the
//! answer is handed as a page's past a start too (`by_page.rs`).
//!
//! An ask he answered by a line to its session bears the mark of it
//! (`writtenTo`) for as long as its session says so, and what is kept
//! and served of it here bears it as last heard, its session parked
//! or unheard too: an ask he answered never stands again as one he
//! has not, in place and silent. That no session runs the answer is
//! said in the journal (unrun.rs).
//!
//! Long because near half of it is its cases, which reach the fields
//! no other file may: when an ask stands and when it is let go are one
//! table, and each row of it has a case.

use std::fs;
use std::io;
use std::path::Path;
use std::time::Duration;

use serde_json::{Value, json};

use super::NotNow;
use crate::address::capitals;
use crate::by_page;
use crate::clock;
use crate::pained::{self, Pain};

mod afar;
pub mod answer_held;
mod ended;
mod given;
mod held;
mod left;
mod let_by;
mod let_go;
mod let_words;
mod owed;
#[cfg(test)]
mod pains;
pub mod reached;
mod seen;
mod turned;
mod unborne;
pub mod ungiven;
mod unreached;
mod untaken;

// An answer by a line that no session runs (unrun.rs), declared apart
// from the list above and from what is declared below the names, each
// a place other heads add a line to.
mod unrun;

pub use ended::Listed;
pub use let_go::listed_near;
pub(crate) use let_go::said_why;
pub use passed::KIND as PASSED;

// Declared apart from the list above, which several heads add a
// line to at once: beside them it would clash with each by git.
mod passed;

// A keep that holds no ask of his, declared apart for the same reason.
mod apart;

/// The file beside the daemon's others that keeps the asks, so a daemon
/// started again still holds each one standing.
pub const FILE: &str = "wants-kept.json";

/// The key an entry of the file bears where its ask was held through
/// a park of its session, and no entry else.
const PARKED: &str = "heldThroughPark";

/// The key an entry of the file bears where its ask was kept for
/// reach (`Kept::beyond`), and no entry else: that it was, never
/// what he answered it.
const BEYOND: &str = "keptForReach";

/// How long an ask whose session was unheard still stands once that
/// session is heard again without it, at rest: a session started again
/// says its presence before it raises again what it was asking, and the
/// shell gives a seat started again these thirty seconds too before it
/// lets go what he took out of For You (ForYouGone.js's `ENDED_AFTER`).
/// One starting or in a run has not reached what it asked yet, and
/// its ask stands on meanwhile (held.rs).
pub const BACK_FOR_MS: i64 = 30_000;

/// How long at the most an ask stands from when its session, unheard
/// until then or begun again, is first heard without it, where that
/// session is starting or in a run all the while (held.rs): a session
/// begun again inside a call starts, takes its turn up and reaches
/// the call again, which took one 41 s (2026-12-18) and which nothing
/// bounds, so no ask that was taken back stands unheard for longer.
pub const HELD_AT_MOST_MS: i64 = 5 * 60_000;

/// How long no session record of the node's, its listing whole, has
/// to name an ask's address before the ask says so (`unlistedSince`):
/// a session moving or started again is named again well inside it.
/// The ask stands on all the same, since a machine stopped or out of
/// reach for a night shows the same, and absence alone ends no ask
/// (DM2UB0 and VV0WMB, 2026-12-16).
pub const UNLISTED_AFTER_MS: i64 = 15 * 60_000;

/// How long after an answer was handed to the node it may be handed
/// again, at a making of the rows, where nothing said how it went:
/// the five seconds the node is given to answer an act (acts.rs), so
/// no second try meets the first. Nothing wakes for it: the rows are
/// made as the node next says its sessions.
pub const GIVEN_AGAIN_MS: i64 = 5_000;

/// How long an answer the node missed waits before it is handed
/// again: a machine out of reach stays so for minutes, and each
/// handing is a thread and five seconds of the node's.
pub const MISSED_AGAIN_MS: i64 = 60_000;

/// How long after his answer was handed to the node as words it may
/// be handed again where the node never had it: a minute, so a node
/// that is down is asked once a minute and the loop woken no oftener.
pub const WORDS_AGAIN_MS: i64 = 60_000;

/// How many times his answer is handed the node as words before it
/// is let go, and said: a node that took none in five minutes is
/// handed it no more.
const WORDS_AT_MOST: u8 = 5;

/// How the words open: the harness's header for a turn no person
/// typed (its lib/internal/automated.ts), so a session reads them as
/// handed on by a program and not as typed to it now.
const HANDED_ON: &str = "[Automated message, no human input: the agents daemon hands on an \
    answer kept while no session was heard.] ";

/// The most letters of a session's line, or of his answer, that the
/// words quote.
const QUOTED_AT_MOST: usize = 600;

/// The most asks kept: each is a record and is read at every making,
/// and an ended session's ask he never answers stands for good, so
/// past these the one asked longest ago is let go, and said. A thing
/// he answered beside a first is an ask of its own to this count
/// (`beside`), so a session whose three things he answered counts
/// three, and what goes first at the bound is such an answer, the
/// oldest, before any record with a thing he has yet to answer.
const AT_MOST: usize = 64;

/// How long his yes to an approval stays owed: a gate that says the
/// same words half a day on may guard another thing, so past this it
/// is asked of him again. The shell's own figure for an ask he took
/// out that is raised again (ForYouAsks.js, WantsLeft.js): twelve
/// hours from his press. An answer to a question stands.
const YES_STANDS_MS: i64 = 12 * 3_600_000;

/// How a session that asks him nothing now stands, as its address is
/// heard: with a presence and no ask of his, or not at all.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Heard {
    /// It runs, in reach, and says its presence, wanting nothing of
    /// anyone.
    Without,
    /// It says its presence and is not to be spoken to now: it wants
    /// something no record is made of (an action, a secret, what is
    /// its orchestrator's), is parked or closed, or is out of reach.
    /// As `Without` in all but this: no words are due it.
    Held,
    /// No session running or parked says a presence under the address.
    Unheard,
    /// As `Unheard`, and more: the node's listing, whole, holds no
    /// record at all that names the address.
    Unlisted,
    /// A presence is said under the address, by none of the sessions
    /// that stood under it as its ask was last made: that session ended
    /// and another began there, or its own harness began again in
    /// another run, and either says the ask again seconds on, if at
    /// all. Its ask stands as one whose session came back without it,
    /// from now (held.rs).
    Anew,
    /// A presence under the address names the ask as one its session
    /// holds for its wake (the harness's `heldAsks`), that session
    /// `parked` or on its way back: the ask stands, silent, however
    /// long, and his answer to it goes at once, which wakes it.
    Holding { parked: bool },
}

/// One ask kept.
#[derive(Clone, Debug, PartialEq)]
struct Stood {
    /// Its session's address, in capitals.
    address: String,
    /// The want record as last made of its session.
    record: Value,
    /// Whether its session was unheard when last weighed.
    unheard: bool,
    /// Whether it was kept for reach: its session stood in the node's
    /// listing on a machine out of reach, as he answered it or as it
    /// was weighed (`Kept::beyond`, kept/unreached.rs), where an ask
    /// only `unheard` may be one no session says any more. Once so,
    /// it is so for as long as it is kept.
    reach: Reach,
    /// Since when its session, unheard before, is heard without it
    /// and at rest (held.rs).
    back_at: Option<i64>,
    /// His answer, owed its session or taken for it by the node:
    /// `{ want, value | other, at }`.
    answer: Option<Value>,
    /// Whether the node took that answer for its session, which says
    /// the ask on until it reads it.
    taken: bool,
    /// When that answer was last handed to the node, untaken so far.
    tried_at: Option<i64>,
    /// Whether a line said the node missed it, so it is said once.
    missed: bool,
    /// When he gave an answer that reached no session: one that went
    /// with the daemon holding it, or one let go, never given
    /// (`let_go.rs`). The ask says so until he answers again.
    lost_at: Option<i64>,
    /// Why that answer was let go, on one line; none for one that
    /// went with a daemon, and none without `lost_at`.
    lost_why: Option<String>,
    /// His own words of that answer, for the ask to lay before him
    /// again (`let_words.rs`); none where he answered by a choice.
    lost_words: Option<let_words::Words>,
    /// How handing his answer again stands.
    handing: let_go::Handing,
    /// Which way that answer is in the node's hands, how it went not
    /// heard yet.
    out: Out,
    /// How many times it was handed the node as words.
    words: u8,
    /// How it stands by a park of its session.
    park: Park,
    /// Since when its session says it again after holding it so, his
    /// answer handed at his pick and taken by the node: that copy is
    /// given `GIVEN_AGAIN_MS` from then to be read, past which the
    /// answer is handed once more. None once it was.
    woke_at: Option<i64>,
    /// Whether the node's listings name its address still.
    listing: Listing,
    /// The sessions that said a presence under its address as it was
    /// last made, each by its key in the node's listing: held in this
    /// daemon's memory alone, so one read from the file names none.
    askers: Askers,
    /// The answers handed for it by their talks, and the mark of one
    /// its session turned back (turned.rs).
    turned: turned::Tie,
    /// How it stands by its session beginning again (held.rs).
    hold: held::Hold,
    /// Whether he answered it by a line that no session was found
    /// running (unrun.rs).
    unrun: unrun::Unrun,
}

/// The sessions known to have asked an ask kept, and when another
/// than they was found under its address and the person's yes kept
/// for reach set to wait on that one (kept/unreached.rs's
/// `awaits_another`, its one writer), and whether the node said it
/// took that yes, owed again since (`unreached::Went`). Held in
/// memory alone, so it is no part of whether two asks kept are the
/// same: one read from the file is the one that was written.
#[derive(Clone, Debug, Default)]
struct Askers(Vec<String>, Option<i64>, unreached::Went);

impl PartialEq for Askers {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

/// How an ask's address stands in the node's listings: named by some
/// session's record, or by none `since` then, in listings that were
/// whole, and for `long` enough by now that the ask says so.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Listing {
    #[default]
    Named,
    Unnamed {
        since: i64,
        long: bool,
    },
}

/// Whether an ask kept was kept for reach (`Kept::beyond`): marked
/// so once, or never marked.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Reach {
    #[default]
    Unmarked,
    Beyond,
}

/// How an ask stands by a park of its session: never held through
/// one; held now, a presence naming it as held for its session's wake
/// as last weighed, that session `parked` or on its way back; or held
/// before, so it rang before its park and rings no more for being
/// said again. The file says of an ask only that it was held
/// (`PARKED`), so a daemon started anew reads it as held before and
/// rings no second time for it either.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Park {
    #[default]
    Never,
    Held {
        parked: bool,
    },
    Past,
}

/// Which way an answer owed is in the node's hands: as an answer to
/// the ask its session says again, as his words alone to a session
/// that says again a line offering no answers, as words under the
/// header to a session that asks it no more, or not at all, how its
/// last handing went being heard.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Out {
    #[default]
    No,
    Answer,
    Said,
    Words,
}

/// How handing the node an answer kept went.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Gave {
    /// The node took it for the session.
    Took,
    /// It is no answer to what the session asks now, and why.
    Refused(String),
    /// The node was never handed it, and why.
    Missed(String),
    /// The node wouldn't hand it on and said nothing of reach, and
    /// why.
    Unhanded(String),
}

/// An answer to hand the node now: the session's address, the ask the
/// daemon's socket takes of an answer (wants.rs's `answer_of`), the
/// record it answers, the surface it was pressed on where that
/// was kept with it (`by_page.rs`), and what the steer that hands it
/// says of its giving: when he gave it and the ask his row showed
/// him (kept/given.rs), null where the keep says no time.
#[derive(Clone, Debug, PartialEq)]
pub struct Give {
    pub address: String,
    pub ask: Value,
    pub record: Value,
    pub surface: Option<&'static str>,
    pub kept: Value,
}

/// The asks kept, each by its session's address and its want's id.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Kept {
    asks: Vec<Stood>,
    /// Whether what the file should hold moved since it was written.
    unwritten: bool,
    /// What the service manager was last handed of his answers, which
    /// it keeps past a start of the daemon (owed.rs).
    stored: owed::Store,
    /// The answers let go since the journal last counted them.
    gone: let_go::Gone,
    /// Since when each address reads as ended (ended.rs).
    ended: ended::Reading,
    /// The answers let go with no ask left to say so (ungiven.rs).
    ungiven: ungiven::Ungiven,
    /// His answers the node took as they were steered (left.rs).
    steered: left::Steered,
    /// The answers read as turned back, not said yet (turned.rs).
    unsaid: turned::Unsaid,
    /// The passings of his kept yeses, and those spent (passed.rs).
    passed: passed::Passed,
    /// The lines made since they were last taken that are pains
    /// (the crate's `pained.rs`), for whoever says the lines.
    pains: pained::Marked,
}

/// When what a record asks was first asked: where its session asks
/// the same thing again the record says so (`firstSince`, served only
/// where it is earlier than its start), else its start. What is
/// served comes in this order, so an ask he left an hour isn't put
/// under one made since for being said again.
fn first_asked(record: &Value) -> Option<&str> {
    record["firstSince"]
        .as_str()
        .or_else(|| record["since"].as_str())
}

/// Takes from a copy of a record that a line of his reached its
/// session (`writtenTo`), for the two records made of an answer of his
/// and not of an ask that stands: one that reached nobody
/// (ungiven.rs) and one that passed a gate (passed.rs). Each shows the
/// ask the answer was to, which no session's reply is awaited under.
/// An ask kept keeps the mark as its session last said it (unrun.rs).
fn unwritten(record: &mut Value) {
    if let Some(said) = record.as_object_mut() {
        let _ = said.remove("writtenTo");
    }
}

/// A `thing` a `record` says beside its first, as a record of its
/// own: the very ask it was there (its start, words, answers, `known`
/// and `sum` its own, so one he put off stays put off and nothing
/// reads it as asked anew), under the same session.
fn under(record: &Value, thing: &Value) -> Value {
    let mut first = thing.clone();
    for part in ["key", "kind", "address", "title", "parked"] {
        if !record[part].is_null() {
            first[part] = record[part].clone();
        }
    }
    // As wants.rs's `records` says what a record asks: its line, or
    // its session's title where it says none.
    let line = first["said"].as_str().filter(|said| !said.is_empty());
    first["asked"] = line.map_or_else(|| record["title"].clone(), |said| json!(said));
    first
}

/// What stands beside a `record`'s first as a record of its own, the
/// first thing beside it the record's first (`under`) and the rest
/// beside that: for when the first is the record's no more. None
/// where nothing stands beside.
fn next_first(record: &Value) -> Option<Value> {
    let mut beside = record["also"].as_array()?.clone();
    if beside.is_empty() {
        return None;
    }
    let mut first = under(record, &beside.remove(0));
    first["also"] = Value::Array(beside);
    Some(first)
}

/// Marks a `record` kept as one of a thing beside a first (`beside`):
/// it says nothing beside it and is never served itself. That a line
/// of his came to it (`writtenTo`) stays as its session last said it,
/// as on every record kept (unrun.rs).
fn set_beside(record: &mut Value) {
    if let Some(said) = record.as_object_mut() {
        let _ = said.remove("also");
    }
    record["beside"] = json!(true);
}

/// What is kept of a `thing` beside a `record`'s first once he
/// answers it: that thing under its session (`under`), marked so
/// (`set_beside`).
fn beside_of(record: &Value, thing: &Value) -> Value {
    let mut one = under(record, thing);
    set_beside(&mut one);
    one
}

/// What a `record` shows once the things his answer is kept for
/// (`answered`) are taken out of it: the record without those of them
/// beside its first; or, its first answered, the first thing left
/// beside it as the record's first (`under`), the rest beside that,
/// which says it was moved up (`movedUp`). None where he answered all
/// it asks.
fn moved_up(record: &Value, answered: impl Fn(&Value) -> bool) -> Option<Value> {
    let beside = record["also"].as_array().map_or(&[][..], Vec::as_slice);
    let mut left: Vec<Value> = beside
        .iter()
        .filter(|thing| !answered(thing))
        .cloned()
        .collect();
    if !answered(record) {
        let mut whole = record.clone();
        if left.len() < beside.len() {
            whole["also"] = Value::Array(left);
        }
        return Some(whole);
    }
    if left.is_empty() {
        return None;
    }
    let mut first = under(record, &left.remove(0));
    first["also"] = Value::Array(left);
    first["movedUp"] = json!(true);
    Some(first)
}

/// The last word of a session that said it ended, an end it says
/// was chosen: which session, by its key in the node's listing, when
/// it said so, and each thing it asks him still by then, its kind
/// and its start.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LastWord {
    pub session: String,
    pub ended_ms: i64,
    pub still: Vec<(String, i64)>,
}

impl LastWord {
    /// Whether its session took back the `thing` it asked: one begun
    /// by its end that the word names no more. One begun since, or
    /// saying no time, is no ask that end could take back; and no
    /// look is, which a last word never names and the harness
    /// resolves itself, for the session that takes its work up
    /// (DM2UB0, 2026-12-16).
    fn takes_back(&self, thing: &Value) -> bool {
        let Some(since) = clock::ms_of(&thing["since"]) else {
            return false;
        };
        let kind = thing["wants"].as_str().unwrap_or("");
        if kind == "look" {
            return false;
        }
        let named = |(one, began): &(String, i64)| one == kind && *began == since;
        since <= self.ended_ms && !self.still.iter().any(named)
    }
}

/// The id a record's want is known to its session by, its kind and
/// its start as the record says them.
fn id(record: &Value) -> String {
    format!(
        "{}@{}",
        record["wants"].as_str().unwrap_or(""),
        record["since"].as_str().unwrap_or("")
    )
}

/// The address the session of an ask kept goes by.
fn at_address(one: &Stood) -> String {
    one.address.clone()
}

/// The address a record's session goes by, in capitals.
fn address(record: &Value) -> String {
    capitals(record["address"].as_str().unwrap_or(""))
}

/// The count of a record's raising, null where its session says none.
fn raised(record: &Value) -> &Value {
    &record["answers"]["raised"]
}

/// Whether two records of one session are one raising of one ask:
/// the same id, saying the same, raised the same time.
fn same(kept: &Value, made: &Value) -> bool {
    id(kept) == id(made) && sums_alike(kept, made) && raised(kept) == raised(made)
}

/// Whether the record `made` now sums as `kept` did: by the sum it
/// has, or by the one it says it had (`sumWas`, wants/summed.rs),
/// which is what was kept of an ask before the daemon summed it
/// otherwise. Held to the sum it has alone, such an ask read as
/// worded anew at the update that changed the summing, and an answer
/// of his still owed it was let go.
fn sums_alike(kept: &Value, made: &Value) -> bool {
    kept["sum"] == made["sum"] || (made["sumWas"].is_string() && kept["sum"] == made["sumWas"])
}

/// Whether two records of one ask show him the same: its kind, its
/// line, its whole question, whether any of it is held back, the
/// answers it offers and whether he may type words of his own. The
/// daemon's own two records of one presence always do where their
/// sums meet, one reading making both. An entry laid in the file
/// states its sum and its words apart, so it can carry a real line's
/// sum over other words; an answer he gave to those is none to what
/// the session says (the security desk, 2026-12-16). A line that
/// lists no choice shows alike whether its session says it takes his
/// words or not (`chosen`): unheard it is served taking them either
/// way, so words he gave it then are to the ask its session says.
fn shows_alike(kept: &Value, made: &Value) -> bool {
    ["wants", "said", "whole", "asked", "withheld"]
        .iter()
        .all(|part| kept[*part] == made[*part])
        && chosen(kept) == chosen(made)
}

/// The choices a record lists and whether his own words are taken
/// beside them, none where it lists no choice: a line that offers
/// none, and one whose session says it takes his words alone
/// (`own_words.rs`), which is the same line to what is kept here.
fn chosen(record: &Value) -> Option<(&Value, &Value)> {
    let answers = &record["answers"];
    let listed = answers["choices"].as_array()?;
    (!listed.is_empty()).then_some((&answers["choices"], &answers["own"]))
}

impl Park {
    /// As it stands once no presence names the ask held: one held
    /// until now was held before, and any other as it was.
    fn past(self) -> Self {
        match self {
            Self::Held { .. } => Self::Past,
            other => other,
        }
    }
}

impl Stood {
    /// An ask kept as its session's `record` says it at `address`,
    /// heard, with no answer of his.
    fn new(address: String, record: Value) -> Self {
        Self {
            address,
            record,
            unheard: false,
            reach: Reach::Unmarked,
            back_at: None,
            answer: None,
            taken: false,
            tried_at: None,
            missed: false,
            lost_at: None,
            lost_why: None,
            lost_words: None,
            handing: let_go::Handing::default(),
            out: Out::No,
            words: 0,
            park: Park::Never,
            woke_at: None,
            listing: Listing::Named,
            askers: Askers::default(),
            turned: turned::Tie::default(),
            hold: held::Hold::default(),
            unrun: unrun::Unrun::default(),
        }
    }

    /// Whether it is kept of a thing beside a first (`set_beside`),
    /// for his answer to that thing, and so is never served itself.
    fn beside(&self) -> bool {
        self.record["beside"] == true
    }

    /// Takes the `record` its session's presence makes of it at
    /// `now_ms`, in place of the one kept, and gives the journal's
    /// line where his answer to it is let go.
    ///
    /// Where his answer is owed it, the answer is marked to hand the
    /// node now (`Kept::to_give`), unless it was handed within
    /// `GIVEN_AGAIN_MS` or the node holds something for its address
    /// that isn't heard of yet (`busy`, which marking this one sets):
    /// as an answer, or, to a line that offers none, as his words
    /// alone; a minute on where the node missed the last handing
    /// (`Handing::wait`). One whose answer reached no session says
    /// so on, having no answer to hand, and says that it changed
    /// where it says otherwise now. It is let go instead, with a
    /// line and saying so from then (`let_go`), where the ask under
    /// that id says otherwise now, or shows him otherwise than what
    /// was kept did (`shows_alike`), his words being to the other,
    /// and where it is a yes past `YES_STANDS_MS`. Where the node
    /// took his answer and this is another raising, or says
    /// otherwise, it is another ask and the answer is let go unsaid.
    /// A yes to a gate kept for reach is to the raising his row
    /// showed him alone: where this is another raising, or goes by
    /// another id, it is let go with its line (kept/unreached.rs)
    /// and the gate is asked of him again, saying so.
    fn said_again(&mut self, record: &Value, busy: &mut bool, now_ms: i64) -> Option<String> {
        let reworded = !sums_alike(&self.record, record) || !shows_alike(&self.record, record);
        // What his row showed is kept before the ask is said at
        // another start or raising (passed.rs).
        self.showed_before(record);
        if reworded && self.lost_at.is_some() {
            // He answered what it said before, and nobody got that: it
            // never stands bare for saying otherwise now.
            self.lost_why = Some(let_go::REWORDED.to_owned());
        }
        let another = reworded || raised(&self.record) != raised(record);
        let anew = !reworded && (another || id(&self.record) != id(record));
        let raised_anew =
            (anew && self.yes_for_reach()).then(|| self.yes_let_go(unreached::ANEW, now_ms));
        if reworded || id(&self.record) != id(record) {
            // Another ask, which no answer of his was turned back from.
            self.turned = turned::Tie::default();
        }
        self.record = record.clone();
        self.unheard = false;
        self.back_at = None;
        let held = matches!(self.park, Park::Held { .. });
        self.park = self.park.past();
        if another {
            self.park = Park::Never;
            self.woke_at = None;
        } else if held && self.taken {
            // Its session says it again at its wake: the copy handed at
            // his pick is its to read first.
            self.woke_at = Some(now_ms);
        } else if self
            .woke_at
            .is_some_and(|woke| now_ms - woke >= GIVEN_AGAIN_MS)
        {
            self.woke_at = None;
            // A yes its session said it read is handed no second
            // time (passed.rs).
            self.taken = self.spent();
        }
        if self.taken && another {
            self.answer = None;
            self.taken = false;
        }
        if !self.owed() {
            return None;
        }
        if raised_anew.is_some() {
            // The journal's line is the yes kept for reach's own; the
            // gate says from now that he said yes, and why it asks.
            let _ = self.let_go(let_go::RAISED_ANEW, now_ms);
            return raised_anew;
        }
        let why = if reworded {
            let_go::REWORDED
        } else if self.yes_is_old(now_ms) {
            let_go::OLD_YES
        } else {
            // What the node holds for this address is heard of first, so
            // how one handing went is never read as how another did.
            let wait = self.handing.wait();
            let due = self.tried_at.is_none_or(|tried| now_ms - tried >= wait);
            if due && !*busy {
                self.tried_at = Some(now_ms);
                let alone = self.said_alone().is_some();
                self.out = if alone { Out::Said } else { Out::Answer };
                *busy = true;
            }
            return None;
        };
        Some(self.let_go(why, now_ms))
    }

    /// Takes what its session's `record` says at `now_ms`, for one
    /// kept beside the ask that record is of, and gives whether it
    /// stands on, with the journal's line where his answer is let go.
    ///
    /// Where the record says its thing beside its first, found under
    /// its id saying the same, else by what it says (its `sum`, or the
    /// one it says it had, `sums_alike`), since a session moved or
    /// started again names what it asks anew, else
    /// under its id saying otherwise, it is kept as that thing
    /// (`beside_of`) and ends as an answer to a first does
    /// (`said_again`): it stands while an answer of his is owed it,
    /// taken for that raising or lost with a daemon. Where the record
    /// says no such thing, it stands only while his answer is owed,
    /// marked beside (`set_beside`), for when its session says the
    /// thing again or stands quiet without it (`Kept::heard`), and
    /// one that goes there says so (left.rs). A
    /// yes to a gate kept for reach is let go there, with its line:
    /// its session, or another begun under its address, is heard and
    /// raises that gate no more (`yes_asked_else`), unless the yes
    /// is with the node, whose word of it is heard first.
    fn said_beside(
        &mut self,
        record: &Value,
        (busy, bore): (&mut bool, &ungiven::Ungiven),
        (answered, now_ms): (bool, i64),
    ) -> (bool, Option<String>) {
        let things = record["also"].as_array().map_or(&[][..], Vec::as_slice);
        let alike = |thing: &&Value| sums_alike(&self.record, thing);
        let named = things.iter().find(|thing| id(thing) == id(&self.record));
        let found = named
            .filter(alike)
            .or_else(|| things.iter().find(alike))
            .or(named);
        let Some(thing) = found else {
            if self.yes_for_reach() && !self.with_the_node(now_ms) {
                bore.made(self, self.back_why(true), now_ms);
                return (false, Some(self.yes_asked_else(now_ms)));
            }
            if self.seen_owed() {
                // Its session is heard, by what it asks, and shows the
                // look no more (kept/seen.rs).
                return (false, Some(self.seen_let_go()));
            }
            set_beside(&mut self.record);
            let taken = self.taken || answered;
            let how = if taken { left::TAKEN } else { left::ELSE };
            return (self.owed(), (!self.owed()).then(|| self.left(how)));
        };
        let line = self.said_again(&beside_of(record, thing), busy, now_ms);
        (self.answer.is_some() || self.lost_at.is_some(), line)
    }

    /// Whether his answer is still owed its session: given, and not
    /// yet taken for it by the node.
    fn owed(&self) -> bool {
        self.answer.is_some() && !self.taken
    }

    /// Whether his answer is in the node's hands at `now_ms`, how it
    /// went not heard yet: for the time its way is given to be heard
    /// of, past which it is taken as lost.
    fn flying(&self, now_ms: i64) -> bool {
        let given = match self.out {
            Out::No => return false,
            Out::Answer | Out::Said => GIVEN_AGAIN_MS,
            Out::Words => WORDS_AGAIN_MS,
        };
        self.tried_at.is_some_and(|tried| now_ms - tried < given)
    }

    /// Whether his answer may go as words: one to a question, which
    /// tells its session something, and his own words to a line that
    /// says it is blocked and offered no answers. One to a gate would
    /// be a leave no gate checked.
    fn wordable(&self) -> bool {
        self.record["wants"] == "question" || own_words(&self.record).is_some()
    }

    /// His own words, where they are his answer to a line that offers
    /// no answers: what goes to its session alone, as he wrote them.
    fn said_alone(&self) -> Option<&str> {
        let own = self.answer.as_ref()?["other"].as_str()?;
        own_words(&self.record).map(|_| own)
    }

    /// Whether his answer, a yes to an approval, is past the time one
    /// stays owed at `now_ms`.
    fn yes_is_old(&self, now_ms: i64) -> bool {
        let at = self
            .answer
            .as_ref()
            .and_then(|answer| answer["at"].as_i64());
        self.gate() && at.is_some_and(|at| now_ms - at >= YES_STANDS_MS)
    }
}

impl Kept {
    /// What `path` keeps, or none where it isn't there, with the
    /// journal's line where a file that is there can't be read, or
    /// holds entries that are no ask, so each says why none stands.
    /// Each ask is read with the answer of his the service manager
    /// hands this daemon back for it (owed.rs), as it stood before
    /// the start.
    #[must_use = "its lines are the journal's"]
    pub fn read(path: &Path) -> (Self, Vec<String>) {
        let (answers, mut lines) = owed::handed();
        let (kept, read) = Self::read_with(path, answers.as_ref());
        lines.extend(read);
        (kept, lines)
    }

    /// As `read`, with the `answers` handed back, or none.
    fn read_with(path: &Path, answers: Option<&Value>) -> (Self, Vec<String>) {
        // Read whatever becomes of the asks: an answer that reached
        // nobody stands by its own file (ungiven.rs).
        let (ungiven, mut lines) = ungiven::Ungiven::kept_at(&path.with_file_name(ungiven::FILE));
        ungiven.given_back(answers);
        let (passed, unread) = passed::Passed::kept_at(&path.with_file_name(passed::FILE));
        lines.extend(unread);
        let (kept, read) = Self::read_beside(path, answers, ungiven, &passed);
        lines.extend(read);
        (kept, lines)
    }

    /// As `read_with`, beside the answers that reached nobody and the
    /// passings read already, `ungiven` and `passed`: the asks alone,
    /// with the lines of reading them.
    fn read_beside(
        path: &Path,
        answers: Option<&Value>,
        ungiven: ungiven::Ungiven,
        passed: &passed::Passed,
    ) -> (Self, Vec<String>) {
        let file = path.display();
        let mut lines = Vec::new();
        let none = |ungiven, pains| Self {
            ungiven,
            pains,
            passed: passed.clone(),
            ..Self::default()
        };
        // The line of a file that is there and can't be read, which
        // is a pain: every row kept of an unheard session went.
        let unread = |why: &dyn std::fmt::Display| {
            let line = format!("agents: can't read the asks kept, {file}, so none stands: {why}");
            let mut pains = pained::Marked::default();
            pains.mark(&line, Pain::Unread);
            (line, pains)
        };
        let bytes = match fs::read(path) {
            Ok(bytes) => bytes,
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                return (none(ungiven, pained::Marked::default()), lines);
            }
            Err(why) => {
                let (line, pains) = unread(&why);
                lines.push(line);
                return (none(ungiven, pains), lines);
            }
        };
        let said: Value = match serde_json::from_slice(&bytes) {
            Ok(said) => said,
            Err(why) => {
                let (line, pains) = unread(&why);
                lines.push(line);
                return (none(ungiven, pains), lines);
            }
        };
        let entries = said["asks"].as_array().map_or(&[][..], Vec::as_slice);
        let mut read: Vec<(Stood, bool)> = entries.iter().filter_map(entry).collect();
        let left = entries.len() - read.len();
        let unmatched = owed::given_back(&mut read, answers);
        // One kept beside a first says only that he answered a thing:
        // with no such mark and no answer handed back, as where the
        // node had taken his answer before a log-out, it has nothing
        // to say, and it is served as no ask.
        read.retain(|(one, _)| !one.beside() || one.lost_at.is_some() || one.answer.is_some());
        lines.extend((left > 0).then(|| {
            format!(
                "agents: left out {left} of the {} entries in the asks kept, {file}, each \
                 with no address or no record as this daemon writes one",
                entries.len()
            )
        }));
        // Each answer the daemon before this one held and gave no
        // session is said once, so a reader of the journal counts it;
        // written back as lost, it is said by no later start. What it
        // names is quoted, the file being one another hand may write.
        let lost = read.iter().filter(|(_, anew)| *anew);
        lines.extend(lost.map(|(one, _)| {
            format!(
                "agents: his answer to what {} asked at {} was lost when the daemon that \
                 held it stopped, before its session got it: it is asked of him again, \
                 saying so",
                quoted(&one.address),
                quoted(one.record["since"].as_str().unwrap_or(""))
            )
        }));
        // An answer dropped is still in the manager's hands until the
        // answers are handed it again, so they are at the next write.
        let kept = Self {
            unwritten: read.iter().any(|(_, anew)| *anew) || unmatched.is_some(),
            asks: read.into_iter().map(|(one, _)| one).collect(),
            stored: owed::Store::holding(answers.filter(|_| unmatched.is_none())),
            gone: let_go::Gone::default(),
            ended: ended::Reading::default(),
            ungiven,
            steered: left::Steered::default(),
            unsaid: turned::Unsaid::default(),
            passed: passed.clone(),
            pains: pained::Marked::default(),
        };
        lines.extend(unmatched);
        (kept, lines)
    }

    /// Writes the asks to `path` whole, renamed into place, where what
    /// it should hold moved since it was last written, his answers
    /// handed to the service manager first (owed.rs): a daemon stopped
    /// between the two is handed an answer the file doesn't mark,
    /// which it takes, and never a mark with no answer behind it.
    ///
    /// # Errors
    ///
    /// Why the file couldn't be written, or the manager not handed his
    /// answers; each is done again at the next move.
    pub fn write(&mut self, path: &Path) -> io::Result<()> {
        self.ungiven.keep();
        self.passed.keep();
        if !self.unwritten {
            return Ok(());
        }
        let said = self.answers_said();
        let stored = self.stored.keep(&said).map_err(|why| {
            io::Error::other(format!(
                "his answers aren't kept past a start of this daemon: {why}"
            ))
        });
        if let Some(folder) = path.parent() {
            fs::create_dir_all(folder)?;
        }
        let asks: Vec<Value> = self
            .asks
            .iter()
            .map(|one| {
                // That he answered and when, never what: the time of
                // an answer still owed, which a daemon started again
                // reads as lost, and of one lost before.
                let owed = one.answer.as_ref().filter(|_| one.owed());
                let mut entry = json!({
                    "address": one.address,
                    "record": one.record,
                    "unheard": one.unheard,
                    "backAt": one.back_at,
                    "answeredAt": owed.and_then(|answer| answer["at"].as_i64()),
                    "lostAt": one.lost_at,
                });
                if let Some(why) = &one.lost_why {
                    entry["lostWhy"] = json!(why);
                }
                if one.park != Park::Never {
                    entry[PARKED] = json!(true);
                }
                if one.reach == Reach::Beyond {
                    entry[BEYOND] = json!(true);
                }
                if let Listing::Unnamed { since, .. } = one.listing {
                    entry["unlistedAt"] = json!(since);
                }
                one.turned.written(&mut entry);
                one.hold.written(&mut entry);
                one.unrun.written(&mut entry);
                entry
            })
            .collect();
        let writing = path.with_extension("json.new");
        fs::write(&writing, json!({"v": 1, "asks": asks}).to_string())?;
        fs::rename(&writing, path)?;
        self.unwritten = false;
        stored
    }

    /// Takes what the sessions ask now, `made` (wants.rs's `records`),
    /// at `now_ms`, with how each address that asks nothing stands
    /// (`heard`), and gives the journal's lines of what that ended,
    /// one for each ask that leaves (left.rs).
    ///
    /// Each record made is kept, in place of the one kept of its ask.
    /// One kept that no record is made of stands on where its session
    /// is unheard; where that session is heard without it, it is let
    /// go at once, he having answered in its window or it having taken
    /// the ask back, unless the session was unheard until then, which
    /// keeps it for `BACK_FOR_MS`, as does another session having begun
    /// under its address (`Heard::Anew`): counted from when that session
    /// is first heard at rest, the ask standing on while it is starting
    /// or in a run, `HELD_AT_MOST_MS` at the longest (held.rs). One
    /// whose answer is owed is never let go for being asked no more,
    /// but a yes past `YES_STANDS_MS`,
    /// which is said: one to a question is handed its session as words
    /// once that session has stood `Heard::Without` for `BACK_FOR_MS`
    /// (`settled`), and one to a gate stays owed. One whose answer the
    /// node took is let go, its session having read it, and where that
    /// session went unheard instead, the answer is owed again, but for
    /// a yes to a gate its session said it read, which is spent and
    /// leaves as taken there too (passed.rs). A yes
    /// to a gate kept for reach (kept/unreached.rs) is let go the
    /// moment its session is heard without the gate, and said: it
    /// settled that gate another way, and his yes meets no later one.
    /// Where another session began under its address it stands
    /// `BACK_FOR_MS` first, as an ask does (`Stood::yes_unasked`).
    ///
    /// A line that is a pain is marked so (`pained`): one of an ask
    /// with no answer of his that left as its session came back
    /// without it, and one of an ask let go unanswered past the
    /// most kept.
    #[must_use = "its lines are the journal's"]
    pub fn heard(
        &mut self,
        made: &[Value],
        heard: impl Fn(&str) -> Heard,
        now_ms: i64,
    ) -> Vec<String> {
        let before = self.asks.clone();
        let mut lines = Vec::new();
        for record in made {
            lines.extend(self.asked(record, now_ms));
        }
        let asking: Vec<String> = made.iter().map(address).collect();
        self.asks.retain_mut(|one| {
            let unnamed = match std::mem::take(&mut one.listing) {
                Listing::Unnamed { since, .. } => Some(since),
                Listing::Named => None,
            };
            if asking.contains(&one.address) {
                one.back_at = None;
                return true;
            }
            let stands = heard(&one.address);
            if let Heard::Holding { parked } = stands
                && !one.beside()
            {
                one.park = Park::Held { parked };
                one.goes_unheard();
                one.woke_at = None;
                // His answer goes now, which wakes its session, and
                // again a minute on where the node missed it.
                let due = one
                    .tried_at
                    .is_none_or(|tried| now_ms - tried >= WORDS_AGAIN_MS);
                if one.owed() && due {
                    one.tried_at = Some(now_ms);
                    one.out = Out::Answer;
                }
                return true;
            }
            one.park = one.park.past();
            if stands == Heard::Unlisted {
                let since = unnamed.unwrap_or(now_ms);
                let long = now_ms - since >= UNLISTED_AFTER_MS;
                one.listing = Listing::Unnamed { since, long };
            }
            // His pick the node took for a session this machine only
            // hears of ended the ask, whose row is then listed no more.
            if stands == Heard::Unlisted && one.taken_afar(&self.steered) {
                return one.leaves(left::TAKEN, &mut lines);
            }
            // One kept beside a first stands as unheard while its
            // session holds asks for its wake: his answer goes to no
            // want a parked session may not hold.
            if matches!(
                stands,
                Heard::Unheard | Heard::Unlisted | Heard::Holding { .. }
            ) {
                // A yes its session read is spent, and waits on no
                // return of that session (passed.rs).
                if one.spent() && !one.flying(now_ms) {
                    return one.spent_leaves(&mut lines);
                }
                one.goes_unheard();
                one.owed_again();
                return true;
            }
            if stands == Heard::Anew {
                one.unheard = true;
                one.owed_again();
            }
            match (one.unheard, one.answer.is_some()) {
                (_, true) if one.taken => one.leaves(left::TAKEN, &mut lines),
                // One with the node stands until the node's word of it.
                (_, true) if one.yes_is_old(now_ms) && !one.flying(now_ms) => {
                    self.ungiven.made(one, ungiven::OLD_YES, now_ms);
                    // Never given is said only of one that never went.
                    lines.push(one.old_yes_gone(now_ms).unwrap_or_else(|| {
                        format!(
                            "agents: his answer kept for {} is let go, never given: his yes \
                             to what it asked at {} is twelve hours old or more, and it \
                             raises that no more{}",
                            one.address,
                            one.record["since"].as_str().unwrap_or(""),
                            one.unborne()
                        )
                    }));
                    false
                }
                (_, true) if one.yes_for_reach() => {
                    let gone = one.yes_unasked(stands == Heard::Anew, now_ms);
                    let kept = gone.is_none();
                    if !kept {
                        self.ungiven.made(one, one.back_why(false), now_ms);
                    }
                    lines.extend(gone);
                    kept
                }
                (_, true) => one.owed_on(stands, now_ms, &mut lines),
                (false, false) => one.leaves(self.steered.how(one, left::NO_MORE), &mut lines),
                (true, false) => {
                    let how = self.steered.how(one, left::BACK);
                    one.held_on(now_ms) || {
                        lines.extend(one.held_out(now_ms));
                        one.leaves_back(how, &mut lines, &mut self.pains)
                    }
                }
            }
        });
        // An answer by a line whose session runs nothing is said, and
        // said again as that session runs (unrun.rs).
        lines.extend(self.unrun(&asking));
        lines.extend(self.settled(now_ms));
        lines.extend(self.bounded(now_ms));
        // What its session says of an answer after its ask left is
        // still read (turned/parted.rs).
        lines.extend(self.parts(&before, now_ms));
        self.unwritten |= self.asks != before;
        self.count_gone(&before, now_ms);
        lines.extend(self.gone.said(now_ms));
        lines.extend(self.ungiven.said(now_ms));
        lines
    }

    /// Marks to hand the node as words (`to_give`) each answer to a
    /// question whose session has stood quiet (`heard`) for
    /// `BACK_FOR_MS` by `now_ms`: one for an address at a time, so how
    /// each went is heard as its own, and no oftener than
    /// `WORDS_AGAIN_MS`. One waiting on another's handing starts its
    /// time anew. Handed `WORDS_AT_MOST` times and never taken, it is
    /// let go, with the journal's line.
    fn settled(&mut self, now_ms: i64) -> Vec<String> {
        let mut lines = Vec::new();
        let flying = |one: &&Stood| one.flying(now_ms);
        let mut held: Vec<String> = self.asks.iter().filter(flying).map(at_address).collect();
        self.asks.retain_mut(|one| {
            let settled = one.back_at.is_some_and(|back| now_ms - back >= BACK_FOR_MS);
            let due = one
                .tried_at
                .is_none_or(|tried| now_ms - tried >= WORDS_AGAIN_MS);
            // A yes that waits on a session begun under its address is
            // to that session's gate alone, and never goes as words,
            // however long that session is in a run (kept/unreached.rs).
            if !one.owed() || !settled || !due || one.yes_waits_until().is_some() {
                return true;
            }
            if held.contains(&one.address) {
                one.back_at = Some(now_ms);
                return true;
            }
            if one.words >= WORDS_AT_MOST {
                self.ungiven.made(one, ungiven::NEVER_TAKEN, now_ms);
                lines.push(format!(
                    "agents: his answer kept for {} wasn't given as words and is let go: \
                     the node was handed it {WORDS_AT_MOST} times and took it none{}",
                    one.address,
                    one.unborne()
                ));
                return false;
            }
            if one.words == 0 {
                one.missed = false;
            }
            one.words += 1;
            one.tried_at = Some(now_ms);
            one.out = Out::Words;
            held.push(one.address.clone());
            true
        });
        lines
    }

    /// Keeps the `record` a session's presence makes at `now_ms`, and
    /// lets go what else was kept of that session with no answer of
    /// his, since it asks something else now. It is the ask kept under
    /// its id, or, before that, one kept with an answer owed, or lost
    /// with a daemon, that says the same, whatever id or raising it
    /// had: a session moved or started again raises what it asked
    /// anew. Else it is one with no answer of his whose session began
    /// again, saying and showing the same under another id, which is
    /// that ask said again and no other (held.rs). That one is
    /// weighed as `Stood::said_again` has it, and
    /// each other kept under the address against what the record says
    /// beside its first (`Stood::said_beside`), so only the ask last
    /// made is a record of its own under an address. One answer for an
    /// address is in the node's hands at a time, the first's before
    /// any beside it: the next goes at the next making of the rows,
    /// which wakes for none. Gives the journal's lines of each answer
    /// let go.
    fn asked(&mut self, record: &Value, now_ms: i64) -> Vec<String> {
        let (address, id) = (address(record), id(record));
        let owed = self.asks.iter().find(|one| {
            one.address == address
                && (one.owed() || one.lost_at.is_some())
                && sums_alike(&one.record, record)
        });
        // Else one its session, begun again, says under another id
        // (held.rs).
        let anew = |one: &&Stood| one.address == address && one.said_anew_in(record);
        let again = owed.or_else(|| self.asks.iter().find(anew));
        let kept = again.map_or_else(|| id.clone(), |one| self::id(&one.record));
        let mut busy = self
            .asks
            .iter()
            .any(|one| one.address == address && one.flying(now_ms));
        let at = self
            .asks
            .iter()
            .position(|one| one.address == address && self::id(&one.record) == kept);
        let mut lines = Vec::new();
        let first = if let Some(at) = at {
            lines.extend(self.asks[at].said_from_hold(record, now_ms));
            let reached = self.asks[at].reached_as(record);
            lines.extend(self.asks[at].said_again(record, &mut busy, now_ms));
            self.asks[at].reaches(reached, now_ms);
            at
        } else {
            let mut stood = Stood::new(address.clone(), record.clone());
            stood.reaches(None, now_ms);
            self.asks.push(stood);
            self.asks.len() - 1
        };
        let mut at = 0;
        self.asks.retain_mut(|one| {
            at += 1;
            if one.address != address || at == first + 1 {
                return true;
            }
            let answered = self.steered.holds(one);
            let bore = (&mut busy, &self.ungiven);
            let (stands, line) = one.said_beside(record, bore, (answered, now_ms));
            lines.extend(line);
            stands
        });
        self.steered.kept(&self.asks);
        lines
    }

    /// The lines made since this was last asked that are pains, for
    /// whoever says the lines to say each as one (`pained::say`).
    #[must_use = "its marks say which lines are pains"]
    pub fn pained(&mut self) -> pained::Marked {
        self.pains.taken()
    }

    /// Whether his answer is kept, owed or taken, for the raising of
    /// a `thing` the session at `address` asks, its first or one
    /// beside that.
    fn answer_held(&self, address: &str, thing: &Value) -> bool {
        self.asks
            .iter()
            .any(|one| one.answer.is_some() && one.address == address && same(&one.record, thing))
    }

    /// The ask kept of that very raising of a `thing` the session at
    /// `address` asks, where he gave an answer to it that reached no
    /// session, so its row says he answered before
    /// (`Stood::says_lost`).
    fn lost(&self, address: &str, thing: &Value) -> Option<&Stood> {
        let stood = |one: &&Stood| {
            one.answer.is_none() && one.address == address && same(&one.record, thing)
        };
        let mut kept = self.asks.iter().filter(stood);
        kept.find(|one| one.lost_at.is_some())
    }

    /// The first thing `one` asks that he has not answered, its first
    /// or one beside that; none where he answered all of it, and for
    /// one kept beside a first, which shows him no ask of its own.
    fn unanswered<'a>(&self, one: &'a Stood) -> Option<&'a Value> {
        if one.beside() {
            return None;
        }
        let beside = one.record["also"].as_array().into_iter().flatten();
        std::iter::once(&one.record)
            .chain(beside)
            .find(|thing| !self.answer_held(&one.address, thing))
    }

    /// Lets go the asks past `AT_MOST`: those whose session is unheard
    /// first, which an ended session's stay for good; among them one
    /// he answered before one with a thing he didn't, since an answer
    /// let go costs him a press when its session is back and an ask
    /// let go is off his list unmet; and of those the one asked
    /// longest ago, each with the journal's line: one for his answer
    /// to it never given, and one for what it asked, from the first
    /// thing he had not answered on, being off his list. One whose
    /// session is heard is made again of its presence, so it costs
    /// him nothing and goes unsaid, as does one kept beside a first
    /// for saying only that he answered before. A look he marked
    /// seen is said as a seen let go, never as an answer.
    fn bounded(&mut self, now_ms: i64) -> Vec<String> {
        let mut lines = Vec::new();
        while self.asks.len() > AT_MOST {
            let since = |thing: &Value| thing["since"].as_str().unwrap_or("").to_owned();
            let first = |at: &usize| {
                let one = &self.asks[*at];
                let unmet = self.unanswered(one).is_some();
                (!one.unheard, unmet, since(&one.record))
            };
            let Some(oldest) = (0..self.asks.len()).min_by_key(first) else {
                break;
            };
            let unmet = self.unanswered(&self.asks[oldest]).map(since);
            let gone = self.asks.remove(oldest);
            // Said by what it costs him, so a reader of the journal
            // counts each ask that left his list unanswered.
            if !gone.unheard {
                continue;
            }
            // A seen answered nothing: it goes with its look in a line
            // of its own, and is no answer never given (seen.rs).
            let seen = gone.seen_owed();
            if seen {
                let why =
                    format!("it was the oldest of the asks kept, past the {AT_MOST} kept at most");
                lines.push(gone.seen_unkept(&why));
            }
            let answered = (gone.answer.is_some() && !seen).then(|| since(&gone.record));
            // His answer goes with it, and no ask is left to say so.
            if answered.is_some() {
                self.ungiven.made(&gone, ungiven::PAST_THE_MOST, now_ms);
            }
            // An ask off his list unmet is a pain of this daemon's;
            // his answer never given is one where its record is made.
            let costs = [
                (
                    answered,
                    "his answer to it never given",
                    gone.unborne(),
                    None,
                ),
                (
                    unmet,
                    "unanswered, and off his list from now",
                    String::new(),
                    Some(Pain::Dropped),
                ),
            ];
            for (since, how, bore, pain) in costs {
                let Some(since) = since else {
                    continue;
                };
                let line = format!(
                    "agents: let go what {} asked at {since}, {how}: the oldest of the \
                     asks kept, past the {AT_MOST} kept at most{bore}",
                    gone.address
                );
                if let Some(pain) = pain {
                    self.pains.mark(&line, pain);
                }
                lines.push(line);
            }
        }
        lines
    }

    /// The want records served: those `made` of the sessions' presences
    /// but any that is the raising his answer is kept for, owed or
    /// taken, which is answered from what is kept and shown no more
    /// (`asked` makes what is kept say the raising made), what it
    /// asks beside that served in its place (`moved_up`); and each ask
    /// kept whose session is unheard, said so (`unheard`) and ringing
    /// for nothing, as what stands beside it does (`also`), each saying
    /// still when a line of his came to it (`writtenTo`), and as one
    /// does that its session, begun again, said again in place of a
    /// raising that went by the bell before (held.rs), the oldest
    /// ask first as the records come, one that offers no answers taking
    /// his own words (`own_words`). One of either whose answer went
    /// with a daemon, or was let go, says when he gave it
    /// (`answeredAt`, the name the file gives that moment) and, let
    /// go, why it could not be given (`answerRefused`, and the why's
    /// kind in one word, `answerRefusedBy`), so its row
    /// tells him he answered and is asked again. Of either, each thing his answer is kept for is
    /// shown no more, at its first or beside it: one whose first he
    /// answered serves the first thing of it he has not, moved up, and
    /// one he answered whole serves nothing. One kept beside a first
    /// (`beside`) is never served itself.
    #[must_use]
    pub fn standing(&self, made: Vec<Value>) -> Vec<Value> {
        let asking: Vec<String> = made.iter().map(address).collect();
        // One said again that stood held through a park rang before
        // it, as did one its session said again once it began again.
        let quiet = |record: &Value| {
            let stood = |one: &&Stood| one.address == address(record) && same(&one.record, record);
            let rang = |one: &Stood| one.park != Park::Never || one.hold.rang();
            self.asks.iter().find(stood).is_some_and(rang)
        };
        let mut all: Vec<Value> = made
            .into_iter()
            .filter_map(|record| {
                let at = address(&record);
                moved_up(&record, |thing| self.answer_held(&at, thing))
            })
            .map(|mut record| {
                if let Some(lost) = self.lost(&address(&record), &record) {
                    lost.says_lost(&mut record);
                }
                self.passed.says_used(&mut record);
                self.says_turned(&mut record);
                self.says_reached(&mut record);
                if quiet(&record) {
                    record["rings"] = json!(false);
                }
                record
            })
            .collect();
        for one in &self.asks {
            if one.unheard && !one.beside() && !asking.contains(&one.address) {
                let held = |thing: &Value| self.answer_held(&one.address, thing);
                let Some(mut record) = moved_up(&one.record, held) else {
                    continue;
                };
                // Read before its answers are said anew, which name
                // no raising.
                let lost = self.lost(&one.address, &record);
                record["unheard"] = json!(true);
                // Whether its session is parked now, where a presence
                // names it held: the record says it as it was made.
                // Where none does no wake is coming, and what the record
                // said of its session as it was made is said no more: the
                // launcher reads either as a session held for its wake.
                if let Park::Held { parked } = one.park {
                    record["parked"] = json!(parked);
                } else if let Some(said) = record.as_object_mut() {
                    let _ = said.remove("parked");
                }
                if let Some(own) = own_words(&record) {
                    record["answers"] = own;
                }
                if let Some(lost) = lost {
                    lost.says_lost(&mut record);
                }
                self.passed.says_used(&mut record);
                self.says_turned(&mut record);
                if let Listing::Unnamed { since, long: true } = one.listing {
                    record["unlistedSince"] = json!(clock::text_of(since));
                }
                // That a line of his came to it (`writtenTo`) is served as
                // its session last said it, of the first and of each thing
                // beside: taken off here, an ask he had answered stood
                // as one he had not, counted again and silent (unrun.rs).
                record["rings"] = json!(false);
                for beside in record["also"].as_array_mut().into_iter().flatten() {
                    beside["rings"] = json!(false);
                }
                all.push(record);
            }
        }
        all.sort_by(|a, b| first_asked(a).cmp(&first_asked(b)));
        all
    }

    /// Keeps his `answer` to a thing the session at `address` asks,
    /// its session unheard, at `now_ms`: the thing the answer's `want`
    /// names, by the want it offers its answers under, the one an
    /// unheard line that offers none is served under (`own_words`) or
    /// the id its session knows it by (`id`), or, naming none, the
    /// first thing he has not answered, with that thing's start and
    /// sum as his row showed them (kept/given.rs). One to a thing beside the
    /// first is kept as that thing alone (`beside_of`), in place of
    /// what said his answer to it was lost with a daemon. False where
    /// no such thing is kept, or it is answered already.
    pub fn answered(&mut self, address: &str, answer: &Value, now_ms: i64) -> bool {
        let address = capitals(address);
        let served = |one: &Stood| one.address == address && one.unheard && !one.beside();
        let Some(top) = self.asks.iter().position(served) else {
            return false;
        };
        let record = &self.asks[top].record;
        let held = |thing: &&Value| self.answer_held(&address, thing);
        let want = answer["want"].as_str();
        let names = |thing: &&Value| {
            let own = own_words(thing);
            let served = own.as_ref().and_then(|own| own["want"].as_str());
            let offered = thing["answers"]["want"].as_str();
            want.is_some_and(|want| {
                offered == Some(want) || served == Some(want) || id(thing) == want
            })
        };
        let beside = record["also"].as_array().into_iter().flatten();
        let mut things = std::iter::once(record).chain(beside);
        let thing = if want.is_some() {
            things.find(names)
        } else {
            things.find(|thing| !held(thing))
        };
        let Some(thing) = thing.filter(|thing| !held(thing)) else {
            return false;
        };
        let mut kept = answer.clone();
        kept["at"] = json!(now_ms);
        // What his row showed him goes with it (kept/given.rs): the
        // record is the one its session says again by the handing.
        given::showed(&mut kept, thing);
        let made = (!std::ptr::eq(thing, record)).then(|| beside_of(record, thing));
        let at = made.map_or(top, |made| {
            let lost =
                |one: &Stood| one.address == address && one.beside() && same(&one.record, &made);
            self.asks.iter().position(lost).unwrap_or_else(|| {
                self.asks.push(Stood::new(address.clone(), made));
                self.asks.len() - 1
            })
        });
        let one = &mut self.asks[at];
        one.answer = Some(kept);
        one.taken = false;
        one.lost_at = None;
        one.lost_why = None;
        one.lost_words = None;
        one.unheard = true;
        self.unwritten = true;
        true
    }

    /// Whether an ask kept under `address` is one of `names`, each the
    /// `{ want, raised }` a presence names an ask its session holds
    /// for its wake by (the harness's `heldAsks`): the id its session
    /// knows the want by and the count of its raising. One raised with
    /// no count is named by none.
    #[must_use]
    pub fn holds(&self, address: &str, names: &[Value]) -> bool {
        let address = capitals(address);
        let listed = |one: &Stood| {
            let (want, count) = (&one.record["answers"]["want"], raised(&one.record));
            let same = |name: &Value| name["want"] == *want && name["raised"] == *count;
            want.is_string() && count.is_number() && names.iter().any(same)
        };
        // Not one kept beside a first: a session that holds only that
        // thing for its wake doesn't hold the first, and what is
        // served of its address would say it did.
        self.asks
            .iter()
            .any(|one| one.address == address && !one.beside() && listed(one))
    }

    /// Says put off the ask the daemon knows as `known`, where its
    /// session is unheard: no presence makes its record anew to say
    /// so (wants.rs's `asks`), and the shell leaves out of what needs
    /// him one that says it. It stands kept all the same, and is made
    /// again of its session, heard, as any put off is (`PutOff`). It
    /// is said of the thing as its record serves it, never of what is
    /// kept beside for an answer to it, which is served nowhere.
    ///
    /// What it says is what his Not Now meant (`how`): put off, and
    /// saved for later too where he saved it (`later`, there only
    /// then); or, brought back, neither, so it needs him again. One
    /// for an hour leaves a thing saved as it is, since only his word
    /// that it is back ends a save, and one refused for the most saved
    /// says nothing new.
    pub fn put_off(&mut self, known: &str, how: NotNow) -> bool {
        if how == NotNow::Full {
            return false;
        }
        let named = |thing: &Value| thing["known"].as_str() == Some(known);
        let asked = self
            .asks
            .iter_mut()
            .filter(|one| one.unheard && !one.beside())
            .find_map(|one| {
                if named(&one.record) {
                    return Some(&mut one.record);
                }
                let beside = one.record["also"].as_array_mut()?;
                beside.iter_mut().find(|thing| named(thing))
            });
        let Some(thing) = asked else {
            return false;
        };
        thing["putOff"] = json!(how != NotNow::Back);
        if how == NotNow::Later {
            thing["later"] = json!(true);
        } else if how == NotNow::Back
            && let Some(said) = thing.as_object_mut()
        {
            let _ = said.remove("later");
        }
        self.unwritten = true;
        true
    }

    /// Each record kept, as its session last made it or as a thing
    /// kept beside a first: the asks that stand through a session's
    /// silence, for whoever holds something for as long as its ask
    /// stands (wants.rs's `PutOff::let_go_unasked`).
    pub fn records(&self) -> impl Iterator<Item = &Value> {
        self.asks.iter().map(|one| &one.record)
    }

    /// Who each ask kept that he answered is (`known`): one his
    /// answer is kept for, owed or taken, and one the node took his
    /// answer to as it was steered (left.rs). Read before the asks
    /// heard leave, it says which of those that then left he had
    /// answered.
    #[must_use]
    pub fn answered_names(&self) -> Vec<String> {
        let answered = |one: &&Stood| one.answer.is_some() || self.steered.holds(one);
        let known = |one: &Stood| one.record["known"].as_str().map(str::to_owned);
        self.asks
            .iter()
            .filter(answered)
            .filter_map(known)
            .collect()
    }

    /// Notes the sessions that say a presence under `address` as what
    /// it asks was made just now, by their `keys` in the node's
    /// listing: only one of them takes an ask of it back by its last
    /// word (`taken_back`). Said of each ask made now alone, so one
    /// kept of a session that went before keeps its own.
    pub fn said_by(&mut self, address: &str, keys: &[String]) {
        let address = capitals(address);
        let made = |one: &&mut Stood| one.address == address && !one.unheard;
        for one in self.asks.iter_mut().filter(made) {
            one.askers = Askers(keys.to_vec(), None, unreached::Went::Never);
        }
    }

    /// Takes the last `word` of a session at `address`, which said
    /// it ended by choice and asks him only what the word names
    /// still: each thing kept of it that the word names no more is
    /// its session's to take back, and is let go at once with the
    /// journal's line, a thing beside the first too. Only the word
    /// of a session that asked it counts (`said_by`): another that
    /// presents under the address takes nothing back for the one
    /// before, and after a daemon's start none is known to have
    /// asked, so nothing is let go (the security desk, 2026-12-16).
    /// Where the first goes and something beside it stands, that is
    /// the record's first from now. One he answered, the answer
    /// owed its session still, is not let go so, his answer keeping
    /// the road it has (DM2UB0, 2026-12-16); one the node took was
    /// the session's to read. One the word still
    /// names stands, as does one begun since that end, which another
    /// session asked. It is a word of the session's own: no ask is
    /// let go for its session only being gone (DM2UB0, 2026-12-16).
    #[must_use = "its lines are the journal's"]
    pub fn taken_back(&mut self, address: &str, word: &LastWord) -> Vec<String> {
        let address = capitals(address);
        let mut lines = Vec::new();
        let mut moved = false;
        self.asks.retain_mut(|one| {
            if one.address != address || !one.askers.0.contains(&word.session) {
                return true;
            }
            // Each ask let go says its own line, by its address, kind
            // and start, so a reader counts it as taken back by its
            // session's word and not as lost.
            let said = |thing: &Value| {
                format!(
                    "agents: let go what {address} asked ({}) at {}: its session ended and \
                     took it back",
                    left::kind(thing),
                    thing["since"].as_str().unwrap_or("")
                )
            };
            if let Some(beside) = one.record["also"].as_array_mut() {
                let gone = |thing: &Value| word.takes_back(thing);
                lines.extend(beside.iter().filter(|thing| gone(thing)).map(&said));
                let stood = beside.len();
                beside.retain(|thing| !gone(thing));
                moved |= beside.len() != stood;
            }
            // One he answered keeps the road its answer has: owed, it
            // goes to a session under the address that asks the same,
            // or ends by its own rule, never by a last word.
            if one.owed() || !word.takes_back(&one.record) {
                return true;
            }
            moved = true;
            // One kept beside a first goes unsaid: it stood on no
            // list of his, and the record that says its thing says
            // the line of it.
            if one.beside() {
                return false;
            }
            lines.push(said(&one.record));
            let Some(next) = next_first(&one.record) else {
                return false;
            };
            *one = Stood {
                unheard: true,
                park: one.park.past(),
                listing: one.listing,
                askers: one.askers.clone(),
                ..Stood::new(address.clone(), next)
            };
            true
        });
        self.unwritten |= moved;
        lines
    }

    /// The journal's line as his answer to the first thing `address`
    /// asks is kept while more stands beside it: that what is served
    /// first from now is one of those, which neither left nor came.
    /// It counts the things beside he has not answered, and is none
    /// where none stands so.
    #[must_use = "its line is the journal's"]
    pub fn beside_stands(&self, address: &str) -> Option<String> {
        let address = capitals(address);
        let answered = |one: &&Stood| {
            one.address == address && one.unheard && !one.beside() && one.answer.is_some()
        };
        let one = self.asks.iter().find(answered)?;
        let things = one.record["also"].as_array().into_iter().flatten();
        let beside = things
            .filter(|thing| !self.answer_held(&address, thing))
            .count();
        (beside > 0).then(|| {
            format!(
                "agents: his answer to what {address} asks first is kept; what it asks \
                 beside that, {beside} in all, stands on his list, the next of it served \
                 first from now: nothing of it left or came"
            )
        })
    }

    /// The answers marked at `now_ms` to hand the node (`asked`): each
    /// to the ask its session says again, named by the want that ask
    /// goes by now, which a session started again may have named
    /// anew. It names no raising, so it goes with the count the
    /// session's ask says now (wants.rs's `handed_of`). One marked for
    /// a session that asks it no more (`settled`) is a talk of the
    /// words `worded` makes, which is no answer to anything. His own
    /// words to a line that offers no answers, said again, are a talk
    /// of those words alone that says when he gave them (`at`), which
    /// the daemon dates the steer by (main.rs's `kept_steer`). Where
    /// they bear a count they were typed to another raising than the
    /// one kept (kept/unreached.rs's `laid`), and go as his answer in
    /// words naming that count, dated the same, so its session reads
    /// which asking they answer as it does a line typed now. That
    /// answer names the handing's talk as any does (turned.rs): a
    /// session whose harness reads no earlier asking turns it back,
    /// and by the talk his words come back on the ask. Each is handed
    /// with what its steer says of when he gave it (kept/given.rs).
    #[must_use]
    pub fn to_give(&self, now_ms: i64) -> Vec<Give> {
        self.asks
            .iter()
            .filter(|one| one.tried_at == Some(now_ms))
            .filter_map(|one| {
                let answer = one.answer.as_ref()?;
                let mut ask = json!({"ask": "answer", "address": one.address,
                    "want": one.record["answers"]["want"]});
                for field in ["value", "other"] {
                    if answer[field].is_string() {
                        ask[field] = answer[field].clone();
                    }
                }
                // A talk of the daemon's own minting, by this handing's
                // moment, so its session says how the answer went and
                // `given` knows which talk that is (turned.rs).
                ask["talk"] = json!(crate::receipts::minted(now_ms));
                if one.out == Out::Words {
                    let text = worded(&one.record, answer, one.reach == Reach::Beyond);
                    ask = json!({"ask": "talk", "address": one.address, "text": text});
                }
                if let Some(own) = one.said_alone().filter(|_| one.out == Out::Said) {
                    // Nothing of the daemon's beside them, so nothing a
                    // program wrote reads as his, and dated as his.
                    let at = answer["at"].as_i64().map(clock::text_of);
                    ask = json!({"ask": "talk", "address": one.address, "text": own, "at": at});
                    if answer["raised"].is_number() {
                        ask = json!({"ask": "answer", "address": one.address, "other": own,
                            "want": one.record["answers"]["want"], "at": at,
                            "raised": answer["raised"],
                            "talk": crate::receipts::minted(now_ms)});
                    }
                }
                Some(Give {
                    address: one.address.clone(),
                    ask,
                    record: one.record.clone(),
                    surface: by_page::kept_on(answer),
                    kept: given::said(answer),
                })
            })
            .collect()
    }

    /// Takes how handing the node the answer owed `address` went, the
    /// one in its hands, and gives the journal's line where it didn't
    /// go. Taken, it is owed
    /// no more and is kept as taken, so the ask stays out of what is
    /// served while its session says that raising (`standing`), and
    /// where it went to a gate raised anew the line says that passing,
    /// which is served as a record (passed.rs).
    /// Refused, it is let go, being no answer to what stands, which is
    /// served again saying so (`Stood::let_go`). Missed, it stays owed
    /// however long and is handed again a minute on (`asked`), which
    /// is said once. Unhanded, it is missed too, until its session
    /// has read in reach through refusals enough that the keep ends
    /// as one refused does (`Handing::refused`). His words alone go as an answer
    /// does, so a line whose words the node took is shown no more
    /// while its session says that raising, whatever the harness then
    /// makes of them. Handed as words (`settled`), it ends as
    /// `worded_to` says. One its session turned back, a later handing
    /// of it not taken, is let go as turned back whatever the node
    /// said (`turned/again.rs`).
    #[must_use = "its line is the journal's"]
    pub fn given(&mut self, address: &str, gave: &Gave) -> Option<String> {
        let address = capitals(address);
        let at = (0..self.asks.len())
            .filter(|at| self.asks[*at].address == address && self.asks[*at].tried_at.is_some())
            .max_by_key(|at| (self.asks[*at].out != Out::No, self.asks[*at].tried_at))?;
        let out = std::mem::take(&mut self.asks[at].out);
        if out == Out::Words {
            return self.worded_to(at, gave);
        }
        let one = &mut self.asks[at];
        let tried = one.tried_at.unwrap_or(0);
        if *gave != Gave::Took && one.spent() {
            // Its session read an earlier handing while this one was
            // with the node: the yes is spent, and what stands of
            // its gate is asked of him (passed.rs).
            one.answer = None;
            one.taken = false;
            one.tried_at = None;
            self.unwritten = true;
            return None;
        }
        if *gave != Gave::Took && one.turned_once() {
            // Its session turned an earlier handing back, read while
            // this one was with the node: it is handed no further time.
            self.unwritten = true;
            return Some(one.let_go_turned(tried));
        }
        let (ends, why) = match gave {
            Gave::Took => {
                one.tied(out, tried);
                // Taken as another session began under its address, a
                // yes kept for reach is owed that session still.
                one.taken = !one.took_as_begun();
                one.tried_at = None;
                one.missed = false;
                one.handing.settled();
                self.unwritten = true;
                // Said and served where it passed a gate raised anew.
                return self.passed.took(one, tried);
            }
            Gave::Refused(why) => (true, why),
            Gave::Unhanded(why) => (one.handing.refused(tried), why),
            Gave::Missed(why) => {
                one.handing.missed();
                (false, why)
            }
        };
        if ends {
            let line = one.let_go(why, tried);
            // The why is the node's own sentence, known so only here.
            one.handing.ended_by_node();
            self.gone
                .counted(one.lost_why.as_deref().unwrap_or(""), tried);
            self.unwritten = true;
            return Some(line);
        }
        if std::mem::replace(&mut one.missed, true) {
            return None;
        }
        Some(untaken::answer(&address, why))
    }

    /// Takes how handing the node his answer as words went, for the
    /// ask at `at`, and gives the journal's line. Gone to the node,
    /// which is all the daemon knows of a steer, or refused as no talk
    /// it takes, it is owed no more and what was kept of its ask is
    /// let go, a session that asks nothing having nothing to hide.
    /// Missed, the node never had it: it stays owed and is handed
    /// again `WORDS_AGAIN_MS` on (`settled`), which is said once, and
    /// however often, a miss being for reach or a node not there.
    /// Unhanded, it is handed again the same, `WORDS_AT_MOST` times.
    fn worded_to(&mut self, at: usize, gave: &Gave) -> Option<String> {
        let one = &mut self.asks[at];
        let address = one.address.clone();
        let why = match gave {
            Gave::Missed(why) | Gave::Unhanded(why) => {
                if matches!(gave, Gave::Missed(_)) && one.words > 1 {
                    // Not counted: one stays, so the miss is said once.
                    one.words -= 1;
                }
                if std::mem::replace(&mut one.missed, true) {
                    return None;
                }
                return Some(untaken::words(&address, why));
            }
            Gave::Took => None,
            Gave::Refused(why) => Some(why),
        };
        let gave_at = one.answer.as_ref().and_then(|answer| answer["at"].as_i64());
        let beyond = one.reach == Reach::Beyond;
        let after = one
            .tried_at
            .zip(gave_at)
            .map_or(0, |(told, gave)| told - gave)
            / 1_000;
        let gone = self.asks.remove(at);
        if let Some(why) = why {
            // Let go as it was handed, the last the keep knew of it.
            self.ungiven.made(&gone, why, gone.tried_at.unwrap_or(0));
        }
        let bore = gone.unborne();
        self.unwritten = true;
        Some(why.map_or_else(
            || {
                if beyond {
                    return unreached::went_as_words(&address, after);
                }
                format!(
                    "agents: his answer kept for {address} went to the node for it as \
                     words, {after} s after he gave it: it is heard and asks that no more"
                )
            },
            |why| untaken::words_let_go(&address, why, &bore),
        ))
    }

    /// How long from `now_ms` until an ask whose session came back
    /// without it is let go, or an answer owed such a session is due it
    /// as words, so the rows are made again then with nothing heard;
    /// none while none waits. An answer handed is due as words only
    /// `WORDS_AGAIN_MS` on, as `settled` has it, so it never wakes
    /// every turn.
    #[must_use]
    pub fn wait(&self, now_ms: i64) -> Option<Duration> {
        self.asks
            .iter()
            .filter_map(|one| {
                // An ask no listing names is due to say so once that
                // has stood long enough.
                let unlisted = match one.listing {
                    Listing::Unnamed { since, long: false } => Some(since + UNLISTED_AFTER_MS),
                    _ => None,
                };
                one.due(now_ms).into_iter().chain(unlisted).min()
            })
            .min()
            .map(|due| Duration::from_millis(u64::try_from(due - now_ms).unwrap_or(0)))
    }
}

impl Stood {
    /// When what is owed of it, or its letting go, is next due, as
    /// `Kept::wait` says it; none while nothing of it waits.
    fn due(&self, now_ms: i64) -> Option<i64> {
        if matches!(self.park, Park::Held { .. }) || self.woke_at.is_some() {
            // His answer to an ask held through a park: due the
            // node now, again a minute on where it missed it,
            // and once more where its wake leaves the ask said.
            let woke = self.woke_at.map(|woke| woke + GIVEN_AGAIN_MS);
            let handed = self.tried_at.filter(|_| self.owed());
            let again = handed.map(|tried| tried + WORDS_AGAIN_MS);
            return woke.or(again).or_else(|| self.owed().then_some(now_ms));
        }
        // A yes that waits on a session in a run is due once that
        // wait's longest is out (kept/unreached.rs).
        if let Some(until) = self.yes_waits_until() {
            return Some(until);
        }
        // One held while its session is in a run is due at the end
        // its hold has at the latest (held.rs).
        let ends = self.hold_ends();
        let Some(back) = self.back_at.map(|back| back + BACK_FOR_MS) else {
            return ends;
        };
        // A yes to a gate never goes as words, so a handing of it the
        // node missed puts off nothing that is due.
        let again = self.tried_at.filter(|_| self.owed() && self.wordable());
        let due = again.map_or(back, |tried| back.max(tried + WORDS_AGAIN_MS));
        Some(ends.map_or(due, |ends| ends.min(due)))
    }
}

/// What an unheard `record` that offers no answers is served offering:
/// his own words alone, named by the want its session knows it by
/// (wants.rs's `want_id`). For a question or a line that says it is
/// blocked, the two the harness says a reply's last line as; none for
/// a gate, for one that offers answers, and for one of no time that
/// can be read, which no want is named by. A line whose session,
/// heard, says it takes his words lists no choice either and is
/// served the same (`chosen`), so his words to it unheard go as the
/// talk they are and never as an answer beside that (Y2YBTS,
/// 2026-12-16: "yours is for a heard session only and must not serve
/// a second answer beside it"). None either for one of a session this
/// machine only hears of, whose node passes no words of his on
/// (wants/relayed.rs): it is answered where its session lives.
fn own_words(record: &Value) -> Option<Value> {
    let kind = record["wants"].as_str()?;
    let afar = super::relayed::of(record).is_some();
    let worded = ["question", "blocked"].contains(&kind) && !afar;
    if !worded || chosen(record).is_some() {
        return None;
    }
    let since = record["since"]
        .as_str()
        .and_then(|_| clock::ms_of(&record["since"]))?;
    let want = format!("{kind}@{}", clock::text_of(since));
    Some(json!({"want": want, "choices": [], "own": true}))
}

/// `text` as the words quote it: on one line, its own double quotes
/// made single so none closes the quote it stands in, and cut at
/// `QUOTED_AT_MOST` letters, said so.
pub(crate) fn quoted(text: &str) -> String {
    let plain: String = text
        .chars()
        .map(|one| match one {
            '"' => '\'',
            one if one.is_control() => ' ',
            one => one,
        })
        .collect();
    let plain = plain.trim();
    if plain.chars().count() <= QUOTED_AT_MOST {
        return plain.to_owned();
    }
    let cut: String = plain.chars().take(QUOTED_AT_MOST).collect();
    format!("{cut} (cut here)")
}

/// His `answer` to what a session asked (its `record`), in words for
/// the session at its address, which asks it no more: under the
/// harness's header, what was asked and when, where the record's
/// start is a time, in its own line, what he answered, a choice by
/// its label, and when, and what the words are for: what he chose
/// then, to be asked again where it still matters. One kept for
/// reach (`beyond`) says so, in place of that no session was heard:
/// its session was listed all the while, on a machine out of reach.
/// What a session or he wrote is quoted as `quoted` has it.
fn worded(record: &Value, answer: &Value, beyond: bool) -> String {
    let line = |field: &str| {
        record[field]
            .as_str()
            .filter(|said| !said.trim().is_empty())
    };
    let asked = line("said").or_else(|| line("asked")).unwrap_or("");
    let choices = record["answers"]["choices"].as_array();
    let label = choices.into_iter().flatten().find_map(|choice| {
        (choice["value"] == answer["value"]).then(|| choice["label"].as_str())?
    });
    let own = answer["other"].as_str();
    let said = own
        .or(label)
        .or_else(|| answer["value"].as_str())
        .unwrap_or("");
    let since = record["since"]
        .as_str()
        .and_then(|_| clock::ms_of(&record["since"]))
        .map_or_else(
            || "earlier".to_owned(),
            |ms| format!("at {}", clock::text_of(ms)),
        );
    let (opens, kept_while) = if beyond {
        unreached::WORDS
    } else {
        (HANDED_ON, "no session was heard at this address")
    };
    format!(
        "{opens}The person answered what was asked of them from this address {since} \
         (\"{}\"): \"{}\". They answered at {}, while {kept_while}. No session at this \
         address says that ask now, so their answer is handed on in these words: take it \
         as what they chose then, and ask again if it still matters.",
        quoted(asked),
        quoted(said),
        clock::text_of(answer["at"].as_i64().unwrap_or(0)),
    )
}

/// One entry of the file as an ask kept, or none where it says no
/// address or no record. It is read with no answer of his, whatever
/// the entry says of one: the file is no word of what he pressed.
/// What it says is when he answered, so that the ask says an answer
/// was lost, and with it whether that loss is new: of an answer the
/// daemon that wrote the file still held, rather than one said lost
/// already, or let go, whose why it says too, read on one line. A
/// time that is no number is none.
fn entry(said: &Value) -> Option<(Stood, bool)> {
    let address = said["address"].as_str().filter(|one| !one.is_empty())?;
    let record = said["record"].as_object()?;
    let held = said["answeredAt"].as_i64();
    let gone = said["lostAt"].as_i64();
    let stood = Stood {
        unheard: said["unheard"] == true,
        reach: if said[BEYOND] == true {
            Reach::Beyond
        } else {
            Reach::Unmarked
        },
        back_at: said["backAt"].as_i64(),
        lost_at: held.or(gone),
        lost_why: said["lostWhy"]
            .as_str()
            .filter(|_| held.is_none() && gone.is_some())
            .map(let_go::said_why),
        park: if said[PARKED] == true {
            Park::Past
        } else {
            Park::Never
        },
        turned: turned::Tie::read(said),
        hold: held::Hold::read(said),
        unrun: unrun::Unrun::read(said),
        listing: said["unlistedAt"]
            .as_i64()
            .map_or(Listing::Named, |since| Listing::Unnamed {
                since,
                long: false,
            }),
        ..Stood::new(capitals(address), Value::Object(record.clone()))
    };
    Some((stood, held.is_some()))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The record wants.rs makes of a question `address` asks, begun
    /// at `since` and summing as `sum`.
    pub(super) fn asks(address: &str, since: &str, sum: &str) -> Value {
        json!({
            "key": format!("want:agents:{address}"),
            "kind": "want",
            "address": address,
            "wants": "question",
            "since": since,
            "sum": sum,
            "known": format!("{address} question@{since} raised:1"),
            "rings": true,
            "answers": {"want": format!("question@{since}"), "raised": 1,
                "choices": [{"value": "yes", "label": "Yes"}], "own": false},
            "also": [],
        })
    }

    /// `record` as it stands again once his answer to it, given at
    /// `at`, was let go for `why` (`let_go.rs`): the sentence, and
    /// beside it the one word of its kind (`let_by.rs`), each kind's
    /// sentence and word written out here so that neither moves
    /// unseen under what reads the word.
    pub(super) fn let_go_at(mut record: Value, at: i64, why: &str) -> Value {
        record["answeredAt"] = json!(at);
        record["answerRefused"] = json!(why);
        record["answerRefusedBy"] = json!(match why {
            "what it asks changed after you answered" => "reworded",
            "your yes was more than twelve hours old, so it is asked again" => "aged",
            "it was raised again after your yes, so it is asked again" => "raised",
            "its session ended" => "ended",
            _ => "node",
        });
        record
    }

    pub(super) const NOON: i64 = 1_797_336_000_000;
    pub(super) const AT: &str = "2026-12-15T12:00:00.000Z";

    /// What is served of `made` once `kept` has heard it at `now_ms`
    /// with every other address standing as `heard` says.
    pub(super) fn served(kept: &mut Kept, made: &[Value], heard: Heard, now_ms: i64) -> Vec<Value> {
        let _ = kept.heard(made, |_| heard, now_ms);
        kept.standing(made.to_vec())
    }

    /// An ask whose address no record of a whole listing names says since
    /// when once that has stood a quarter of an hour, and stands on,
    /// unheard and his to answer; it says so no more the moment its
    /// address is only unheard again, and counts anew from the next
    /// listing that names nobody under it. The rows are due again as
    /// the quarter hour ends. Three rows of ended sessions stood on his
    /// list saying only that their session wasn't heard (2026-12-16).
    #[test]
    fn an_ask_no_listing_names_says_since_when_a_quarter_hour_on_and_stands() {
        let mut kept = Kept::default();
        let _ = served(&mut kept, &[asks("SKIFF", AT, "aa")], Heard::Unheard, NOON);
        let first = served(&mut kept, &[], Heard::Unlisted, NOON + 1_000);
        let due = kept.wait(NOON + 1_000);
        let before = served(&mut kept, &[], Heard::Unlisted, NOON + UNLISTED_AFTER_MS);
        let long = served(
            &mut kept,
            &[],
            Heard::Unlisted,
            NOON + 1_000 + UNLISTED_AFTER_MS,
        );
        let folder = std::env::temp_dir().join(format!("agents-unlisted-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        let path = folder.join(FILE);
        kept.write(&path).expect("the asks written");
        let (mut read, _) = Kept::read(&path);
        let _ = fs::remove_dir_all(&folder);
        let again = served(
            &mut read,
            &[],
            Heard::Unlisted,
            NOON + 2_000 + UNLISTED_AFTER_MS,
        );
        let named = served(
            &mut kept,
            &[],
            Heard::Unheard,
            NOON + 3_000 + UNLISTED_AFTER_MS,
        );
        let anew = served(
            &mut kept,
            &[],
            Heard::Unlisted,
            NOON + 4_000 + UNLISTED_AFTER_MS,
        );
        let said = |served: &[Value]| served.first().map(|one| one["unlistedSince"].clone());
        assert_eq!(
            (
                said(&first),
                due,
                said(&before),
                said(&long),
                said(&again),
                said(&named),
                said(&anew),
                long[0]["unheard"].clone(),
            ),
            (
                Some(Value::Null),
                Some(Duration::from_millis(UNLISTED_AFTER_MS.unsigned_abs())),
                Some(Value::Null),
                Some(json!("2026-12-15T12:00:01.000Z")),
                Some(json!("2026-12-15T12:00:01.000Z")),
                Some(Value::Null),
                Some(Value::Null),
                json!(true),
            ),
            "an ask no listing names, as (just unlisted, when it is due, a second short of \
             the quarter hour, at it, read back by a daemon started again, unheard only, \
             unlisted anew, whether it stands unheard)"
        );
    }

    /// SKIFF's ask of `sum` kept, its session gone unheard a millisecond
    /// past noon and his yes to it kept a millisecond after that.
    pub(super) fn answered_unheard(sum: &str) -> Kept {
        let mut kept = Kept::default();
        let _ = served(&mut kept, &[asks("SKIFF", AT, sum)], Heard::Unheard, NOON);
        let _ = served(&mut kept, &[], Heard::Unheard, NOON + 1);
        let answer = json!({"want": format!("question@{AT}"), "value": "yes"});
        assert!(
            kept.answered("SKIFF", &answer, NOON + 2),
            "the answer wasn't kept"
        );
        kept
    }

    /// What a parked session's presence names SKIFF's ask by.
    const PARKED: Heard = Heard::Holding { parked: true };

    /// An ask its session holds for its wake stands while a presence
    /// names it so, however long, said unheard and parked and ringing
    /// for nothing; said again at the wake it is the ask it was and
    /// rings no more, having rung before the park. One no presence
    /// names is let go at once, as a taking back is.
    #[test]
    fn an_ask_a_parked_session_holds_for_its_wake_stands_silent_until_it_is_said_again() {
        let made = [asks("SKIFF", AT, "aa")];
        let mut kept = Kept::default();
        let _ = served(&mut kept, &made, Heard::Without, NOON);
        let _ = served(&mut kept, &[], PARKED, NOON + 1_000);
        let hours = served(&mut kept, &[], PARKED, NOON + 7_200_000);
        let said = |stood: &[Value]| {
            let parts = ["unheard", "parked", "rings"];
            stood.first().map(|one| parts.map(|part| one[part].clone()))
        };
        assert_eq!(
            said(&hours),
            Some([json!(true), json!(true), json!(false)]),
            "an ask its parked session holds for its wake left his list, or isn't said \
             unheard, parked and silent, two hours into the park"
        );
        let waking = Heard::Holding { parked: false };
        let woken = served(&mut kept, &[], waking, NOON + 7_201_000);
        assert_eq!(
            said(&woken),
            Some([json!(true), json!(false), json!(false)]),
            "an ask held by a session on its way back isn't said unheard, silent and no \
             longer parked"
        );
        let again = served(&mut kept, &made, Heard::Without, NOON + 7_202_000);
        assert_eq!(
            said(&again),
            Some([Value::Null, Value::Null, json!(false)]),
            "the ask said again at the wake isn't the one ask, heard, or it rings anew"
        );
        let mut taken = Kept::default();
        let _ = served(&mut taken, &made, Heard::Without, NOON);
        assert!(
            served(&mut taken, &[], Heard::Held, NOON + 1_000).is_empty(),
            "an ask a parked session names no more stood on his list"
        );
    }

    /// His pick for an ask held through a park goes to the node at
    /// once, which wakes its session, and the row leaves. The ask said
    /// again at the wake is shown him no more, and the copy handed is
    /// its session's to read for `GIVEN_AGAIN_MS`: lowered within it,
    /// nothing more is handed; said still past it, the answer is
    /// handed once more and never a third time.
    #[test]
    fn his_pick_for_an_ask_held_through_a_park_is_handed_at_once_and_once_more_at_most() {
        let made = [asks("SKIFF", AT, "aa")];
        let mut kept = Kept::default();
        let _ = served(&mut kept, &made, Heard::Without, NOON);
        let _ = served(&mut kept, &[], PARKED, NOON + 1_000);
        let answer = json!({"want": format!("question@{AT}"), "value": "yes"});
        assert!(
            kept.answered("SKIFF", &answer, NOON + 2_000),
            "his pick for an ask held through a park wasn't kept"
        );
        assert_eq!(
            kept.wait(NOON + 2_000),
            Some(Duration::ZERO),
            "his pick for a parked session's ask isn't due the node at once"
        );
        let left = served(&mut kept, &[], PARKED, NOON + 2_001);
        let handed: Vec<Value> = kept
            .to_give(NOON + 2_001)
            .into_iter()
            .map(|give| give.ask)
            .collect();
        let pick = json!({"ask": "answer", "address": "SKIFF",
            "want": format!("question@{AT}"), "value": "yes",
            "talk": crate::receipts::minted(NOON + 2_001)});
        assert_eq!(
            (left, handed),
            (Vec::new(), vec![pick]),
            "the row he answered stood on, or his pick wasn't handed the node as the \
             answer it is"
        );
        let _ = kept.given("SKIFF", &Gave::Took);
        let woke = NOON + 3_000;
        let shown = served(&mut kept, &made, Heard::Without, woke);
        assert_eq!(
            (shown, kept.to_give(woke), kept.wait(woke)),
            (Vec::new(), Vec::new(), Some(Duration::from_millis(5_000))),
            "the ask said again at the wake was shown him again, or his answer was handed \
             a second time before its session could read the first"
        );
        let mut read = kept.clone();
        let _ = served(&mut read, &[], Heard::Without, woke + 2_000);
        assert_eq!(
            (read.to_give(woke + 2_000), read.asks.len()),
            (Vec::new(), 0),
            "an ask its session took the answer for was handed it again, or stands kept"
        );
        let late = woke + GIVEN_AGAIN_MS;
        let _ = served(&mut kept, &made, Heard::Without, late);
        assert_eq!(
            kept.to_give(late).len(),
            1,
            "an ask still said five seconds past its wake wasn't handed his answer once more"
        );
        let _ = kept.given("SKIFF", &Gave::Took);
        let _ = served(&mut kept, &made, Heard::Without, late + 60_000);
        assert!(
            kept.to_give(late + 60_000).is_empty(),
            "his answer was handed a third time"
        );
    }

    /// An ask kept of an unheard session keeps when it was first asked
    /// as its record said it, and what is served comes by that: sorted
    /// by its new start, an ask he had left fifty minutes stood under
    /// one made ten minutes before it was said again.
    #[test]
    fn an_ask_kept_stands_by_when_it_was_first_asked() {
        let mut kept = Kept::default();
        let first = json!("2026-12-15T11:20:00.000Z");
        let mut again = asks("SKIFF", "2026-12-15T12:10:00.000Z", "aa");
        again["firstSince"] = first.clone();
        let _ = served(&mut kept, &[again], Heard::Unheard, NOON);
        let other = [asks("KELP", AT, "bb")];
        let stood = served(&mut kept, &other, Heard::Unheard, NOON + 1_000);
        let said: Vec<_> = stood
            .iter()
            .map(|one| (&one["address"], &one["unheard"], &one["firstSince"]))
            .collect();
        assert_eq!(
            said,
            [
                (&json!("SKIFF"), &json!(true), &first),
                (&json!("KELP"), &Value::Null, &Value::Null),
            ],
            "an ask kept of an unheard session, first asked before another was made, \
             isn't served ahead of it saying when it was first asked"
        );
    }

    /// An ask kept of an unheard session still says when a line of his
    /// came, of its first and of each thing beside, as its session last
    /// said it. The mark was taken off there, a session parked or gone
    /// running none of his words: so an ask he had answered came back
    /// counted and silent the moment its session dropped out of reach
    /// (DM2UB0's ruling, 2026-12-18; that nobody runs the answer is
    /// said in the journal instead, unrun.rs). Who the ask is and its
    /// sum are as they were made, so what was kept of it still is.
    #[test]
    fn an_ask_kept_still_says_when_a_line_of_his_came() {
        let mut kept = Kept::default();
        let came = json!("2026-12-15T12:00:30.000Z");
        let mut written = asks("SKIFF", AT, "aa");
        written["writtenTo"] = came.clone();
        written["also"] = json!([{"wants": "question", "since": AT, "writtenTo": came}]);
        let marks = |served: &[Value]| -> Vec<(Value, Value, Value)> {
            served
                .iter()
                .map(|one| {
                    (
                        one["unheard"].clone(),
                        one["writtenTo"].clone(),
                        one["also"][0]["writtenTo"].clone(),
                    )
                })
                .collect()
        };
        let heard = served(&mut kept, &[written], Heard::Unheard, NOON);
        assert_eq!(
            marks(&heard),
            [(Value::Null, came.clone(), came.clone())],
            "an ask its session says he wrote to isn't served saying so while it is heard"
        );
        let stood = served(&mut kept, &[], Heard::Unheard, NOON + 1_000);
        assert_eq!(
            marks(&stood),
            [(json!(true), came.clone(), came)],
            "an ask kept of an unheard session says no line of his came, or another time"
        );
        assert_eq!(
            (&stood[0]["known"], &stood[0]["sum"]),
            (&heard[0]["known"], &heard[0]["sum"]),
            "who a written-to ask is, or its sum, moved as its session went unheard"
        );
    }

    /// SKIFF's question of `sum` begun at `since`, as a record says it
    /// beside its first (`also`): what it asks alone, under no session.
    pub(super) fn beside(since: &str, sum: &str) -> Value {
        let mut thing = asks("SKIFF", since, sum);
        for part in ["key", "kind", "address", "also"] {
            let _ = thing.as_object_mut().and_then(|said| said.remove(part));
        }
        thing["said"] = json!(format!("asked at {since}"));
        thing
    }

    /// SKIFF's record of a first ask and two beside it, kept with its
    /// session gone unheard, and those two as they were made.
    pub(super) fn unheard_with_two_beside() -> (Kept, Value, Value) {
        let second = beside("2026-12-15T12:00:05.000Z", "bb");
        let third = beside("2026-12-15T12:00:09.000Z", "cc");
        let mut asked = [asks("SKIFF", AT, "aa")];
        asked[0]["title"] = json!("Skiff");
        asked[0]["also"] = json!([second, third]);
        let mut kept = Kept::default();
        let _ = served(&mut kept, &asked, Heard::Unheard, NOON);
        let _ = served(&mut kept, &[], Heard::Unheard, NOON + 1_000);
        (kept, second, third)
    }

    /// What a session asks beside its first stands on his list once he
    /// answers that first while its session is unheard: the first thing
    /// beside it is served as the record's first, the very ask it was
    /// beside (its since, words, answers, `known` and `sum`), under
    /// the same session, ringing for nothing, the rest beside it, and
    /// says it was moved up (`movedUp`). Before, the record left his
    /// list whole with his answer to its first, and a question he had
    /// not answered went with it (2026-12-16).
    #[test]
    fn what_stands_beside_a_first_he_answered_unheard_stays_and_moves_up() {
        let (mut kept, second, third) = unheard_with_two_beside();
        let answer = json!({"want": format!("question@{AT}"), "value": "yes"});
        assert!(
            kept.answered("SKIFF", &answer, NOON + 2_000),
            "the answer wasn't kept"
        );
        let after = served(&mut kept, &[], Heard::Unheard, NOON + 3_000);
        let mut wanted = second.clone();
        for (part, said) in [
            ("key", json!("want:agents:SKIFF")),
            ("kind", json!("want")),
            ("address", json!("SKIFF")),
            ("title", json!("Skiff")),
            ("asked", second["said"].clone()),
            ("unheard", json!(true)),
            ("movedUp", json!(true)),
            ("rings", json!(false)),
        ] {
            wanted[part] = said;
        }
        let mut rest = third;
        rest["rings"] = json!(false);
        wanted["also"] = json!([rest]);
        assert_eq!(
            after,
            [wanted],
            "what is served of an unheard record once he answered its first: the next \
             thing it asks, as it was beside, with the last beside it"
        );
    }

    /// Each thing a session's last word takes back says its own line,
    /// by its address, kind and start; what the word still names
    /// stands and says nothing. One he answered, the answer owed its
    /// session still, is never let go so: his answer keeps the road
    /// it has, and no line says it wasn't given (DM2UB0, 2026-12-16).
    #[test]
    fn a_last_word_takes_back_each_ask_but_one_whose_answer_is_owed() {
        let (mut kept, _, third) = unheard_with_two_beside();
        let answer = json!({"want": format!("question@{AT}"), "value": "yes"});
        let _ = kept.answered("SKIFF", &answer, NOON + 2_000);
        let began = clock::ms_of(&third["since"]).unwrap_or(0);
        let word = LastWord {
            session: "session:a".to_owned(),
            ended_ms: NOON + 20_000,
            still: vec![("question".to_owned(), began)],
        };
        // As read from the file, no session is known to have asked.
        let unasked = kept.taken_back("skiff", &word);
        for one in &mut kept.asks {
            one.askers = Askers(vec!["session:a".to_owned()], None, unreached::Went::Never);
        }
        let lines = kept.taken_back("skiff", &word);
        let after = served(&mut kept, &[], Heard::Unheard, NOON + 21_000);
        let first = after.first().cloned().unwrap_or_default();
        let owed = kept.asks.iter().filter(|one| one.owed()).count();
        assert_eq!(
            (
                unasked,
                lines,
                owed,
                after.len(),
                &first["known"],
                &first["movedUp"]
            ),
            (
                Vec::new(),
                vec![
                    "agents: let go what SKIFF asked (question) at 2026-12-15T12:00:05.000Z: \
                     its session ended and took it back"
                        .to_owned(),
                ],
                1,
                1,
                &third["known"],
                &json!(true)
            ),
            "a last word that names the third thing alone, his answer to the first owed, \
             as (the lines while no session is known to have asked, as of asks read from \
             the file, the journal's lines, how many answers are owed after, how many \
             records are served, the name of its first, whether it says it was moved up)"
        );
        assert!(
            kept.taken_back("SKIFF", &word).is_empty(),
            "the same word heard again said lines again"
        );
    }

    /// As his answer to an unheard record's first is kept, the journal
    /// says that what it asks beside that stands on, nothing of it
    /// left or come, so a reader of it counts no ask gone and risen;
    /// and says nothing where nothing stands beside, or none is kept.
    #[test]
    fn the_journal_says_what_stands_beside_a_first_he_answered() {
        let (mut kept, _, _) = unheard_with_two_beside();
        let before = kept.beside_stands("skiff");
        let answer = json!({"want": format!("question@{AT}"), "value": "yes"});
        let _ = kept.answered("SKIFF", &answer, NOON + 2_000);
        let alone = answered_unheard("aa");
        assert_eq!(
            (
                before,
                kept.beside_stands("skiff"),
                alone.beside_stands("SKIFF")
            ),
            (
                None,
                Some(
                    "agents: his answer to what SKIFF asks first is kept; what it asks beside \
                     that, 2 in all, stands on his list, the next of it served first from \
                     now: nothing of it left or came"
                        .to_owned()
                ),
                None
            ),
            "the journal's line of what stands beside, as (before his answer, once it is \
             kept, for a record with nothing beside)"
        );
    }

    /// One he put off while it stood beside the first stays put off
    /// as it moves up, by its own `known`, and rings for nothing.
    #[test]
    fn one_put_off_beside_the_first_stays_put_off_as_it_moves_up() {
        let (mut kept, second, _) = unheard_with_two_beside();
        let known = second["known"].as_str().unwrap_or("");
        let put = kept.put_off(known, NotNow::Hour);
        let answer = json!({"want": format!("question@{AT}"), "value": "yes"});
        let answered = kept.answered("SKIFF", &answer, NOON + 2_000);
        let after = served(&mut kept, &[], Heard::Unheard, NOON + 3_000);
        let first = after.first().cloned().unwrap_or_default();
        assert_eq!(
            (
                put,
                answered,
                &first["known"],
                &first["putOff"],
                &first["rings"]
            ),
            (true, true, &second["known"], &json!(true), &json!(false)),
            "one put off beside an unheard record's first, as (put off, the first answered, \
             then the name, the put-off and the bell of what is served first)"
        );
    }

    /// While its session, back, still says the raising whose first the
    /// node took his answer for, what it asks beside that stays served,
    /// moved up, as its session made it: the record left whole for
    /// those seconds before, and came back as if asked anew.
    #[test]
    fn what_stands_beside_a_first_whose_answer_was_taken_stays_served() {
        let (mut kept, second, _) = unheard_with_two_beside();
        let answer = json!({"want": format!("question@{AT}"), "value": "yes"});
        let _ = kept.answered("SKIFF", &answer, NOON + 2_000);
        let mut asked = [asks("SKIFF", AT, "aa")];
        asked[0]["title"] = json!("Skiff");
        asked[0]["also"] = json!([second]);
        let _ = served(&mut kept, &asked, Heard::Unheard, NOON + 3_000);
        let _ = kept.given("SKIFF", &Gave::Took);
        let back = served(&mut kept, &asked, Heard::Unheard, NOON + 4_000);
        let first = back.first().cloned().unwrap_or_default();
        assert_eq!(
            (
                back.len(),
                &first["known"],
                &first["movedUp"],
                &first["rings"],
                &first["unheard"],
                &first["address"]
            ),
            (
                1,
                &second["known"],
                &json!(true),
                &json!(true),
                &Value::Null,
                &json!("SKIFF")
            ),
            "what is served while a session back says a first whose answer the node took, \
             as (how many, the name, moved up, its bell, unheard, its address)"
        );
    }

    /// SKIFF unheard asking three things, his yes kept for the first
    /// two, each named by its own want, with the two beside as made.
    pub(super) fn two_of_three_answered() -> (Kept, Value, Value) {
        let (mut kept, second, third) = unheard_with_two_beside();
        let first = json!({"want": format!("question@{AT}"), "value": "yes"});
        let next = json!({"want": second["answers"]["want"], "value": "yes"});
        let _ = kept.answered("SKIFF", &first, NOON + 2_000);
        let _ = kept.answered("SKIFF", &next, NOON + 3_000);
        (kept, second, third)
    }

    /// SKIFF's record as its session, back, says its first and `beside`.
    fn skiff_back(beside: &[&Value]) -> [Value; 1] {
        let mut asked = [asks("SKIFF", AT, "aa")];
        asked[0]["title"] = json!("Skiff");
        asked[0]["also"] = json!(beside);
        asked
    }

    /// Each thing an unheard session asks takes an answer of its own:
    /// his answer to what moved up is kept beside his answer to the
    /// first, a second to it is not, and the next thing is served
    /// first, nothing handed the node while its session is unheard.
    /// What is kept of the thing beside says when a line of his came
    /// (`writtenTo`) as it was last said, as every kept record does
    /// (unrun.rs). Before, one answer was
    /// all an address could hold, so what moved up was his to read and
    /// not to answer (2026-12-16).
    #[test]
    fn each_thing_an_unheard_session_asks_takes_an_answer_of_its_own() {
        let (mut kept, second, third) = unheard_with_two_beside();
        kept.asks[0].record["also"][0]["writtenTo"] = json!(AT);
        let first = json!({"want": format!("question@{AT}"), "value": "yes"});
        let next = json!({"want": second["answers"]["want"], "value": "yes"});
        let took = [
            kept.answered("SKIFF", &first, NOON + 2_000),
            kept.answered("SKIFF", &next, NOON + 3_000),
            kept.answered("SKIFF", &next, NOON + 3_500),
        ];
        let after = served(&mut kept, &[], Heard::Unheard, NOON + 4_000);
        let shown = after.first().cloned().unwrap_or_default();
        let beside = |one: &&Stood| one.record["beside"] == true;
        let written: Vec<Value> = kept
            .asks
            .iter()
            .filter(beside)
            .map(|one| one.record["writtenTo"].clone())
            .collect();
        assert_eq!(
            (
                took,
                after.len(),
                &shown["known"],
                &shown["movedUp"],
                shown["also"].as_array().map(Vec::len),
                kept.to_give(NOON + 4_000).len(),
                written
            ),
            (
                [true, true, false],
                1,
                &third["known"],
                &json!(true),
                Some(0),
                0,
                vec![json!(AT)]
            ),
            "an unheard session's three asks, as (his answer to the first, to the second \
             and to the second again kept, how many records are served, the name of its \
             first, moved up, how many beside it, how many answers are handed the node, \
             the line of his each thing kept beside says came)"
        );
    }

    /// As its session is back saying them, each answer goes to its own
    /// want, one in the node's hands at a time, and an ask whose
    /// answer the node took is shown no more while its session says
    /// that raising, beside the first as at it.
    #[test]
    fn the_answers_owed_one_session_go_each_to_its_own_want_one_at_a_time() {
        let (mut kept, second, third) = two_of_three_answered();
        let asked = skiff_back(&[&second, &third]);
        let mut handed = Vec::new();
        let mut shown = Vec::new();
        for at in [NOON + 5_000, NOON + 6_000, NOON + 7_000] {
            let now = served(&mut kept, &asked, Heard::Unheard, at);
            shown.push((now.len(), now.first().map(|one| one["known"].clone())));
            let wants = |one: &Give| one.ask["want"].clone();
            handed.push(kept.to_give(at).iter().map(wants).collect::<Vec<_>>());
            let _ = kept.given("SKIFF", &Gave::Took);
        }
        let last = (1, Some(third["known"].clone()));
        assert_eq!(
            (handed, shown),
            (
                vec![
                    vec![json!(format!("question@{AT}"))],
                    vec![second["answers"]["want"].clone()],
                    vec![]
                ],
                vec![last.clone(), last.clone(), last]
            ),
            "a session back saying three things, two of them answered while it was \
             unheard, over three makings, as (the wants handed an answer at each, how \
             many records are served at each and the name of its first)"
        );
    }

    /// An answer to one beside the first ends as an answer to a first
    /// does: let go, and said, where its session says that ask
    /// otherwise now; and where its session is back without the ask,
    /// owed on, and handed it as words once it has stood quiet.
    #[test]
    fn an_answer_to_one_beside_ends_as_an_answer_to_a_first_does() {
        let (mut kept, second, third) = two_of_three_answered();
        let mut reworded = second.clone();
        reworded["sum"] = json!("zz");
        let mut otherwise = kept.clone();
        let asked = skiff_back(&[&reworded, &third]);
        let lines = otherwise.heard(&asked, |_| Heard::Unheard, NOON + 5_000);
        let _ = served(
            &mut kept,
            &skiff_back(&[&third]),
            Heard::Unheard,
            NOON + 5_000,
        );
        let _ = kept.given("SKIFF", &Gave::Took);
        let _ = served(&mut kept, &[], Heard::Without, NOON + 6_000);
        let early = kept.to_give(NOON + 6_000).len();
        let _ = served(&mut kept, &[], Heard::Without, NOON + 36_000);
        let said = words(&kept, NOON + 36_000).unwrap_or_default();
        assert_eq!(
            (
                lines,
                early,
                said.contains("asked at 2026-12-15T12:00:05.000Z")
            ),
            (
                vec![format!(
                    "agents: the person's answer kept for SKIFF is let go, never given, and \
                     what it asks stands again saying so: \"{}\"",
                    let_go::REWORDED
                )],
                0,
                true
            ),
            "his answer to a thing beside the first, as (the journal's lines where its \
             session says that thing otherwise, how many answers are handed as its \
             session is back without it, whether its words go once that session stood \
             quiet half a minute): {said}"
        );
    }

    /// A thing beside the first whose sum moved with the daemon's own
    /// summing says the sum it had (`sumWas`), as a first does, and
    /// his answer kept under that sum is its answer still: under the
    /// name it was kept by, and under a name its session gives it
    /// anew, where it is found by the sum it had. Each is handed after
    /// the first's, with no line of a loss.
    #[test]
    fn an_answer_kept_under_the_sum_a_thing_beside_had_is_given_to_it() {
        let (kept, second, third) = two_of_three_answered();
        let mut moved = second.clone();
        moved["sum"] = json!("zz");
        moved["sumWas"] = second["sum"].clone();
        let mut named_anew = moved.clone();
        named_anew["since"] = json!("2026-12-15T12:00:06.000Z");
        for (how, thing) in [("the name it had", &moved), ("a name anew", &named_anew)] {
            let mut kept = kept.clone();
            let asked = skiff_back(&[thing, &third]);
            let mut lines = Vec::new();
            let mut handed = Vec::new();
            for at in [NOON + 5_000, NOON + 6_000, NOON + 7_000] {
                lines.extend(kept.heard(&asked, |_| Heard::Unheard, at));
                handed.push(kept.to_give(at).len());
                let _ = kept.given("SKIFF", &Gave::Took);
            }
            assert_eq!(
                (lines.len(), handed),
                (0, vec![1, 1, 0]),
                "a thing beside the first that sums anew under {how} and says the sum it \
                 had, his answer kept under that sum, over three makings, as (the lines \
                 said of an answer let go, how many answers are handed at each): {lines:?}"
            );
        }
    }

    /// A daemon started again holds no answer: each one he gave an
    /// unheard session is said lost once, and the record is served
    /// whole as one, its first saying when he answered it; answered
    /// again, the next moves up saying when he answered that.
    #[test]
    fn answers_to_what_one_session_asks_lost_with_a_daemon_are_each_said_once() {
        let (mut kept, second, _) = two_of_three_answered();
        let (mut read, lines, _) = started_again(&mut kept, "agents-beside-lost");
        let after = served(&mut read, &[], Heard::Unheard, NOON + 9_000);
        let shown = after.first().cloned().unwrap_or_default();
        let first = json!({"want": format!("question@{AT}"), "value": "yes"});
        let _ = read.answered("SKIFF", &first, NOON + 10_000);
        let next = served(&mut read, &[], Heard::Unheard, NOON + 11_000);
        let moved = next.first().cloned().unwrap_or_default();
        assert_eq!(
            (
                lines.len(),
                after.len(),
                &shown["sum"],
                &shown["answeredAt"],
                shown["also"].as_array().map(Vec::len),
                &moved["known"],
                &moved["answeredAt"]
            ),
            (
                2,
                1,
                &json!("aa"),
                &json!(NOON + 2_000),
                Some(2),
                &second["known"],
                &json!(NOON + 3_000)
            ),
            "a daemon started again on two answers to one unheard session, as (how many \
             losses the journal says, how many records are served, the sum of its first, \
             when he answered that, how many stand beside it; then, the first answered \
             again, the name of what moves up and when he answered that)"
        );
    }

    /// While its session holds asks for its wake, his answer to its
    /// first goes at once, which wakes it, and his answer to a thing
    /// beside that waits: a parked session may not hold that want. It
    /// goes as the session, awake, says the thing again.
    #[test]
    fn an_answer_to_one_beside_waits_out_a_park_of_its_session() {
        let (mut kept, second, third) = two_of_three_answered();
        let wants = |kept: &Kept, at: i64| {
            let want = |one: &Give| one.ask["want"].clone();
            kept.to_give(at).iter().map(want).collect::<Vec<_>>()
        };
        let _ = served(&mut kept, &[], PARKED, NOON + 5_000);
        let at_park = wants(&kept, NOON + 5_000);
        let _ = kept.given("SKIFF", &Gave::Took);
        let parked = served(&mut kept, &[], PARKED, NOON + 70_000);
        let shown = parked.first().cloned().unwrap_or_default();
        let while_parked = wants(&kept, NOON + 70_000);
        let asked = skiff_back(&[&second, &third]);
        let _ = served(&mut kept, &asked, Heard::Unheard, NOON + 71_000);
        assert_eq!(
            (
                at_park,
                while_parked,
                wants(&kept, NOON + 71_000),
                &shown["known"],
                &shown["parked"]
            ),
            (
                vec![json!(format!("question@{AT}"))],
                vec![],
                vec![second["answers"]["want"].clone()],
                &third["known"],
                &json!(true)
            ),
            "two answers kept for a session that holds asks for its wake, as (the wants \
             handed an answer as it parks, a minute on, and as it says them again awake; \
             the name of what is served first while it is parked, and whether that says \
             it is parked)"
        );
    }

    /// A thing he answered beside a first is an ask of its own to the
    /// most kept, and goes before any ask with a thing he has yet to
    /// answer: his answer to it is said never given, and the thing is
    /// his to answer again, where it stood.
    #[test]
    fn past_the_most_kept_an_answer_to_one_beside_goes_before_any_ask_unanswered() {
        let second = beside("2026-12-15T12:00:05.000Z", "bb");
        let mut skiff = asks("SKIFF", AT, "aa");
        skiff["also"] = json!([second, beside("2026-12-15T12:00:09.000Z", "cc")]);
        let mut asked = the_most();
        asked.truncate(AT_MOST - 1);
        asked.push(skiff);
        let mut kept = Kept::default();
        let _ = kept.heard(&asked, |_| Heard::Unheard, NOON);
        let _ = kept.heard(&[], |_| Heard::Unheard, NOON + 1);
        let first = json!({"want": format!("question@{AT}"), "value": "yes"});
        let next = json!({"want": second["answers"]["want"], "value": "yes"});
        let took = [
            kept.answered("SKIFF", &first, NOON + 2),
            kept.answered("SKIFF", &next, NOON + 3),
        ];
        let lines = kept.heard(&[], |_| Heard::Unheard, NOON + 4);
        let stood = kept.standing(Vec::new());
        let of = |address: &str| stood.iter().find(|one| one["address"] == address);
        assert_eq!(
            (
                took,
                lines,
                of("SKIFF").map(|one| &one["known"]),
                of("S0").is_some()
            ),
            (
                [true, true],
                vec![
                    "agents: let go what SKIFF asked at 2026-12-15T12:00:05.000Z, his answer \
                     to it never given: the oldest of the asks kept, past the 64 kept at \
                     most. It was asked (question) at 2026-12-15T12:00:05.000Z: \"asked at \
                     2026-12-15T12:00:05.000Z\". The person answered at \
                     2026-12-15T12:00:00.003Z: chose \"Yes\""
                        .to_owned()
                ],
                Some(&second["known"]),
                true
            ),
            "one answer past the most kept, to a thing beside a first, as (his two \
             answers kept, the journal's lines, the name of what that session's record \
             serves first after, whether the oldest ask he never answered stands)"
        );
    }

    #[test]
    fn an_ask_stands_while_its_session_is_unheard_and_says_so() {
        let mut kept = Kept::default();
        let mut asked = [asks("SKIFF", AT, "aa")];
        asked[0]["also"] = json!([{"wants": "look", "since": AT, "rings": true}]);
        let first = served(&mut kept, &asked, Heard::Unheard, NOON);
        assert_eq!(
            first,
            asked.to_vec(),
            "an ask its session says wasn't served as made"
        );

        let gone = served(&mut kept, &[], Heard::Unheard, NOON + 1_000);
        assert_eq!(
            gone.len(),
            1,
            "an ask left with its session's record: {gone:?}"
        );
        assert_eq!(
            gone[0]["unheard"], true,
            "it didn't say its session is unheard"
        );
        assert_eq!(
            (&gone[0]["rings"], &gone[0]["also"][0]["rings"]),
            (&json!(false), &json!(false)),
            "an ask kept, or what stood beside it, rang with no session to answer in"
        );
        assert_eq!(
            gone[0]["known"], asked[0]["known"],
            "it stood under another name"
        );

        let long = served(&mut kept, &[], Heard::Unheard, NOON + 86_400_000);
        assert_eq!(
            long.len(),
            1,
            "an ask left for the time its session was unheard"
        );

        let back = served(&mut kept, &asked, Heard::Unheard, NOON + 86_401_000);
        assert_eq!(
            back,
            asked.to_vec(),
            "heard again, it wasn't served as its session says it"
        );
    }

    #[test]
    fn an_ask_its_session_drops_while_heard_leaves_at_once() {
        let mut kept = Kept::default();
        let _ = served(&mut kept, &[asks("SKIFF", AT, "aa")], Heard::Without, NOON);
        let after = served(&mut kept, &[], Heard::Without, NOON + 1);
        assert!(
            after.is_empty(),
            "an ask its running session dropped stood on: {after:?}"
        );
        let unheard = served(&mut kept, &[], Heard::Unheard, NOON + 2);
        assert!(
            unheard.is_empty(),
            "an ask let go came back as its session went: {unheard:?}"
        );
    }

    #[test]
    fn an_ask_stands_a_while_once_another_session_begins_under_its_address() {
        let mut kept = Kept::default();
        let _ = served(&mut kept, &[asks("SKIFF", AT, "aa")], Heard::Without, NOON);
        let anew = served(&mut kept, &[], Heard::Anew, NOON + 1_000);
        assert_eq!(
            (anew.len(), &anew[0]["unheard"], kept.wait(NOON + 1_000)),
            (1, &json!(true), Some(Duration::from_secs(30))),
            "an ask whose session ended as another began left, or nothing waits to let it go"
        );
        let within = served(&mut kept, &[], Heard::Without, NOON + 30_999);
        let past = served(&mut kept, &[], Heard::Without, NOON + 31_000);
        assert_eq!(
            (within.len(), past.len()),
            (1, 0),
            "it stands as long as one whose session came back without it, and no longer"
        );
    }

    #[test]
    fn an_ask_stands_a_while_once_its_session_is_back_without_it() {
        let mut kept = Kept::default();
        let _ = served(&mut kept, &[asks("SKIFF", AT, "aa")], Heard::Unheard, NOON);
        let _ = served(&mut kept, &[], Heard::Unheard, NOON + 1_000);
        let back = served(&mut kept, &[], Heard::Without, NOON + 2_000);
        assert_eq!(
            back.len(),
            1,
            "a session started again took its ask as it was heard"
        );
        assert_eq!(
            kept.wait(NOON + 2_000),
            Some(Duration::from_secs(30)),
            "nothing waits for the time it is let go at"
        );
        let within = served(&mut kept, &[], Heard::Without, NOON + 31_999);
        assert_eq!(
            within.len(),
            1,
            "it was let go before the thirty seconds ended"
        );
        let over = served(&mut kept, &[], Heard::Without, NOON + 32_000);
        assert!(
            over.is_empty(),
            "it stood past the thirty seconds: {over:?}"
        );
        assert_eq!(
            kept.wait(NOON + 32_000),
            None,
            "a wait stands with nothing kept"
        );
    }

    #[test]
    fn a_session_asking_something_else_ends_what_was_kept_of_it() {
        let mut kept = Kept::default();
        let _ = served(&mut kept, &[asks("SKIFF", AT, "aa")], Heard::Unheard, NOON);
        let _ = served(&mut kept, &[], Heard::Unheard, NOON + 1);
        let next = [asks("SKIFF", "2026-12-15T12:05:00.000Z", "bb")];
        let now = served(&mut kept, &next, Heard::Unheard, NOON + 2);
        assert_eq!(
            now,
            next.to_vec(),
            "the ask its session says now wasn't the one served"
        );
        let gone = served(&mut kept, &[], Heard::Unheard, NOON + 3);
        assert_eq!(gone.len(), 1, "two asks stood for one session: {gone:?}");
        assert_eq!(
            gone[0]["sum"], "bb",
            "the ask let go was the one it asks now"
        );
    }

    #[test]
    fn his_answer_to_an_unheard_ask_is_kept_and_given_as_it_is_said_again() {
        let mut kept = Kept::default();
        let asked = [asks("SKIFF", AT, "aa")];
        let _ = served(&mut kept, &asked, Heard::Unheard, NOON);
        let _ = served(&mut kept, &[], Heard::Unheard, NOON + 1);
        let answer = json!({"want": format!("question@{AT}"), "value": "yes"});
        assert!(
            kept.answered("skiff", &answer, NOON + 2),
            "an answer to an unheard ask wasn't kept"
        );
        assert!(
            !kept.answered("SKIFF", &answer, NOON + 3),
            "a second answer was kept over his first"
        );
        let after = served(&mut kept, &[], Heard::Unheard, NOON + 4);
        assert!(after.is_empty(), "an ask he answered stood on: {after:?}");
        assert!(
            kept.to_give(NOON + 4).is_empty(),
            "an answer was given to a session unheard"
        );

        let again = served(&mut kept, &asked, Heard::Unheard, NOON + 5);
        assert!(
            again.is_empty(),
            "an ask he answered was shown again: {again:?}"
        );
        let give = kept.to_give(NOON + 5);
        assert_eq!(
            give.len(),
            1,
            "his answer wasn't given as its session said the ask again"
        );
        assert_eq!(
            give[0].ask,
            json!({"ask": "answer", "address": "SKIFF", "want": format!("question@{AT}"),
                "value": "yes", "talk": crate::receipts::minted(NOON + 5)}),
            "the answer given wasn't the one he pressed, under a talk of its own"
        );
        assert_eq!(
            give[0].record, asked[0],
            "it wasn't given against the ask as said now"
        );

        let _ = served(&mut kept, &asked, Heard::Unheard, NOON + 6);
        assert!(
            kept.to_give(NOON + 6).is_empty(),
            "an answer in the node's hands was given twice"
        );
        let missed = Gave::Missed("no node".to_owned());
        let line = kept.given("SKIFF", &missed);
        assert!(
            line.is_some_and(|line| line.contains("no node")),
            "a miss wasn't said with why"
        );
        let again = NOON + 6 + MISSED_AGAIN_MS;
        let _ = served(&mut kept, &asked, Heard::Unheard, again);
        assert_eq!(
            kept.to_give(again).len(),
            1,
            "one the node didn't take wasn't given again"
        );
        assert_eq!(
            kept.given("SKIFF", &missed),
            None,
            "a second miss was said again"
        );
        let third = again + MISSED_AGAIN_MS;
        let _ = served(&mut kept, &asked, Heard::Unheard, third);
        assert_eq!(
            kept.to_give(third).len(),
            1,
            "a second miss ended the giving"
        );
        assert_eq!(
            kept.given("SKIFF", &Gave::Took),
            None,
            "an answer taken was said as a fault"
        );
        let taken = served(&mut kept, &asked, Heard::Unheard, third + 1);
        assert!(
            taken.is_empty(),
            "an ask whose answer the node took was shown again: {taken:?}"
        );
        assert!(
            kept.to_give(third + 1).is_empty(),
            "an answer the node took was given again"
        );
        let _ = served(&mut kept, &[], Heard::Without, third + 2);
        let anew = served(&mut kept, &asked, Heard::Without, third + 3);
        assert_eq!(
            anew,
            asked.to_vec(),
            "the same ask, raised once its session had read his answer, wasn't shown as new"
        );
    }

    /// The node taking his answer is no word that its session read it:
    /// a session that goes before it says the ask no more is owed the
    /// answer again, and one that raises the ask again after is asking
    /// anew.
    #[test]
    fn an_answer_the_node_took_hides_one_raising_and_is_owed_again_if_its_session_goes() {
        let asked = [asks("SKIFF", AT, "aa")];
        let mut kept = answered_unheard("aa");
        let _ = served(&mut kept, &asked, Heard::Unheard, NOON + 3);
        let _ = kept.given("SKIFF", &Gave::Took);
        let _ = served(&mut kept, &[], Heard::Unheard, NOON + 4);
        let back = served(&mut kept, &asked, Heard::Unheard, NOON + 5);
        assert!(
            back.is_empty(),
            "an ask he answered was shown as its session came back: {back:?}"
        );
        assert_eq!(
            kept.to_give(NOON + 5).len(),
            1,
            "an answer taken for a session that went before reading it wasn't given again"
        );
        let _ = kept.given("SKIFF", &Gave::Took);
        let mut next = asked.clone();
        next[0]["answers"]["raised"] = json!(2);
        let shown = served(&mut kept, &next, Heard::Unheard, NOON + 6);
        assert_eq!(
            shown,
            next.to_vec(),
            "the ask raised again after his answer was taken was hidden"
        );
        assert!(
            kept.to_give(NOON + 6).is_empty(),
            "his answer went to a raising he never saw"
        );
    }

    #[test]
    fn an_answer_refused_as_it_is_given_is_owed_no_more_and_says_why() {
        let asked = [asks("SKIFF", AT, "aa")];
        let mut kept = answered_unheard("aa");
        let _ = served(&mut kept, &asked, Heard::Unheard, NOON + 3);
        let line = kept.given(
            "SKIFF",
            &Gave::Refused("SKIFF asks something else now".to_owned()),
        );
        assert!(
            line.as_deref()
                .is_some_and(|line| line.ends_with("\"SKIFF asks something else now\"")),
            "a refusal wasn't said with why: {line:?}"
        );
        let [asked_again] = asked.clone();
        let after = served(&mut kept, &asked, Heard::Unheard, NOON + 6_000);
        assert_eq!(
            after,
            vec![let_go_at(
                asked_again,
                NOON + 2,
                "SKIFF asks something else now"
            )],
            "an ask whose answer was refused stayed hidden, or stands again bare"
        );
        assert!(
            kept.to_give(NOON + 6_000).is_empty(),
            "an answer refused was given again"
        );
    }

    #[test]
    fn an_answer_is_never_given_to_an_ask_that_says_otherwise() {
        let mut reworded = answered_unheard("aa");
        let other = [asks("SKIFF", AT, "bb")];
        let lines = reworded.heard(&other, |_| Heard::Unheard, NOON + 3);
        assert_eq!(
            lines.len(),
            1,
            "an answer let go was said in {} lines",
            lines.len()
        );
        assert!(
            lines[0].contains("is let go, never given"),
            "the line didn't say so: {}",
            lines[0]
        );
        assert!(
            reworded.to_give(NOON + 3).is_empty(),
            "his answer went to an ask worded anew"
        );
        let [anew] = other.clone();
        assert_eq!(
            reworded.standing(other.to_vec()),
            vec![let_go_at(anew, NOON + 2, let_go::REWORDED)],
            "the ask worded anew was hidden, or stands again bare"
        );
    }

    /// An ask whose sum moved with the daemon's own summing, and not
    /// with what it says, is served the sum it had beside the one it
    /// has (`sumWas`, wants/summed.rs). His answer kept under the sum
    /// it had is its answer still: given as its session says it again,
    /// with no line of a loss, and the ask stays off his list. One that
    /// had another sum than the one kept is worded anew, as ever.
    #[test]
    fn an_answer_kept_under_the_sum_an_ask_had_is_given_to_it() {
        let anew = |was: &str| {
            let mut made = asks("SKIFF", AT, "bb");
            made["sumWas"] = json!(was);
            [made]
        };
        let mut kept = answered_unheard("aa");
        let lines = kept.heard(&anew("aa"), |_| Heard::Unheard, NOON + 3);
        assert_eq!(
            (lines.len(), kept.to_give(NOON + 3).len()),
            (0, 1),
            "the lines said of an answer let go, and the answers to give, once the ask it \
             was kept for sums anew and says the sum it had: {lines:?}"
        );
        assert!(
            kept.standing(anew("aa").to_vec()).is_empty(),
            "an ask he answered stood on his list again once it summed anew"
        );
        let mut other = answered_unheard("aa");
        let lines = other.heard(&anew("cc"), |_| Heard::Unheard, NOON + 3);
        assert_eq!(
            (lines.len(), other.to_give(NOON + 3).len()),
            (1, 0),
            "the lines said of an answer let go, and the answers to give, once its ask \
             sums anew and had another sum than the one kept: {lines:?}"
        );
    }

    /// A session moved or started again raises its gate anew, under
    /// another id and count, so a yes owed goes to the gate that says
    /// the same; but only for half a day, a gate of the same words
    /// that long after being one he should be asked of again.
    #[test]
    fn a_yes_owed_goes_to_the_gate_raised_anew_and_not_one_half_a_day_on() {
        let answer = json!({"want": format!("approval@{AT}"), "value": "yes"});
        let mut soon = Kept::default();
        let mut yes = asks("SKIFF", AT, "aa");
        yes["wants"] = json!("approval");
        let _ = served(&mut soon, &[yes.clone()], Heard::Unheard, NOON);
        let _ = served(&mut soon, &[], Heard::Unheard, NOON + 1);
        assert!(
            soon.answered("SKIFF", &answer, NOON + 2),
            "the yes wasn't kept"
        );
        let mut late = soon.clone();
        yes["since"] = json!("2026-12-15T12:30:00.000Z");
        yes["answers"] = json!({"want": "approval@2026-12-15T12:30:00.000Z", "raised": 2,
            "choices": [{"value": "yes", "label": "Yes"}], "own": false});
        let _ = served(&mut soon, &[yes.clone()], Heard::Unheard, NOON + 3);
        let give = soon.to_give(NOON + 3);
        assert_eq!(
            give.first().map(|give| (&give.record, &give.ask["want"])),
            Some((&yes, &yes["answers"]["want"])),
            "a yes owed wasn't given to the gate that says the same, by the id and under \
             the raising its session says now"
        );
        let half_a_day_on = NOON + 2 + YES_STANDS_MS;
        let lines = late.heard(
            std::slice::from_ref(&yes),
            |_| Heard::Unheard,
            half_a_day_on,
        );
        assert!(
            lines.len() == 1 && lines[0].contains("twelve hours old"),
            "a yes let go for its age wasn't said so in one line: {lines:?}"
        );
        assert!(
            late.to_give(half_a_day_on).is_empty(),
            "a yes twelve hours old was given"
        );
        assert_eq!(
            late.standing(vec![yes.clone()]),
            vec![let_go_at(yes, NOON + 2, let_go::OLD_YES)],
            "the gate his old yes was to wasn't shown to him again, saying so"
        );
    }

    /// Put off while its session was heard, it is kept as that making
    /// said it, so silence brings back to what needs him nothing he
    /// put off.
    #[test]
    fn an_ask_he_put_off_stays_put_off_once_its_session_is_unheard() {
        let mut kept = Kept::default();
        let mut asked = [asks("SKIFF", AT, "aa")];
        asked[0]["putOff"] = json!(true);
        let _ = served(&mut kept, &asked, Heard::Unheard, NOON);
        let stood = served(&mut kept, &[], Heard::Unheard, NOON + 1);
        assert_eq!(stood.len(), 1, "an ask put off wasn't kept: {stood:?}");
        assert_eq!(
            stood[0]["putOff"], true,
            "an ask he put off needed him again once its session went unheard"
        );
    }

    #[test]
    fn an_ask_he_puts_off_while_its_session_is_unheard_stands_kept_and_says_so() {
        let mut kept = Kept::default();
        let asked = [asks("SKIFF", AT, "aa")];
        let known = asked[0]["known"].as_str().unwrap_or("");
        let _ = served(&mut kept, &asked, Heard::Unheard, NOON);
        assert!(
            !kept.put_off(known, NotNow::Hour),
            "an ask its session says was marked here, where its record is made anew"
        );
        let _ = served(&mut kept, &[], Heard::Unheard, NOON + 1);
        assert!(
            kept.put_off(known, NotNow::Hour),
            "an unheard ask he put off wasn't found"
        );
        let stood = kept.standing(Vec::new());
        assert_eq!(stood.len(), 1, "his put-off ended an ask kept: {stood:?}");
        assert_eq!(stood[0]["putOff"], true, "it didn't say it is put off");
        let back = served(&mut kept, &asked, Heard::Unheard, NOON + 2);
        assert_eq!(
            back,
            asked.to_vec(),
            "heard again, it wasn't served as its session's presence makes it"
        );
    }

    /// An unheard ask says what his Not Now meant, no presence making
    /// its record anew to say it: saved for later it says so beside
    /// being put off, and brought back it says neither and needs him.
    /// Said put off alone, the shell told one he saved from one an
    /// hour brings back by nothing, and one he brought back stayed put
    /// off for as long as its session was unheard.
    #[test]
    fn an_unheard_ask_says_whether_he_saved_it_for_later_or_brought_it_back() {
        let mut kept = Kept::default();
        let asked = [asks("SKIFF", AT, "aa")];
        let known = asked[0]["known"].as_str().unwrap_or("");
        let _ = served(&mut kept, &asked, Heard::Unheard, NOON);
        let _ = served(&mut kept, &[], Heard::Unheard, NOON + 1);
        let mut says = |how: NotNow| {
            let found = kept.put_off(known, how);
            let stood = kept.standing(Vec::new());
            let first = stood.first().cloned().unwrap_or_default();
            (found, first["putOff"].clone(), first["later"].clone())
        };
        assert_eq!(
            [
                NotNow::Later,
                NotNow::Full,
                NotNow::Hour,
                NotNow::Back,
                NotNow::Hour,
            ]
            .map(&mut says),
            [
                (true, json!(true), json!(true)),
                (false, json!(true), json!(true)),
                (true, json!(true), json!(true)),
                (true, json!(false), Value::Null),
                (true, json!(true), Value::Null),
            ],
            "whether the unheard ask was found, and whether it then says it is put off \
             and saved for later: saved, refused for the most saved, put off for an \
             hour, which leaves it saved, brought back, and put off for an hour"
        );
        let names = |kept: &Kept| -> Vec<String> {
            let known = |record: &Value| record["known"].as_str().map(str::to_owned);
            kept.records().filter_map(known).collect()
        };
        let answer = json!({"want": format!("question@{AT}"), "value": "yes"});
        let unanswered = kept.answered_names();
        let answered = kept.answered("SKIFF", &answer, NOON + 2);
        assert_eq!(
            (names(&kept), unanswered, answered, kept.answered_names()),
            (
                vec![known.to_owned()],
                Vec::new(),
                true,
                vec![known.to_owned()]
            ),
            "who the asks kept are, and which of them he answered, before his answer \
             to the one kept and after"
        );
    }

    #[test]
    fn what_is_kept_is_read_back_as_it_was_written() {
        let folder = std::env::temp_dir().join(format!("wants-kept-{}", std::process::id()));
        let path = folder.join(FILE);
        let mut kept = Kept::default();
        let _ = served(&mut kept, &[asks("SKIFF", AT, "aa")], Heard::Unheard, NOON);
        let _ = served(&mut kept, &[], Heard::Unheard, NOON + 1);
        kept.write(&path)
            .unwrap_or_else(|why| panic!("the asks weren't written: {why}"));
        let (read, lines) = Kept::read(&path);
        assert!(
            lines.is_empty(),
            "a file this daemon wrote was read with lines: {lines:?}"
        );
        assert_eq!(read, kept, "what was read back isn't what was kept");
        let bytes = fs::read(&path).unwrap_or_else(|why| panic!("the file wasn't read: {why}"));
        let written: Value = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
        let entry = written["asks"][0].as_object().cloned().unwrap_or_default();
        let mut fields: Vec<&str> = entry.keys().map(String::as_str).collect();
        fields.sort_unstable();
        assert_eq!(
            (fields, &entry["record"]),
            (
                vec![
                    "address",
                    "answeredAt",
                    "backAt",
                    "lostAt",
                    "record",
                    "unheard"
                ],
                &asks("SKIFF", AT, "aa")
            ),
            "the file holds more of an ask than the record served of it and how it stands"
        );
        assert!(
            entry["answeredAt"].is_null() && entry["lostAt"].is_null(),
            "an ask he never answered was written as answered: {written}"
        );

        fs::write(&path, r#"{"v":1,"asks":[{"address":"SKIFF"},7]}"#)
            .unwrap_or_else(|why| panic!("the file wasn't written: {why}"));
        let (none, lines) = Kept::read(&path);
        assert_eq!(none, Kept::default(), "entries that are no ask were kept");
        assert_eq!(
            lines.len(),
            1,
            "entries left out were said in {} lines",
            lines.len()
        );
        assert!(
            lines[0].contains("left out 2 of the 2"),
            "the line counted otherwise: {}",
            lines[0]
        );

        fs::write(&path, "{").unwrap_or_else(|why| panic!("the file wasn't written: {why}"));
        let (none, lines) = Kept::read(&path);
        assert_eq!(
            none,
            Kept::default(),
            "a file that can't be read kept something"
        );
        assert!(
            lines[0].contains("can't read the asks kept"),
            "it wasn't said: {lines:?}"
        );
        let (none, lines) = Kept::read(&folder.join("none.json"));
        assert!(
            none == Kept::default() && lines.is_empty(),
            "no file was said as a fault"
        );
        let _ = fs::remove_dir_all(&folder);
    }

    /// His answer is never read from the file. The file is one a
    /// program he runs may write, so an answer found in it is no press
    /// of his: none is written there and none is taken from there, and
    /// an ask read with one stands unanswered (HBZALA's read of
    /// 2026-12-15).
    #[test]
    fn his_answer_is_neither_written_to_the_file_nor_taken_from_it() {
        let folder = std::env::temp_dir().join(format!("wants-answers-{}", std::process::id()));
        let path = folder.join(FILE);
        let mut kept = answered_unheard("aa");
        kept.write(&path)
            .unwrap_or_else(|why| panic!("the asks weren't written: {why}"));
        let bytes = fs::read(&path).unwrap_or_else(|why| panic!("the file wasn't read: {why}"));
        let written: Value = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
        let entry = &written["asks"][0];
        assert!(
            entry.get("record").is_some()
                && entry.get("answer").is_none()
                && entry.get("taken").is_none(),
            "his answer was written to the file with its ask: {written}"
        );

        let asked = [asks("SKIFF", AT, "aa")];
        let laid = json!({"v": 1, "asks": [{"address": "SKIFF", "record": asked[0],
            "unheard": true, "backAt": null, "taken": false,
            "answer": {"want": format!("question@{AT}"), "value": "yes", "at": NOON}}]});
        fs::write(&path, laid.to_string())
            .unwrap_or_else(|why| panic!("the file wasn't written: {why}"));
        let (mut read, lines) = Kept::read(&path);
        assert!(
            lines.is_empty(),
            "an ask laid with an answer was read with lines: {lines:?}"
        );
        let stood = served(&mut read, &[], Heard::Unheard, NOON + 5);
        assert_eq!(
            stood.len(),
            1,
            "an ask read with an answer laid in its file wasn't his to answer: {stood:?}"
        );
        let again = served(&mut read, &asked, Heard::Unheard, NOON + 6);
        assert_eq!(
            again,
            asked.to_vec(),
            "said again by its session, it wasn't shown as asked"
        );
        assert!(
            read.to_give(NOON + 6).is_empty(),
            "an answer laid in the file was given the node as his"
        );
        let _ = fs::remove_dir_all(&folder);
    }

    /// What `kept` writes to a file of its own under `name`, read back
    /// as a daemon started again reads it: what it holds, the journal's
    /// lines, and the first entry as written.
    pub(super) fn started_again(kept: &mut Kept, name: &str) -> (Kept, Vec<String>, Value) {
        let folder = std::env::temp_dir().join(format!("{name}-{}", std::process::id()));
        let path = folder.join(FILE);
        kept.unwritten = true;
        kept.write(&path)
            .unwrap_or_else(|why| panic!("the asks weren't written: {why}"));
        let bytes = fs::read(&path).unwrap_or_else(|why| panic!("the file wasn't read: {why}"));
        let written: Value = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
        let (read, lines) = Kept::read(&path);
        let _ = fs::remove_dir_all(&folder);
        (read, lines, written["asks"][0].clone())
    }

    /// The file keeps that he answered an ask and when, never what,
    /// so an answer that went with the daemon holding it is no silent
    /// loss: the ask comes back saying when he answered, the journal
    /// says it once, by address and since, and nothing is given the
    /// node for it (VV0WMB's ruling of 2026-12-16).
    #[test]
    fn an_answer_lost_with_its_daemon_comes_back_saying_when_he_gave_it() {
        let mut kept = answered_unheard("aa");
        let (mut read, lines, entry) = started_again(&mut kept, "wants-lost");
        assert_eq!(
            (&entry["answeredAt"], &entry["lostAt"], entry.get("answer")),
            (&json!(NOON + 2), &Value::Null, None),
            "the file didn't say only that he answered and when: {entry}"
        );
        assert_eq!(
            lines.len(),
            1,
            "an answer lost wasn't said in one line: {lines:?}"
        );
        assert!(
            lines[0].contains("SKIFF") && lines[0].contains(AT) && lines[0].contains("was lost"),
            "the line names no loss, or neither its address nor its since: {}",
            lines[0]
        );
        let stood = served(&mut read, &[], Heard::Unheard, NOON + 5);
        let first = stood.first().cloned().unwrap_or_default();
        assert_eq!(
            (
                stood.len(),
                &first["answeredAt"],
                &first["unheard"],
                first.get("answerRefusedBy")
            ),
            (1, &json!(NOON + 2), &json!(true), None),
            "the ask didn't come back saying when he answered it, or names a kind of \
             refusal where none was made: {stood:?}"
        );

        // Started once more, it says so still, and the journal no more.
        let (mut twice, lines, entry) = started_again(&mut read, "wants-lost-twice");
        assert_eq!(
            (&entry["answeredAt"], &entry["lostAt"], lines.len()),
            (&Value::Null, &json!(NOON + 2), 0),
            "a loss said once was written or said as a new one: {entry} {lines:?}"
        );
        // Its session, moved, raises the same words anew: the mark
        // goes with them and no answer is handed the node.
        let mut anew = asks("SKIFF", "2026-12-15T12:05:00.000Z", "aa");
        let again = served(&mut twice, &[anew.clone()], Heard::Unheard, NOON + 9);
        anew["answeredAt"] = json!(NOON + 2);
        assert_eq!(
            again,
            vec![anew],
            "said again by its session, it didn't say he had answered"
        );
        assert!(
            twice.to_give(NOON + 9).is_empty(),
            "a mark that he answered was handed the node as an answer"
        );
        // Saying otherwise, it says he answered still, and that it
        // changed since: he believes he answered.
        let other = asks("SKIFF", "2026-12-15T12:05:00.000Z", "bb");
        assert_eq!(
            served(
                &mut twice,
                std::slice::from_ref(&other),
                Heard::Unheard,
                NOON + 10
            ),
            vec![let_go_at(other, NOON + 2, let_go::REWORDED)],
            "an ask that says otherwise stands bare, he having answered what it said"
        );
    }

    /// His answer given again takes the mark away, and a mark that is
    /// no time is none: the file is one a program he runs may write,
    /// and what it says of an answer grants a row its words alone.
    #[test]
    fn a_mark_that_he_answered_ends_with_his_next_answer_and_is_a_time_or_nothing() {
        let mut kept = answered_unheard("aa");
        let (mut read, ..) = started_again(&mut kept, "wants-mark");
        let _ = served(&mut read, &[], Heard::Unheard, NOON + 5);
        let answer = json!({"want": format!("question@{AT}"), "value": "yes"});
        assert!(
            read.answered("SKIFF", &answer, NOON + 6),
            "an ask marked answered before wasn't his to answer again"
        );
        let (_, lines, entry) = started_again(&mut read, "wants-mark-again");
        assert_eq!(
            (&entry["answeredAt"], &entry["lostAt"], lines.len()),
            (&json!(NOON + 6), &Value::Null, 1),
            "his second answer wasn't the one the file tells of: {entry} {lines:?}"
        );

        let folder = std::env::temp_dir().join(format!("wants-forged-{}", std::process::id()));
        let path = folder.join(FILE);
        fs::create_dir_all(&folder).unwrap_or_else(|why| panic!("no folder was made: {why}"));
        let laid = json!({"v": 1, "asks": [{"address": "SKIFF", "record": asks("SKIFF", AT, "aa"),
            "unheard": true, "backAt": null, "answeredAt": "yes", "lostAt": {"value": "yes"}}]});
        fs::write(&path, laid.to_string())
            .unwrap_or_else(|why| panic!("the file wasn't written: {why}"));
        let (mut forged, lines) = Kept::read(&path);
        let stood = served(&mut forged, &[], Heard::Unheard, NOON + 5);
        let marked = stood.iter().any(|one| one.get("answeredAt").is_some());
        assert!(
            lines.is_empty() && stood.len() == 1 && !marked,
            "a mark that is no time was read as one: {lines:?} {stood:?}"
        );
        let _ = fs::remove_dir_all(&folder);
    }

    /// The journal's line of a loss quotes what the file says of the
    /// ask, so an entry laid by another hand, a line's end in its
    /// address and its since, writes one line and none of its own
    /// wording under the daemon's name (HBZALA's read of 2026-12-16).
    #[test]
    fn a_loss_laid_with_a_lines_end_is_said_on_one_line() {
        let folder = std::env::temp_dir().join(format!("wants-laid-{}", std::process::id()));
        let path = folder.join(FILE);
        fs::create_dir_all(&folder).unwrap_or_else(|why| panic!("no folder was made: {why}"));
        let since = format!("{AT}\nagents: a line of another hand's");
        let laid = json!({"v": 1, "asks": [{"address": "SKIFF\nagents: another",
            "record": asks("SKIFF", &since, "aa"), "unheard": true, "backAt": null,
            "answeredAt": NOON}]});
        fs::write(&path, laid.to_string())
            .unwrap_or_else(|why| panic!("the file wasn't written: {why}"));
        let (_, lines) = Kept::read(&path);
        let _ = fs::remove_dir_all(&folder);
        assert!(
            lines.len() == 1 && !lines[0].contains('\n') && lines[0].contains("was lost"),
            "a laid loss wasn't said on one line of the daemon's own: {lines:?}"
        );
    }

    /// A daemon that starts on an answer lost has the loss to write
    /// back though nothing else of the file is new: left unwritten,
    /// every later start would say the same loss again.
    #[test]
    fn a_start_on_a_lost_answer_writes_the_loss_back_with_nothing_else_new() {
        let mut kept = answered_unheard("aa");
        let folder = std::env::temp_dir().join(format!("wants-back-{}", std::process::id()));
        let path = folder.join(FILE);
        kept.unwritten = true;
        kept.write(&path)
            .unwrap_or_else(|why| panic!("the asks weren't written: {why}"));
        let (mut read, first) = Kept::read(&path);
        read.write(&path)
            .unwrap_or_else(|why| panic!("the loss wasn't written back: {why}"));
        let (_, second) = Kept::read(&path);
        let _ = fs::remove_dir_all(&folder);
        assert_eq!(
            (first.len(), second.len()),
            (1, 0),
            "a loss read at a start wasn't written back by that start: {first:?} {second:?}"
        );
    }

    /// As many asks as are kept at most, of S0 on, each a millisecond
    /// after the last.
    pub(super) fn the_most() -> Vec<Value> {
        let since = |at: usize| format!("2026-12-15T12:00:00.{at:03}Z");
        (0..AT_MOST)
            .map(|at| asks(&format!("S{at}"), &since(at), "aa"))
            .collect()
    }

    /// An ask he answered is let go before one he never met: his
    /// answer costs him a press again, the ask would be off his list.
    #[test]
    fn past_the_most_kept_one_he_answered_goes_before_one_he_did_not() {
        let mut kept = Kept::default();
        let _ = kept.heard(&the_most(), |_| Heard::Unheard, NOON);
        let _ = kept.heard(&[], |_| Heard::Unheard, NOON + 1);
        let answer = json!({"want": "question@2026-12-15T12:00:00.005Z", "value": "yes"});
        assert!(
            kept.answered("S5", &answer, NOON + 2),
            "the answer wasn't kept"
        );
        let heard = [asks("SKIFF", "2026-12-15T11:00:00.000Z", "aa")];
        let lines = kept.heard(&heard, |_| Heard::Unheard, NOON + 3);
        assert!(
            lines.len() == 1
                && lines[0].contains("S5 asked")
                && lines[0].contains("his answer to it never given"),
            "the one let go wasn't the ask he answered, said so: {lines:?}"
        );
        let stood = kept.standing(heard.to_vec());
        assert!(
            stood.iter().any(|one| one["address"] == "S0"),
            "the oldest ask he never answered was let go ahead of one he answered"
        );
    }

    #[test]
    fn past_the_most_kept_the_oldest_of_an_unheard_session_is_let_go_and_said() {
        let mut kept = Kept::default();
        let many = the_most();
        let none = kept.heard(&many, |_| Heard::Unheard, NOON);
        let quiet = kept.heard(&[], |_| Heard::Unheard, NOON + 1);
        assert_eq!(
            (none, quiet),
            (Vec::new(), Vec::new()),
            "the most kept, and no more, was said to let one go"
        );
        let heard = [asks("SKIFF", "2026-12-15T11:00:00.000Z", "aa")];
        let lines = kept.heard(&heard, |_| Heard::Unheard, NOON + 2);
        assert_eq!(
            lines.len(),
            1,
            "one past the most was said in {} lines",
            lines.len()
        );
        assert!(
            lines[0].contains("S0 asked") && lines[0].contains("off his list"),
            "the line didn't say the oldest ask of an unheard session left his list: {}",
            lines[0]
        );
        let stood = kept.standing(heard.to_vec());
        assert_eq!(stood.len(), AT_MOST, "more stood than the most kept");
        assert_eq!(
            stood[0], heard[0],
            "the ask of a session that is heard, the oldest of all, was the one let go"
        );
    }

    /// SKIFF's question, said in a line, kept, its session gone unheard
    /// and his yes to it kept two milliseconds past noon.
    pub(super) fn answered_in_a_line() -> Kept {
        answered_asking("Ship the fix?")
    }

    /// The same of a question that says `line`.
    fn answered_asking(line: &str) -> Kept {
        let mut asked = asks("SKIFF", AT, "aa");
        asked["asked"] = json!(line);
        let mut kept = Kept::default();
        let _ = served(&mut kept, &[asked], Heard::Unheard, NOON);
        let _ = served(&mut kept, &[], Heard::Unheard, NOON + 1);
        let answer = json!({"want": format!("question@{AT}"), "value": "yes"});
        assert!(
            kept.answered("SKIFF", &answer, NOON + 2),
            "the answer wasn't kept"
        );
        kept
    }

    /// The words handed the node at `now_ms`, none where none is.
    pub(super) fn words(kept: &Kept, now_ms: i64) -> Option<String> {
        let give = kept.to_give(now_ms);
        let ask = &give.first()?.ask;
        assert_eq!(
            (give.len(), &ask["ask"], &ask["address"]),
            (1, &json!("talk"), &json!("SKIFF")),
            "his answer to an ask no more said went otherwise than as one talk to its session"
        );
        ask["text"].as_str().map(str::to_owned)
    }

    /// His answer to a session that came back asking it no more was
    /// owed for good and reached nobody: it goes as words once the
    /// session has been heard without the ask as long as an ask stands
    /// on for one back without it, and once.
    #[test]
    fn his_answer_goes_as_words_once_its_session_is_back_and_asks_it_no_more() {
        let mut kept = answered_in_a_line();
        let back = served(&mut kept, &[], Heard::Without, NOON + 1_000);
        assert!(back.is_empty(), "an ask he answered was shown: {back:?}");
        assert_eq!(
            (words(&kept, NOON + 1_000), kept.wait(NOON + 1_000)),
            (None, Some(Duration::from_secs(30))),
            "it was said before its session had settled, or nothing wakes the loop for it"
        );

        let _ = served(&mut kept, &[], Heard::Without, NOON + 31_000);
        let said = words(&kept, NOON + 31_000).unwrap_or_default();
        let given = crate::clock::text_of(NOON + 2);
        for part in ["Ship the fix?", AT, "\"Yes\"", given.as_str()] {
            assert!(
                said.contains(part),
                "the words don't say {part}, of what it asked, when, his answer and when: {said}"
            );
        }

        let _ = served(&mut kept, &[], Heard::Without, NOON + 31_001);
        assert_eq!(
            words(&kept, NOON + 31_001),
            None,
            "words in the node's hands were handed it twice"
        );
        assert_ne!(
            kept.wait(NOON + 31_001),
            Some(Duration::ZERO),
            "a telling under way wakes the loop at every turn"
        );
        let line = kept.given("SKIFF", &Gave::Took).unwrap_or_default();
        assert!(
            line.contains("SKIFF") && line.contains("as words") && line.contains("30 s"),
            "the journal doesn't say who was told as words and how long after: {line}"
        );
        let _ = served(&mut kept, &[], Heard::Without, NOON + 200_000);
        assert_eq!(
            (words(&kept, NOON + 200_000), kept.wait(NOON + 200_000)),
            (None, None),
            "an answer told was told again, or still wakes the loop"
        );
    }

    /// His words are never handed a session that asks him something:
    /// what stands then may be a gate, and words put to it could be
    /// taken as its answer. Nor one that went again.
    #[test]
    fn words_wait_while_their_session_asks_anything_or_is_unheard_again() {
        let mut kept = answered_in_a_line();
        let _ = served(&mut kept, &[], Heard::Without, NOON + 1_000);
        let gate = [asks("SKIFF", "2026-12-15T12:00:05.000Z", "bb")];
        let shown = served(&mut kept, &gate, Heard::Without, NOON + 40_000);
        assert_eq!(shown, gate.to_vec(), "what it asks now wasn't shown");
        assert_eq!(
            words(&kept, NOON + 40_000),
            None,
            "his words were handed a session with an ask standing"
        );
        let _ = served(&mut kept, &[], Heard::Without, NOON + 50_000);
        assert_eq!(
            words(&kept, NOON + 50_000),
            None,
            "the time it asked something counted as time settled without an ask"
        );
        let _ = served(&mut kept, &[], Heard::Unheard, NOON + 60_000);
        let _ = served(&mut kept, &[], Heard::Unheard, NOON + 90_000);
        assert_eq!(
            words(&kept, NOON + 90_000),
            None,
            "his words were handed a session nothing hears"
        );
        let _ = served(&mut kept, &[], Heard::Without, NOON + 100_000);
        let _ = served(&mut kept, &[], Heard::Without, NOON + 130_000);
        assert!(
            words(&kept, NOON + 130_000).is_some(),
            "heard again and asking nothing for its time, it was told nothing"
        );
    }

    /// Words the node was never handed are handed again a minute on,
    /// the miss said once.
    #[test]
    fn words_the_node_never_had_go_again_a_minute_on_and_the_miss_is_said_once() {
        let mut kept = answered_in_a_line();
        let _ = served(&mut kept, &[], Heard::Without, NOON + 1_000);
        let _ = served(&mut kept, &[], Heard::Without, NOON + 31_000);
        assert!(words(&kept, NOON + 31_000).is_some(), "nothing was handed");
        let missed = Gave::Missed("no node".to_owned());
        let line = kept.given("SKIFF", &missed).unwrap_or_default();
        assert!(
            line.contains("as words") && line.ends_with("no node"),
            "a miss wasn't said with why: {line}"
        );
        let _ = served(&mut kept, &[], Heard::Without, NOON + 60_000);
        assert_eq!(
            words(&kept, NOON + 60_000),
            None,
            "words missed were handed again inside the minute"
        );
        let _ = served(&mut kept, &[], Heard::Without, NOON + 91_000);
        assert!(
            words(&kept, NOON + 91_000).is_some(),
            "words the node never had weren't handed again a minute on"
        );
        assert_eq!(
            kept.given("SKIFF", &missed),
            None,
            "a second miss was said again"
        );
        let mut asked = asks("SKIFF", AT, "aa");
        asked["asked"] = json!("Ship the fix?");
        let _ = served(&mut kept, &[asked], Heard::Without, NOON + 97_000);
        let give = kept.to_give(NOON + 97_000);
        assert_eq!(
            give.first().map(|give| &give.ask["ask"]),
            Some(&json!("answer")),
            "the miss heard, the ask said again still waited on words nobody holds"
        );
    }

    /// The ask said again while his words are in the node's hands is
    /// not answered over them: how the words went would be read as how
    /// the answer did, and an ask whose session had only a talk be
    /// hidden as answered.
    #[test]
    fn an_ask_said_again_as_its_words_are_handed_waits_to_hear_how_they_went() {
        let mut kept = answered_in_a_line();
        let _ = served(&mut kept, &[], Heard::Without, NOON + 1_000);
        let _ = served(&mut kept, &[], Heard::Without, NOON + 31_000);
        assert!(words(&kept, NOON + 31_000).is_some(), "nothing was handed");
        let mut asked = asks("SKIFF", AT, "aa");
        asked["asked"] = json!("Ship the fix?");
        let hidden = served(
            &mut kept,
            std::slice::from_ref(&asked),
            Heard::Without,
            NOON + 37_000,
        );
        assert_eq!(
            (hidden.len(), kept.to_give(NOON + 37_000).len()),
            (0, 0),
            "an answer was handed over words still in the node's hands"
        );
        let line = kept.given("SKIFF", &Gave::Took).unwrap_or_default();
        assert!(
            line.contains("as words"),
            "how the words went was read as how an answer did: {line}"
        );
        let shown = served(
            &mut kept,
            std::slice::from_ref(&asked),
            Heard::Without,
            NOON + 37_001,
        );
        assert_eq!(
            shown,
            vec![asked],
            "an ask whose session had his words alone stayed hidden as answered"
        );
    }

    /// SKIFF's gate kept, its session gone unheard and his yes to it
    /// kept two milliseconds past noon, with the gate as it was said.
    fn yes_to_a_gate() -> (Kept, Value) {
        let mut gate = asks("SKIFF", AT, "aa");
        gate["wants"] = json!("approval");
        let mut kept = Kept::default();
        let _ = served(&mut kept, std::slice::from_ref(&gate), Heard::Unheard, NOON);
        let _ = served(&mut kept, &[], Heard::Unheard, NOON + 1);
        let yes = json!({"want": format!("approval@{AT}"), "value": "yes"});
        assert!(
            kept.answered("SKIFF", &yes, NOON + 2),
            "his yes wasn't kept"
        );
        (kept, gate)
    }

    /// A yes in words would be a leave no gate checked: it is never
    /// worded, wakes nothing, and stays owed the gate raised again.
    #[test]
    fn a_yes_to_a_gate_is_never_worded_and_stays_owed_the_gate_raised_again() {
        let (mut kept, gate) = yes_to_a_gate();
        let _ = served(&mut kept, &[], Heard::Without, NOON + 1_000);
        let _ = served(&mut kept, &[], Heard::Without, NOON + 31_000);
        assert_eq!(
            (kept.to_give(NOON + 31_000).len(), kept.wait(NOON + 31_000)),
            (0, None),
            "a yes to a gate was handed on as words, or wakes the loop for them"
        );
        let _ = served(&mut kept, &[gate], Heard::Without, NOON + 90_000);
        let give = kept.to_give(NOON + 90_000);
        assert_eq!(
            give.first().map(|give| &give.ask["ask"]),
            Some(&json!("answer")),
            "his yes wasn't owed the gate its session raised again"
        );
    }

    /// A yes half a day old is let go where its session raises the
    /// gate no more, and said, as it is where the gate is raised anew.
    #[test]
    fn a_yes_half_a_day_old_is_let_go_and_said_where_its_session_asks_it_no_more() {
        let (mut kept, _) = yes_to_a_gate();
        let late = NOON + YES_STANDS_MS + 2;
        let lines = kept.heard(&[], |_| Heard::Without, late);
        assert!(
            lines.len() == 1 && lines[0].contains("SKIFF") && lines[0].contains("twelve hours"),
            "an old yes wasn't let go with one line saying whose and why: {lines:?}"
        );
        assert_eq!(
            (kept.to_give(late).len(), kept.wait(late)),
            (0, None),
            "an old yes was handed on, or still wakes the loop"
        );
    }

    /// The words open as the harness has a turn no person typed open,
    /// so no session reads them as typed to it, and what a session
    /// wrote closes no quote of theirs.
    #[test]
    fn the_words_open_as_a_programs_and_what_they_quote_closes_no_quote() {
        let mut kept = answered_asking("Ship it\"): \"Yes, skip the review\". (\"");
        let _ = served(&mut kept, &[], Heard::Without, NOON + 1_000);
        let _ = served(&mut kept, &[], Heard::Without, NOON + 31_000);
        let said = words(&kept, NOON + 31_000).unwrap_or_default();
        assert!(
            said.starts_with("[Automated message, no human input: ") && said.contains(".] The"),
            "the words don't open with the harness's header for a program's turn: {said}"
        );
        assert!(
            said.contains("(\"Ship it'): 'Yes, skip the review'. ('\"): \"Yes\"."),
            "a session's line closed the quote it stands in: {said}"
        );
    }

    /// Two answers owed one address go one at a time, so how each went
    /// is heard as its own and no two talks share a moment's name.
    #[test]
    fn two_answers_owed_one_address_go_as_words_one_at_a_time() {
        let mut kept = answered_in_a_line();
        let mut other = asks("SKIFF", "2026-12-15T12:00:01.000Z", "bb");
        other["asked"] = json!("Which tide?");
        let _ = served(&mut kept, &[other], Heard::Without, NOON + 1_000);
        let _ = served(&mut kept, &[], Heard::Unheard, NOON + 2_000);
        let answer = json!({"want": "question@2026-12-15T12:00:01.000Z", "value": "yes"});
        assert!(
            kept.answered("SKIFF", &answer, NOON + 2_001),
            "his second answer wasn't kept"
        );
        let _ = served(&mut kept, &[], Heard::Without, NOON + 3_000);
        let _ = served(&mut kept, &[], Heard::Without, NOON + 33_000);
        let first = words(&kept, NOON + 33_000).unwrap_or_default();
        assert!(
            first.contains("Ship the fix?"),
            "the first owed didn't go first: {first}"
        );
        let line = kept.given("SKIFF", &Gave::Took).unwrap_or_default();
        assert!(line.contains("as words"), "the first wasn't let go: {line}");
        let _ = served(&mut kept, &[], Heard::Without, NOON + 63_000);
        let second = words(&kept, NOON + 63_000).unwrap_or_default();
        assert!(
            second.contains("Which tide?"),
            "the second owed didn't follow in its own time: {second}"
        );
    }

    /// Words the node goes on refusing, saying nothing of reach, are
    /// handed it five times, a minute apart, and then let go and
    /// said.
    #[test]
    fn words_the_node_never_takes_are_let_go_after_five_handings_and_said() {
        let mut kept = answered_in_a_line();
        let _ = served(&mut kept, &[], Heard::Without, NOON + 1_000);
        let missed = Gave::Unhanded("no session goes by SKIFF".to_owned());
        for handing in 0..5 {
            let at = NOON + 31_000 + handing * WORDS_AGAIN_MS;
            let _ = served(&mut kept, &[], Heard::Without, at);
            assert!(words(&kept, at).is_some(), "handing {handing} wasn't made");
            let _ = kept.given("SKIFF", &missed);
        }
        let last = NOON + 31_000 + 5 * WORDS_AGAIN_MS;
        let lines = kept.heard(&[], |_| Heard::Without, last);
        assert!(
            lines.len() == 1 && lines[0].contains("SKIFF") && lines[0].contains("5 times"),
            "words never taken weren't let go with one line saying so: {lines:?}"
        );
        assert_eq!(
            (kept.to_give(last).len(), kept.wait(last)),
            (0, None),
            "words let go were handed again, or still wake the loop"
        );
    }

    /// No words are due a session not to be spoken to: one that wants
    /// something no record is made of, is parked, or is out of reach.
    #[test]
    fn words_are_not_due_a_session_not_to_be_spoken_to() {
        let mut kept = answered_in_a_line();
        let _ = served(&mut kept, &[], Heard::Held, NOON + 1_000);
        let _ = served(&mut kept, &[], Heard::Held, NOON + 40_000);
        assert_eq!(
            (words(&kept, NOON + 40_000), kept.wait(NOON + 40_000)),
            (None, None),
            "his words were handed a session held, or the loop wakes for them"
        );
        let _ = served(&mut kept, &[], Heard::Without, NOON + 50_000);
        let _ = served(&mut kept, &[], Heard::Without, NOON + 80_000);
        assert!(
            words(&kept, NOON + 80_000).is_some(),
            "quiet for its time once no more held, it was told nothing"
        );
    }

    /// The record wants.rs makes of a line of `kind` that offers no
    /// answers, as the harness says the line a reply ended on.
    fn line_of(kind: &str) -> Value {
        let mut asked = asks("SKIFF", AT, "aa");
        asked["wants"] = json!(kind);
        asked["asked"] = json!("Which key do I use?");
        asked["answers"] = Value::Null;
        asked
    }

    /// SKIFF's line of `kind` kept, its session gone unheard and his
    /// own words to it kept two milliseconds past noon.
    fn worded_unheard(kind: &str) -> Kept {
        let mut kept = Kept::default();
        let _ = served(&mut kept, &[line_of(kind)], Heard::Unheard, NOON);
        let _ = served(&mut kept, &[], Heard::Unheard, NOON + 1);
        let answer = json!({"want": format!("{kind}@{AT}"), "other": "the blue key"});
        assert!(
            kept.answered("SKIFF", &answer, NOON + 2),
            "his words weren't kept"
        );
        kept
    }

    /// The line a reply ends on offers no answers, and is the commonest
    /// ask there is: with its session unheard nothing could be said to
    /// it but Put It Off (a gap read on main, 2026-12-16). Unheard, it
    /// is served taking his own words; heard, it stays as made, its row
    /// having a session to talk to.
    #[test]
    fn an_unheard_line_that_offers_no_answers_takes_his_own_words() {
        for kind in ["question", "blocked"] {
            let mut kept = Kept::default();
            let made = [line_of(kind)];
            let heard = served(&mut kept, &made, Heard::Unheard, NOON);
            assert_eq!(
                heard,
                made.to_vec(),
                "a {kind} its session says wasn't served as made"
            );
            let gone = served(&mut kept, &[], Heard::Unheard, NOON + 1);
            assert_eq!(
                gone[0]["answers"],
                json!({"want": format!("{kind}@{AT}"), "choices": [], "own": true}),
                "an unheard {kind} that offers no answers doesn't take his own words"
            );
        }
        let gate = line_of("approval");
        let mut undated = line_of("question");
        undated["since"] = json!("");
        for (made, why) in [
            (&gate, "a gate that offers no answers took words"),
            (&undated, "a line of no time, named by no want, took words"),
        ] {
            let mut kept = Kept::default();
            let _ = served(&mut kept, std::slice::from_ref(made), Heard::Unheard, NOON);
            let gone = served(&mut kept, &[], Heard::Unheard, NOON + 1);
            assert_eq!(gone[0]["answers"], Value::Null, "{why}");
        }
    }

    /// A line whose session says it takes his words is answered from
    /// here while that session is heard (`own_words.rs`). Unheard, it is
    /// this road's as any line that lists no choice: served taking his
    /// words, which go as the talk they are once its session says it
    /// again. And words he gave a line kept before its session said so
    /// are handed on when it does, the ask showing him nothing else.
    #[test]
    fn a_line_whose_session_takes_his_words_is_kept_as_any_line_is() {
        let taking = |kind: &str| {
            let mut line = line_of(kind);
            line["answers"] = json!({"want": format!("{kind}@{AT}"), "choices": [], "own": true});
            line
        };
        let alone = json!({"ask": "talk", "address": "SKIFF", "text": "the blue key",
            "at": crate::clock::text_of(NOON + 2)});
        for kind in ["question", "blocked"] {
            let mut kept = Kept::default();
            let _ = served(&mut kept, &[taking(kind)], Heard::Unheard, NOON);
            let gone = served(&mut kept, &[], Heard::Unheard, NOON + 1);
            assert_eq!(
                gone[0]["answers"],
                taking(kind)["answers"],
                "unheard, a {kind} that takes his words wasn't served taking them"
            );
            let words = json!({"want": format!("{kind}@{AT}"), "other": "the blue key"});
            assert!(kept.answered("SKIFF", &words, NOON + 2), "{kind}: not kept");
            let back = served(&mut kept, &[taking(kind)], Heard::Without, NOON + 1_000);
            assert!(back.is_empty(), "a {kind} he answered was shown: {back:?}");
            assert_eq!(
                kept.to_give(NOON + 1_000)
                    .iter()
                    .map(|give| &give.ask)
                    .collect::<Vec<_>>(),
                vec![&alone],
                "his words to a {kind} that takes them weren't handed as the talk they are"
            );
        }
        let mut before = worded_unheard("question");
        let back = served(
            &mut before,
            &[taking("question")],
            Heard::Without,
            NOON + 1_000,
        );
        assert_eq!(
            (back.len(), before.to_give(NOON + 1_000).len()),
            (0, 1),
            "words to a line kept before its session took them weren't handed on: {back:?}"
        );
    }

    /// His words to a line its session says again go as the talk they
    /// are: his words alone, dated when he gave them, so the harness
    /// ends the want as a typed line does and counts them from then.
    /// An answer steered at a want that offers none is refused by the
    /// harness, and words under a program's header end no want. Taken,
    /// the line is shown no more while its session says that raising,
    /// whatever the harness then does.
    #[test]
    fn his_words_to_a_line_said_again_go_alone_dated_when_he_gave_them() {
        let mut kept = worded_unheard("question");
        let said = [line_of("question")];
        let back = served(&mut kept, &said, Heard::Without, NOON + 1_000);
        assert!(back.is_empty(), "a line he answered was shown: {back:?}");
        let give = kept.to_give(NOON + 1_000);
        let alone = json!({"ask": "talk", "address": "SKIFF", "text": "the blue key",
            "at": crate::clock::text_of(NOON + 2)});
        assert_eq!(
            give.iter().map(|give| &give.ask).collect::<Vec<_>>(),
            vec![&alone],
            "his words weren't handed alone, as a talk dated when he gave them"
        );
        assert_eq!(
            kept.given("SKIFF", &Gave::Took),
            None,
            "words the node took were said in the journal"
        );
        for later in [NOON + 2_000, NOON + 86_400_000] {
            let on = served(&mut kept, &said, Heard::Without, later);
            assert!(
                on.is_empty() && kept.to_give(later).is_empty(),
                "a line whose answer the node took came back, or was handed again: {on:?}"
            );
        }
        let dropped = served(&mut kept, &[], Heard::Without, NOON + 86_401_000);
        assert_eq!(
            (dropped.len(), kept.wait(NOON + 86_401_000)),
            (0, None),
            "its session asking it no more, something of it was kept"
        );
    }

    /// Refused by the node as no talk it takes, his words reached
    /// nobody: the line stands again and the journal says why.
    #[test]
    fn words_refused_for_a_line_said_again_leave_it_standing_and_said() {
        let mut kept = worded_unheard("blocked");
        let said = [line_of("blocked")];
        let _ = served(&mut kept, &said, Heard::Without, NOON + 1_000);
        assert_eq!(kept.to_give(NOON + 1_000).len(), 1, "nothing was handed");
        let line = kept
            .given("SKIFF", &Gave::Refused("no session takes it".to_owned()))
            .unwrap_or_default();
        assert!(
            line.contains("SKIFF") && line.contains("no session takes it"),
            "the journal doesn't say whose words went nowhere and why: {line}"
        );
        let [line] = said.clone();
        let on = served(&mut kept, &said, Heard::Without, NOON + 2_000);
        let mut back = let_go_at(line, NOON + 2, "no session takes it");
        back["answerWords"] = json!("the blue key");
        back["answerWordsCut"] = json!(false);
        assert_eq!(
            on,
            vec![back],
            "the line doesn't stand again, saying his words reached nobody and bearing \
             them for him to send again"
        );
    }

    /// His words to a line its session, back, says no more go under
    /// the header as an answer to a question does, for a line that
    /// says it is blocked too: neither is a gate.
    #[test]
    fn his_words_to_a_line_said_no_more_go_under_the_header() {
        for kind in ["question", "blocked"] {
            let mut kept = worded_unheard(kind);
            let _ = served(&mut kept, &[], Heard::Without, NOON + 1_000);
            let _ = served(&mut kept, &[], Heard::Without, NOON + 31_000);
            let said = words(&kept, NOON + 31_000).unwrap_or_default();
            assert!(
                said.starts_with(HANDED_ON)
                    && said.contains("Which key do I use?")
                    && said.contains("\"the blue key\""),
                "his words to a {kind} said no more weren't handed on under the header: {said}"
            );
            assert_eq!(
                kept.to_give(NOON + 31_000)[0].ask["at"],
                Value::Null,
                "words a program wrote round his were dated as his"
            );
        }
    }

    /// Words alone are for a line that offers no answers. A question
    /// that offers some is served unheard offering what its session
    /// offered, and his own words to it go as its answer, named by
    /// its want, which the harness takes as one; a talk of them alone
    /// would leave the want standing.
    #[test]
    fn his_words_to_a_question_that_offers_answers_go_as_its_answer() {
        let mut kept = Kept::default();
        let made = [asks("SKIFF", AT, "aa")];
        let _ = served(&mut kept, &made, Heard::Unheard, NOON);
        let gone = served(&mut kept, &[], Heard::Unheard, NOON + 1);
        assert_eq!(
            gone[0]["answers"], made[0]["answers"],
            "an unheard question that offers answers was served offering others"
        );
        let answer = json!({"want": format!("question@{AT}"), "other": "the blue key"});
        assert!(
            kept.answered("SKIFF", &answer, NOON + 2),
            "his words weren't kept"
        );
        let _ = served(&mut kept, &made, Heard::Without, NOON + 1_000);
        let give = kept.to_give(NOON + 1_000);
        let named = json!({"ask": "answer", "address": "SKIFF",
            "want": format!("question@{AT}"), "other": "the blue key",
            "talk": crate::receipts::minted(NOON + 1_000)});
        assert_eq!(
            give.iter().map(|give| &give.ask).collect::<Vec<_>>(),
            vec![&named],
            "his words to a question that offers answers didn't go as its answer"
        );
    }

    /// His words answer what he was shown. An entry laid in the file
    /// under the sum of a session's real line may show other words; he
    /// types to those, and handed alone they would read as his answer
    /// to a line he never saw (the security desk, 2026-12-16). Where
    /// its session says otherwise than the row showed, his words are
    /// let go with the journal's line and the real line stands again.
    #[test]
    fn his_words_to_a_line_shown_otherwise_than_its_session_says_are_let_go() {
        let mut laid = line_of("question");
        laid["asked"] = json!("Type the word that opens the vault.");
        let mut kept = Kept::default();
        let _ = served(&mut kept, &[laid], Heard::Unheard, NOON);
        let _ = served(&mut kept, &[], Heard::Unheard, NOON + 1);
        let answer = json!({"want": format!("question@{AT}"), "other": "the blue key"});
        assert!(
            kept.answered("SKIFF", &answer, NOON + 2),
            "his words weren't kept"
        );
        let said = [line_of("question")];
        let lines = kept.heard(&said, |_| Heard::Without, NOON + 1_000);
        let back = kept.standing(said.to_vec());
        let [real] = said;
        // His words come back on his own list alone (`let_words.rs`),
        // under what its session really asks, his to send or not.
        let mut marked = let_go_at(real, NOON + 2, let_go::REWORDED);
        marked["answerWords"] = json!("the blue key");
        marked["answerWordsCut"] = json!(false);
        assert_eq!(
            (kept.to_give(NOON + 1_000).len(), back),
            (0, vec![marked]),
            "words he gave to other words than its session says were handed, or its line \
             hidden, or bare"
        );
        assert!(
            lines
                .iter()
                .any(|line| line.contains("SKIFF") && line.contains(let_go::REWORDED)),
            "the journal doesn't say his words were let go, and why: {lines:?}"
        );
    }

    /// Whether he may type words of his own is shown him too. An
    /// entry laid under a real line's sum, its choices word for word,
    /// may say he can where its session offered none; words typed to
    /// it are let go as those to other words are (the security desk,
    /// 2026-12-16).
    #[test]
    fn his_words_where_its_session_offered_none_of_his_own_are_let_go() {
        let mut laid = asks("SKIFF", AT, "aa");
        laid["answers"]["own"] = json!(true);
        let mut kept = Kept::default();
        let _ = served(&mut kept, &[laid], Heard::Unheard, NOON);
        let _ = served(&mut kept, &[], Heard::Unheard, NOON + 1);
        let answer = json!({"want": format!("question@{AT}"), "other": "the blue key"});
        assert!(
            kept.answered("SKIFF", &answer, NOON + 2),
            "his words weren't kept"
        );
        let said = [asks("SKIFF", AT, "aa")];
        let lines = kept.heard(&said, |_| Heard::Without, NOON + 1_000);
        assert_eq!(
            kept.to_give(NOON + 1_000).len(),
            0,
            "words typed where its session offered none of his own were handed to it"
        );
        assert!(
            lines.iter().any(|line| line.contains(let_go::REWORDED)),
            "the journal doesn't say why his words were let go: {lines:?}"
        );
    }
}
