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
//! a part of which goes unread (its state, the ask it names, its
//! asker, or the time it is judged by) is said of to no one: what was
//! said of it before stays said, and it is counted on the run's own
//! line ([`unjudged_of`]). One refused at a time
//! yet to come is said to no one either. Each is said once, with
//! its `why`, to the session that leads its asker, since the road
//! tells the asker itself; an ask by a session that is none under the
//! lead goes to the keeper of `runs` where one was given, else to no
//! one. Three or more waiting under the lead at once are one thing,
//! said once a spell to the lead of them all; rows that may wait so
//! with a part unread hold a spell open, alone for a day and no
//! longer. One why that refused the asks of three or more sessions
//! under the lead is one thing too, said once to the lead while an ask
//! stands refused for it: one mend cures them all, which no asker's
//! own line shows; a why said is held through a read that leaves
//! unjudged a row that may be an ask under the lead refused for it,
//! its own why unread or the same, for a day and no longer. A row
//! that names no ask may be any of those said,
//! and holds them all for a day of its own and no longer too, where
//! they were said under a week ago. A state the signal
//! doesn't know is said of to no one, and what was said of its ask
//! stays said, as with a state unread: a road that renamed its states
//! for one read would else have every ask said twice. Such rows are
//! counted apart on the run's own line ([`unknown_of`]), since that
//! road would else read as one with nothing waiting.
//!
//! The road rewrites the table whole, by a move, as each ask changes
//! state, so the table's age says nothing and it has no stamp: a road
//! that has stopped leaves its asks waiting, which is what they do.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use serde_json::Value;

use super::copies::{Row, cell, table, there, worded};
use super::{
    COSTS_THE_LEAD_AT, Line, Look, State, UNPROVEN, WAITED, holdable, holds_all, lapse, let_go,
    not_ahead, stamped,
};
use crate::hour::measures::ruled::clean;

/// The first name of the table's header.
const FIRST: &str = "set";
/// How many characters of an ask's `why` a line carries.
const WHY_AT_MOST: usize = 120;
/// How many waiting asks the lead's line names before "and more".
const NAMED_AT_MOST: usize = 10;
/// How long ago an ask may have been refused, in seconds, and still be
/// one its asker waits on.
const LONG_REFUSED: i64 = 86_400;
/// The states in which an ask costs no one a line would cure.
const SETTLED: [&str; 3] = ["placed", "running", "ended"];
/// The parts of a row that stay as they are while its ask does, by
/// which a row that names no ask is known from read to read.
const STAYS: [&str; 6] = ["from", "tag", "asker", "cores", "memory", "asked"];

