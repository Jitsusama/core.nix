//! The networks a weaving's groups make, and their names: each keeps
//! the name most of its cells were woven under, where no network keeps
//! more of that name's cells, and a network new to the weaving is named
//! for its strongest cell.

use std::collections::{BTreeMap, BTreeSet};

use super::{BRIDGING, FEWEST, Kept, NOTHING, Woven};

/// The networks `groups` make of the cells `names` and `links` say,
/// each named as [`super::weave`] says, the largest first.
pub(super) fn named(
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
    // The heaviest first, so the networks named afresh are named in
    // their weight's order.
    made.sort_by(|one, other| {
        let weight = |cells: &[(usize, f64)]| cells.iter().map(|(_, weight)| weight).sum::<f64>();
        weight(&other.0)
            .total_cmp(&weight(&one.0))
            .then_with(|| names[one.0[0].0].cmp(&names[other.0[0].0]))
    });
    let (mut given, mut taken) = kept_names(&made, names, kept);
    let held: BTreeSet<&str> = kept.0.values().map(String::as_str).collect();
    let mut woven: Vec<Woven> = made
        .into_iter()
        .zip(given.iter_mut())
        .map(|((weighed, bridges), given)| {
            let name = given
                .take()
                .unwrap_or_else(|| name_of(&weighed, names, &held, &mut taken));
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

/// The name each of `made` keeps, in its order, and every name given.
/// Each network claims the name most of its cells were woven under, by
/// how many, then by their weight within, and a name two claim goes to
/// the one keeping more of its cells, then more of their weight. So a
/// heavy network that took in one cell of another never takes its name
/// from the many cells it left, and only a network's own claim is
/// tried, so one never takes a name most of its cells didn't hold.
fn kept_names(
    made: &[Weighed],
    names: &[String],
    kept: &Kept,
) -> (Vec<Option<String>>, BTreeSet<String>) {
    let mut claims: Vec<(usize, &str, Held)> = made
        .iter()
        .enumerate()
        .filter_map(|(at, (weighed, _))| {
            let mut held: BTreeMap<&str, Held> = BTreeMap::new();
            for (cell, weight) in weighed {
                if let Some(was) = kept.of(&names[*cell]) {
                    let held = held.entry(was).or_default();
                    held.cells += 1;
                    held.weight += weight;
                }
            }
            let (name, held) = held
                .into_iter()
                .min_by(|one, other| other.1.against(&one.1).then_with(|| one.0.cmp(other.0)))?;
            Some((at, name, held))
        })
        .collect();
    claims.sort_by(|one, other| other.2.against(&one.2).then_with(|| one.0.cmp(&other.0)));
    let mut given = vec![None; made.len()];
    let mut taken = BTreeSet::new();
    for (at, name, _) in claims {
        if taken.insert(name.to_owned()) {
            given[at] = Some(name.to_owned());
        }
    }
    (given, taken)
}

/// How much of a network a name was held by: how many of its cells, and
/// their weight within it.
#[derive(Debug, Clone, Copy, Default)]
struct Held {
    cells: usize,
    weight: f64,
}

impl Held {
    /// More cells first, then more weight, a gain no sum's rounding could
    /// make counting as none.
    fn against(&self, other: &Self) -> std::cmp::Ordering {
        self.cells.cmp(&other.cells).then_with(|| {
            if (self.weight - other.weight).abs() <= NOTHING {
                std::cmp::Ordering::Equal
            } else {
                self.weight.total_cmp(&other.weight)
            }
        })
    }
}

/// A new name for the network of `weighed` cells: its strongest cell's,
/// in lower case and of its letters, digits and dashes only, with a
/// count after it where that is taken or was another network's
/// (`held_by`). A cell's name is its peer's to choose, so a name of
/// nothing else is named as a network.
fn name_of(
    weighed: &[(usize, f64)],
    names: &[String],
    held_by: &BTreeSet<&str>,
    taken: &mut BTreeSet<String>,
) -> String {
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
