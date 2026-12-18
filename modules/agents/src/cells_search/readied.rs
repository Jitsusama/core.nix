//! What Cells' search keeps between asks: each cell's three texts made
//! ready to match, and each closed orchestrator's name, for as long as
//! what they are made of reads as it did.
//!
//! A search made every cell's texts and readied each at every letter
//! typed. At 472 cells that was 9 ms of the 16 an ask that finds
//! nothing took (a profile of a running daemon, 2026-12-17), so no
//! letter's answer came within the 8 ms its list waits and every letter
//! was listed twice. A cell's texts are made of its own record, the
//! short name the harness lists it by, its quest's title and the name
//! its machine is said as. Kept by the record's key, they are made
//! again only once that record moved (daemon-serve's
//! `Held::moved_at`) or any of those names reads otherwise; a
//! closed orchestrator's, once its name does. What is found, and in
//! what order, is as a search keeping nothing finds it.

use std::collections::HashMap;

use ready_rows::fuzzy::{Item, Typed};
use serde_json::Value;

use super::{Found, Hit, closed_named, found_by, listed};
use crate::realm::Realm;

/// A cell's texts made ready, and what they were made of.
struct Ready {
    /// What its record's `moved_at` read as they were made.
    moved: u64,
    /// The short name the harness listed it by, or "".
    short: String,
    /// Its quest's title, which a title kept here may stand in for.
    title: String,
    /// What its machine was called, which its node may rename.
    called: String,
    /// What it is found by, the nearest to its name first.
    by: [Item; 3],
    /// The last ask that read it, so one of a cell long gone is let go.
    asked: u64,
}

/// How many more than are read a keep holds before those unread go.
const SPARE: usize = 64;

/// What searches keep between them.
#[derive(Default)]
pub struct Readied {
    /// Each cell's texts, by its record's key.
    cells: HashMap<String, Ready>,
    /// Each closed orchestrator's name and that name made ready, by
    /// its address.
    closed: HashMap<String, (String, Item)>,
    /// How many asks have read it.
    asks: u64,
    /// How many cells and names were made ready, which only a case
    /// counts.
    #[cfg(test)]
    made: usize,
}

/// The tier `by` is found at by `typed`, and how well.
fn scored(by: &[Item; 3], typed: &Typed) -> Option<(usize, i32)> {
    by.iter()
        .enumerate()
        .find_map(|(tier, item)| Some((tier, item.score(typed)?)))
}

/// The short name the harness lists each orchestrator by, by its
/// address: the first listed, as `Inputs::listed` finds it, read once a
/// search rather than once a cell.
fn shorts<'a>(realm: &'a Realm) -> HashMap<&'a str, &'a str> {
    let listed = listed(realm.inputs);
    let mut shorts = HashMap::with_capacity(listed.len());
    for one in listed {
        if let Some(address) = one.get("address").and_then(Value::as_str) {
            let short = one.get("short").and_then(Value::as_str).unwrap_or("");
            shorts.entry(address).or_insert(short);
        }
    }
    shorts
}

