//! The repository a repository's network is of, by the key its cells'
//! trees say (`github:owner/name`), which for GitHub as it is commonly
//! cloned is the key Code keys its row by, so a row of Code can find the
//! network its cells stand in without a rule of its own. The node names such a
//! network `repo.` and the repository's name as the mesh spells a group's
//! part, and its record holds no key, so the key is read from where a
//! cell says one: the trees its cells work in. It is the one key those
//! trees name whose name the mesh spells as the network is named. A
//! network none of whose cells holds a tree of it, and one two
//! repositories spelled alike both have trees in, says none: no key is
//! better than one guessed.
//!
//! So the key says what the trees in view agree on, and no more. A cell
//! in a repository's main checkout lists no tree, so where a fork and
//! its upstream share a name and only one has a tree in view, the
//! network says that one's key though cells of both stand in it; only
//! Code, which lists every repository, could tell.
//!
//! The key is the harness's (`repositoryKey` in lib/mesh/scope.ts), and
//! Code's rule (modules/repos/src/keys.rs and read.rs) is another. The
//! two give one key where `origin` names a host in lower case with no
//! `www.` and no port that is not `gitlab.com`. They part where the host
//! is `gitlab.com` (Code says `gitlab`), where it is written with
//! capitals, `www.` or a port (Code drops them, the harness keeps them),
//! where there is no `origin` (Code keys by the first remote, the
//! harness by none) and where there is no remote or it is a path on the
//! machine (in Code `local:` and the folder from home, here otherwise:
//! `local:` and the folder's name where there is none). A key they part
//! on finds no row in Code. A key is a cell's own word: it is to be
//! matched against Code's keys, never built from.

use crate::survey::Cell;

/// What begins the name of a repository's network.
const NAMED: &str = "repo.";

/// A repository's name as the mesh spells it in a network's name:
/// lower-cased, each run of anything but letters and digits one hyphen,
/// none at either end. The harness's `part()` (lib/mesh/scope.ts) is the
/// rule itself, which the repositories' page spells by too
/// (modules/repos/site/joins.ts): the three change together. Open to
/// the crate, since a lens filtered by a repository finds the cells
/// with a tree of it by the same spelling (`lens_asked.rs`).
pub(crate) fn spelled(name: &str) -> String {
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

/// A repository's name as its `key` holds it: what follows the last
/// slash of what follows the key's place, which no place holds a colon
/// in, so a folder's name keeps its colon. The harness names the
/// network from the remote's last part after a slash or a colon
/// (`repositoryName`, lib/mesh/scope.ts), so a remote whose last part
/// holds a colon, which no forge allows, names none here. Open to the
/// crate, since a cell's page says a tree's repository by the same cut.
pub(crate) fn named(key: &str) -> &str {
    let path = key.split_once(':').map_or(key, |(_, path)| path);
    path.rsplit('/').next().unwrap_or(path)
}

/// The repository a network called `name` is of, as the mesh spells
/// it, or none for a network that isn't a repository's.
pub(crate) fn of_network(name: &str) -> Option<&str> {
    name.strip_prefix(NAMED).filter(|rest| !rest.is_empty())
}

/// The key of the repository the network `name` is of, read from the
/// trees of its `cells`, or none where they name none or more than one.
#[must_use]
pub fn key<'a>(name: &str, cells: &[&'a Cell<'a>]) -> Option<&'a str> {
    let spelling = of_network(name)?;
    let trees = cells
        .iter()
        .flat_map(|cell| cell.trees.as_array().into_iter().flatten());
    let mut keys = trees
        .filter_map(|tree| tree["repo"].as_str())
        .filter(|key| spelled(named(key)) == spelling);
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
            ("Tide2 Tables", "tide2-tables"),
        ] {
            assert_eq!(spelled(name), spelling, "{name} is spelled {spelling}");
        }
    }

    #[test]
    fn a_network_is_of_the_repository_its_cells_trees_name() {
        let kelp = json!([{"repo": "github:joel/kelp", "branch": "tide-tables"}]);
        let both = json!([{"repo": "github:joel/charts"}, {"repo": "github:joel/kelp"}]);
        let deep = json!([{"repo": "reef.example:joel/tide/nets"}]);
        let none = Value::Null;
        // What no harness writes names nothing: trees that are no list, a
        // tree that is no record, a key that is no string or spells none.
        let unread = json!({"repo": "github:joel/lamps"});
        let odd = json!(["github:joel/lamps", {"repo": 7}, {"repo": "github:joel/--"}]);
        let cells = [
            working(&none),
            working(&both),
            working(&kelp),
            working(&unread),
            working(&odd),
            working(&deep),
        ];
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
            [key("repo.nets", &cells), key("repo.tide", &cells)],
            [Some("reef.example:joel/tide/nets"), None],
            "a key's name is what follows its last slash, however deep its path"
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
            "a network of no name is of none, though a tree's name spells nothing too"
        );
    }

    #[test]
    fn two_repositories_spelled_alike_name_none() {
        let dotted = json!([{"repo": "github:joel/core.nix"}]);
        let dashed = json!([{"repo": "local:core-nix"}]);
        let forked = json!([{"repo": "github:reef/core.nix"}]);
        let cells = [working(&dotted), working(&dashed), working(&forked)];
        let cells: Vec<&Cell> = cells.iter().collect();
        assert_eq!(
            key("repo.core-nix", &cells),
            None,
            "the network's name can't say which of the three it is of"
        );
        assert_eq!(
            key("repo.core-nix", &cells[..2]),
            None,
            "a dot and a dash are spelled alike, so the two are two"
        );
        assert_eq!(
            key("repo.core-nix", &cells[..1]),
            Some("github:joel/core.nix"),
            "one alone is the one it is of"
        );
        let owners = [cells[0], cells[2]];
        assert_eq!(
            key("repo.core-nix", &owners),
            None,
            "one name under two owners is two repositories"
        );
    }

    #[test]
    fn a_folders_name_keeps_its_colon() {
        let colon = json!([{"repo": "local:tide:tables"}]);
        let colon = [&working(&colon)];
        assert_eq!(
            [key("repo.tide-tables", &colon), key("repo.tables", &colon)],
            [Some("local:tide:tables"), None],
            "the place ends at the key's first colon, and the name is the rest"
        );
    }
}
