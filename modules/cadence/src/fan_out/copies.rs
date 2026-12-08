//! Three records kept by hubs on their own rooms, which the rooms'
//! owner copies to this machine every five minutes: each a
//! tab-separated table with a header row, and beside each copy a stamp
//! file, `NAME.read`, whose first word is when the file was last read
//! well.
//!
//! - The bookings of the shared staging machines. Their keeper says a
//!   queued row waits on named things and never on a clock, so the
//!   one cost the sheet shows is a row whose `waits_on` names other
//!   rows, each of them done, and nothing else.
//! - The heads handed to a reader. One handed and not begun twenty
//!   minutes on waits on a reader; one that waits on its own writer is
//!   the writer's.
//! - The pairs of open changes that share files. Three or more changes
//!   ready to land and joined so are one thing costing three writers,
//!   since each landing sends the rest to a rebase.
//!
//! A copy is judged by its stamp, not the file's own time, and one
//! that opens with no header row is refused: the first night, two
//! copies held the copier's own error line in the record's place. A
//! copy that has read and is there no longer is unread too, where one
//! never laid is only absent: a folder emptied would else read as all
//! being well. Gone a day of reads it is taken as laid no more, the
//! keeper asked a last time: the day is counted from its going, not
//! from when it first went unread, so one long stale and then removed
//! is asked of as any gone is.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use serde_json::Value;

use super::keeper::let_go;
use super::{COSTS_THE_LEAD_AT, Gathered, Line, Look, State, stamped};

/// A copy last read well longer ago than this many seconds is unread:
/// three of the copier's rounds missed.
const TOO_OLD: i64 = 900;
/// A copy stamped more than this many seconds after the read is unread
/// too: two machines' clocks drift by less, and a stamp allowed as far
/// ahead as behind would read as fresh for near twice [`TOO_OLD`] after
/// its copier stopped.
const AHEAD_AT_MOST: i64 = 120;
/// How many reads running a copy that was there may be gone before it
/// is taken as laid no more: a day of reads ten minutes apart. A read
/// that finds it there and unread for another reason is no read of
/// it gone, and neither adds to the count nor ends it.
const GONE_FOR: u32 = 144;
/// How long a head may stand handed and not begun, in seconds, before
/// it is said.
const HEAD_WAITED: i64 = 1200;
/// The words that only join the rows a booking's `waits_on` names.
const JOINS: [&str; 22] = [
    "a", "after", "and", "both", "done", "deploy", "ended", "ends", "finished", "finishes", "is",
    "it", "its", "landed", "lands", "of", "row", "rows", "slot", "the", "then", "-",
];
/// How many pairs a line of changes sharing files names.
const PAIRS_AT_MOST: usize = 8;

/// A row of a table, each cell by its header's name.
pub type Row = BTreeMap<String, String>;

/// A record copied here: its file, the first name of its header, what
/// a line on stderr calls it, and what reads its rows.
pub struct Kept {
    pub file: &'static str,
    pub first: &'static str,
    pub what: &'static str,
    pub lines: fn(&Look, &[Row], &mut State) -> Vec<Line>,
}

/// The three records, as the rooms' owner names their copies.
pub const ALL: [Kept; 3] = [
    Kept {
        file: "staging-3-bookings.tsv",
        first: "id",
        what: "bookings",
        lines: bookings,
    },
    Kept {
        file: "trust-heads.tsv",
        first: "sha",
        what: "heads",
        lines: heads,
    },
    Kept {
        file: "ci-shares.tsv",
        first: "a",
        what: "shared pairs",
        lines: shares,
    },
];

/// A table's rows; lines opening `#` are its keeper's notes.
///
/// # Errors
///
/// When it doesn't open with the header whose first name is `first`.
pub fn table(text: &str, first: &str) -> Result<Vec<Row>, String> {
    let mut rows = text
        .lines()
        .filter(|line| !line.trim().is_empty() && !line.starts_with('#'))
        .map(|line| line.split('\t').map(str::trim).collect::<Vec<&str>>());
    let header = rows.next().filter(|header| header.first() == Some(&first));
    let Some(header) = header else {
        let opens: String = text
            .trim()
            .lines()
            .next()
            .unwrap_or("nothing")
            .chars()
            .take(80)
            .collect();
        return Err(format!("it opens with no header row but: {opens}"));
    };
    Ok(rows
        .map(|cells| {
            header
                .iter()
                .zip(cells)
                .map(|(name, cell)| ((*name).to_owned(), cell.to_owned()))
                .collect()
        })
        .collect())
}

