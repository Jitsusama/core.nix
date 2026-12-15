//! The networks the realm's ties weave: cells that work with each other
//! now, grouped by how strongly they are tied, across whatever quests
//! they descend from. A quest's hypha says where work comes from; a
//! network of ties says who works on it together, so a person reads the
//! realm as its streams of work rather than as a tree of orchestrators.
//!
//! The cells are grouped as Louvain groups a graph: each cell moves to
//! the group it gains most by joining, measured against what its ties
//! would gain by chance, until none moves, and then each group is folded
//! into one cell and grouped again, until no group joins another. Every
//! weaving starts from each cell alone and reads nothing but the ties it
//! is given, taking the cells and groups in their names' order, so the
//! same ties weave the same networks whatever was woven before and on
//! whichever node. A network is named for the cell that carries the
//! most weight within it, so its name moves only when another cell
//! carries more of its talk, and no word a cell says of itself moves
//! it. A tie to a receptor, or to any name only a node speaks as
//! ([`fed_by`]), is passed over: a source that feeds two cells is no
//! talk between
//! them. `read` takes a network back from the
//! node's record of it.

mod named;

use std::collections::{BTreeMap, BTreeSet, HashMap};

use serde_json::Value;

use named::named;

/// The kind of a network of ties' records, as the node serves them.
pub const KIND: &str = "woven";

/// A network's cells, at the fewest.
const FEWEST: usize = 2;

/// How much of a cell's tie weight must run outside its network for it
/// to be a bridge: a third.
const BRIDGING: f64 = 1.0 / 3.0;

/// The most passes a weaving makes over the cells at one level, so a
/// graph whose cells trade places for ever still ends.
const MOST_PASSES: usize = 32;

/// What a gain must pass to move a cell, so a sum's rounding never does.
const NOTHING: f64 = 1e-12;

/// What a receptor's end of a tie opens with, as the node names one
/// of what was found, read here in any case. The node weaves of its
/// cells' talk and of the ties a carried cell brought, which hold no
/// such tie, so this keeps any other caller's weaving to the same
/// rule. The talk does hold what a feeding says, as its receptor's
/// cell or as the node itself ([`fed_by`]).
pub const RECEPTOR: &str = "receptor:";

/// Two cells tied, and how strongly, each said once whichever way round.
#[derive(Debug, Clone, PartialEq)]
pub struct Tie {
    /// Its two cells, by name.
    pub ends: [String; 2],
    /// How strongly they are tied: more than none, or it ties nothing.
    pub weight: f64,
}

/// A network of ties, as one weaving made it.
#[derive(Debug, Clone, PartialEq)]
pub struct Woven {
    /// Its name: the cell carrying the most weight within it, in lower
    /// case.
    pub name: String,
    /// Its cells, the most strongly tied within it first.
    pub cells: Vec<String>,
    /// Those of its cells tied outside it by a third of their weight or
    /// more, in the order of `cells`.
    pub bridges: Vec<String>,
}

/// The networks `ties` weave, each of [`FEWEST`] cells or more, the
/// largest first, every cell started alone. A tie of no weight, to its
/// own cell, to a receptor or to a name only a node speaks as is
/// passed over.
#[must_use]
pub fn weave(ties: &[Tie]) -> Vec<Woven> {
    let Graph { names, links } = Graph::of(ties);
    let groups = louvain(&links, (0..names.len()).collect());
    named(&names, &links, &groups)
}

/// A `woven` record as the network of ties it names, or none for one
/// without a name or with fewer than [`FEWEST`] cells.
#[must_use]
pub fn read(record: &Value) -> Option<Woven> {
    let names = |field: &str| -> Vec<String> {
        record[field]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .map(str::to_owned)
            .collect()
    };
    let name = record["name"].as_str().filter(|name| !name.is_empty())?;
    let cells = names("cells");
    (cells.len() >= FEWEST).then(|| Woven {
        name: name.to_owned(),
        cells,
        bridges: names("bridges"),
    })
}

