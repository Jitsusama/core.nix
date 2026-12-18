//! What a lens is asked for beyond whose cells it holds: the words Joel
//! typed after `:filter` and the order he typed after `:sort`, so one
//! cell is found among hundreds. A watch is asked for by its place's
//! name alone, so the two ride the lens's name as named parts after its
//! holder, ahead of `rest` where the place is the fold's:
//! `lens/<holder>/filter/<words>/sort/<order>`. Nothing is kept of
//! either: the lens named without them is the lens as it was.
//!
//! `filter` holds the words typed, a space between them, read in lower
//! case and each once whoever wrote the name. Each names one thing a
//! cell is on that exists now: a standing by its id, a machine by its
//! name, a repository as the mesh spells it, or a network by its short
//! name, or by its whole name where an earlier thing took the short
//! one. A thing whose word an earlier one took, as a network called
//! what a machine is, goes by its kind and that word, `network-harbour`,
//! so each word names one thing and each thing offered has a word that
//! keeps its cells. A cell is kept that is on every one of them. A
//! word that names nothing keeps no cell, and the lens says which
//! word.
//!
//! `sort` is `spend`, `context`, `age` or `turn`: the cell that spent
//! the most today first, the one whose context is fullest, the one
//! begun last, the one whose last turn ended last. A `!` after it
//! turns it round. A cell with no such figure comes after those with
//! one either way, in the one order, and is never ordered as nought.

use std::collections::{BTreeSet, HashMap};

use serde_json::{Value, json};

use crate::network_repository;
use crate::realm::{Cell, Realm};
use crate::said::Said;
use crate::standing::STANDINGS;
use crate::survey;

/// The parts of a lens's name that say what follows is its filter's
/// words, its order, and that the place is its fold's.
pub const FILTER: &str = "filter";
pub const SORT: &str = "sort";
pub const REST: &str = "rest";

/// The kinds of holder a lens names with two parts, its kind and its
/// name; any other holder is one part, a figure's name.
const NAMED: [&str; 4] = ["standing", "machine", "network", "budget"];

/// How many values a lens offers to filter by at the most, as no answer
/// holds more than fifty of anything.
pub const OFFERED_MOST: usize = 50;

/// A figure of a cell's own that `:sort` orders by.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Figure {
    Spend,
    Context,
    Age,
    Turn,
}

/// Each figure by the word typed for it, and the key of the words that
/// say which way it orders.
const FIGURES: [(&str, Figure, &str); 4] = [
    ("spend", Figure::Spend, "sortSpend"),
    ("context", Figure::Context, "sortContext"),
    ("age", Figure::Age, "sortAge"),
    ("turn", Figure::Turn, "sortTurn"),
];

/// An order asked for: the figure, and whether it is turned round.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Order {
    pub by: Figure,
    pub turned: bool,
}

impl Order {
    /// The order `word` names, a `!` after it turning it round; none
    /// for a word that names no figure.
    fn of(word: &str) -> Option<Self> {
        let (named, turned) = match word.strip_suffix('!') {
            Some(named) => (named, true),
            None => (word, false),
        };
        let (_, by, _) = FIGURES.into_iter().find(|(id, ..)| *id == named)?;
        Some(Self { by, turned })
    }

    /// Which way it orders, in Cells' words: "costliest first".
    pub fn said(self, words: &Said) -> String {
        let key = FIGURES
            .into_iter()
            .find(|(_, by, _)| *by == self.by)
            .map_or("", |(.., key)| key);
        if self.turned {
            words.word(&format!("{key}Turned")).to_owned()
        } else {
            words.word(key).to_owned()
        }
    }
}

/// The orders `:sort` takes, each with which way it orders, as Tab
/// offers them.
pub fn sorts(words: &Said) -> Value {
    FIGURES
        .into_iter()
        .map(|(id, _, key)| json!({"value": id, "note": words.word(key)}))
        .collect()
}