/// The text of the file at `path`, or nothing where none is there.
///
/// # Errors
///
/// When a file is there and can't be read.
pub fn there(path: &Path) -> Result<Option<String>, String> {
    match fs::read_to_string(path) {
        Ok(text) => Ok(Some(text)),
        Err(err) if err.kind() == ErrorKind::NotFound => Ok(None),
        Err(err) => Err(err.to_string()),
    }
}

/// The rows of `name` as last copied into `folder`, or nothing where
/// no copy is there yet.
///
/// # Errors
///
/// When the stamp beside it names no time, one more than [`TOO_OLD`]
/// seconds before `now` or one more than [`AHEAD_AT_MOST`] after it,
/// or the copy is no table.
pub fn copied(
    folder: &Path,
    name: &str,
    first: &str,
    now: i64,
) -> Result<Option<Vec<Row>>, String> {
    let Some(stamp) = there(&folder.join(format!("{name}.read")))? else {
        return Ok(None);
    };
    let read_at = stamp
        .split_whitespace()
        .next()
        .and_then(stamped)
        .ok_or("the stamp beside it names no time")?;
    if now - read_at > TOO_OLD {
        return Err(format!(
            "it was last copied {} min ago",
            (now - read_at) / 60
        ));
    }
    if read_at - now > AHEAD_AT_MOST {
        let ahead = (read_at - now) / 60;
        return Err(format!("its stamp says it was copied {ahead} min from now"));
    }
    let Some(text) = there(&folder.join(name))? else {
        return Ok(None);
    };
    table(&text, first).map(Some)
}

/// The one question of every copy let go whose question has yet to go
/// ([`let_go`]), or none: due at each read until it has gone, whether
/// or not the copies are read then, and of a copy no more once it
/// reads again. Only the three copies are asked of, each by the name
/// a read lets it go under: the state's file is whatever the disk
/// holds, and a name read back from it that is none of theirs would
/// put its words into a question to the keeper as the signal's own.
pub(super) fn asked_a_last_time(state: &State) -> Option<Line> {
    let known = ALL
        .iter()
        .map(|copy| format!("the {}", copy.what))
        .filter(|what| state.let_go.contains(what))
        .collect();
    let_go(&known, GONE_FOR)
}

/// The read of each of the three copies in `folder`, gathered with the
/// other records' reads: its rows' lines where it reads, and counted
/// as unread where it doesn't. A copy that has read once and has no
/// stamp or no file now is unread, by the name it is unread under for
/// any other reason, so the keeper is asked of it as of those; gone
/// more than [`GONE_FOR`] reads running, it is taken as laid no more
/// and is absent, as one never laid is, and the keeper is asked of it
/// a last time ([`asked_a_last_time`]).
pub(super) fn gathered(folder: &Path, look: &Look, state: &mut State, got: &mut Gathered) {
    for copy in ALL {
        let what = format!("the {}", copy.what);
        match copied(folder, copy.file, copy.first, look.now) {
            Ok(Some(rows)) => {
                state.copied.insert(copy.file.to_owned());
                state.gone.remove(copy.file);
                state.let_go.remove(&what);
                let read = format!("{} {} read", rows.len(), copy.what);
                got.read_as.push(read);
                got.due.extend((copy.lines)(look, &rows, state));
            }
            Ok(None) if state.copied.contains(copy.file) => {
                let before = state.gone.get(copy.file).copied().unwrap_or(0);
                let gone = before.saturating_add(1);
                if gone <= GONE_FOR {
                    state.gone.insert(copy.file.to_owned(), gone);
                    got.went_unread(state, &what, "the copy that was there is gone");
                } else {
                    state.copied.remove(copy.file);
                    state.gone.remove(copy.file);
                    got.read_as.push(format!("no copy of the {}", copy.what));
                    state.let_go.insert(what);
                }
            }
            Ok(None) => got.read_as.push(format!("no copy of the {}", copy.what)),
            Err(why) => got.went_unread(state, &what, &why),
        }
    }
}