/// Whether a tie's `end` is no cell's, which no weaving ties a cell
/// by and a worker's door hands no hold: a receptor's, which opens
/// [`RECEPTOR`] in any case, or a name only a node speaks as, a
/// `NAME@MACHINE`, as a receptor's cell and a node's own name are, or
/// one outside ASCII, which reads as one. No cell's address is any of
/// them. A feeding is said under one, so a weaving that took it named
/// a cell with its source.
#[must_use]
pub fn fed_by(end: &str) -> bool {
    (end.get(..RECEPTOR.len())).is_some_and(|opens| opens.eq_ignore_ascii_case(RECEPTOR))
        || end.contains('@')
        || !end.is_ascii()
}

/// The cells the ties name, in their names' order, and each cell's ties
/// by its number, the weight of a pair tied twice summed.
struct Graph {
    names: Vec<String>,
    links: Vec<Vec<(usize, f64)>>,
}

impl Graph {
    fn of(ties: &[Tie]) -> Self {
        let kept: Vec<&Tie> = ties
            .iter()
            .filter(|tie| tie.weight.is_finite() && tie.weight > 0.0 && tie.ends[0] != tie.ends[1])
            .filter(|tie| !tie.ends.iter().any(|end| fed_by(end)))
            .collect();
        let names: Vec<String> = kept
            .iter()
            .flat_map(|tie| tie.ends.iter().cloned())
            .collect::<BTreeSet<String>>()
            .into_iter()
            .collect();
        let number: HashMap<&str, usize> = names
            .iter()
            .enumerate()
            .map(|(at, name)| (name.as_str(), at))
            .collect();
        let mut summed: BTreeMap<(usize, usize), f64> = BTreeMap::new();
        for tie in kept {
            let (one, other) = (number[tie.ends[0].as_str()], number[tie.ends[1].as_str()]);
            *summed.entry((one.min(other), one.max(other))).or_default() += tie.weight;
        }
        let mut links = vec![Vec::new(); names.len()];
        for ((one, other), weight) in summed {
            links[one].push((other, weight));
            links[other].push((one, weight));
        }
        Self { names, links }
    }
}

/// The group of each of `links`' cells, started from `seed`: Louvain's
/// moves at each level, then each group folded into one cell, until a
/// level joins no group to another.
fn louvain(links: &[Vec<(usize, f64)>], seed: Vec<usize>) -> Vec<usize> {
    let mut level = Level {
        links: links.to_vec(),
        own: vec![0.0; links.len()],
    };
    // The group each of the first level's cells is in, through the
    // folds.
    let mut of_cell: Vec<usize> = (0..links.len()).collect();
    let mut start = seed;
    loop {
        let groups = compact(&level.parted(&level.moved(start)));
        let count = groups.iter().copied().max().map_or(0, |most| most + 1);
        for group in &mut of_cell {
            *group = groups[*group];
        }
        if count == level.links.len() {
            return of_cell;
        }
        level = level.folded(&groups, count);
        start = (0..count).collect();
    }
}

/// One level of a weaving: each cell's ties to the others, and the
/// weight of the ties folded inside it.
struct Level {
    links: Vec<Vec<(usize, f64)>>,
    own: Vec<f64>,
}

impl Level {
    /// Each cell's group once moves gain nothing more, started from
    /// `groups`.
    fn moved(&self, mut groups: Vec<usize>) -> Vec<usize> {
        let degree: Vec<f64> = self
            .links
            .iter()
            .zip(&self.own)
            .map(|(links, own)| links.iter().map(|(_, weight)| weight).sum::<f64>() + 2.0 * own)
            .collect();
        let whole: f64 = degree.iter().sum();
        if whole <= 0.0 {
            return groups;
        }
        let mut total: HashMap<usize, f64> = HashMap::new();
        for (cell, group) in groups.iter().enumerate() {
            *total.entry(*group).or_default() += degree[cell];
        }
        // A group no cell is in yet, for a cell better off alone.
        let mut fresh = groups.iter().copied().max().map_or(0, |most| most + 1);
        for _ in 0..MOST_PASSES {
            let mut moved = false;
            for cell in 0..self.links.len() {
                let was = groups[cell];
                let mut toward: BTreeMap<usize, f64> = BTreeMap::new();
                for (other, weight) in &self.links[cell] {
                    *toward.entry(groups[*other]).or_default() += weight;
                }
                *total.entry(was).or_default() -= degree[cell];
                let gain = |group: usize, toward: f64| {
                    toward - total.get(&group).copied().unwrap_or_default() * degree[cell] / whole
                };
                let mut best = (
                    was,
                    gain(was, toward.get(&was).copied().unwrap_or_default()),
                );
                // Alone, a cell gains nothing and loses nothing, so it
                // leaves a group it would lose by staying in.
                if best.1 < -NOTHING {
                    best = (fresh, 0.0);
                }
                for (group, weight) in &toward {
                    let gained = gain(*group, *weight);
                    if gained > best.1 + NOTHING {
                        best = (*group, gained);
                    }
                }
                *total.entry(best.0).or_default() += degree[cell];
                if best.0 != was {
                    if best.0 == fresh {
                        fresh += 1;
                    }
                    groups[cell] = best.0;
                    moved = true;
                }
            }
            if !moved {
                break;
            }
        }
        groups
    }

