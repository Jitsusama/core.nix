//! The networks the realm's ties weave: cells that work with each other
//! now, grouped by how strongly they are tied, across whatever quests
//! they descend from. A quest's hypha says where work comes from; a
//! network of ties says who works on it together, so a person reads the
//! realm as its streams of work rather than as a tree of orchestrators.
//!
//! The cells are grouped as Louvain groups a graph: each cell moves to
//! the group it gains most by joining, measured against what its ties
//! would gain by chance, until none moves, and then each group is folded
//! into one cell and grouped again, until no group joins another. A
//! weaving starts from the one before it, each cell in the group it was
//! in, so a cell moves only when its ties have, and a network keeps its
//! name while its cells come and go: the name its cells held most of
//! their weight under, or, for one new, its strongest cell's. The
//! weaving reads nothing but the ties it is given, taking the cells and
//! groups in their names' order every time, so the same ties always
//! weave the same networks; `read` takes one back from the node's
//! record of it.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use serde_json::Value;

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
    /// Its name, kept while most of its weight stays in it.
    pub name: String,
    /// Its cells, the most strongly tied within it first.
    pub cells: Vec<String>,
    /// Those of its cells tied outside it by a third of their weight or
    /// more, in the order of `cells`.
    pub bridges: Vec<String>,
}

/// The network each cell was in, by name, as the last weaving left it:
/// what the next starts from.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Kept(BTreeMap<String, String>);

impl Kept {
    /// The network `cell` was in, if any.
    #[must_use]
    pub fn of(&self, cell: &str) -> Option<&str> {
        self.0.get(cell).map(String::as_str)
    }
}

