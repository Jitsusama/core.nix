//! The merge requests of the lead's changes, from a table a reader on
//! this machine lays: tab-separated with a header row opening
//! `change`, and beside it a stamp file as the copied records have
//! (copies.rs). A row is a change's newest request: `change` (its
//! number alone, since a row opening `#` is a note), `branch`, `asked`
//! and `ended` (times, `ended` empty or `-` while it stands), `code`
//! (why it ended, or `-`), `asked_head` and `head` (the head it was
//! asked at and the change's head now) and `blockers`
//! (how many things still bar the merge, `-` where that went unread).
//!
//! Two ways a request costs its writer, counted over one account's
//! two days of requests: 98 of 100 merged within forty minutes of
//! being asked, so one standing longer with nothing left to approve is
//! the queue's; and one refused or thrown out, most often asked while
//! a required check was still pending, which its writer learns of
//! only by looking. A request that waits on an approval is nobody's to
//! press and is never said, nor is one its writer took out, nor one
//! whose change has a new head since, which its writer is on, nor one
//! that ended a day ago or more, which its writer has left. A part
//! the reader couldn't read, a dash, says nothing either way: a
//! request with such a part is left unsaid where it wasn't said and
//! stays said where it was, and one that may have stood long keeps
//! the queue's spell from ending, alone for a day and no longer. A
//! row that names no change may be any request said, and holds them
//! all for a day of its own and no longer too. Such rows are counted
//! on the run's own line ([`unjudged_of`]).
//!
//! The table names no session. A request is told to the hub the heads'
//! table names for its change, where that is a session under the
//! lead, else to the keeper of `merges` where one was given.

use std::collections::BTreeMap;
use std::path::Path;

use serde_json::Value;

use super::copies::{Row, cell, copied, worded};
use super::{
    COSTS_THE_LEAD_AT, Line, Look, State, holdable, holds_all, lapse, let_go, not_ahead, stamped,
};

/// The first name of the table's header.
const FIRST: &str = "change";
/// How long a request may stand in the queue with nothing left to
/// approve, in seconds, before it is said.
const STOOD: i64 = 2400;
/// How long a request refused may be left with no new head and no new
/// request, in seconds, before it is said.
const LEFT: i64 = 1800;
/// How long ago a request may have ended, in seconds, and still be
/// one its writer waits on.
const LONG_LEFT: i64 = 86_400;
/// The code of a request its own writer took out of the queue.
const TAKEN_OUT: &str = "user_dequeue";
/// The parts of a row that stay as they are while its request does,
/// by which a row that names no change is known from read to read.
const STAYS: [&str; 3] = ["branch", "asked", "asked_head"];

/// A request that costs its writer: the key it is kept by, its
/// change's number, how a line names it, and whether it still stands.
struct Wait {
    key: String,
    change: String,
    named: String,
    stands: bool,
}

/// The table's rows as last laid at `path`, or nothing where none is
/// there yet.
///
/// # Errors
///
/// When `path` names no file, or the table reads as no copy does
/// ([`copied`]).
pub fn record(path: &Path, now: i64) -> Result<Option<Vec<Row>>, String> {
    let name = path.file_name().and_then(|name| name.to_str());
    let (Some(folder), Some(name)) = (path.parent(), name) else {
        return Err("its path names no file".to_owned());
    };
    copied(folder, name, FIRST, now)
}

/// A change's number as either table writes it: its digits alone.
pub fn numbered(change: &str) -> String {
    change.chars().filter(char::is_ascii_digit).collect()
}

/// The key a row's request is kept by, with its change's number and
/// when it was asked, or nothing where it names no change or no time.
fn keyed(row: &Row) -> Option<(String, String, i64)> {
    let change = numbered(cell(row, "change"));
    let asked = cell(row, "asked");
    let asked_at = stamped(asked)?;
    (!change.is_empty()).then(|| (format!("{change}:{asked}"), change, asked_at))
}

/// Whether a part of `row` went unread: empty or a dash.
fn unread(row: &Row, name: &str) -> bool {
    matches!(cell(row, name), "" | "-")
}