    /// `groups` with each split into the parts its cells' ties within it
    /// hold together, so a group whose cells a move left untied is never
    /// kept whole because none of them gains by leaving alone.
    fn parted(&self, groups: &[usize]) -> Vec<usize> {
        let mut parts = vec![usize::MAX; groups.len()];
        for start in 0..groups.len() {
            if parts[start] != usize::MAX {
                continue;
            }
            parts[start] = start;
            let mut reached = vec![start];
            while let Some(cell) = reached.pop() {
                for (other, _) in &self.links[cell] {
                    if parts[*other] == usize::MAX && groups[*other] == groups[cell] {
                        parts[*other] = start;
                        reached.push(*other);
                    }
                }
            }
        }
        parts
    }

    /// This level with each of its `count` groups folded into one cell,
    /// the ties between two groups summed and those within one kept as
    /// its own.
    fn folded(&self, groups: &[usize], count: usize) -> Self {
        let mut own = vec![0.0; count];
        let mut between: BTreeMap<(usize, usize), f64> = BTreeMap::new();
        for (cell, links) in self.links.iter().enumerate() {
            own[groups[cell]] += self.own[cell];
            for (other, weight) in links {
                // Each tie is listed at both its cells, so it is taken
                // from the lower.
                if cell > *other {
                    continue;
                }
                let (one, two) = (groups[cell], groups[*other]);
                if one == two {
                    own[one] += weight;
                } else {
                    *between.entry((one.min(two), one.max(two))).or_default() += weight;
                }
            }
        }
        let mut links = vec![Vec::new(); count];
        for ((one, two), weight) in between {
            links[one].push((two, weight));
            links[two].push((one, weight));
        }
        Self { links, own }
    }
}

