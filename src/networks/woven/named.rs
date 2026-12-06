//! The networks a weaving's groups make, and their names: each is named
//! for the cell carrying the most weight within it, level ones for the
//! one whose name comes first.

use std::collections::{BTreeMap, BTreeSet};

use super::{BRIDGING, FEWEST, Woven};

/// The networks `groups` make of the cells `names` and `links` say,
/// each named as [`super::weave`] says, the largest first.
pub(super) fn named(names: &[String], links: &[Vec<(usize, f64)>], groups: &[usize]) -> Vec<Woven> {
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
    // One named for a cell whose name is plain as it stands comes before
    // one whose name had to be made plain, and then the heaviest first:
    // where two read alike a cell's own name is its network's, whatever
    // another made of odd letters to read as it, and the other is
    // counted.
    made.sort_by(|one, other| {
        let odd = |cells: &[(usize, f64)]| !plain(&names[cells[0].0]);
        let weight = |cells: &[(usize, f64)]| cells.iter().map(|(_, weight)| weight).sum::<f64>();
        odd(&one.0)
            .cmp(&odd(&other.0))
            .then_with(|| weight(&other.0).total_cmp(&weight(&one.0)))
            .then_with(|| names[one.0[0].0].cmp(&names[other.0[0].0]))
    });
    let mut taken = BTreeSet::new();
    let mut woven: Vec<Woven> = made
        .into_iter()
        .map(|(weighed, bridges)| Woven {
            name: name_of(&weighed, names, &mut taken),
            cells: weighed
                .iter()
                .map(|(cell, _)| names[*cell].clone())
                .collect(),
            bridges: bridges
                .into_iter()
                .map(|cell| names[cell].clone())
                .collect(),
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

/// Whether a cell's `name` is of letters, digits and dashes alone, as
/// a network's name is, so it names one without a letter left out.
fn plain(name: &str) -> bool {
    !name.is_empty()
        && name
            .chars()
            .all(|each| each.is_ascii_alphanumeric() || each == '-')
}

/// The name of the network of `weighed` cells: that of the cell
/// carrying the most weight within it, which comes first, in lower case
/// and of its letters, digits and dashes only, with a count after it
/// where another network of this weaving took that. A cell's name is
/// its peer's to choose, so a name of nothing else is named as a
/// network, and two that read alike once made plain are told apart,
/// the one whose cell's name was plain already taking the name bare.
fn name_of(weighed: &[(usize, f64)], names: &[String], taken: &mut BTreeSet<String>) -> String {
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
    while taken.contains(&name) {
        count += 1;
        name = format!("{strongest}-{count}");
    }
    taken.insert(name.clone());
    name
}
