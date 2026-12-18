//! What the hyphae under a cell's own quest delivered and spent: the
//! row right under Delivered on the cell's page. A lead's own quest
//! lands little itself, since the cells it or the mesh started build on
//! hyphae of their own, so its Delivered alone reads as money spent on
//! nothing. This row says what those hyphae came to, and Delivered's
//! drawer what a landing cost over the two together.
//!
//! The measure says it in the quest's row of its daily file, as
//! `under`: how many hyphae are beneath it at every depth (`quests`),
//! their changes counted `live`, `merged`, `unknown`, `open` and
//! `unread`, and the dollars their sessions took in the same seven
//! days, in the logs of the machine that measured (`here`) and as
//! sessions on other machines said them (`said`). Its own are left out.
//! `whole` is false where any hypha beneath wasn't read whole, or the
//! row sits in a loop of hyphae each under the next. A row with nothing
//! beneath says no `under` at all, and a file of before the measure
//! counted any says none either: the two are told apart by the file's
//! top, which counts the rows it could place under nothing
//! (`unplaced`) only once it counts what is under each.
//!
//! So the row says its counts, as Delivered does, only of an `under`
//! read whole; one short of that says those known live as a floor, or
//! the unread mark where none is. A file older than the figure says
//! the mark too: the figure exists and can't yet be said. Where
//! nothing was started for the quest it says none, in words.
//! Its amounts are the harness's own count and so are said as about so
//! much, and never while the screen is shared.

use ready_rows::money::{dollars, maybe_about};
use serde_json::{Value, json};

use super::{Quest, Unsaid, changes, count, counted, fact, floored, saying, sided};
use crate::page::Row;
use crate::spoken::Spoken;

/// The thing the row is named by, and its drawer's own facts under it.
pub(super) const THING: &str = "agents:under-it";

/// Why the row says no count of a quest the file names: nothing was
/// started for it, and the file is of before the figure.
const NONE_STARTED: &str = "agents:under-it/noneStarted";
const OLDER: &str = "agents:under-it/older";

/// What its drawer says of an `under` not read whole.
const IN_PART: &str = "agents:under-it/inPart";

/// Every count an `under` says.
const COUNTS: [&str; 6] = ["quests", "live", "merged", "unknown", "open", "unread"];

/// The least amount said: under half a cent is none.
const LEAST: f64 = 0.005;

/// What the measure's file says is under a quest it names.
enum Beneath<'a> {
    /// The file is of before the measure counted what is under a quest.
    Older,
    /// No hypha is under it.
    Nothing,
    /// What the hyphae under it came to.
    Counted(&'a Value),
}

impl<'a> Beneath<'a> {
    fn of(quest: &Quest<'a>) -> Self {
        if !quest.file["unplaced"].is_u64() {
            return Self::Older;
        }
        match &quest.row["under"] {
            Value::Null => Self::Nothing,
            under => Self::Counted(under),
        }
    }
}

/// Whether the measure says it read all that is under a quest: its
/// `under` says so, and says every count and both amounts.
fn read(under: &Value) -> bool {
    let counts = COUNTS.iter().all(|key| under[*key].is_u64());
    under["whole"] == true && counts && spent(under).is_some()
}

/// Whether what is under a quest is known whole: the measure read all
/// of it and counts nothing unknown or unread, as a quest's own row is
/// held to.
fn whole(under: &Value) -> bool {
    let known = count(under, "unknown") == 0 && count(under, "unread") == 0;
    read(under) && known
}

/// The dollars `row` says were taken, in the measuring machine's logs
/// and as said from the others; none where it says either as no amount.
fn spent(row: &Value) -> Option<f64> {
    let amount = |key: &str| {
        let amount = row[key].as_f64()?;
        (amount.is_finite() && amount >= 0.0).then_some(amount)
    };
    Some(amount("here")? + amount("said")?)
}

/// An amount as the harness counts it, "about $41"; none under half a
/// cent.
fn about(amount: f64) -> Option<String> {
    (amount.is_finite() && amount >= LEAST).then(|| maybe_about(dollars(amount), true))
}

