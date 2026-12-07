//! The runs sessions ask a run road to place on a room with cores and
//! memory to spare, from the table the road's placer keeps on this
//! machine: tab-separated with a header row opening `set`, `-` where a
//! part says nothing, a row an ask. Of its parts the signal reads `set`
//! (the ask's key), `asker` (the session told of it), `cores` and
//! `memory`, `asked` (when it was taken), `state` (`waiting`, `placed`,
//! `running`, `ended` or `refused`), `since` (when it came to that
//! state) and `why` (what the rooms' doors said, or why it was
//! refused). A time is read as the road writes its own, to the second
//! with a `Z`: `2026-12-07T10:05:38Z`.
//!
//! Two states cost an asker: an ask still `waiting` ten minutes after
//! it was taken, which the road has found no room for, and one
//! `refused`, which will never run as asked, while it was refused
//! within a day: an older one its asker has mended or left, and a
//! table first read would else say every refusal it ever held. A row
//! whose time doesn't read is said of to no one: what was said of it
//! before stays said, and it is counted on the run's own line
//! ([`untimed`]). What was said of a row stays said too while its
//! asker, or a refusal's `since`, goes unread. One refused at a time
//! yet to come is said to no one either. Each is said once, with
//! its `why`, to the session that leads its asker, since the road
//! tells the asker itself; an ask by a session that is none under the
//! lead goes to the keeper of `runs` where one was given, else to no
//! one. Three or more waiting under the lead at once are one thing,
//! said once a spell to the lead of them all; rows whose time doesn't
//! read hold a spell open a day and no longer.
//!
//! The road rewrites the table whole, by a move, as each ask changes
//! state, so the table's age says nothing and it has no stamp: a road
//! that has stopped leaves its asks waiting, which is what they do.

use std::collections::BTreeMap;
use std::path::Path;

use serde_json::Value;

use super::copies::{Row, cell, table, there};
use super::{COSTS_THE_LEAD_AT, Line, Look, State, WAITED, seconds, stamped};

/// The first name of the table's header.
const FIRST: &str = "set";
/// How many characters of an ask's `why` a line carries.
const WHY_AT_MOST: usize = 120;
/// How many waiting asks the lead's line names before "and more".
const NAMED_AT_MOST: usize = 10;
/// How long ago an ask may have been refused, in seconds, and still be
/// one its asker waits on.
const LONG_REFUSED: i64 = 86_400;

/// An ask that costs its asker: the key it is kept by, who asked, how
/// a line names it, and whether it still waits for a room.
struct Costs {
    key: String,
    asker: String,
    named: String,
    waits: bool,
}

/// The table's rows at `path`, or nothing where no table is there.
///
/// # Errors
///
/// When the file can't be read, or opens with no header row.
pub fn record(path: &Path) -> Result<Option<Vec<Row>>, String> {
    there(path)?.map(|text| table(&text, FIRST)).transpose()
}

/// What a part of `row` says, or nothing where it is empty or a dash.
fn said<'a>(row: &'a Row, name: &str) -> Option<&'a str> {
    Some(cell(row, name)).filter(|part| !matches!(*part, "" | "-"))
}

/// The seconds of the time `row` gives for when it was taken, or for
/// when it was refused where it was: the time since it stood as it
/// does, else when it was asked.
fn timed(row: &Row) -> Option<i64> {
    let read = |name: &str| said(row, name).and_then(stamped);
    if cell(row, "state") == "refused" {
        read("since").or_else(|| read("asked"))
    } else {
        read("asked")
    }
}

/// How many rows that wait or were refused give no time that reads,
/// so none of them is said: for the run's own line, since a road that
/// writes its times another way would else read as costing no one.
pub fn untimed(rows: &[Row]) -> usize {
    rows.iter()
        .filter(|row| matches!(cell(row, "state"), "waiting" | "refused"))
        .filter(|row| timed(row).is_none())
        .count()
}

/// The key what was said of `row` is kept by, where it waits or was
/// refused and a part it is judged by went unread this time: its
/// asker, when it was asked where it waits, or since when it was
/// refused. Neither said again nor let go: a refusal whose `since`
/// alone went unread would else be judged by when it was asked, found
/// a day old, forgotten, and said again once `since` read anew.
fn unjudged(row: &Row) -> Option<String> {
    let set = said(row, "set")?;
    let read = |name: &str| said(row, name).and_then(stamped).is_some();
    let (key, timed) = match cell(row, "state") {
        "waiting" => (set.to_owned(), read("asked")),
        "refused" => (format!("{set}:refused"), read("since")),
        _ => return None,
    };
    (!timed || said(row, "asker").is_none()).then_some(key)
}

