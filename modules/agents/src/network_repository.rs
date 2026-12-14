//! The repository a repository's network is of, by the key Code keys its
//! row by (`github:owner/name`, or `local:` and a folder), so a row of
//! Code can find the network its cells stand in without a rule of its
//! own. The node names such a network `repo.` and the repository's name
//! as the mesh spells a group's part, and its record holds no key, so the
//! key is read from where a cell says one: the trees its cells work in.
//! It is the one key those trees name whose name the mesh spells as the
//! network is named. A network none of whose cells holds a tree of it,
//! and one two repositories spelled alike both have trees in, says none:
//! no key is better than one guessed.

use crate::survey::Cell;

/// What begins the name of a repository's network.
const NAMED: &str = "repo.";

/// A repository's name as the mesh spells it in a network's name:
/// lower-cased, each run of anything but letters and digits one hyphen,
/// none at either end. The harness's `part()` (lib/mesh/scope.ts) is the
/// rule itself, which the repositories' page spells by too
/// (modules/repos/site/joins.ts).
fn spelled(name: &str) -> String {
    let mut spelling = String::with_capacity(name.len());
    for letter in name.to_lowercase().chars() {
        if letter.is_ascii_lowercase() || letter.is_ascii_digit() {
            spelling.push(letter);
        } else if !spelling.ends_with('-') {
            spelling.push('-');
        }
    }
    spelling.trim_matches('-').to_owned()
}

/// The key of the repository the network `name` is of, read from the
/// trees of its `cells`, or none where they name none or more than one.
#[must_use]
pub fn key<'a>(name: &str, cells: &[&'a Cell<'a>]) -> Option<&'a str> {
    let spelling = name.strip_prefix(NAMED).filter(|rest| !rest.is_empty())?;
    let trees = cells
        .iter()
        .flat_map(|cell| cell.trees.as_array().into_iter().flatten());
    let mut keys = trees
        .filter_map(|tree| tree["repo"].as_str())
        .filter(|key| spelled(key.rsplit(['/', ':']).next().unwrap_or("")) == spelling);
    let first = keys.next()?;
    keys.all(|key| key == first).then_some(first)
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::*;
    use crate::survey::fixture::CELLS;

    /// A cell of the fixture working in `trees`.
    fn working(trees: &Value) -> Cell<'_> {
        Cell { trees, ..CELLS[0] }
    }

    #[test]
    fn a_name_is_spelled_as_the_mesh_spells_a_groups_part() {
        for (name, spelling) in [
            ("kelp", "kelp"),
            ("core.nix", "core-nix"),
            ("Agentic_Harness.pi", "agentic-harness-pi"),
            (".tide.tables.", "tide-tables"),
            ("a -- b", "a-b"),
        ] {
            assert_eq!(spelled(name), spelling, "{name} is spelled {spelling}");
        }
    }

    #[test]
    fn a_network_is_of_the_repository_its_cells_trees_name() {
        let kelp = json!([{"repo": "github:joel/kelp", "branch": "tide-tables"}]);
        let both = json!([{"repo": "github:joel/charts"}, {"repo": "github:joel/kelp"}]);
        let none = Value::Null;
        let cells = [working(&none), working(&both), working(&kelp)];
        let cells: Vec<&Cell> = cells.iter().collect();
        assert_eq!(
            key("repo.kelp", &cells),
            Some("github:joel/kelp"),
            "the key two cells' trees name, though one works in charts too"
        );
        assert_eq!(
            key("repo.charts", &cells),
            Some("github:joel/charts"),
            "a cell working across two is of each by its own key"
        );
        assert_eq!(
            key("repo.lamps", &cells),
            None,
            "no tree names a repository spelled lamps"
        );
        assert_eq!(
            key("repo.kelp", &cells[..1]),
            None,
            "a cell that lists no tree names none"
        );
        assert_eq!(
            key("ties.kelp", &cells),
            None,
            "only a repository's network is of one"
        );
        assert_eq!(
            key("repo.", &cells),
            None,
            "a network of no name is of none"
        );
    }

    #[test]
    fn two_repositories_spelled_alike_name_none() {
        let dotted = json!([{"repo": "github:joel/core.nix"}]);
        let dashed = json!([{"repo": "local:/home/joel/src/core-nix"}]);
        let cells = [working(&dotted), working(&dashed)];
        let cells: Vec<&Cell> = cells.iter().collect();
        assert_eq!(
            key("repo.core-nix", &cells),
            None,
            "the network's name can't say which of the two it is of"
        );
        assert_eq!(
            key("repo.core-nix", &cells[..1]),
            Some("github:joel/core.nix"),
            "one alone is the one it is of"
        );
    }
}
