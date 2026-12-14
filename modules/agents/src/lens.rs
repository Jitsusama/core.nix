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

use serde_json::{Value, json};

use crate::cell_row;
use crate::cells_place::step;
use crate::ready::{self, Made};
use crate::realm::{Cell, Realm};
use crate::standing::Standing;
use crate::tally::Tally;

/// The first part of every lens's name.
pub const PLACE: &str = "lens";

/// The part that names a lens's fold.
const REST: &str = "rest";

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

/// The row that counts the cells a lens doesn't show, a step in to them.
fn fold(place: &str, folded: &[&Cell], realm: &Realm) -> Value {
    let words = &realm.inputs.words;
    let tally = Tally::of(folded.iter().copied());
    json!({
        "key": ready::key(place, REST),
        "place": place,
        "kind": "fold",
        "name": words.names.word("at-rest"),
        "depth": 0,
        "side": tally.each(&words.agents),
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
        Some((last, holder)) if last == REST && holder.len() == 2 => (holder, true),
        _ => (rest, false),
    };
    let mut cells = held(realm, holder)?;
    cell_row::in_order(&mut cells, realm.now_ms);
    let parts: Vec<&str> = std::iter::once(PLACE)
        .chain(rest.iter().map(String::as_str))
        .collect();
    let place = ready::named(&parts);
    let (listed, folded) = cells.split_at(shown(&cells));
    let of = if folds { folded } else { listed };
    let most = if folds { REST_MOST } else { SHOWN_MOST };
    let mut rows: Vec<Value> = of
        .iter()
        .take(most)
        .map(|cell| cell_row::row(realm, cell, &place, None))
        .collect();
    if folds && of.len() > most {
        rows.push(more(&place, of.len() - most, realm));
    } else if !folds && !folded.is_empty() {
        rows.push(fold(&place, folded, realm));
    }
    let tally = Tally::of(if folds { folded } else { &cells[..] }.iter().copied());
    let words = &realm.inputs.words.agents;
    let head = json!({"said": Tally::said(&tally.side(words)), "graph": tally.strip()});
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
}