/// What a row costs its asker at `now`, or nothing where it costs
/// nothing a line would cure: one placed, running or ended, one that
/// has waited under ten minutes, one refused a day ago or more or at a
/// time yet to come, or one that names no ask, no asker or no time
/// that reads.
fn costs(row: &Row, now: i64) -> Option<Costs> {
    let part = |name: &str| said(row, name);
    let (set, asker) = (part("set")?, part("asker")?);
    let age = now - timed(row)?;
    let why: String = part("why")
        .unwrap_or("the road gives no why")
        .chars()
        .take(WHY_AT_MOST)
        .collect();
    let sized = format!(
        "{set}, asked by {asker} for {} cores and {} GiB,",
        part("cores").unwrap_or("unsaid"),
        part("memory").unwrap_or("unsaid")
    );
    let (key, named, waits) = match cell(row, "state") {
        "waiting" => {
            if age < WAITED {
                return None;
            }
            let named = format!("{sized} has waited {} min for a room ({why})", age / 60);
            (set.to_owned(), named, true)
        }
        "refused" if (0..LONG_REFUSED).contains(&age) => {
            let named = format!("{sized} was refused ({why})");
            (format!("{set}:refused"), named, false)
        }
        _ => return None,
    };
    Some(Costs {
        key,
        asker: asker.to_owned(),
        named,
        waits,
    })
}

/// What is due of the runs asked for: each that costs its asker said
/// once to the session leading that asker, to the lead where the lead
/// asked, else to the keeper of `runs`; one with none of those is left
/// unsaid, so it is said once it has one. Three or more waiting under
/// the lead at once are said once a spell to the lead of them all.
pub fn lines(look: &Look, rows: &[Row], state: &mut State) -> Vec<Line> {
    let asks: Vec<Costs> = rows.iter().filter_map(|row| costs(row, look.now)).collect();
    let held: Vec<String> = rows.iter().filter_map(unjudged).collect();
    state
        .runs
        .retain(|kept, _| held.contains(kept) || asks.iter().any(|ask| ask.key == *kept));
    let lead = look.who.lead.as_str();
    let hub = |asker: &str| {
        let above = look.leads.get(asker).map(String::as_str);
        above.or_else(|| (asker == lead).then_some(lead))
    };
    let keeper = look.who.keepers.get("runs").map(String::as_str);
    let mut told: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for ask in &asks {
        let fresh = !state.runs.contains_key(&ask.key);
        if let Some(to) = hub(&ask.asker).or(keeper).filter(|_| fresh) {
            told.entry(to).or_default().push(&ask.named);
            state.runs.insert(ask.key.clone(), Value::from(look.now));
        }
    }
    let mut due: Vec<Line> = told
        .iter()
        .map(|(to, theirs)| {
            let text = format!(
                "Cadence signal: runs asked of the run road that cost their askers now, {}: \
                 {}. Cheapest cure: for one that waits, its words in brackets are what the \
                 rooms' doors said, and work that doesn't stand on the run goes on; for one \
                 refused, mend what its words name and ask again. Said once for each ask.",
                theirs.len(),
                theirs.join("; ")
            );
            Line::new(to, text)
        })
        .collect();
    let waiting: Vec<&str> = asks
        .iter()
        .filter(|ask| ask.waits && hub(&ask.asker).is_some())
        .map(|ask| ask.named.as_str())
        .collect();
    let may_wait = rows
        .iter()
        .filter(|row| cell(row, "state") == "waiting" && timed(row).is_none())
        .filter(|row| said(row, "asker").is_some_and(|asker| hub(asker).is_some()))
        .count();
    due.extend(many(look, &waiting, may_wait, state));
    due
}

/// The lead's line while three or more asks under it wait for a room
/// at once, said once for the spell. `may_wait` more wait with no time
/// that reads: the spell ends only once fewer than three could have
/// waited long with them, or once it is a day old with fewer than
/// three known to wait, since a row that never reads would else hold
/// it open for as long as the row stays.
fn many(look: &Look, waiting: &[&str], may_wait: usize, state: &mut State) -> Option<Line> {
    if waiting.len() < COSTS_THE_LEAD_AT {
        let began = state.runs_waited.as_ref().and_then(seconds);
        let long = began.is_some_and(|began| look.now - began >= LONG_REFUSED);
        if long || waiting.len() + may_wait < COSTS_THE_LEAD_AT {
            state.runs_waited = None;
        }
        return None;
    }
    let said_before = state.runs_waited.is_some();
    state
        .runs_waited
        .get_or_insert_with(|| Value::from(look.now));
    if said_before {
        return None;
    }
    let more = if waiting.len() > NAMED_AT_MOST {
        "; and more"
    } else {
        ""
    };
    let named: Vec<&str> = waiting.iter().copied().take(NAMED_AT_MOST).collect();
    let text = format!(
        "Cadence signal: {} runs asked under you have waited ten minutes or more for a room: \
         {}{more}. Cheapest cure: none of their askers': the rooms have no place for what these \
         ask, so {} and {}, who keeps the rooms, are the ones to ask, and each asker goes on \
         with work that doesn't stand on its run. Said once while three or more wait.",
        waiting.len(),
        named.join("; "),
        look.who.keeper("runs", "the road's keeper"),
        look.who.rooms_owner
    );
    Some(Line::new(&look.who.lead, text))
}