/// The networks `ties` weave, each of [`FEWEST`] cells or more, the
/// largest first, started from where `kept` left each cell, and what the
/// next weaving starts from. A tie of no weight, or to its own cell, is
/// passed over.
#[must_use]
pub fn weave(ties: &[Tie], kept: &Kept) -> (Vec<Woven>, Kept) {
    let Graph { names, links } = Graph::of(ties);
    // Each cell starts in the network it was in, a cell new to the
    // weaving alone in its own.
    let mut seeded: BTreeMap<&str, usize> = BTreeMap::new();
    let seed: Vec<usize> = names
        .iter()
        .enumerate()
        .map(|(at, name)| match kept.of(name) {
            Some(was) => {
                let next = seeded.len();
                *seeded.entry(was).or_insert(next)
            }
            None => names.len() + at,
        })
        .collect();
    let groups = louvain(&links, seed);
    let woven = named(&names, &links, &groups, kept);
    let kept = Kept(
        woven
            .iter()
            .flat_map(|network| {
                network
                    .cells
                    .iter()
                    .map(|cell| (cell.clone(), network.name.clone()))
            })
            .collect(),
    );
    (woven, kept)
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
    /// hold together, so a group a weaving started from, whose cells are
    /// no longer tied, is never kept whole because none of them gains by
    /// leaving alone.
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

/// The networks `groups` make of the cells `names` and `links` say,
/// each named as [`weave`] says, the largest first.
fn named(
    names: &[String],
    links: &[Vec<(usize, f64)>],
    groups: &[usize],
    kept: &Kept,
) -> Vec<Woven> {
    let mut members: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for (cell, group) in groups.iter().enumerate() {
        members.entry(*group).or_default().push(cell);
    }
    let mut made: Vec<Weighed> = members
        .into_values()
        .filter(|cells| cells.len() >= FEWEST)
        .map(|cells| {
            let mut weighed: Vec<(usize, f64)> = cells
                .iter()
                .map(|cell| {
                    let within = links[*cell]
                        .iter()
                        .filter(|(other, _)| groups[*other] == groups[*cell])
                        .map(|(_, weight)| weight)
                        .sum::<f64>();
                    (*cell, within)
                })
                .collect();
            weighed.sort_by(|one, other| {
                other
                    .1
                    .total_cmp(&one.1)
                    .then_with(|| names[one.0].cmp(&names[other.0]))
            });
            let bridges = weighed
                .iter()
                .filter(|(cell, within)| {
                    let all: f64 = links[*cell].iter().map(|(_, weight)| weight).sum();
                    all - within >= BRIDGING * all
                })
                .map(|(cell, _)| *cell)
                .collect();
            (weighed, bridges)
        })
        .collect();
    // The heaviest first, so a name two networks were left holding goes
    // to the one keeping most of its weight.
    made.sort_by(|one, other| {
        let weight = |cells: &[(usize, f64)]| cells.iter().map(|(_, weight)| weight).sum::<f64>();
        weight(&other.0)
            .total_cmp(&weight(&one.0))
            .then_with(|| names[one.0[0].0].cmp(&names[other.0[0].0]))
    });
    let mut taken: BTreeSet<String> = BTreeSet::new();
    let held: BTreeSet<&str> = kept.0.values().map(String::as_str).collect();
    let mut woven: Vec<Woven> = made
        .into_iter()
        .map(|(weighed, bridges)| {
            let name = name_of(&weighed, names, (kept, &held), &mut taken);
            Woven {
                name,
                cells: weighed
                    .iter()
                    .map(|(cell, _)| names[*cell].clone())
                    .collect(),
                bridges: bridges
                    .into_iter()
                    .map(|cell| names[cell].clone())
                    .collect(),
            }
        })
        .collect();
    woven.sort_by(|one, other| {
        other
            .cells
            .len()
            .cmp(&one.cells.len())
            .then_with(|| one.name.cmp(&other.name))
    });
    woven
}

/// A network's cells, each with its weight within, the strongest first,
/// and those of them that bridge.
type Weighed = (Vec<(usize, f64)>, Vec<usize>);

/// The name of the network of `weighed` cells: the one its cells held
/// most of their weight under, where a heavier network hasn't taken it,
/// or else its strongest cell's, in lower case and of its letters, digits
/// and dashes only, with a count after it where that is taken or was
/// another network's (`held`). Only the name held most is tried, so a
/// network never takes one most of whose cells went on to another. A
/// cell's name is its peer's to choose, so a name of nothing else is
/// named as a network.
fn name_of(
    weighed: &[(usize, f64)],
    names: &[String],
    (kept, held_by): (&Kept, &BTreeSet<&str>),
    taken: &mut BTreeSet<String>,
) -> String {
    let mut held: BTreeMap<&str, f64> = BTreeMap::new();
    for (cell, weight) in weighed {
        if let Some(was) = kept.of(&names[*cell]) {
            // A cell tied within by nothing still counts for something.
            *held.entry(was).or_default() += weight + NOTHING;
        }
    }
    let mut was: Vec<(&str, f64)> = held.into_iter().collect();
    was.sort_by(|one, other| other.1.total_cmp(&one.1).then_with(|| one.0.cmp(other.0)));
    if let Some(&(name, _)) = was.first().filter(|(name, _)| !taken.contains(*name)) {
        taken.insert(name.to_owned());
        return name.to_owned();
    }
    let mut strongest: String = names[weighed[0].0]
        .chars()
        .filter(|each| each.is_ascii_alphanumeric() || *each == '-')
        .collect::<String>()
        .to_ascii_lowercase();
    if strongest.is_empty() {
        "network".clone_into(&mut strongest);
    }
    let mut name = strongest.clone();
    let mut count = 1;
    while taken.contains(&name) || held_by.contains(name.as_str()) {
        count += 1;
        name = format!("{strongest}-{count}");
    }
    taken.insert(name.clone());
    name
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

    #[test]
    fn cells_tied_closely_weave_a_network_each_across_a_faint_tie() {
        let (woven, _) = weave(&two_threes(), &Kept::default());
        assert_eq!(
            cells(&woven),
            [["A", "B", "C"], ["D", "E", "F"]],
            "the faint tie joins nothing"
        );
    }

    #[test]
    fn a_new_network_is_named_by_its_strongest_cell() {
        let (woven, _) = weave(&two_threes(), &Kept::default());
        let names: Vec<&str> = woven.iter().map(|network| network.name.as_str()).collect();
        // B and E hold 10 each within, the most.
        assert_eq!(
            names,
            ["b", "e"],
            "each named by its strongest, in lower case"
        );
        assert_eq!(woven[0].cells[0], "B", "the strongest cell comes first");
    }

    #[test]
    fn a_network_keeps_its_name_as_its_cells_change() {
        let (_, kept) = weave(&two_threes(), &Kept::default());
        let mut grown = two_threes();
        // G joins the first three, more strongly than any of them, so a
        // network named afresh would be named after it.
        grown.extend([tie("G", "A", 9.0), tie("G", "B", 9.0)]);
        let (woven, _) = weave(&grown, &kept);
        let first = woven
            .iter()
            .find(|network| network.cells.iter().any(|cell| cell == "G"))
            .expect("G in a network");
        assert_eq!(
            first.name, "b",
            "the network G joined keeps the name it had"
        );
    }

    #[test]
    fn a_cell_tied_as_much_each_way_stays_where_it_was() {
        // H ties to both threes alike; where it was before decides.
        let mut both = two_threes();
        both.extend([tie("H", "A", 3.0), tie("H", "F", 3.0)]);
        let (woven, _) = weave(&both, &Kept::default());
        let with_h = |woven: &[Woven]| {
            woven
                .iter()
                .find(|network| network.cells.iter().any(|cell| cell == "H"))
                .map(|network| network.name.clone())
        };
        let first = with_h(&woven).expect("H woven in");
        let mut kept = Kept::default();
        for network in &woven {
            for cell in &network.cells {
                kept.0.insert(cell.clone(), network.name.clone());
            }
        }
        let other = woven
            .iter()
            .map(|network| network.name.clone())
            .find(|name| *name != first)
            .expect("two networks");
        kept.0.insert("H".to_owned(), other.clone());
        let (again, _) = weave(&both, &kept);
        assert_eq!(
            with_h(&again),
            Some(other),
            "a cell tied alike both ways stays in the network it was in"
        );
    }

    #[test]
    fn a_tie_of_no_weight_or_to_itself_weaves_nothing() {
        let ties = [
            tie("A", "B", 0.0),
            tie("C", "C", 3.0),
            tie("D", "E", f64::NAN),
        ];
        let (woven, kept) = weave(&ties, &Kept::default());
        assert!(woven.is_empty(), "no network from ties that tie nothing");
        assert_eq!(kept, Kept::default(), "and nothing kept for the next");
    }

    #[test]
    fn a_cell_tied_outside_by_a_third_of_its_weight_is_a_bridge() {
        let mut ties = two_threes();
        // C's tie to D now weighs as much as its strongest within, so
        // more than a third of C's weight, and of D's, runs outside.
        ties.retain(|tie| tie.ends != ["C", "D"]);
        ties.push(tie("C", "D", 5.0));
        let (woven, _) = weave(&ties, &Kept::default());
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
    fn a_name_two_networks_were_left_holding_goes_to_the_heavier() {
        // A, B, C and D were one network, kept as "old"; now A and B are
        // tied strongly, C and D faintly, and nothing between.
        let kept = Kept(
            ["A", "B", "C", "D"]
                .into_iter()
                .map(|cell| (cell.to_owned(), "old".to_owned()))
                .collect(),
        );
        let ties = [tie("A", "B", 9.0), tie("C", "D", 1.0)];
        let (woven, _) = weave(&ties, &kept);
        let named: BTreeMap<&str, &str> = woven
            .iter()
            .map(|network| (network.cells[0].as_str(), network.name.as_str()))
            .collect();
        assert_eq!(named.get("A"), Some(&"old"), "the heavier keeps the name");
        assert_eq!(named.get("C"), Some(&"c"), "the lighter is named afresh");
    }

    #[test]
    fn a_new_network_named_as_another_was_is_counted_past_it() {
        // X and Y were the network "q", and stay tied; P, Q and R are new,
        // and Q the strongest of them.
        let kept = Kept(
            ["X", "Y"]
                .into_iter()
                .map(|cell| (cell.to_owned(), "q".to_owned()))
                .collect(),
        );
        let ties = [
            tie("X", "Y", 9.0),
            tie("P", "Q", 5.0),
            tie("Q", "R", 5.0),
            tie("P", "R", 4.0),
        ];
        let (woven, _) = weave(&ties, &kept);
        let named: BTreeMap<&str, &str> = woven
            .iter()
            .map(|network| (network.cells[0].as_str(), network.name.as_str()))
            .collect();
        assert_eq!(named.get("X"), Some(&"q"), "X and Y keep theirs");
        assert_eq!(
            named.get("Q"),
            Some(&"q-2"),
            "the new one is counted past the name another holds"
        );
    }

    #[test]
    fn a_strongest_cell_named_oddly_names_its_network_plainly() {
        let ties = [tie("Q.1/../", "R", 5.0), tie("#$", "S", 5.0)];
        let (woven, _) = weave(&ties, &Kept::default());
        let mut names: Vec<&str> = woven.iter().map(|network| network.name.as_str()).collect();
        names.sort_unstable();
        assert_eq!(
            names,
            ["network", "q1"],
            "only letters, digits and dashes name a network, and nothing as one"
        );
    }

    #[test]
    fn two_networks_tied_closely_weave_as_one_under_the_heavier_name() {
        let (_, kept) = weave(&two_threes(), &Kept::default());
        let mut joined = two_threes();
        // E and F are tied to the first three more than they were apart.
        joined.extend([
            tie("A", "E", 6.0),
            tie("B", "E", 6.0),
            tie("C", "F", 6.0),
            tie("B", "F", 6.0),
            tie("A", "D", 6.0),
        ]);
        let (woven, _) = weave(&joined, &kept);
        assert_eq!(
            cells(&woven),
            [["A", "B", "C", "D", "E", "F"]],
            "one network"
        );
        assert_eq!(
            woven[0].name, "b",
            "named as the heavier of the two was, ties breaking by name"
        );
    }

    #[test]
    fn a_weaving_started_from_its_own_settles() {
        let mut ties = two_threes();
        ties.extend([
            tie("H", "A", 3.0),
            tie("H", "F", 3.0),
            tie("G", "C", 2.0),
            tie("G", "D", 2.5),
            tie("I", "G", 1.0),
        ]);
        let (_, first) = weave(&ties, &Kept::default());
        let (second, kept) = weave(&ties, &first);
        let (third, again) = weave(&ties, &kept);
        assert_eq!(third, second, "a second weaving from its own moves none");
        assert_eq!(again, kept, "and keeps the same");
    }

    #[test]
    fn the_same_ties_weave_the_same_networks_in_any_order() {
        let ties = two_threes();
        let mut turned = ties.clone();
        turned.reverse();
        for tie in &mut turned {
            tie.ends.reverse();
        }
        assert_eq!(
            weave(&ties, &Kept::default()),
            weave(&turned, &Kept::default()),
            "the order ties come in changes nothing"
        );
    }
}
