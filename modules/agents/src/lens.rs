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
//!
//! Any lens takes a filter and an order, named after its holder
//! (`lens/<holder>/filter/<words>/sort/<order>`, `lens_asked.rs`): the
//! cells its holder holds that are on everything the words name, in
//! the order asked, which shows its first twelve whatever they do, as
//! a lens of a figure does, each row saying the figure it is ordered
//! by. Such a lens leads with one row saying what it is filtered and
//! ordered by and how many of its cells it holds, which says so in
//! words where it holds none. A filter is of cells, so the sessions to
//! reopen, which are none, are left out of the ended filtered. Every
//! lens's headline says what Tab offers after `:filter` and `:sort`.

use std::cmp::Ordering;
use std::collections::HashSet;

use ready_rows::time::{self, Form};
use serde_json::{Value, json};

use crate::cell_row;
use crate::cell_spend;
use crate::cell_uses;
use crate::cells_place::step;
use crate::clock;
use crate::figures;
use crate::lens_asked::{self, Asked, Figure, Narrowed, Order, REST, Values};
use crate::ready::{self, Made};
use crate::realm::{Cell, Realm};
use crate::standing::Standing;
use crate::tally::Tally;

/// The first part of every lens's name.
pub const PLACE: &str = "lens";

/// The lens of every live cell ordered by what each uses of its
/// machine: `lens/heaviest`.
const HEAVIEST: &str = "heaviest";

/// Whether the place `name` is that lens or its fold, filtered or not:
/// the lists whose rows say what a cell uses, of cells on other
/// machines too. Asked for in another order, its rows say that
/// order's figure and nothing of what a cell uses.
#[must_use]
pub fn shows_uses(name: &str) -> bool {
    let parts = ready::parts(name);
    let Some((PLACE, rest)) = parts
        .split_first()
        .map(|(first, rest)| (first.as_str(), rest))
    else {
        return false;
    };
    Asked::of(rest).is_some_and(|asked| is(asked.holder, &[HEAVIEST]) && asked.order.is_none())
}

/// The kind of holder a budget is: `lens/budget/<name>`.
const BUDGET: &str = "budget";

/// Whether `holder` is named by just these parts.
fn is(holder: &[String], parts: &[&str]) -> bool {
    holder.iter().map(String::as_str).eq(parts.iter().copied())
}

/// How much a cell has of a figure, as a lens orders by it and then by
/// what breaks a tie; none where its row says the figure in words that
/// give nothing to order by.
type Much = Option<(f64, u64)>;

/// A figure of a cell's own that a lens orders by.
#[derive(Clone, Copy)]
enum By {
    /// What it spent today (`lens/costliest`, `sort/spend`).
    Spent,
    /// What it holds of its machine (`lens/heaviest`).
    Held,
    /// How full its context is (`sort/context`).
    Full,
    /// When it began (`sort/age`).
    Began,
    /// When its last turn ended (`sort/turn`).
    Turned,
}

/// A moment as a row says it after its standing: how long ago, in
/// `words`, which hold `{time}`.
fn moment(at: i64, words: &str) -> Vec<Value> {
    let mut said = time::said(at, Form::Ago, words);
    said["keep"] = json!(3);
    vec![said]
}

impl By {
    /// The figure an order asked for is by.
    fn asked(order: Order) -> Self {
        match order.by {
            Figure::Spend => Self::Spent,
            Figure::Context => Self::Full,
            Figure::Age => Self::Began,
            Figure::Turn => Self::Turned,
        }
    }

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
    /// it, and what its row says of it after how it stands. None where
    /// nothing reads it: what it spent where its row says none
    /// ([`cell_row::spent`]), which is the watch's figure or the floor
    /// its own harness counts, and an amount of nothing, which the
    /// day's book says in words alone, is no amount to order by. What
    /// it uses is always said, and where no reading says how much it
    /// comes after those one does. How full it is only of a cell whose
    /// row may say so, and not again on a row that leads with it.
    fn figure(self, realm: &Realm, cell: &Cell) -> Option<(Much, Vec<Value>)> {
        let words = &realm.inputs.words;
        let presence = cell.session.presence();
        let at = |said: Option<&Value>| {
            let at = said.and_then(clock::ms_of)?;
            Some(at.min(realm.now_ms))
        };
        // A moment is ordered by its whole milliseconds, which is what
        // breaks a tie between two amounts alike.
        let latest = |at: i64| Some((0.0, u64::try_from(at).unwrap_or(0)));
        match self {
            Self::Spent => {
                // The money every row ends with, held longer here, where
                // the lens is ordered by it.
                let (dollars, mut said) = cell_row::spent(realm, cell)?;
                said["keep"] = json!(3);
                Some(((dollars > 0.0).then_some((dollars, 0)), vec![said]))
            }
            Self::Held => {
                let worded = cell_uses::worded(realm, cell);
                // The processor is kept longest, then the memory, as
                // one figure alone is.
                let keeps = [3, 1].into_iter().skip(2 - worded.side.len().min(2));
                let said = worded.side.iter().zip(keeps);
                let said = said.map(|(said, keep)| json!({"said": said, "keep": keep}));
                Some((worded.much, said.collect()))
            }
            Self::Full => {
                if matches!(cell.stands, Standing::Ended | Standing::Unreachable) {
                    return None;
                }
                let usage = presence.and_then(|presence| presence.get("usage"));
                let share = figures::fullness(usage);
                let leads = !figures::full(usage, &words.agents).is_empty();
                let said = words.agents.fill("full", &[("share", &share.to_string())]);
                let said = (!leads).then(|| json!({"said": said, "keep": 3}));
                (share > 0.0).then(|| (Some((share, 0)), said.into_iter().collect()))
            }
            Self::Began => {
                let began = at(presence.map(cell_spend::began))?;
                Some((latest(began), moment(began, words.cells.word("begun"))))
            }
            Self::Turned => {
                let last = presence.and_then(|presence| presence.pointer("/usage/turns/last/at"));
                let last = at(last)?;
                Some((latest(last), moment(last, words.cells.word("lastTurn"))))
            }
        }
    }