/// What a landing cost over the quest and all under it: what both
/// spent, over the changes of both that are live. Said only where both
/// were read whole and one or more is live, and never while the screen
/// is shared; of a file older than `under`, what is under the quest
/// isn't known, so nothing is said.
pub(super) fn landing(quest: &Quest, sharing: bool) -> Option<String> {
    if sharing || !quest.whole() {
        return None;
    }
    let (beneath, live) = match Beneath::of(quest) {
        Beneath::Nothing => (0.0, 0),
        Beneath::Counted(under) if whole(under) => (spent(under)?, count(under, "live")),
        Beneath::Older | Beneath::Counted(_) => return None,
    };
    let live = live.saturating_add(changes(quest.row, "live").len());
    let live = u32::try_from(live).ok().filter(|live| *live > 0)?;
    about((spent(quest.row)? + beneath) / f64::from(live))
}

/// The drawer of an `under` the file says: how many hyphae, where it
/// counts any, what of theirs is live, merged and open, what isn't
/// known, that it is in part where it is, what they spent and the days
/// counted. Of an `under` not known whole those live are the floor the
/// row says, never a count that reads as all of them; those merged and
/// open stand as counted, beside what isn't known or that it is in
/// part.
fn drawer(spoken: &Spoken, quest: &Quest, under: &Value, (title, sharing): (&str, bool)) -> Value {
    let own = |id: &str| spoken.name(&format!("{THING}:{id}"));
    let shared = |id: &str| spoken.name(&format!("agents:delivered:{id}"));
    let whole = whole(under);
    let mut facts = Vec::new();
    let hyphae = count(under, "quests");
    if hyphae > 0 {
        facts.push(fact(own("hyphae"), spoken.whole(hyphae)));
    }
    let live = count(under, "live");
    if live > 0 {
        let word = if whole { "live" } else { "liveAtLeast" };
        facts.push(fact(shared("live"), counted(spoken, word, live)));
    } else if whole {
        let none = spoken.word("agents:delivered/noneLive");
        facts.push(fact(shared("live"), none));
    }
    let rest = [
        ("merged", "merged"),
        ("open", "open"),
        ("unknown-count", "unknown"),
        ("unread", "unread"),
    ];
    for (id, word) in rest {
        let count = count(under, word);
        if count > 0 {
            facts.push(fact(shared(id), counted(spoken, word, count)));
        }
    }
    if !read(under) {
        facts.push(fact(shared("part"), spoken.word(IN_PART)));
    }
    let spent = spent(under).and_then(about).filter(|_| !sharing);
    facts.extend(spent.map(|spent| fact(own("spent"), spent)));
    facts.push(fact(shared("span"), quest.span(spoken)));
    json!({"title": title, "facts": facts})
}

/// The row of what the hyphae under a cell's own quest delivered, as
/// `found` says the measure's file names the quest or why it doesn't.
pub(super) fn row(
    spoken: &Spoken,
    found: &Result<Quest, Unsaid>,
    sharing: bool,
    (row, title): (Row, String),
) -> Value {
    let quest = match found {
        Ok(quest) => quest,
        Err(unsaid) => return unsaid.row(spoken, row, &title),
    };
    let alone =
        |says: String, why: &str| Unsaid::worded(row.clone(), &title, says, spoken.word(why));
    let under = match Beneath::of(quest) {
        Beneath::Older => return alone(spoken.unread(), OLDER),
        Beneath::Nothing => return alone(spoken.none(), NONE_STARTED),
        Beneath::Counted(under) => under,
    };
    let whole = whole(under);
    if whole && count(under, "quests") == 0 {
        return alone(spoken.none(), NONE_STARTED);
    }
    let row = if whole {
        let (live, merged) = (count(under, "live"), count(under, "merged"));
        saying(
            row,
            sided(spoken, live, merged, count(under, "open")),
            Vec::new(),
        )
    } else {
        floored(spoken, row, count(under, "live"), Vec::new())
    };
    row.with("drawer", drawer(spoken, quest, under, (&title, sharing)))
        .made()
}

#[cfg(test)]
#[path = "under_tests.rs"]
mod tests;