impl Readied {
    /// The cells `typed` finds, each with the tier it is found at and
    /// how well, in the realm's one order of cells.
    pub(super) fn cells_found<'a>(&mut self, realm: &'a Realm, typed: &Typed) -> Vec<Hit<'a>> {
        self.asks += 1;
        let shorts = shorts(realm);
        let held = &realm.inputs.sessions;
        let cells = realm.cells();
        let mut found = Vec::new();
        for cell in cells {
            let session = cell.session;
            let short = shorts.get(session.address()).copied().unwrap_or("");
            let called = realm.goes_by(session.machine());
            let key = session.0.get("key").and_then(Value::as_str);
            let Some((key, moved)) = key.and_then(|key| Some((key, held.moved_at(key)?))) else {
                // One no watch holds by a key is made ready each time.
                let by = found_by(cell, (short, called)).map(|text| Item::of(&text));
                #[cfg(test)]
                {
                    self.made += 1;
                }
                if let Some((tier, score)) = scored(&by, typed) {
                    found.push((tier, score, Found::Cell(cell)));
                }
                continue;
            };
            let title = session.quest_title();
            let stands = self.cells.get(key).is_some_and(|ready| {
                ready.moved == moved
                    && ready.short == short
                    && ready.title == title
                    && ready.called == called
            });
            if !stands {
                let ready = Ready {
                    moved,
                    short: short.to_owned(),
                    title: title.into_owned(),
                    called: called.to_owned(),
                    by: found_by(cell, (short, called)).map(|text| Item::of(&text)),
                    asked: self.asks,
                };
                self.cells.insert(key.to_owned(), ready);
                #[cfg(test)]
                {
                    self.made += 1;
                }
            }
            if let Some(ready) = self.cells.get_mut(key) {
                ready.asked = self.asks;
                if let Some((tier, score)) = scored(&ready.by, typed) {
                    found.push((tier, score, Found::Cell(cell)));
                }
            }
        }
        if self.cells.len() > cells.len() * 2 + SPARE {
            let asks = self.asks;
            self.cells.retain(|_, ready| ready.asked == asks);
        }
        found
    }

    /// How well `typed` finds the closed orchestrator `one`, by its name
    /// and its title (`closed_named`), that name made ready once for as
    /// long as it reads the same.
    pub(super) fn closed_scored(&mut self, one: &Value, typed: &Typed) -> Option<i32> {
        let named = closed_named(one);
        let address = one["address"].as_str().unwrap_or("");
        if let Some((was, item)) = self.closed.get(address)
            && *was == named
        {
            return item.score(typed);
        }
        let item = Item::of(&named);
        let score = item.score(typed);
        self.closed.insert(address.to_owned(), (named, item));
        #[cfg(test)]
        {
            self.made += 1;
        }
        score
    }

    /// Lets go every closed orchestrator's name once far more are kept
    /// than the `listed` the harness now lists.
    pub(super) fn closed_within(&mut self, listed: usize) {
        if self.closed.len() > listed * 2 + SPARE {
            self.closed.clear();
        }
    }

    /// How many cells and names were made ready so far.
    #[cfg(test)]
    pub fn made(&self) -> usize {
        self.made
    }
}

#[cfg(test)]
mod tests {
    use std::sync::{Mutex, PoisonError};

    use serde_json::{Value, json};

    use super::Readied;
    use crate::cells_search::{answer, answer_keeping};
    use crate::contract;
    use crate::inputs::Inputs;
    use crate::realm::Realm;
    use crate::session::Session;

    /// What typing `words` finds of `inputs` with `readied` kept, as an
    /// answer whole.
    fn found(inputs: &Inputs, readied: &Mutex<Readied>, words: &str) -> Value {
        let asked = json!({"ask": "search", "place": "cells", "words": words});
        inputs.knowing(0, |known| {
            let realm = Realm::of(inputs, known, contract::now_ms());
            answer_keeping(&realm, &asked, readied)
        })
    }

    /// How many cells and names `readied` has made ready.
    fn made(readied: &Mutex<Readied>) -> usize {
        readied
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .made()
    }

    /// The record of the cell at `address`, as `inputs` hold it.
    fn record(inputs: &Inputs, address: &str) -> Value {
        (inputs.sessions.records())
            .find(|(_, one)| Session(one).address() == address)
            .map(|(_, one)| one.clone())
            .expect("the contract holds that cell")
    }

    #[test]
    fn a_second_letter_makes_no_cell_ready_again() {
        let inputs = contract::inputs();
        let readied = Mutex::new(Readied::default());
        let first = found(&inputs, &readied, "r");
        let once = made(&readied);
        assert!(once > 0, "the first letter made no cell ready");
        let second = found(&inputs, &readied, "re");
        assert_eq!(
            made(&readied),
            once,
            "a second letter made a cell or a name ready again"
        );
        assert!(
            first["found"].as_u64() >= second["found"].as_u64(),
            "a letter more found more: {first} then {second}"
        );
    }

    #[test]
    fn what_is_kept_finds_as_a_search_keeping_nothing() {
        let inputs = contract::inputs();
        let readied = Mutex::new(Readied::default());
        for words in [
            "r", "reef", "lamp", "slip", "tern", "oldc", "kelp", "zzz", "re ef",
        ] {
            let asked = json!({"ask": "search", "place": "cells", "words": words});
            let fresh = inputs.knowing(0, |known| {
                answer(&Realm::of(&inputs, known, contract::now_ms()), &asked)
            });
            assert_eq!(
                found(&inputs, &readied, words),
                fresh,
                "{words:?} found otherwise from what was kept"
            );
        }
    }