/// `groups` numbered from none up, in the order each is first met.
fn compact(groups: &[usize]) -> Vec<usize> {
    let mut numbered: HashMap<usize, usize> = HashMap::new();
    groups
        .iter()
        .map(|group| {
            let next = numbered.len();
            *numbered.entry(*group).or_insert(next)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tie(one: &str, other: &str, weight: f64) -> Tie {
        Tie {
            ends: [one.to_owned(), other.to_owned()],
            weight,
        }
    }

    /// The networks `ties` weave: the one place these tests say how a
    /// weaving is asked for.
    fn woven(ties: &[Tie]) -> Vec<Woven> {
        weave(ties)
    }

    /// Two close threes, A, B and C, and D, E and F, joined only by a
    /// faint tie from C to D.
    fn two_threes() -> Vec<Tie> {
        vec![
            tie("A", "B", 5.0),
            tie("B", "C", 5.0),
            tie("A", "C", 4.0),
            tie("D", "E", 5.0),
            tie("E", "F", 5.0),
            tie("D", "F", 4.0),
            tie("C", "D", 0.5),
        ]
    }

    fn cells(woven: &[Woven]) -> Vec<Vec<&str>> {
        woven
            .iter()
            .map(|network| {
                let mut cells: Vec<&str> = network.cells.iter().map(String::as_str).collect();
                cells.sort_unstable();
                cells
            })
            .collect()
    }

    fn names(woven: &[Woven]) -> Vec<&str> {
        woven.iter().map(|network| network.name.as_str()).collect()
    }

    #[test]
    fn cells_tied_closely_weave_a_network_each_across_a_faint_tie() {
        assert_eq!(
            cells(&woven(&two_threes())),
            [["A", "B", "C"], ["D", "E", "F"]],
            "the faint tie joins nothing"
        );
    }

    #[test]
    fn a_new_network_is_named_by_its_strongest_cell() {
        let threes = woven(&two_threes());
        // B and E hold 10 each within, the most.
        assert_eq!(
            names(&threes),
            ["b", "e"],
            "each named by its strongest, in lower case"
        );
        assert_eq!(threes[0].cells[0], "B", "the strongest cell comes first");
        // Level ones go to the name that comes first, however told.
        let level = [tie("Q", "P", 3.0), tie("R", "Q", 3.0), tie("P", "R", 3.0)];
        assert_eq!(names(&woven(&level)), ["p"]);
    }

    // The name follows the talk: it moves when another cell comes to
    // carry more of the network's weight, and for nothing else.
    #[test]
    fn a_network_is_named_anew_once_another_cell_carries_more_of_it() {
        let mut grown = two_threes();
        // G carries 24 of it then, where B carries 22 and A 21.
        grown.extend([tie("G", "A", 12.0), tie("G", "B", 12.0)]);
        let with_g = woven(&grown);
        let first = with_g
            .iter()
            .find(|network| network.cells.iter().any(|cell| cell == "G"))
            .expect("G in a network");
        assert_eq!(first.name, "g", "G carries the most within it now");
        assert_eq!(first.cells[0], "G", "and comes first");
        assert_eq!(names(&with_g), ["g", "e"], "the other keeps its own");
    }

    #[test]
    fn a_tie_of_no_weight_or_to_itself_weaves_nothing() {
        let ties = [
            tie("A", "B", 0.0),
            tie("C", "C", 3.0),
            tie("D", "E", f64::NAN),
        ];
        assert!(
            woven(&ties).is_empty(),
            "no network from ties that tie nothing"
        );
    }

    // Our round on #1916 (000055 F1, F8, F14): a feeding is a message
    // its receptor's cell sends the cell fed, or the node itself where
    // it starts a desk's turn, so the talk a weaving is given ties a
    // cell to `mail@skiff` or `mycelium@skiff`, and a record of the
    // weaving named the cell with its source. Neither is a cell.
    #[test]
    fn a_tie_to_a_name_only_a_node_speaks_as_weaves_no_cell_to_another() {
        let fed = [
            tie("A", "MAIL@SKIFF", 9.0),
            tie("mail@skiff", "B", 9.0),
            tie("A", "MYCELIUM@SKIFF", 9.0),
            tie("MYCELIUM@SKIFF", "B", 9.0),
        ];
        assert!(
            woven(&fed).is_empty(),
            "two cells one source or one node feeds are in no network for it"
        );
        let mut beside = two_threes();
        beside.extend([tie("C", "MAIL@SKIFF", 40.0), tie("D", "MAIL@SKIFF", 40.0)]);
        assert_eq!(
            cells(&woven(&beside)),
            [["A", "B", "C"], ["D", "E", "F"]],
            "nor does it join their networks, or stand in one"
        );
    }

    // A room's door hands no tie with an end outside ASCII, which
    // reads as a name only a receptor speaks as, and the weaving had no
    // such arm, so the two read "an end that is no cell's" apart (our
    // round on #1925, 000056 F9, F18, F20).
    #[test]
    fn a_tie_to_a_name_outside_ascii_weaves_no_cell_to_another() {
        let fed = [tie("A", "MAÏL", 9.0), tie("MAÏL", "B", 9.0)];
        assert!(
            woven(&fed).is_empty(),
            "two cells tied to one such name are in no network for it"
        );
    }

    // A source that feeds two cells is no talk between them.
    #[test]
    fn a_tie_to_a_receptor_weaves_no_cell_to_another() {
        let fed = [
            tie("A", "receptor:mail@skiff", 9.0),
            tie("Receptor:mail@skiff", "B", 9.0),
            tie("receptor:mail@skiff", "receptor:chat@skiff", 9.0),
        ];
        assert!(
            woven(&fed).is_empty(),
            "two cells one source feeds are in no network for it"
        );
        let mut beside = two_threes();
        beside.extend([
            tie("C", "receptor:mail@skiff", 40.0),
            tie("D", "receptor:mail@skiff", 40.0),
        ]);
        let woven = woven(&beside);
        assert_eq!(
            cells(&woven),
            [["A", "B", "C"], ["D", "E", "F"]],
            "nor does it join their networks, or stand in one"
        );
        assert_eq!(names(&woven), ["b", "e"], "or weigh in a name");
        assert!(
            woven.iter().all(|network| network.bridges.is_empty()),
            "or make a bridge of a cell it feeds"
        );
    }

    #[test]
    fn a_cell_tied_outside_by_a_third_of_its_weight_is_a_bridge() {
        let mut ties = two_threes();
        // C's tie to D now weighs as much as its strongest within, so
        // more than a third of C's weight, and of D's, runs outside.
        ties.retain(|tie| tie.ends != ["C", "D"]);
        ties.push(tie("C", "D", 5.0));
        let woven = woven(&ties);
        let bridges: Vec<&str> = woven
            .iter()
            .flat_map(|network| network.bridges.iter().map(String::as_str))
            .collect();
        assert_eq!(
            bridges,
            ["C", "D"],
            "both ends of the strong tie between bridge"
        );
    }

    #[test]
    fn a_strongest_cell_named_oddly_names_its_network_plainly() {
        let ties = [
            tie("Q.1/../", "R", 5.0),
            tie("#$", "S", 5.0),
            tie("q1", "t", 4.0),
        ];
        let networks = woven(&ties);
        let named_for = |cell: &str| {
            let network = networks.iter().find(|network| network.cells[0] == cell);
            network.map(|network| network.name.as_str())
        };
        assert_eq!(
            (named_for("#$"), named_for("q1"), named_for("Q.1/../")),
            (Some("network"), Some("q1"), Some("q1-2")),
            "only letters, digits and dashes name a network, nothing as one, and of two \
             that then read alike the cell named so plainly keeps its name, whatever \
             the other weighs"
        );

        // Of two that both had to be made plain and read alike, the
        // heavier takes the name bare, though the other's comes first.
        let ties = [tie("Q 1", "R", 3.0), tie("Q.1", "S", 5.0)];
        let networks = woven(&ties);
        let named_for = |cell: &str| {
            let network = networks.iter().find(|network| network.cells[0] == cell);
            network.map(|network| network.name.as_str())
        };
        assert_eq!(
            (named_for("Q.1"), named_for("Q 1")),
            (Some("q1"), Some("q1-2")),
            "the heavier of two named oddly keeps the name, and the other is counted"
        );
    }

    #[test]
    fn two_networks_tied_closely_weave_as_one_under_the_heaviest_cells_name() {
        let mut joined = two_threes();
        // Each cell of one three is tied to each of the other more
        // closely than to its own.
        joined.retain(|tie| tie.ends != ["C", "D"]);
        for one in ["A", "B", "C"] {
            joined.extend(["D", "E", "F"].map(|other| tie(one, other, 6.0)));
        }
        let woven = woven(&joined);
        assert_eq!(
            cells(&woven),
            [["A", "B", "C", "D", "E", "F"]],
            "one network"
        );
        assert_eq!(
            woven[0].name, "b",
            "named for B, which carries 28 of it as E does, and comes first"
        );
    }

    #[test]
    fn the_same_ties_weave_the_same_networks_in_any_order() {
        let mut ties = two_threes();
        ties.extend([
            tie("H", "A", 3.0),
            tie("H", "F", 3.0),
            tie("G", "C", 2.0),
            tie("G", "D", 2.5),
            tie("I", "G", 1.0),
        ]);
        let first = woven(&ties);
        let mut turned = ties.clone();
        turned.reverse();
        for tie in &mut turned {
            tie.ends.reverse();
        }
        assert_eq!(
            woven(&turned),
            first,
            "the order ties come in changes nothing"
        );
        // A cell tied alike both ways goes one way, every time.
        let mut rolled = ties;
        rolled.rotate_left(5);
        assert_eq!(woven(&rolled), first, "nor does where the telling starts");
    }
}