/// The hub the heads' copy in `folder` names for each change, by the
/// change's number; nothing where that copy is unread, which the read
/// of the heads themselves says.
pub fn hubs(folder: &Path, now: i64) -> BTreeMap<String, String> {
    let heads = &ALL[1];
    let rows = copied(folder, heads.file, heads.first, now);
    rows.ok()
        .flatten()
        .unwrap_or_default()
        .iter()
        .filter(|row| !cell(row, "hub").is_empty())
        .map(|row| {
            let change = super::merges::numbered(cell(row, "change"));
            (change, cell(row, "hub").to_owned())
        })
        .collect()
}

/// A row's cell by name, empty where the row has none.
pub fn cell<'a>(row: &'a Row, name: &str) -> &'a str {
    row.get(name).map_or("", String::as_str)
}

/// A row's words in the `parts` named, for a row that names nothing to
/// be known by from one read to the next.
pub fn worded(row: &Row, parts: &[&str]) -> String {
    let cells: Vec<&str> = parts.iter().map(|part| cell(row, part)).collect();
    cells.join("\t")
}

/// What is due of the bookings: each queued behind rows that are done
/// said once to the session that asked for it, else to the sheet's
/// keeper, and to the lead of them all while three or more stand so.
fn bookings(look: &Look, rows: &[Row], state: &mut State) -> Vec<Line> {
    let done: BTreeSet<&str> = rows
        .iter()
        .filter(|row| cell(row, "state") == "done")
        .map(|row| cell(row, "id"))
        .collect();
    let free: Vec<(&Row, Vec<&str>)> = rows
        .iter()
        .filter(|row| cell(row, "state") == "queued")
        .filter_map(|row| {
            let behind = named_rows(rows, row)?;
            behind
                .iter()
                .all(|id| done.contains(id))
                .then_some((row, behind))
        })
        .collect();
    state
        .bookings
        .retain(|id, _| free.iter().any(|(row, _)| cell(row, "id") == id));
    let named = |row: &Row, behind: &[&str]| {
        let what: String = cell(row, "what").chars().take(60).collect();
        format!(
            "{} ({what}) is queued behind {}, done in the sheet",
            cell(row, "id"),
            behind.join(", ")
        )
    };
    let keeper = look.who.keeper("bookings", "the sheet's keeper");
    let mut by_asker: BTreeMap<&str, Vec<String>> = BTreeMap::new();
    for (row, behind) in &free {
        let id = cell(row, "id");
        if state.bookings.contains_key(id) {
            continue;
        }
        state.bookings.insert(id.to_owned(), Value::from(look.now));
        // The sheet is written on a room by whoever books: a name in
        // it is told only where it is a session under the lead.
        let asker = cell(row, "asked_by")
            .split_whitespace()
            .find(|word| look.under(word))
            .or_else(|| look.who.keepers.get("bookings").map(String::as_str))
            .unwrap_or(&look.who.lead);
        by_asker.entry(asker).or_default().push(named(row, behind));
    }
    let mut due: Vec<Line> = by_asker
        .iter()
        .map(|(asker, theirs)| {
            Line::new(
                asker,
                format!(
                    "Cadence signal: {} of your staging bookings wait on nothing the sheet \
                     shows: {}. Cheapest cure: begin each, or have {keeper} name what else it \
                     waits on. Said once for each.",
                    theirs.len(),
                    theirs.join("; ")
                ),
            )
        })
        .collect();
    let many = free.len() >= COSTS_THE_LEAD_AT;
    if many && !state.many_bookings {
        let each: Vec<String> = free
            .iter()
            .map(|(row, behind)| named(row, behind))
            .collect();
        due.push(Line::new(
            &look.who.lead,
            format!(
                "Cadence signal: {} staging bookings are queued behind rows that are done: {}. \
                 Cheapest cure: {keeper} begins them in the sheet's order. Said once while three \
                 or more stand so.",
                free.len(),
                each.join("; ")
            ),
        ));
    }
    state.many_bookings = many;
    due
}