/// What the parts of a lens's name after `lens` ask for.
#[derive(Debug, PartialEq, Eq)]
pub struct Asked<'a> {
    /// What holds its cells.
    pub holder: &'a [String],
    /// The filter's words, in lower case; none for no filter.
    pub filter: Vec<String>,
    pub order: Option<Order>,
    /// Whether the place is its fold's.
    pub folds: bool,
}

impl<'a> Asked<'a> {
    /// What `rest` asks for; none where its parts name no lens, as a
    /// filter of no word, an order of no figure or a part unknown.
    pub fn of(rest: &'a [String]) -> Option<Self> {
        let named = rest
            .first()
            .is_some_and(|kind| NAMED.contains(&kind.as_str()));
        let (holder, mut tail) = rest.split_at_checked(if named { 2 } else { 1 })?;
        let mut filter = Vec::new();
        if let [part, words, after @ ..] = tail
            && part == FILTER
        {
            // A space alone parts them, as the name is written, and a
            // word twice is one word: the lens says each once, whoever
            // named the place.
            let typed = words.split(' ').filter(|word| !word.is_empty());
            for word in typed.map(str::to_lowercase) {
                if !filter.contains(&word) {
                    filter.push(word);
                }
            }
            if filter.is_empty() {
                return None;
            }
            tail = after;
        }
        let mut order = None;
        if let [part, word, after @ ..] = tail
            && part == SORT
        {
            order = Some(Order::of(word)?);
            tail = after;
        }
        let folds = match tail {
            [] => false,
            [last] if last == REST => true,
            _ => return None,
        };
        Some(Self {
            holder,
            filter,
            order,
            folds,
        })
    }

    /// Whether it asks for the lens as it is with neither.
    pub fn plain(&self) -> bool {
        self.filter.is_empty() && self.order.is_none()
    }
}

/// The kinds of thing a filter's word names, in the order a word is
/// read: one that names two is the earlier's.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Field {
    Standing,
    Machine,
    Repository,
    Network,
}

impl Field {
    /// Its name as an offer says which it fills.
    fn id(self) -> &'static str {
        match self {
            Self::Standing => "standing",
            Self::Machine => "machine",
            Self::Repository => "repository",
            Self::Network => "network",
        }
    }
}

/// One thing a filter can name: the word typed for it, none where
/// every word it could go by was taken, and its name as the lens says
/// it.
#[derive(Debug)]
struct Named {
    field: Field,
    word: String,
    name: String,
}

/// A name as one word of a filter: in lower case, each run of spaces
/// a hyphen.
fn worded(name: &str) -> String {
    name.split_whitespace()
        .collect::<Vec<_>>()
        .join("-")
        .to_lowercase()
}

/// What a network's row is called where it is listed, near enough for
/// a note beside its word: the title it was given, else its short name,
/// else its name.
fn called(network: &Value) -> &str {
    let text = |field: &str| network[field].as_str().filter(|said| !said.is_empty());
    let given = text("title_by").is_none_or(|by| by == "given");
    text("title")
        .filter(|_| given || network["shape"] == "ties")
        .or_else(|| text("short"))
        .unwrap_or_else(|| survey::name_of(network))
}

/// Everything a filter's word can name now, and which cells are on
/// each: the standings, and the machines, repositories and networks
/// the realm's cells are on.
pub struct Values<'r> {
    each: Vec<Named>,
    /// Each by the word typed for it, the first to take a word.
    by_word: HashMap<String, usize>,
    /// Each machine by its name in lower case.
    machines: HashMap<String, usize>,
    /// The repositories and networks a session is on, by pi's id of it:
    /// a set, since a session writes its own list of trees, and one of
    /// thousands searched at each would cost their square.
    on: HashMap<&'r str, BTreeSet<usize>>,
}

