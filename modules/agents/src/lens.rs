//! The place `lens/<holder>`: one list of cells, for whatever holds them
//! (a standing, a network, a machine) in the one order every list of
//! cells keeps. Every list of cells the mycelium's places step in to is
//! one of these, so a count, a network's cells and a machine's cells read
//! and fold alike.
//!
//! A lens shows the cells awake (needing Joel, stuck, paused, moving),
//! twelve at the most, and counts every other by how it stands in one
//! fold row: At Rest, or where it folds cells awake past the twelfth,
//! how many more, in the role of the worst of them. One with no cell
//! awake shows its first twelve. The
//! fold never holds its rows under it, where they'd ride every answer:
//! it steps in to `lens/<holder>/rest`, a place of its own made only
//! once stepped in to, which lists fifty at the most and then says how
//! many more there are to find by typing.
//!
//! `lens/costliest` holds every cell that hasn't ended, the one that
//! spent the most today first, each saying what it spent after how it
//! stands; it shows its first twelve whatever they do. A cell the
//! spend watch says nothing of is ordered among the rest by the floor
//! its own harness counts, which its row says as one, "about $6.42+"
//! (`cell_row.rs`'s `spent`). `lens/heaviest`
//! is the same by what each uses of its machine: the one keeping the
//! most processors busy first, then by the memory it holds, each saying
//! both as its page's Footprint does (`cell_uses.rs`), the unread mark
//! where its figure can't be said yet, and in words that nothing counts
//! it where it has none. What each uses is asked of its node only while
//! something that shows it is watched, so the lens asks as it's made.
//!
//! `lens/budget/<name>` holds the cells that draw on one budget, as
//! spend-watch's budgets say which each session draws on, costliest
//! first as `lens/costliest` is: a budget's Draws On It.
//!
//! The lens of the ended leads with the sessions there are to reopen,
//! which no record of the node's holds any more, each holding what it
//! is reopened from, and ahead of them with one row for reopening them
//! all. Reopening opens a window, which the shell does, so Reopen is its
//! act to put first and Reopen Them All its act to do; what the daemon
//! does of them, Forget It and Not Now, each row asks.

use std::collections::HashSet;

use ready_rows::time::{self, Form};
use serde_json::{Value, json};

use crate::cell_row;
use crate::cell_uses;
use crate::cells_place::step;
use crate::clock;
use crate::ready::{self, Made};
use crate::realm::{Cell, Realm};
use crate::standing::Standing;
use crate::tally::Tally;

/// The first part of every lens's name.
pub const PLACE: &str = "lens";

/// The part that names a lens's fold.
const REST: &str = "rest";

/// The lens of every live cell ordered by what each uses of its
/// machine: `lens/heaviest`.
const HEAVIEST: &str = "heaviest";

/// Whether the place `name` is that lens or its fold: the lists whose
/// rows say what a cell uses, of cells on other machines too.
#[must_use]
pub fn shows_uses(name: &str) -> bool {
    let parts = ready::parts(name);
    let parts: Vec<&str> = parts.iter().map(String::as_str).collect();
    matches!(
        parts.as_slice(),
        [PLACE, HEAVIEST] | [PLACE, HEAVIEST, REST]
    )
}

/// The kind of holder a budget is: `lens/budget/<name>`.
const BUDGET: &str = "budget";

/// Whether `holder` is named by just these parts.
fn is(holder: &[String], parts: &[&str]) -> bool {
    holder.iter().map(String::as_str).eq(parts.iter().copied())
}

/// How much a cell of whom nothing is read has of a figure, as a lens
/// orders by it: less than any that is read.
const UNREAD: (f64, u64) = (-1.0, 0);

/// A figure of a cell's own that a lens of every live cell orders by.
#[derive(Clone, Copy)]
enum By {
    /// What it spent today (`lens/costliest`).
    Spent,
    /// What it holds of its machine (`lens/heaviest`).
    Held,
}

impl By {
    /// The figure the lens `holder` names orders by, where it names one.
    fn of(holder: &[String]) -> Option<Self> {
        match holder {
            [only] if only == "costliest" => Some(Self::Spent),
            [only] if only == HEAVIEST => Some(Self::Held),
            [kind, _] if kind == BUDGET => Some(Self::Spent),
            _ => None,
        }
    }