/// The other rows a queued row's `waits_on` names, where it names
/// rows and nothing else: whatever its words name beside them may
/// still be waited on, and the sheet can't say, so such a row gives
/// nothing. A row is named by its whole id as a word of its own: an id
/// found inside a longer one, or inside a word, names nothing.
fn named_rows<'a>(rows: &'a [Row], row: &Row) -> Option<Vec<&'a str>> {
    let ids: BTreeSet<&str> = rows
        .iter()
        .map(|other| cell(other, "id"))
        .filter(|id| !id.is_empty() && *id != cell(row, "id"))
        .collect();
    let mut named: BTreeSet<&str> = BTreeSet::new();
    let mut rest = false;
    let words = cell(row, "waits_on")
        .split(|mark: char| !(mark.is_ascii_alphanumeric() || "'-_".contains(mark)))
        .filter(|word| !word.is_empty());
    for word in words {
        if let Some(id) = ids.get(word) {
            named.insert(*id);
        } else {
            rest |= !JOINS.contains(&word.to_lowercase().as_str());
        }
    }
    (!named.is_empty() && !rest).then(|| named.into_iter().collect())
}

/// What is due of the heads: each handed and not begun twenty minutes
/// on said once to the hub whose head it is, where the table names a
/// session under the lead, else to the table's keeper where one was
/// given; one with neither is left unsaid, so it is said once its hub
/// runs again. A reader with three or more waiting is said once a
/// spell to the lead of them all. A head is one head whichever waiting
/// state it passes through.
fn heads(look: &Look, rows: &[Row], state: &mut State) -> Vec<Line> {
    let waiting: Vec<(&Row, i64)> = rows
        .iter()
        .filter(|row| {
            let theirs = cell(row, "state") == "waits" && cell(row, "waits_on").contains("writer");
            matches!(cell(row, "state"), "handed" | "waits") && !theirs
        })
        .filter_map(|row| Some((row, look.now - stamped(cell(row, "since"))?)))
        .filter(|(_, age)| *age >= HEAD_WAITED)
        .collect();
    let mut due = hubs_heads(look, &waiting, state);
    let mut by_reader: BTreeMap<&str, Vec<String>> = BTreeMap::new();
    for (row, age) in &waiting {
        let reader = match cell(row, "reader") {
            "" => "no reader",
            reader => reader,
        };
        by_reader
            .entry(reader)
            .or_default()
            .push(head_named(row, *age));
    }
    state.readers.retain(|reader, _| {
        by_reader
            .get(reader.as_str())
            .is_some_and(|theirs| theirs.len() >= COSTS_THE_LEAD_AT)
    });
    for (reader, theirs) in &by_reader {
        if theirs.len() < COSTS_THE_LEAD_AT || state.readers.contains_key(*reader) {
            continue;
        }
        state
            .readers
            .insert((*reader).to_owned(), Value::from(look.now));
        due.push(Line::new(
            &look.who.lead,
            format!(
                "Cadence signal: {} heads wait on {reader} for a read, twenty minutes on or \
                 more: {}. Cheapest cure: a second reader for that zone, or the oldest handed to \
                 a free reader. Said once while three or more wait on it.",
                theirs.len(),
                theirs.join("; ")
            ),
        ));
    }
    due
}

/// A waiting head as a line names it: its change, sha, state, reader,
/// minutes and what it waits on.
fn head_named(row: &Row, age: i64) -> String {
    let on = match cell(row, "waits_on") {
        "" | "-" => String::new(),
        on => format!(", waits on {on}"),
    };
    let sha: String = cell(row, "sha").chars().take(8).collect();
    format!(
        "{} ({sha}) {} with {} {} min{on}",
        cell(row, "change"),
        cell(row, "state"),
        cell(row, "reader"),
        age / 60
    )
}