/// An ask that costs its asker: the key it is kept by, who asked, how
/// a line names it, whether it still waits for a room, and the road's
/// why where it was refused and the road gave one.
struct Costs {
    key: String,
    asker: String,
    named: String,
    waits: bool,
    refused_for: Option<String>,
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

/// Whether a part `row` is judged by went unread this time: its
/// state, or, where it waits or was refused, the ask it names, its
/// asker, when it was asked where it waits, or since when it was
/// refused. What was said of such a row's ask is neither said again
/// nor let go: a refusal whose `since` alone went unread would else be
/// judged by when it was asked, found a day old, forgotten, and said
/// again once `since` read anew.
fn unjudged(row: &Row) -> bool {
    let read = |name: &str| said(row, name).and_then(stamped).is_some();
    let timed = match cell(row, "state") {
        "waiting" => read("asked"),
        "refused" => read("since"),
        state if SETTLED.contains(&state) => return false,
        // Unread, or a state the signal doesn't know: a road that names
        // its states anew for one read would else have every ask said
        // let go, and said again once the old names came back.
        _ => false,
    };
    !timed || said(row, "set").is_none() || said(row, "asker").is_none()
}

/// How many rows had a part unread, so nothing new is said of them
/// and what was said of them stays said: for the run's own line, since
/// a road that writes its times another way, or leaves a part out,
/// would else read as costing no one.
pub fn unjudged_of(rows: &[Row]) -> usize {
    rows.iter()
        .filter(|row| unjudged(row) && !unknown(row))
        .count()
}

/// Whether `row` is in a state the signal doesn't know: one that
/// reads, and is none of those it judges or leaves as settled.
fn unknown(row: &Row) -> bool {
    said(row, "state")
        .is_some_and(|state| !matches!(state, "waiting" | "refused") && !SETTLED.contains(&state))
}

/// How many rows are in a state the signal doesn't know, of which
/// nothing new is said and what was said stays said: for the run's
/// own line, apart from those with a part unread.
pub fn unknown_of(rows: &[Row]) -> usize {
    rows.iter().filter(|row| unknown(row)).count()
}

/// Whether a row that went unjudged may be an ask under the lead that
/// has waited ten minutes. One that waits may, since a time unread or
/// one ten minutes old, its asker unread or one `led` places there.
/// One whose state went unread, or is none the signal knows, may only
/// with an asker that reads and a time unread or under a day old: a
/// stray line with nothing of an ask in it, or every old row of a
/// table whose states stopped reading, would else hold the spell.
fn might_wait(row: &Row, now: i64, led: impl Fn(&str) -> bool) -> bool {
    let state = cell(row, "state");
    let asker = said(row, "asker");
    let age = timed(row).map(|asked| now - asked);
    let may = if state == "waiting" {
        age.is_none_or(|age| age >= WAITED)
    } else {
        state != "refused"
            && asker.is_some()
            && age.is_none_or(|age| (WAITED..UNPROVEN).contains(&age))
    };
    may && unjudged(row) && asker.is_none_or(led)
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
    let given = part("why");
    let why = told_as(given.unwrap_or("the road gives no why"));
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
        refused_for: (!waits && given.is_some()).then_some(why),
    })
}

/// A why as a line tells it and as it is kept as said: cleaned here as
/// every line's words are, since the lead is told by these words and
/// a row is matched to a why said by them, and cut to
/// [`WHY_AT_MOST`] characters.
fn told_as(given: &str) -> String {
    clean(given).chars().take(WHY_AT_MOST).collect()
}

/// What is due of the runs asked for: each that costs its asker said
/// once to the session leading that asker, to the lead where the lead
/// asked, else to the keeper of `runs`; one with none of those is left
/// unsaid, so it is said once it has one. Three or more waiting under
/// the lead at once are said once a spell to the lead of them all, and
/// so is one why that refused the asks of three or more sessions.
pub fn lines(look: &Look, rows: &[Row], state: &mut State) -> Vec<Line> {
    let asks: Vec<Costs> = rows.iter().filter_map(|row| costs(row, look.now)).collect();
    // A row unjudged holds what was said of its ask, waiting or
    // refused; one that names no ask may be any of them, and holds all
    // for under a day from the first read that found it so.
    let blind: Vec<&Row> = rows.iter().filter(|row| unjudged(row)).collect();
    let held: Vec<&str> = blind
        .iter()
        .copied()
        .filter_map(|row| said(row, "set"))
        .collect();
    let unnamed = blind
        .iter()
        .copied()
        .filter(|row| said(row, "set").is_none())
        .map(|row| worded(row, &STAYS));
    let (all, ran_out) = holds_all(&mut state.runs_unnamed, unnamed, look.now);
    state.noted.extend(let_go(ran_out, "runs asked for"));
    state.runs.retain(|kept, at| {
        not_ahead(at, look.now);
        let set = kept.strip_suffix(":refused").unwrap_or(kept);
        let costing = asks.iter().any(|ask| ask.key == *kept);
        (all && holdable(at, look.now)) || held.contains(&set) || costing
    });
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
        .filter(|row| might_wait(row, look.now, |asker| hub(asker).is_some()))
        .count();
    due.extend(many(look, &waiting, may_wait, state));
    let refused: Vec<(&str, &str)> = asks
        .iter()
        .filter(|ask| hub(&ask.asker).is_some())
        .filter_map(|ask| Some((ask.refused_for.as_deref()?, ask.asker.as_str())))
        .collect();
    // Of the rows unjudged, only one that may be a refused ask under
    // the lead holds a why said: one that waits can't be, nor can one
    // whose asker reads and is none of the lead's. Each is kept with
    // its own why where that reads, the only one it can be refused for.
    let may_refuse: Vec<Option<String>> = blind
        .iter()
        .copied()
        .filter(|row| {
            let maybe_theirs = said(row, "asker").is_none_or(|asker| hub(asker).is_some());
            maybe_theirs && cell(row, "state") != "waiting"
        })
        .map(|row| said(row, "why").map(told_as))
        .collect();
    due.extend(one_why(look, &refused, &may_refuse, state));
    due
}