    /// What `cell` has of this figure: how much, as the lens orders by
    /// it and then by what breaks a tie, and what its row says of it
    /// after how it stands. None where nothing reads it: what it spent
    /// where its row says none ([`cell_row::spent`]), which is the
    /// watch's figure or the floor its own harness counts. What it uses is
    /// always said, and where no reading says how much it comes last.
    fn figure(self, realm: &Realm, cell: &Cell) -> Option<((f64, u64), Vec<Value>)> {
        match self {
            Self::Spent => {
                // The money every row ends with, held longer here, where
                // the lens is ordered by it.
                let (dollars, mut said) = cell_row::spent(realm, cell)?;
                said["keep"] = json!(3);
                Some(((dollars, 0), vec![said]))
            }
            Self::Held => {
                let worded = cell_uses::worded(realm, cell);
                // The processor is kept longest, then the memory, as
                // one figure alone is.
                let keeps = [3, 1].into_iter().skip(2 - worded.side.len().min(2));
                let said = worded.side.iter().zip(keeps);
                let said = said.map(|(said, keep)| json!({"said": said, "keep": keep}));
                Some((worded.much.unwrap_or(UNREAD), said.collect()))
            }
        }
    }
}

/// A cell's row in a lens: as every list says it, and where the lens
/// orders by a figure, that after how it stands and ahead of what the
/// cell spent today, which a row ends with. Where the figure is that
/// money, it stands in the row's own place and is said once.
fn listed(realm: &Realm, cell: &Cell, place: &str, by: Option<By>) -> Value {
    let mut row = cell_row::row(realm, cell, place, None);
    let figure = by.and_then(|by| by.figure(realm, cell));
    if let (Some((_, said)), Some(side)) = (figure, row["side"].as_array_mut()) {
        let spent = cell_row::spent(realm, cell).and_then(|_| side.pop());
        side.extend(said);
        // What the cell holds ends at the lowest keep a row says, and the
        // shell gives way the earlier of two alike: the money says one
        // under it, so it is still the first to go.
        if let Some(mut spent) = spent.filter(|_| matches!(by, Some(By::Held))) {
            spent["keep"] = json!(0);
            side.push(spent);
        }
    }
    row
}

/// How many cells a lens shows before its fold, and how many its fold's
/// own place lists.
pub const SHOWN_MOST: usize = 12;
pub const REST_MOST: usize = 50;

/// The cells a holder holds, by the parts that name it; none where they
/// name no kind of holder. A network's and a machine's are those that
/// haven't ended, which a list of what runs there never shows; only the
/// lens of the ended lists them.
fn held<'r, 'a>(realm: &'r Realm<'a>, holder: &[String]) -> Option<Vec<&'r Cell<'a>>> {
    let [kind, name] = holder else {
        return By::of(holder).map(|_| realm.live().collect());
    };
    match kind.as_str() {
        // The budget each session draws on is spend-watch's to say, by
        // the session's whole id; one it names no budget of draws on
        // none that is known, and is in no budget's list. With no
        // such book there is no such place: an empty list would say
        // nothing draws on it.
        BUDGET => {
            let draws = realm
                .inputs
                .budgets
                .as_ref()?
                .get("sessions")?
                .as_object()?;
            let drawing = |cell: &&Cell| {
                draws.get(cell.session.id()).and_then(Value::as_str) == Some(name.as_str())
            };
            Some(realm.live().filter(drawing).collect())
        }
        "standing" => {
            let stands = Standing::of_id(name)?;
            Some(realm.standing(stands).collect())
        }
        "machine" => Some(
            realm
                .live()
                .filter(|cell| cell.session.machine() == name)
                .collect(),
        ),
        "network" => {
            let named = realm
                .inputs
                .networks
                .records()
                .find(|(_, network)| network["name"] == name.as_str());
            let addresses = named.and_then(|(_, network)| network["cells"].as_array());
            Some(
                addresses
                    .into_iter()
                    .flatten()
                    .filter_map(Value::as_str)
                    .filter_map(|address| realm.cell(address))
                    .filter(|cell| cell.stands.lives())
                    .collect(),
            )
        }
        _ => None,
    }
}

/// How many of `cells`, in the one order, a lens shows: those awake, or
/// with none awake the first of them, twelve at the most either way.
fn shown(cells: &[&Cell]) -> usize {
    let awake = cells.iter().filter(|cell| !cell.stands.rests()).count();
    let most = if awake == 0 { cells.len() } else { awake };
    most.min(SHOWN_MOST)
}

/// The sessions there are to reopen, which the lens of the ended lists
/// ahead of its cells, and what Reopen Them All says where some can't
/// be reopened; none for any other lens.
fn waiting(realm: &Realm, holder: &[String]) -> (Vec<Value>, Vec<Value>) {
    if !is(holder, &["standing", Standing::Ended.id()]) {
        return (Vec::new(), Vec::new());
    }
    // Beside the sessions to reopen comes the record of their place,
    // which words how many can be reopened and how many folders are
    // gone where any is (reopen.rs's `worded`).
    let (offered, place): (Vec<Value>, Vec<Value>) = (realm.inputs.reopens())
        .into_iter()
        .partition(|record| record["kind"] == "reopen");
    let cant =
        place
            .into_iter()
            .find_map(|mut record| match record["toReopen"]["allItems"].take() {
                Value::Array(items) if !items.is_empty() => Some(items),
                _ => None,
            });
    (offered, cant.unwrap_or_default())
}