impl<'r> Values<'r> {
    /// Those of `realm`, read once for a lens.
    pub fn of(realm: &'r Realm) -> Self {
        let words = &realm.inputs.words.agents;
        let mut values = Self {
            each: Vec::new(),
            by_word: HashMap::new(),
            machines: HashMap::new(),
            on: HashMap::new(),
        };
        for stands in STANDINGS {
            values.add(
                Field::Standing,
                &[stands.id().to_owned()],
                words.word(stands.id()),
            );
        }
        for cell in realm.cells() {
            let machine = cell.session.machine();
            let word = worded(machine);
            if !word.is_empty() && !values.machines.contains_key(&word) {
                let at = values.add(Field::Machine, std::slice::from_ref(&word), machine);
                values.machines.insert(word, at);
            }
        }
        values.repositories(realm);
        values.networks(realm);
        values
    }

    /// Adds a value, answering where it is held. Its word is the first
    /// of `words` no earlier value took, else its kind and the first of
    /// them, as `network-harbour`, so no two values go by one word:
    /// offered under a word an earlier one took, a value said how many
    /// cells it would keep and the word kept the other's. Where that is
    /// taken too it has no word, and is neither offered nor named.
    fn add(&mut self, field: Field, words: &[String], name: &str) -> usize {
        let at = self.each.len();
        let by_kind = words.first().map(|word| format!("{}-{word}", field.id()));
        let free = |word: &&String| !word.is_empty() && !self.by_word.contains_key(*word);
        let word = words.iter().chain(&by_kind).find(free).cloned();
        if let Some(word) = &word {
            self.by_word.insert(word.clone(), at);
        }
        self.each.push(Named {
            field,
            word: word.unwrap_or_default(),
            name: name.to_owned(),
        });
        at
    }

    /// Says the session `id` is on the value at `at`, once.
    fn holds(&mut self, id: &'r str, at: usize) {
        self.on.entry(id).or_default().insert(at);
    }

    /// The repositories: each a repository's network names, which the
    /// node calls `repo.` and its spelling, holding its cells, and each
    /// a cell's tree is of, holding that cell, the two one where the
    /// mesh spells them alike. A network's name is spelled again here,
    /// so one the node wrote otherwise is still the word a tree of it
    /// gives and the word typed, which is read in lower case.
    fn repositories(&mut self, realm: &'r Realm) {
        let mut spelled: HashMap<String, usize> = HashMap::new();
        for (_, network) in realm.inputs.networks.records() {
            let name = survey::name_of(network);
            let Some(spelling) = network_repository::of_network(name) else {
                continue;
            };
            let spelling = network_repository::spelled(spelling);
            if spelling.is_empty() {
                continue;
            }
            let at = *spelled
                .entry(spelling.clone())
                .or_insert_with(|| self.add(Field::Repository, &[spelling], called(network)));
            for cell in members(realm, network) {
                self.holds(cell.session.id(), at);
            }
        }
        for cell in realm.cells() {
            let trees = cell.session.presence().map(|presence| &presence["trees"]);
            let trees = trees.and_then(Value::as_array).into_iter().flatten();
            for key in trees.filter_map(|tree| tree["repo"].as_str()) {
                let name = network_repository::named(key);
                let spelling = network_repository::spelled(name);
                if spelling.is_empty() {
                    continue;
                }
                let at = *spelled
                    .entry(spelling.clone())
                    .or_insert_with(|| self.add(Field::Repository, &[spelling], name));
                self.holds(cell.session.id(), at);
            }
        }
    }

    /// The networks of every other shape, each by its short name, or
    /// by its whole name where an earlier value took the short one.
    fn networks(&mut self, realm: &'r Realm) {
        for (_, network) in realm.inputs.networks.records() {
            let name = survey::name_of(network);
            if network_repository::of_network(name).is_some() {
                continue;
            }
            let short = network["short"].as_str().map(worded);
            let words: Vec<String> = short.into_iter().chain([worded(name)]).collect();
            let words: Vec<String> = words.into_iter().filter(|word| !word.is_empty()).collect();
            if words.is_empty() {
                continue;
            }
            let at = self.add(Field::Network, &words, called(network));
            for cell in members(realm, network) {
                self.holds(cell.session.id(), at);
            }
        }
    }