    #[test]
    fn a_cell_whose_record_moved_is_found_by_what_it_says_now() {
        let mut inputs = contract::inputs();
        let readied = Mutex::new(Readied::default());
        assert_eq!(
            found(&inputs, &readied, "xebec")["found"],
            0,
            "no cell of the contract's says a xebec"
        );
        let once = made(&readied);
        let mut reef = record(&inputs, "REEF01");
        reef["presence"]["worksOn"] = json!("mends the xebec");
        let moved = inputs.sessions.took(&json!({"changed": [{
            "key": reef["key"], "presence": reef["presence"],
        }]}));
        assert_eq!(moved.changed.len(), 1, "the change moved its record");
        let now = found(&inputs, &readied, "xebec");
        assert_eq!(
            now["keys"],
            json!(["row:cells:cell:REEF01"]),
            "the cell that now works on one wasn't found by it: {now}"
        );
        assert_eq!(
            made(&readied),
            once + 1,
            "more than the one cell that moved was made ready again"
        );
    }

    #[test]
    fn a_cell_listed_by_another_short_name_is_found_by_it() {
        let mut inputs = contract::inputs();
        let readied = Mutex::new(Readied::default());
        assert_eq!(
            found(&inputs, &readied, "quillwort")["found"],
            0,
            "nothing of the contract's is named for a quillwort"
        );
        inputs.orchestrators = Some(json!({"orchestrators": [
            {"quest": "QEST-REEF01", "address": "REEF01", "title": "Reef", "short": "Quillwort"},
        ]}));
        let now = found(&inputs, &readied, "quillwort");
        assert_eq!(
            now["keys"][0], "row:cells:cell:REEF01",
            "a cell the harness now lists by that name wasn't found by it: {now}"
        );
        assert_eq!(
            now,
            found(&inputs, &Mutex::new(Readied::default()), "quillwort"),
            "it was found otherwise than by a search keeping nothing"
        );
    }

    // A cell kept ready was found by what its machine was called when
    // it was made so, and by no name its node gave the machine since.
    #[test]
    fn a_cell_whose_machine_is_called_otherwise_is_found_by_the_new_name() {
        let mut inputs = contract::inputs();
        let readied = Mutex::new(Readied::default());
        let kelp = "row:cells:cell:KELP01";
        assert_eq!(
            found(&inputs, &readied, "petrel")["keys"][0],
            kelp,
            "a cell on the machine its node calls petrel wasn't found by that"
        );
        let mut tern = inputs
            .measured
            .machines
            .records()
            .find_map(|(_, machine)| (machine["name"] == "tern").then(|| machine.clone()))
            .expect("the contract's tern");
        tern["declared"]["called"] = json!("fulmar");
        inputs.measured.machines.took(&json!({"changed": [tern]}));
        let now = found(&inputs, &readied, "fulmar");
        assert_eq!(
            now["keys"][0], kelp,
            "its machine called otherwise, it wasn't found by the new name: {now}"
        );
        assert_eq!(
            found(&inputs, &readied, "petrel")["found"],
            0,
            "and it was still found by the name its machine goes by no more"
        );
    }

    #[test]
    fn a_cell_gone_is_found_no_more_from_what_was_kept() {
        let mut inputs = contract::inputs();
        let readied = Mutex::new(Readied::default());
        found(&inputs, &readied, "r");
        let keys: Vec<Value> = (inputs.sessions.records())
            .map(|(key, _)| json!(key))
            .collect();
        inputs.sessions.took(&json!({ "gone": keys }));
        let now = found(&inputs, &readied, "r");
        assert_eq!(
            now,
            found(&inputs, &Mutex::new(Readied::default()), "r"),
            "with every cell gone, what was kept found otherwise than a search keeping nothing"
        );
        let cells = now["keys"].as_array().map_or(0, |keys| {
            let cell = |key: &&Value| key.as_str().is_some_and(|key| key.contains(":cell:"));
            keys.iter().filter(cell).count()
        });
        assert_eq!(cells, 0, "a cell gone was still found: {now}");
    }
}