/// How many wait to be reopened, as a side says it.
fn to_reopen(count: usize, realm: &Realm) -> Value {
    let words = &realm.inputs.words.cells;
    json!({"said": words.fill("toReopen", &[("count", &count.to_string())])})
}

/// The row that leads the ended while any wait to be reopened: Reopen
/// Them All, which says how many it reopens, or where some can't be
/// (`cant`) how many can and why not the rest, as today's row does:
/// «1 of 2 · 1 folder gone». Reopening opens windows,
/// so the row serves no act of the daemon's and holds which act it is;
/// the shell does it from the records to reopen served beside.
fn reopen_all(place: &str, count: usize, cant: Vec<Value>, realm: &Realm) -> Value {
    const ALL: &str = "verb:agents:to-reopen:all";
    let words = &realm.inputs.words;
    let said = if count == 1 {
        words.to_reopen.word("one").to_owned()
    } else {
        (words.to_reopen).fill("many", &[("count", &count.to_string())])
    };
    let side = if cant.is_empty() {
        vec![json!({"said": said})]
    } else {
        cant
    };
    json!({
        "key": ready::key(place, "act:reopen-all"),
        "place": place,
        "kind": "act",
        "name": words.places.name(ALL),
        "depth": 0,
        "side": side,
        "glyph": words.places.glyph(ALL),
        "hue": "action",
        "acts": [],
        "held": {"act": ALL, "count": count},
    })
}

/// The row of a session to reopen, `record` as reopen.rs offers and
/// words it: named as its row there, its note the way it came, its side
/// where it reopens and, for one whose window shut, when. It holds the
/// record it's reopened from, for the shell's Reopen; Forget It is the
/// daemon's on any of them, and Not Now on the last boot's, which it
/// puts off together.
fn reopen(place: &str, record: &Value, realm: &Realm) -> Value {
    let (said, session) = (&record["row"], &record["session"]);
    let text = |field: &str| session[field].as_str().unwrap_or("");
    let lost = clock::ms_of(&said["lost"]).map(|at| time::at(at, Form::Ago));
    let side: Vec<Value> = std::iter::once(json!({"said": said["side"], "keep": 2}))
        .chain(lost)
        .collect();
    let put_off = (record["way"] == "boot")
        .then(|| json!({"key": "verb:agents:to-reopen:notNow", "ask": {"ask": "put-off"}}));
    let mut forget = json!({"key": "verb:agents:to-reopen:forget",
        "ask": {"ask": "forget", "session": text("id")}});
    // Forgetting one whose folder is gone costs nothing, since it can't
    // be reopened anyway, so it is served as asking nothing first, as
    // today's row of it does, though the act's word says it is costly.
    if said["gone"] == true {
        forget["costly"] = json!(false);
    }
    let acts: Vec<Value> = std::iter::once(forget).chain(put_off).collect();
    let mut from = record.clone();
    for served in ["key", "kind", "order", "row"] {
        if let Some(fields) = from.as_object_mut() {
            fields.remove(served);
        }
    }
    json!({
        "key": ready::key(place, &format!("reopen:{}", text("id"))),
        "place": place,
        "kind": "cell",
        "name": said["name"],
        "depth": 0,
        "note": [{"said": said["note"]}],
        "side": side,
        "glyph": realm.inputs.words.part_glyphs.word("cells"),
        "hue": if said["gone"] == true { "alert" } else { "muted" },
        "acts": acts,
        "held": {
            "address": text("address"),
            "session": text("id"),
            "machine": text("machine"),
            "standing": Standing::Ended.id(),
            "favourite": realm.desk.is_favourite(text("address")),
            "reopen": from,
        },
    })
}

/// The row that counts what a lens doesn't show, a step in to it: its
/// cells by how they stand and, ahead of them, `reopens` more to reopen.
fn fold(place: &str, reopens: usize, folded: &[&Cell], realm: &Realm) -> Value {
    let words = &realm.inputs.words;
    let tally = Tally::of(folded.iter().copied());
    let side: Vec<Value> = (reopens > 0)
        .then(|| to_reopen(reopens, realm))
        .into_iter()
        .chain(tally.each(&words.agents))
        .collect();
    // A lens of many awake folds some that aren't at rest, and the row
    // that stands for those says how many more there are, in the role
    // of the worst of them, never that they rest.
    let worst = folded.iter().map(|cell| cell.stands).min();
    let awake = worst.filter(|stands| !stands.rests());
    let name = match awake {
        Some(_) => {
            let count = (folded.len() + reopens).to_string();
            words.agents.fill("moreCount", &[("count", &count)])
        }
        None => words.names.word("at-rest").to_owned(),
    };
    json!({
        "key": ready::key(place, REST),
        "place": place,
        "kind": "fold",
        "name": name,
        "depth": 0,
        "side": side,
        "graph": tally.strip(),
        "glyph": words.part_glyphs.word("cells"),
        "hue": awake.map_or("muted", |stands| stands.hue().unwrap_or("program")),
        "acts": [step(&format!("{place}/{REST}"))],
    })
}

