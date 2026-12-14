//! The place `lens/<holder>`: one list of cells, for whatever holds them
//! (a standing, a network, a machine) in the one order every list of
//! cells keeps. Every list of cells the mycelium's places step in to is
//! one of these, so a count, a network's cells and a machine's cells read
//! and fold alike.
//!
//! A lens shows the cells awake (needing Joel, stuck, paused, moving),
//! twelve at the most, and counts every other by how it stands in one
//! fold row, At Rest. One with no cell awake shows its first twelve. The
//! fold never holds its rows under it, where they'd ride every answer:
//! it steps in to `lens/<holder>/rest`, a place of its own made only
//! once stepped in to, which lists fifty at the most and then says how
//! many more there are to find by typing.
//!
//! `lens/costliest` holds every cell that hasn't ended, the one that
//! spent the most today first, each saying what it spent after how it
//! stands; it shows its first twelve whatever they do.
//!
//! The lens of the ended leads with the sessions there are to reopen,
//! which no record of the node's holds any more, each holding what it
//! is reopened from. Reopening opens a window, which the shell does, so
//! Reopen is its act to put first; what the daemon does of them, Forget
//! It and Not Now, each row asks.

use std::collections::HashSet;

use ready_rows::time::{self, Form};
use serde_json::{Value, json};

use crate::cell_row;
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

/// The lens of every live cell by what it spent today.
const COSTLIEST: &str = "costliest";

/// Whether `holder` is named by just these parts.
fn is(holder: &[String], parts: &[&str]) -> bool {
    holder.iter().map(String::as_str).eq(parts.iter().copied())
}

/// What `cell` spent today as spend-watch says it, in dollars and as
/// it's said; none where the watch says none of it, and none while the
/// screen is shared, when no amount is served.
fn spent<'a>(realm: &Realm<'a>, cell: &Cell) -> Option<(f64, &'a str)> {
    let inputs = realm.inputs;
    let watch = inputs.spend.as_ref().filter(|_| !inputs.sharing)?;
    let today = &watch["sessionsOver"][cell.session.id()]["today"];
    Some((today["dollars"].as_f64()?, today["said"].as_str()?))
}

/// A cell's row in a lens: as every list says it, and where the lens
/// orders by what was spent, that after how it stands.
fn listed(realm: &Realm, cell: &Cell, place: &str, costly: bool) -> Value {
    let mut row = cell_row::row(realm, cell, place, None);
    if let (true, Some((_, said)), Some(side)) =
        (costly, spent(realm, cell), row["side"].as_array_mut())
    {
        side.push(json!({"said": said, "keep": 3}));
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
    if is(holder, &[COSTLIEST]) {
        return Some(realm.live().collect());
    }
    let [kind, name] = holder else {
        return None;
    };
    match kind.as_str() {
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
/// ahead of its cells; none for any other lens.
fn waiting(realm: &Realm, holder: &[String]) -> Vec<Value> {
    if !is(holder, &["standing", Standing::Ended.id()]) {
        return Vec::new();
    }
    let mut offered = realm.inputs.reopens();
    // Beside the sessions to reopen comes the record of their place.
    offered.retain(|record| record["kind"] == "reopen");
    offered
}

/// How many wait to be reopened, as a side says it.
fn to_reopen(count: usize, realm: &Realm) -> Value {
    let words = &realm.inputs.words.cells;
    json!({"said": words.fill("toReopen", &[("count", &count.to_string())])})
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
    let acts: Vec<Value> = std::iter::once(json!({"key": "verb:agents:to-reopen:forget",
            "ask": {"ask": "forget", "session": text("id")}}))
    .chain(put_off)
    .collect();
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
    json!({
        "key": ready::key(place, REST),
        "place": place,
        "kind": "fold",
        "name": words.names.word("at-rest"),
        "depth": 0,
        "side": side,
        "graph": tally.strip(),
        "glyph": words.part_glyphs.word("cells"),
        "hue": "muted",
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
        Some((last, holder)) if last == REST && (holder.len() == 2 || is(holder, &[COSTLIEST])) => {
            (holder, true)
        }
        _ => (rest, false),
    };
    let mut cells = held(realm, holder)?;
    let waiting = waiting(realm, holder);
    // One to reopen that the node still holds a record of is listed once.
    let reopening: HashSet<&str> = waiting
        .iter()
        .filter_map(|record| record["session"]["id"].as_str())
        .collect();
    cells.retain(|cell| !reopening.contains(cell.session.id()));
    cell_row::in_order(&mut cells, realm.now_ms);
    let costly = is(holder, &[COSTLIEST]);
    if costly {
        // Those that spent the same, and those of whom nothing is read,
        // who come last, keep the one order among themselves.
        let cost = |cell: &Cell| spent(realm, cell).map_or(-1.0, |(dollars, _)| dollars);
        cells.sort_by(|one, other| cost(other).total_cmp(&cost(one)));
    }
    let parts: Vec<&str> = std::iter::once(PLACE)
        .chain(rest.iter().map(String::as_str))
        .collect();
    let place = ready::named(&parts);
    let (first, later) = waiting.split_at(waiting.len().min(SHOWN_MOST));
    let awake = if costly { cells.len() } else { shown(&cells) };
    let (led, folded) = cells.split_at(awake.min(SHOWN_MOST - first.len()));
    let (reopens, of) = if folds { (later, folded) } else { (first, led) };
    let most = if folds { REST_MOST } else { SHOWN_MOST };
    let mut after = !reopens.is_empty();
    let of_cells = of.iter().map(|cell| {
        let mut row = listed(realm, cell, &place, costly);
        // The first cell after those to reopen stands apart from them.
        if std::mem::take(&mut after) {
            row["gap"] = json!(true);
        }
        row
    });
    let mut rows: Vec<Value> = reopens
        .iter()
        .map(|record| reopen(&place, record, realm))
        .chain(of_cells)
        .take(most)
        .collect();
    let here = reopens.len() + of.len();
    if folds && here > most {
        rows.push(more(&place, here - most, realm));
    } else if !folds && here < waiting.len() + cells.len() {
        rows.push(fold(&place, later.len(), folded, realm));
    }
    let tally = Tally::of(if folds { folded } else { &cells[..] }.iter().copied());
    let words = &realm.inputs.words.agents;
    let side: Vec<Value> = (!reopens.is_empty())
        .then(|| to_reopen(if folds { later } else { &waiting[..] }.len(), realm))
        .into_iter()
        .chain(tally.side(words))
        .collect();
    let head = json!({"said": Tally::said(&side), "graph": tally.strip()});
    Some(Made {
        rows,
        beside: vec![ready::head(&place, &head)],
    })
}

#[cfg(test)]
mod tests {
    use crate::contract;

    #[test]
    fn each_lens_is_made_as_the_contract_writes_it() {
        contract::holds("lens/standing/moving", &[]);
        contract::holds("lens/network/repo.kelp", &[]);
        contract::holds("lens/machine/heron", &[]);
    }

    #[test]
    fn the_ended_lead_with_those_to_reopen_as_the_contract_writes_them() {
        contract::holds("lens/standing/ended", &[]);
    }

    #[test]
    fn the_costliest_come_first_as_the_contract_writes_them() {
        contract::holds("lens/costliest", &[]);
    }
}