    /// Which values `cell` is on.
    fn says(&self, cell: &Cell) -> Vec<usize> {
        let stands = STANDINGS.iter().position(|stands| *stands == cell.stands);
        let machine = self.machines.get(&worded(cell.session.machine())).copied();
        let on = self.on.get(cell.session.id());
        stands
            .into_iter()
            .chain(machine)
            .chain(on.into_iter().flatten().copied())
            .collect()
    }

    /// `cells` narrowed to those on everything `words` name.
    pub fn narrowed<'c, 'a>(&self, words: &[String], cells: Vec<&'c Cell<'a>>) -> Narrowed<'c, 'a> {
        let chosen: Vec<usize> = words
            .iter()
            .filter_map(|word| self.by_word.get(word).copied())
            .collect();
        let unknown = words
            .iter()
            .find(|word| !self.by_word.contains_key(*word))
            .cloned();
        let kept = if unknown.is_some() {
            Vec::new()
        } else if chosen.is_empty() {
            cells
        } else {
            let on_all = |cell: &&Cell| {
                let says = self.says(cell);
                chosen.iter().all(|at| says.contains(at))
            };
            cells.into_iter().filter(on_all).collect()
        };
        let names = chosen.iter().map(|at| self.each[*at].name.clone());
        Narrowed {
            kept,
            names: names.collect(),
            unknown,
            chosen,
        }
    }

    /// What Tab offers after `:filter` in a lens narrowed so: each value
    /// not yet named that would keep some of its cells and not all of
    /// them, under the word that keeps them, with how many, the
    /// standings first in their order, then
    /// the machines, repositories and networks, of each the one on the
    /// most cells first, `OFFERED_MOST` at the most.
    pub fn offers(&self, narrowed: &Narrowed) -> Value {
        let mut counts = vec![0_usize; self.each.len()];
        for cell in &narrowed.kept {
            for at in self.says(cell) {
                counts[at] += 1;
            }
        }
        let all = narrowed.kept.len();
        let mut offered: Vec<usize> = (0..self.each.len())
            .filter(|at| counts[*at] > 0 && counts[*at] < all && !narrowed.chosen.contains(at))
            .filter(|at| !self.each[*at].word.is_empty())
            .collect();
        offered.sort_by(|one, other| {
            let (first, second) = (&self.each[*one], &self.each[*other]);
            let by_count = || match first.field {
                Field::Standing => std::cmp::Ordering::Equal,
                _ => counts[*other]
                    .cmp(&counts[*one])
                    .then(first.word.cmp(&second.word)),
            };
            first.field.cmp(&second.field).then_with(by_count)
        });
        offered
            .into_iter()
            .take(OFFERED_MOST)
            .map(|at| {
                let one = &self.each[at];
                json!({"value": one.word, "field": one.field.id(), "note": one.name,
                    "side": counts[at].to_string()})
            })
            .collect()
    }
}

/// The cells of `realm` the record `network` lists, by their addresses.
fn members<'r, 'a>(realm: &'r Realm<'a>, network: &Value) -> impl Iterator<Item = &'r Cell<'a>> {
    let addresses = network["cells"].as_array().into_iter().flatten();
    addresses
        .filter_map(Value::as_str)
        .filter_map(|address| realm.cell(address))
}

/// A lens's cells as a filter's words narrow them.
pub struct Narrowed<'c, 'a> {
    /// Those kept, in the order given.
    pub kept: Vec<&'c Cell<'a>>,
    /// What the words name, each as the lens says it, in the order typed.
    pub names: Vec<String>,
    /// The first word that names nothing, where one does.
    pub unknown: Option<String>,
    chosen: Vec<usize>,
}

#[cfg(test)]
#[path = "lens_asked_tests.rs"]
mod tests;