/// The last row of a fold's place where it holds more than it lists: how
/// many more, to be found by typing. It does nothing itself.
fn more(place: &str, beyond: usize, realm: &Realm) -> Value {
    let words = &realm.inputs.words;
    json!({
        "key": ready::key(place, "more"),
        "place": place,
        "kind": "heading",
        "name": words.cells.fill("toFind", &[("count", &beyond.to_string())]),
        "depth": 0,
        "hue": "muted",
        "acts": [],
    })
}

/// A lens's rows and headline, or its fold's.
pub fn made(realm: &Realm, rest: &[String]) -> Option<Made> {
    let (holder, folds) = match rest.split_last() {
        Some((last, holder)) if last == REST && (holder.len() == 2 || By::of(holder).is_some()) => {
            (holder, true)
        }
        _ => (rest, false),
    };
    let mut cells = held(realm, holder)?;
    let (waiting, cant) = waiting(realm, holder);
    // One to reopen that the node still holds a record of is listed once.
    let reopening: HashSet<&str> = waiting
        .iter()
        .filter_map(|record| record["session"]["id"].as_str())
        .collect();
    cells.retain(|cell| !reopening.contains(cell.session.id()));
    cell_row::in_order(&mut cells, realm);
    let by = By::of(holder);
    if let Some(by) = by {
        if matches!(by, By::Held) {
            realm.inputs.measured.wants_holds();
        }
        // Those with the same, and those of whom nothing is read, who
        // come last, keep the one order among themselves.
        let much = |cell: &Cell| by.figure(realm, cell).map_or(UNREAD, |(much, _)| much);
        let mut each: Vec<_> = cells.iter().map(|cell| (much(cell), *cell)).collect();
        each.sort_by(|(one, _), (other, _)| other.0.total_cmp(&one.0).then(other.1.cmp(&one.1)));
        cells = each.into_iter().map(|(_, cell)| cell).collect();
    }
    let parts: Vec<&str> = std::iter::once(PLACE)
        .chain(rest.iter().map(String::as_str))
        .collect();
    let place = ready::named(&parts);
    let (first, later) = waiting.split_at(waiting.len().min(SHOWN_MOST));
    let awake = by.map_or_else(|| shown(&cells), |_| cells.len());
    let (led, folded) = cells.split_at(awake.min(SHOWN_MOST - first.len()));
    let (reopens, of) = if folds { (later, folded) } else { (first, led) };
    let most = if folds { REST_MOST } else { SHOWN_MOST };
    let mut after = !reopens.is_empty();
    let of_cells = of.iter().map(|cell| {
        let mut row = listed(realm, cell, &place, by);
        // The first cell after those to reopen stands apart from them.
        if std::mem::take(&mut after) {
            row["gap"] = json!(true);
        }
        row
    });
    let all =
        (!folds && !waiting.is_empty()).then(|| reopen_all(&place, waiting.len(), cant, realm));
    let listed = reopens
        .iter()
        .map(|record| reopen(&place, record, realm))
        .chain(of_cells)
        .take(most);
    let mut rows: Vec<Value> = all.into_iter().chain(listed).collect();
    let here = reopens.len() + of.len();
    if folds && here > most {
        rows.push(more(&place, here - most, realm));
    } else if !folds && here < waiting.len() + cells.len() {
        rows.push(fold(&place, later.len(), folded, realm));
    }
    let tally = Tally::of(if folds { folded } else { &cells[..] }.iter().copied());
    let words = &realm.inputs.words.agents;
    // Those to reopen, then the cells; of no cell nothing is said beside
    // those to reopen, and none where there are neither.
    let to_reopen = (!reopens.is_empty())
        .then(|| to_reopen(if folds { later } else { &waiting[..] }.len(), realm));
    let counted = (tally.all() > 0 || to_reopen.is_none()).then(|| tally.side(words));
    let side: Vec<Value> = (to_reopen.into_iter())
        .chain(counted.into_iter().flatten())
        .collect();
    let head = json!({"said": Tally::said(&side), "graph": tally.strip()});
    Some(Made {
        rows,
        beside: vec![ready::head(&place, &head)],
    })
}

#[cfg(test)]
#[path = "lens_tests.rs"]
mod tests;