/// The key of a request a part of which went unread this time, so
/// what was said of it is neither said again nor let go. One that
/// stands is so with its blockers unread; one that ended, with either
/// head unread or an end that is no time.
fn unjudged(row: &Row) -> Option<String> {
    let (key, ..) = keyed(row)?;
    let part = if unread(row, "ended") {
        unread(row, "blockers")
    } else {
        let heads = unread(row, "head") || unread(row, "asked_head");
        heads || stamped(cell(row, "ended")).is_none()
    };
    part.then_some(key)
}

/// Whether a row that went unjudged may be a request that has stood
/// long with nothing left to approve: no end of it reads, its blockers
/// read as none or not at all, and it was asked forty minutes ago or
/// at a time unread. Its change, its blockers or that time is the part
/// unread.
fn might_stand(row: &Row, now: i64) -> bool {
    let asked = stamped(cell(row, "asked"));
    let barred = !unread(row, "blockers") && cell(row, "blockers") != "0";
    let part = unread(row, "blockers") || asked.is_none() || nameless(row);
    part && unread(row, "ended") && !barred && asked.is_none_or(|asked| now - asked >= STOOD)
}

/// Whether `row` names no change: it may be any request said, so it
/// holds what was said of them all, for under a day from the first
/// read that found it so ([`holds_all`]).
fn nameless(row: &Row) -> bool {
    numbered(cell(row, "change")).is_empty()
}

/// The opening of every key kept for a row's change, where the row
/// names a change and when it was asked went unread: a request's key
/// holds that time, so with it unread the row matches no key, and what
/// was said of its change's requests is kept by this instead.
fn unasked(row: &Row) -> Option<String> {
    let change = numbered(cell(row, "change"));
    (!change.is_empty() && stamped(cell(row, "asked")).is_none()).then(|| format!("{change}:"))
}

/// How many rows had a part unread, so nothing new is said of them
/// and what was said of them stays said: for the run's own line, since
/// a reader that leaves parts unread would else read as a queue that
/// costs no one.
pub fn unjudged_of(rows: &[Row]) -> usize {
    rows.iter()
        .filter(|row| unjudged(row).is_some() || unasked(row).is_some() || nameless(row))
        .count()
}

/// What a row costs its writer at `now`, or nothing where it costs
/// nothing a line would cure.
fn wait(row: &Row, now: i64) -> Option<Wait> {
    let (key, change, asked_at) = keyed(row)?;
    let branch = cell(row, "branch");
    let (named, stands) = match cell(row, "ended") {
        "" | "-" => {
            let age = now - asked_at;
            if age < STOOD || cell(row, "blockers") != "0" {
                return None;
            }
            let named = format!("#{change} ({branch}) stands {} min", age / 60);
            (named, true)
        }
        ended => {
            let age = now - stamped(ended)?;
            let head = cell(row, "head");
            let code = cell(row, "code");
            let waited_on = (LEFT..LONG_LEFT).contains(&age);
            let blind = unread(row, "head") || unread(row, "asked_head");
            if !waited_on || code == TAKEN_OUT || blind || head != cell(row, "asked_head") {
                return None;
            }
            let why = match code {
                "" | "-" => "refused",
                code => code,
            };
            let named = format!("#{change} ({branch}) ended {why} {} min ago", age / 60);
            (named, false)
        }
    };
    Some(Wait {
        key,
        change,
        named,
        stands,
    })
}