/// The lines of the waiting heads not yet said: each hub's own in one
/// line, and those whose hub is no session under the lead in one line
/// to the table's keeper.
fn hubs_heads(look: &Look, waiting: &[(&Row, i64)], state: &mut State) -> Vec<Line> {
    // The first cut kept a head by its sha and state, so one it said
    // is known by either.
    let said = |heads: &BTreeMap<String, Value>, row: &Row| {
        let sha = cell(row, "sha");
        heads.contains_key(sha) || heads.contains_key(&format!("{sha}:{}", cell(row, "state")))
    };
    state.heads.retain(|kept, _| {
        let sha = kept.split(':').next().unwrap_or(kept.as_str());
        waiting.iter().any(|(row, _)| cell(row, "sha") == sha)
    });
    let keeper = look.who.keepers.get("heads").map(String::as_str);
    let mut by_hub: BTreeMap<&str, Vec<String>> = BTreeMap::new();
    let mut hubless: Vec<String> = Vec::new();
    for &(row, age) in waiting {
        if said(&state.heads, row) {
            continue;
        }
        let hub = cell(row, "hub");
        let theirs = if look.under(hub) {
            by_hub.entry(hub).or_default()
        } else if keeper.is_some() {
            &mut hubless
        } else {
            // Nobody to tell: left unsaid, for when its hub runs.
            continue;
        };
        theirs.push(head_named(row, age));
        state
            .heads
            .insert(cell(row, "sha").to_owned(), Value::from(look.now));
    }
    let readers = look.who.keeper("heads", "the readers' hub");
    let mut due: Vec<Line> = by_hub
        .iter()
        .map(|(hub, theirs)| {
            Line::new(
                hub,
                format!(
                    "Cadence signal: {} of your heads wait on a read twenty minutes on: {}. \
                     Cheapest cure: go on with work that doesn't stand on the ruling, or ask \
                     {readers} for a free reader. Said once for each.",
                    theirs.len(),
                    theirs.join("; ")
                ),
            )
        })
        .collect();
    if let Some(keeper) = keeper.filter(|_| !hubless.is_empty()) {
        due.push(Line::new(
            keeper,
            format!(
                "Cadence signal: {} heads wait on a read twenty minutes on, and the hub the \
                 table names for each is no session under {}: {}. Cheapest cure: a free reader \
                 for each, or its writer told. Said once for each.",
                hubless.len(),
                look.who.lead,
                hubless.join("; ")
            ),
        ));
    }
    due
}

/// What is due of the changes sharing files: each set of three or more
/// ready to land and joined by shared files, said once to the lead of
/// them all, and again only when a change joins it, since a landing
/// out of it leaves the rest a set already said. The record names no
/// writer, so a pair alone is said to no one; its lists are as its
/// keeper first read them, which the line says.
fn shares(look: &Look, rows: &[Row], state: &mut State) -> Vec<Line> {
    let mut joined: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    let mut paths: BTreeMap<(&str, &str), &str> = BTreeMap::new();
    for row in rows {
        if cell(row, "a_state") != "ready" || cell(row, "b_state") != "ready" {
            continue;
        }
        let (one, other) = (cell(row, "a"), cell(row, "b"));
        joined.entry(one).or_default().insert(other);
        joined.entry(other).or_default().insert(one);
        paths.insert((one.min(other), one.max(other)), cell(row, "shared_paths"));
    }
    let sets = joined_sets(&joined);
    state
        .shares
        .retain(|change, _| sets.iter().any(|set| set.contains(&change.as_str())));
    let keeper = look.who.keeper("shares", "the keeper of those lists");
    let mut due = Vec::new();
    for set in &sets {
        if set.iter().all(|change| state.shares.contains_key(*change)) {
            continue;
        }
        for change in set {
            state
                .shares
                .entry((*change).to_owned())
                .or_insert_with(|| Value::from(look.now));
        }
        let pairs: Vec<String> = paths
            .iter()
            .filter(|((one, other), _)| set.contains(one) && set.contains(other))
            .take(PAIRS_AT_MOST)
            .map(|((one, other), shared)| format!("{one} with {other} ({shared} paths)"))
            .collect();
        due.push(Line::new(
            &look.who.lead,
            format!(
                "Cadence signal: {} changes ready to land share files with one another, by lists \
                 as they were first read: {}. Each landing sends the rest to a rebase. Cheapest \
                 cure: one landing order for them, said by {keeper}, before the first merges. \
                 Said once for this set.",
                set.len(),
                pairs.join("; ")
            ),
        ));
    }
    due
}

/// The sets of three or more changes joined to one another, through
/// any number of pairs, each set in order.
fn joined_sets<'a>(joined: &BTreeMap<&'a str, BTreeSet<&'a str>>) -> Vec<BTreeSet<&'a str>> {
    let mut seen: BTreeSet<&str> = BTreeSet::new();
    let mut sets = Vec::new();
    for start in joined.keys() {
        if seen.contains(start) {
            continue;
        }
        let mut members: BTreeSet<&str> = BTreeSet::new();
        let mut reach = vec![*start];
        while let Some(change) = reach.pop() {
            if members.insert(change) {
                let next = joined.get(change).into_iter().flatten();
                reach.extend(next.filter(|other| !members.contains(*other)));
            }
        }
        seen.extend(members.iter().copied());
        if members.len() >= COSTS_THE_LEAD_AT {
            sets.push(members);
        }
    }
    sets
}