/// The lead's line for each why that refused the asks of three or more
/// sessions under it, said once while any ask stands refused for it:
/// each asker's own line names its ask, and only the lead can see that
/// one mend cures them all. `refused` pairs each such ask's why with
/// its asker. A why said is kept while an ask is refused for it, and,
/// where a row that may be such an ask went unjudged this read, for
/// under a day from the last read that found one: `blind` holds the
/// own why of each such row, or none where it went unread, and a row
/// whose why reads as another holds none but that. A kept time yet to
/// come counts from this read ([`not_ahead`]).
fn one_why(
    look: &Look,
    refused: &[(&str, &str)],
    blind: &[Option<String>],
    state: &mut State,
) -> Vec<Line> {
    let mut sessions: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    for (why, asker) in refused {
        sessions.entry(*why).or_default().insert(*asker);
    }
    let said_for = &mut state.runs_refused_for;
    said_for.retain(|why, last| {
        not_ahead(last, look.now);
        let ago = last.as_i64().and_then(|last| look.now.checked_sub(last));
        let lately = ago.is_some_and(|ago| ago < UNPROVEN);
        let held = blind
            .iter()
            .any(|own| own.as_ref().is_none_or(|own| own == why));
        sessions.contains_key(why.as_str()) || (lately && held)
    });
    let mut due = Vec::new();
    for (why, theirs) in &sessions {
        // One said before is found again, whatever its count now; one
        // of fewer than three sessions is kept only once it was said.
        let fresh = !said_for.contains_key(*why);
        if fresh && theirs.len() < COSTS_THE_LEAD_AT {
            continue;
        }
        said_for.insert((*why).to_owned(), Value::from(look.now));
        if !fresh {
            continue;
        }
        let more = if theirs.len() > NAMED_AT_MOST {
            ", and more"
        } else {
            ""
        };
        let named: Vec<&str> = theirs.iter().copied().take(NAMED_AT_MOST).collect();
        let text = format!(
            "Cadence signal: runs asked by {} sessions under you were refused for one why \
             ({why}): {}{more}. Cheapest cure: one mend of what those words name rather than \
             one by each asker, then each asks again; where the words name nothing an asker \
             can mend, {} is the one to ask. Said once while a run stands refused for it.",
            theirs.len(),
            named.join(", "),
            look.who.keeper("runs", "the road's keeper")
        );
        due.push(Line::new(&look.who.lead, text));
    }
    due
}

/// The lead's line while three or more asks under it wait for a room
/// at once, said once for the spell. `may_wait` more may have waited
/// as long, a part of each unread: the spell ends only once fewer than
/// three could have with them, or once they alone have held it a day
/// ([`lapse`]).
fn many(look: &Look, waiting: &[&str], may_wait: usize, state: &mut State) -> Option<Line> {
    if waiting.len() < COSTS_THE_LEAD_AT {
        let counted = (waiting.len(), may_wait);
        let (spell, unproven) = (&mut state.runs_waited, &mut state.runs_unproven);
        let did = lapse(spell, unproven, counted, look.now);
        state
            .noted
            .extend(did.map(|did| did.note("three runs waiting")));
        return None;
    }
    state.runs_unproven = None;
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
