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
//! stands; it shows its first twelve whatever they do. `lens/heaviest`
//! is the same by what each holds of its machine: the one keeping the
//! most processors busy first, then by the memory it holds, each saying
//! both. The holds are read only while something that shows them is
//! watched, so the lens asks for them as it's made.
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

/// Whether `holder` is named by just these parts.
fn is(holder: &[String], parts: &[&str]) -> bool {
    holder.iter().map(String::as_str).eq(parts.iter().copied())
}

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
            [only] if only == "heaviest" => Some(Self::Held),
            _ => None,
        }
    }

    /// What `cell` has of this figure: how much, as the lens orders by
    /// it and then by what breaks a tie, and what its row says of it
    /// after how it stands. None where nothing reads it: what it spent
    /// where its row says none ([`cell_row::spent`]), and what it
    /// holds where no reading is of it.
    fn figure(self, realm: &Realm, cell: &Cell) -> Option<((f64, u64), Vec<Value>)> {
        let inputs = realm.inputs;
        match self {
            Self::Spent => {
                // The money every row ends with, held longer here, where
                // the lens is ordered by it.
                let (dollars, mut said) = cell_row::spent(realm, cell)?;
                said["keep"] = json!(3);
                Some(((dollars, 0), vec![said]))
            }
            Self::Held => {
                let hold = realm.hold(cell)?;
                let words = &inputs.words;
                let cores = words.places.figure(hold.cores);
                let cores = words.footprint.fill("cores", &[("count", &cores)]);
                let memory = words.places.bytes(hold.memory);
                let said = vec![
                    json!({"said": cores, "keep": 3}),
                    json!({"said": memory, "keep": 1}),
                ];
                Some(((hold.cores, hold.memory), said))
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
    if By::of(holder).is_some() {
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
        let much = |cell: &Cell| by.figure(realm, cell).map_or((-1.0, 0), |(much, _)| much);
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
mod tests {
    use std::sync::Arc;
    use std::time::Instant;

    use serde_json::{Value, json};

    use crate::contract;
    use crate::holds::Wanted;
    use crate::measured::Told;
    use crate::standing::Standing;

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

    /// The contract's one session to reopen is in a folder every machine
    /// has, `/tmp`, since whether it's there is asked of the disk. This
    /// one's folder is nowhere, and the node still holds its session,
    /// ended.
    #[test]
    fn one_to_reopen_whose_folder_is_gone_warns_and_is_listed_once() {
        let mut inputs = contract::inputs();
        let lost = json!({"id": "s-oldc01", "cwd": "/nonexistent/charts",
            "title": "Old Charts", "address": "OLDC01"});
        let waiting = inputs
            .restore
            .as_mut()
            .map(|restore| &mut restore["sessions"]);
        waiting
            .and_then(Value::as_array_mut)
            .expect("the realm's sessions to reopen")
            .push(lost);
        let made = contract::made_of(&inputs, "lens/standing/ended", &[]);
        let said =
            |key: &str, field: &str| made.get(key).map(|record| record["row"][field].clone());
        assert_eq!(
            said("row:lens/standing/ended:reopen:s-oldc01", "hue"),
            Some(json!("alert")),
            "one whose folder is gone wears the alert"
        );
        assert_eq!(
            said("row:lens/standing/ended:reopen:s-moor01", "hue"),
            Some(json!("muted")),
            "and one whose folder is there doesn't"
        );
        assert!(
            !made.contains_key("row:lens/standing/ended:cell:OLDC01"),
            "a session to reopen that the node holds ended is listed once, to reopen"
        );
        assert_eq!(
            made["head:lens/standing/ended"]["head"]["said"], "2 to reopen",
            "and counted once"
        );
        assert_eq!(
            said("row:lens/standing/ended:act:reopen-all", "side"),
            Some(json!([{"said": "1 of 2", "keep": 2},
                {"said": "1 folder gone", "keep": 3, "hue": "alert"}])),
            "Reopen Them All says how many it can reopen and why not the rest"
        );
        let forget = |id: &str| {
            let acts = said(&format!("row:lens/standing/ended:reopen:{id}"), "acts");
            acts.map(|acts| acts[0].clone())
        };
        assert_eq!(
            forget("s-oldc01"),
            Some(
                json!({"key": "verb:agents:to-reopen:forget", "costly": false,
                "ask": {"ask": "forget", "session": "s-oldc01"}})
            ),
            "forgetting one that can't be reopened costs nothing, so it asks nothing first"
        );
        assert_eq!(
            forget("s-moor01"),
            Some(json!({"key": "verb:agents:to-reopen:forget",
                "ask": {"ask": "forget", "session": "s-moor01"}})),
            "while forgetting one that can be still asks, as its word says it does"
        );
    }

    #[test]
    fn a_cell_in_line_says_its_place_where_another_says_it_is_moving() {
        let made = contract::made("lens/standing/moving", &[]);
        let said = |address: &str| {
            let row = &made[&format!("row:lens/standing/moving:cell:{address}")]["row"];
            (row["side"][0].clone(), row["held"]["standing"].clone())
        };
        assert_eq!(
            said("LAMP02"),
            (json!({"said": "2nd in line", "keep": 2}), json!("moving")),
            "one waiting its turn in the machine's queue says where it stands in it"
        );
        assert_eq!(
            said("TIDE01"),
            (json!({"said": "moving", "keep": 2}), json!("moving")),
            "and one at work says it is moving"
        );
    }

    #[test]
    fn a_cell_in_line_that_needs_him_or_says_no_place_keeps_its_standings_word() {
        let first = |inputs: &crate::inputs::Inputs, place: &str| {
            let made = contract::made_of(inputs, place, &[]);
            made[&format!("row:{place}:cell:LAMP02")]["row"]["side"][0]["said"].clone()
        };
        let asks = contract::inputs_but(|realm| {
            realm["session"]["s-lamp02"]["presence"]["wants"] = json!({"kind": "question",
                "prompt": "which lamp?", "since": "2026-12-14T11:59:00.000Z"});
        });
        assert_eq!(
            first(&asks, &crate::cells_place::lens(Standing::Needs)),
            "needs you",
            "one that needs him says so, though its job waits in line"
        );
        let unplaced = contract::inputs_but(|realm| {
            for job in realm["job"].as_object_mut().into_iter().flatten() {
                if job.1["owner"]["session"] == "s-lamp02" {
                    job.1.as_object_mut().map(|job| job.remove("place"));
                }
            }
        });
        assert_eq!(
            first(&unplaced, &crate::cells_place::lens(Standing::Moving)),
            "moving",
            "a waiting job that says no place gives no place in line to say"
        );
        // A waiting job that says 0 beside one that says a place.
        let beside = contract::inputs_but(|realm| {
            realm["job"]["j-beacon"]["place"] = json!(5);
            realm["job"]["a-first"] = json!({"state": "waiting", "place": 0,
                "owner": {"session": "s-lamp02"}});
        });
        assert_eq!(
            first(&beside, &crate::cells_place::lens(Standing::Moving)),
            "5th in line",
            "a place of 0 is none, and the nearest place another says is said"
        );
        let queue = |inputs: &crate::inputs::Inputs| {
            let page = contract::made_of(inputs, "cell/LAMP02", &[]);
            page["row:cell/LAMP02:queue"]["row"]["side"][0]["said"].clone()
        };
        assert_eq!(
            (queue(&contract::inputs()), queue(&unplaced)),
            (json!("2nd in line"), json!("none")),
            "its page says the place its job says, and none where it says none"
        );
    }

    #[test]
    fn a_cell_past_four_fifths_of_its_context_says_how_full_first() {
        let nearly = json!({"context": {"used": 900_000, "limit": 1_000_000}});
        let inputs = contract::inputs_but(|realm| {
            for session in ["s-lamp01", "s-oldc01", "s-dory01"] {
                realm["session"][session]["presence"]["usage"] = nearly.clone();
            }
        });
        let side = |stands: Standing, address: &str| {
            let place = crate::cells_place::lens(stands);
            let made = contract::made_of(&inputs, &place, &[]);
            made[&format!("row:{place}:cell:{address}")]["row"]["side"].clone()
        };
        let quiet = side(Standing::Quiet, "KELP01");
        assert_eq!(
            (&quiet[0], &quiet[1]["said"]),
            (
                &json!({"said": "84% full", "keep": 4, "hue": "warning"}),
                &json!("answered")
            ),
            "how full leads, at the highest keep, ahead of an answer unread"
        );
        let needs = side(Standing::Needs, "LAMP01");
        assert_eq!(
            (&needs[0]["said"], &needs[1]["said"]),
            (&json!("90% full"), &json!("needs you")),
            "of one that needs him too, whose row wears its standing's ink"
        );
        assert_eq!(
            (
                &side(Standing::Ended, "OLDC01")[0]["said"],
                &side(Standing::Unreachable, "DORY01")[0]["said"]
            ),
            (&json!("ended"), &json!("out of reach")),
            "one ended or out of reach says none"
        );
        assert_eq!(
            side(Standing::Quiet, "SKIF01")[0]["said"],
            "quiet",
            "nor does one with room left"
        );
    }

    #[test]
    fn a_cells_row_ends_with_what_it_spent_today_where_spend_watch_says_so() {
        // A row's whole side, so a case that says none holds every item of
        // it and not only that no amount is among them.
        let side = |inputs: &crate::inputs::Inputs, place: &str, address: &str| {
            let made = contract::made_of(inputs, place, &[]);
            let side = &made[&format!("row:{place}:cell:{address}")]["row"]["side"];
            side.as_array().cloned().unwrap_or_default()
        };
        let inputs = contract::inputs_but(|realm| {
            let over = &mut realm["spend"]["sessionsOver"];
            over["s-oldc01"] = over["s-tide01"].clone();
            over["s-skif01"] = json!({"today": {"dollars": 0.004, "said": ""}});
        });
        // The same realm with spend-watch saying nothing at all.
        let bare = contract::inputs_but(|realm| realm["spend"] = Value::Null);
        let moving = crate::cells_place::lens(Standing::Moving);
        let (quiet, ended) = (
            crate::cells_place::lens(Standing::Quiet),
            crate::cells_place::lens(Standing::Ended),
        );
        let last = json!({"said": "$7.88", "keep": 1});
        let mut with = side(&bare, &moving, "TIDE01");
        with.push(last);
        assert_eq!(
            side(&inputs, &moving, "TIDE01"),
            with,
            "spend-watch's own figure, last on the side at the lowest keep"
        );
        for (place, address) in [(&quiet, "SKIF01"), (&quiet, "VOID01"), (&ended, "OLDC01")] {
            assert_eq!(
                side(&inputs, place, address),
                side(&bare, place, address),
                "none of a day under a cent, of one the watch says nothing of, or of one ended"
            );
        }
        let amounts = |side: &[Value]| {
            let money =
                |item: &&Value| item["said"].as_str().is_some_and(|said| said.contains('$'));
            side.iter().filter(money).cloned().collect::<Vec<_>>()
        };
        let costly = side(&inputs, "lens/costliest", "TIDE01");
        assert_eq!(
            (amounts(&costly), costly.last()),
            (
                vec![json!({"said": "$7.88", "keep": 3})],
                Some(&json!({"said": "$7.88", "keep": 3}))
            ),
            "the costliest lens says it once, held longer"
        );
        // The memory before it is at the lowest keep a row says, and the
        // shell gives way the earlier of two alike, so the money says one
        // under it to go first there too.
        let heavy = side(&inputs, "lens/heaviest", "TIDE01");
        let ends: Vec<_> = heavy
            .iter()
            .rev()
            .take(2)
            .map(|item| &item["keep"])
            .collect();
        assert_eq!(
            (amounts(&heavy), ends),
            (
                vec![json!({"said": "$7.88", "keep": 0})],
                vec![&json!(0), &json!(1)]
            ),
            "the heaviest after what it holds, and the first to give way still"
        );
        let mut shared = contract::inputs();
        shared.sharing = true;
        assert_eq!(
            side(&shared, &moving, "TIDE01"),
            side(&bare, &moving, "TIDE01"),
            "and no amount while the screen is shared"
        );
        // A watch that says only each session's day, as an older one
        // does, is read as the cell's page reads it.
        let older = contract::inputs_but(|realm| {
            realm["spend"]["sessionsOver"] = Value::Null;
        });
        assert_eq!(
            amounts(&side(&older, &moving, "TIDE01")),
            vec![json!({"said": "$7.88", "keep": 1})],
            "by the day's own word where the watch says no spans"
        );
    }

    #[test]
    fn an_ended_cell_says_when_it_closed_and_where_it_ran() {
        let inputs = contract::inputs_but(|realm| {
            let ended = &mut realm["session"]["s-oldc01"];
            ended["at"] = json!("2026-12-14T11:00:00.000Z");
            ended["presence"]["repo"] = json!("joel/charts");
        });
        let made = contract::made_of(&inputs, "lens/standing/ended", &[]);
        let row = &made["row:lens/standing/ended:cell:OLDC01"]["row"];
        assert_eq!(
            (&row["side"], &row["note"]),
            (
                &json!([{"said": "ended", "keep": 2},
                    {"as": "moment", "at": 1_797_246_000_000_i64}]),
                &json!([{"said": "harbour \u{b7} joel/charts"}])
            ),
            "when its record says it closed, as a moment, and its machine and repository"
        );
    }

    #[test]
    fn an_ended_cell_that_went_by_a_live_ones_address_answered_nothing() {
        let inputs = contract::inputs_but(|realm| {
            let mut twin = realm["session"]["s-oldc01"].clone();
            twin["presence"]["addresses"] = json!(["KELP01"]);
            twin["presence"]["session"] = json!("s-oldk01");
            realm["session"]["s-oldk01"] = twin;
        });
        let made = contract::made_of(&inputs, "lens/standing/ended", &[]);
        let row = &made["row:lens/standing/ended:cell:KELP01"]["row"];
        assert_eq!(
            row["side"][0]["said"], "ended",
            "the unread answer is the live cell's, and the ended one's row says none: {row}"
        );
        let live = &contract::made_of(&inputs, "cells", &[])["row:cells:cell:KELP01"]["row"];
        assert_eq!(
            live["side"][1]["said"], "answered",
            "while the live one still says it answered, after how full it is"
        );
        // The same of a talk still on its way to the live one.
        let inputs = contract::inputs_but(|realm| {
            let mut twin = realm["session"]["s-oldc01"].clone();
            twin["presence"]["addresses"] = json!(["KELP01"]);
            twin["presence"]["session"] = json!("s-oldk01");
            realm["session"]["s-oldk01"] = twin;
            let lines = &mut realm["talk"]["KELP01/talk-1797249000000"]["lines"];
            lines.as_array_mut().expect("the talk's lines").truncate(1);
        });
        let made = contract::made_of(&inputs, "lens/standing/ended", &[]);
        let row = &made["row:lens/standing/ended:cell:KELP01"]["row"];
        let live = &contract::made_of(&inputs, "cells", &[])["row:cells:cell:KELP01"]["row"];
        assert_eq!(
            (&row["side"][0]["said"], &live["side"][1]["said"]),
            (&json!("ended"), &json!("delivered")),
            "how far his talk has come is the live cell's to say, never the ended one's"
        );
    }

    #[test]
    fn the_costliest_come_first_as_the_contract_writes_them() {
        contract::holds("lens/costliest", &[]);
    }

    #[test]
    fn the_heaviest_come_first_as_the_contract_writes_them() {
        contract::holds("lens/heaviest", &[]);
    }

    /// The holds are read only while a maker says a place shows one,
    /// so a place that shows them and stops saying so would show them
    /// as they last stood, with nothing to say they had gone stale.
    #[test]
    fn the_holds_are_asked_for_by_the_heaviest_and_a_cells_page_alone() {
        let mut inputs = contract::inputs();
        let mut asks = |place: &str| {
            let wanted = Arc::new(Wanted::default());
            inputs
                .measured
                .hear(Told::Reads(Arc::clone(&wanted)), Instant::now());
            let made = contract::made_of(&inputs, place, &[]);
            assert!(!made.is_empty(), "{place} is made");
            wanted.wanted_at(Instant::now())
        };
        for place in ["lens/costliest", "lens/standing/moving", "cells"] {
            assert!(!asks(place), "{place} shows no hold, and asked for them");
        }
        for place in ["lens/heaviest", "lens/heaviest/rest", "cell/TIDE01"] {
            assert!(asks(place), "{place} shows a hold, and didn't ask for them");
        }
    }
}