    /// Which of two cells comes first by how much each has of the
    /// figure: those with an amount, the most first or `turned` the
    /// least, then those that say it in words alone, then those of
    /// whom nothing is read. Those alike keep the order they came in.
    fn first(one: Option<Much>, other: Option<Much>, turned: bool) -> Ordering {
        let tier = |has: Option<Much>| match has {
            Some(Some(_)) => 0,
            Some(None) => 1,
            None => 2,
        };
        let amounts = match (one.flatten(), other.flatten()) {
            (Some(one), Some(other)) => {
                let most = other.0.total_cmp(&one.0).then(other.1.cmp(&one.1));
                if turned { most.reverse() } else { most }
            }
            _ => Ordering::Equal,
        };
        tier(one).cmp(&tier(other)).then(amounts)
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
        match (by, spent) {
            (Some(By::Spent), _) | (_, None) => {}
            // What the cell holds ends at the lowest keep a row says, and
            // the shell gives way the earlier of two alike: the money says
            // one under it, so it is still the first to go.
            (Some(By::Held), Some(mut spent)) => {
                spent["keep"] = json!(0);
                side.push(spent);
            }
            (_, Some(spent)) => side.push(spent),
        }
    }
    row
}

/// The row a lens asked for a filter or an order leads with: what it is
/// filtered by, as each word's thing is called, and ordered by, and at
/// its right how many of its holder's `all` cells it holds. A word that
/// names nothing is said so in its place, and a lens that holds none
/// says none of how many, so it is never an empty place.
fn asked_row(place: &str, asked: &Asked, narrowed: &Narrowed, all: usize, realm: &Realm) -> Value {
    let words = &realm.inputs.words.cells;
    let unknown = narrowed.unknown.as_deref();
    let unknown = unknown.map(|word| words.fill("filterUnknown", &[("word", word)]));
    let filtered = unknown.into_iter().chain(narrowed.names.iter().cloned());
    let ordered = asked.order.map(|order| order.said(words));
    let name: Vec<String> = filtered.chain(ordered).collect();
    let all = all.to_string();
    let side = match narrowed.kept.len() {
        0 => words.fill("noneOf", &[("all", &all)]),
        held => words.fill("heldOf", &[("held", &held.to_string()), ("all", &all)]),
    };
    json!({
        "key": ready::key(place, "asked"),
        "place": place,
        "kind": "heading",
        "name": name.join(" \u{b7} "),
        "depth": 0,
        "side": [{"said": side}],
        "hue": "muted",
        "acts": [],
    })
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
    let asked = Asked::of(rest)?;
    let (holder, folds) = (asked.holder, asked.folds);
    let mut cells = held(realm, holder)?;
    let (waiting, cant) = if asked.filter.is_empty() {
        waiting(realm, holder)
    } else {
        (Vec::new(), Vec::new())
    };
    // One to reopen that the node still holds a record of is listed once.
    let reopening: HashSet<&str> = waiting
        .iter()
        .filter_map(|record| record["session"]["id"].as_str())
        .collect();
    cells.retain(|cell| !reopening.contains(cell.session.id()));
    let all = cells.len();
    // What a word names is read of the whole realm, so only by a lens
    // that is filtered or whose headline offers what to filter by.
    let values = (!folds || !asked.filter.is_empty()).then(|| Values::of(realm));
    let narrowed = values
        .as_ref()
        .map(|values| values.narrowed(&asked.filter, cells.clone()));
    if let Some(narrowed) = &narrowed {
        cells.clone_from(&narrowed.kept);
    }
    cell_row::in_order(&mut cells, realm);
    let by = asked.order.map(By::asked).or_else(|| By::of(holder));
    if let Some(by) = by {
        if matches!(by, By::Held) {
            realm.inputs.measured.wants_holds();
        }
        // Those with the same, and those of whom nothing is read, who
        // come last, keep the one order among themselves.
        let turned = asked.order.is_some_and(|order| order.turned);
        let much = |cell: &Cell| by.figure(realm, cell).map(|(much, _)| much);
        let mut each: Vec<_> = cells.iter().map(|cell| (much(cell), *cell)).collect();
        each.sort_by(|(one, _), (other, _)| By::first(*one, *other, turned));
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
    let reopen_all =
        (!folds && !waiting.is_empty()).then(|| reopen_all(&place, waiting.len(), cant, realm));
    let leads = narrowed.as_ref().filter(|_| !folds && !asked.plain());
    let leads = leads.map(|narrowed| asked_row(&place, &asked, narrowed, all, realm));
    let listed = reopens
        .iter()
        .map(|record| reopen(&place, record, realm))
        .chain(of_cells)
        .take(most);
    let mut rows: Vec<Value> = leads.into_iter().chain(reopen_all).chain(listed).collect();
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
    let mut head = json!({"said": Tally::said(&side), "graph": tally.strip()});
    // What Tab offers after `:filter` and `:sort` is the lens's to say,
    // and its fold's commands read it from the lens above.
    if let (false, Some(values), Some(narrowed)) = (folds, &values, &narrowed) {
        head["filters"] = values.offers(narrowed);
        head["sorts"] = lens_asked::sorts(&realm.inputs.words.cells);
    }
    Some(Made {
        rows,
        beside: vec![ready::head(&place, &head)],
    })
}

#[cfg(test)]
#[path = "lens_tests.rs"]
mod tests;