/// What is due of the merge requests: each that costs its writer said
/// once to its change's hub by `hubs`, where that is a session under
/// the lead, else to the keeper of `merges`; one with neither is left
/// unsaid, so it is said once it has either. Three or more standing at
/// once are the queue's own slowness, said once a spell to the lead of
/// them all.
pub fn lines(
    look: &Look,
    rows: &[Row],
    hubs: &BTreeMap<String, String>,
    state: &mut State,
) -> Vec<Line> {
    let waits: Vec<Wait> = rows.iter().filter_map(|row| wait(row, look.now)).collect();
    let held: Vec<String> = rows.iter().filter_map(unjudged).collect();
    let unasked: Vec<String> = rows.iter().filter_map(unasked).collect();
    let rows_unnamed = rows
        .iter()
        .filter(|row| nameless(row))
        .map(|row| worded(row, &STAYS));
    let (unnamed, ran_out) = holds_all(&mut state.merges_unnamed, rows_unnamed, look.now);
    state.noted.extend(let_go(ran_out, "merge requests"));
    state.merges.retain(|kept, at| {
        not_ahead(at, look.now);
        (unnamed && holdable(at, look.now))
            || held.contains(kept)
            || waits.iter().any(|wait| wait.key == *kept)
            || unasked
                .iter()
                .any(|change| kept.starts_with(change.as_str()))
    });
    let keeper = look.who.keepers.get("merges").map(String::as_str);
    let mut by_hub: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    let mut hubless: Vec<&str> = Vec::new();
    for wait in &waits {
        if state.merges.contains_key(&wait.key) {
            continue;
        }
        let hub = hubs.get(&wait.change).map_or("", String::as_str);
        let theirs = if look.under(hub) {
            by_hub.entry(hub).or_default()
        } else if keeper.is_some() {
            &mut hubless
        } else {
            // Nobody to tell: left unsaid, for when it has a hub.
            continue;
        };
        theirs.push(&wait.named);
        state.merges.insert(wait.key.clone(), Value::from(look.now));
    }
    let cure = "Cheapest cure: for one that ended, read the refusal on its change and ask again \
                once its required checks pass; for one that stands, read what its batch waits \
                on and go on with work that doesn't stand on it. Said once for each request.";
    let mut due: Vec<Line> = by_hub
        .iter()
        .map(|(hub, theirs)| {
            let text = format!(
                "Cadence signal: merge requests of your changes costing their writers now, {}: \
                 {}. {cure}",
                theirs.len(),
                theirs.join("; ")
            );
            Line::new(hub, text)
        })
        .collect();
    if let Some(keeper) = keeper.filter(|_| !hubless.is_empty()) {
        let text = format!(
            "Cadence signal: merge requests costing their writers now, {}, whose changes the \
             heads' table gives no hub under {}, so each one's writer is yours to tell: {}. \
             {cure}",
            hubless.len(),
            look.who.lead,
            hubless.join("; ")
        );
        due.push(Line::new(keeper, text));
    }
    let may_stand = rows.iter().filter(|row| might_stand(row, look.now)).count();
    due.extend(queue(look, &waits, may_stand, state));
    due
}

/// The lead's line while three or more requests stand in the queue at
/// once, said once for the spell. `may_stand` more may stand as long,
/// a part of each unread: the spell ends only once fewer than three
/// could with them, or once they alone have held it a day ([`lapse`]).
fn queue(look: &Look, waits: &[Wait], may_stand: usize, state: &mut State) -> Option<Line> {
    let standing: Vec<&str> = waits
        .iter()
        .filter(|wait| wait.stands)
        .map(|wait| wait.named.as_str())
        .collect();
    if standing.len() < COSTS_THE_LEAD_AT {
        let counted = (standing.len(), may_stand);
        let (spell, unproven) = (&mut state.queue_stood, &mut state.queue_unproven);
        let did = lapse(spell, unproven, counted, look.now);
        state
            .noted
            .extend(did.map(|did| did.note("three merge requests standing")));
        return None;
    }
    state.queue_unproven = None;
    if state.queue_stood.is_some() {
        return None;
    }
    state.queue_stood = Some(Value::from(look.now));
    let text = format!(
        "Cadence signal: {} merge requests have stood in the queue forty minutes or more with \
         nothing left to approve: {}. Cheapest cure: none of their writers': the queue is slow \
         or held, so its keepers are the ones to ask, and work that doesn't stand on these goes \
         on. Said once while three or more stand so.",
        standing.len(),
        standing.join("; ")
    );
    Some(Line::new(&look.who.lead, text))
}
