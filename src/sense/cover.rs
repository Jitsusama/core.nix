//! The cover of what cells want of a source: the units whose reading
//! answers every sense of it, each wanted unit once.
//!
//! A receptor reads for every cell of its machine at once, so what it
//! is asked to read is never one line a sense: a unit two cells want
//! is read once. No unit is left out for a wider one that holds it,
//! since what a wider unit's reading holds is its reader's to know
//! and not the node's. A repository is read as its open changes, or
//! refused as holding too many, so a change wanted by its number
//! would be told nothing once it ended; and a unit no reader reads at
//! all, as an owner is to one that reads repositories, would silence
//! every cell's sense beneath it. A reader that knows one of its
//! readings answers another unit may skip that one itself. The cover
//! is all a receptor is told: which units, never whose.

use super::Unit;

/// The cover of `wanted`: every unit of it, each once, in the order
/// units sort by. That is by their source and then part by part, never
/// by how they are written, so each source's units stand together and
/// a unit stands just ahead of those it holds.
///
/// `wanted` is the units of senses already taken, each judged open to
/// its cell ([`super::Open::opens`]): the cover is all a receptor
/// reads, so a shut unit given here would be read.
#[must_use]
pub fn cover<'a>(wanted: impl IntoIterator<Item = &'a Unit>) -> Vec<Unit> {
    let mut cover: Vec<Unit> = wanted.into_iter().cloned().collect();
    cover.sort_unstable();
    cover.dedup();
    cover
}

#[cfg(test)]
mod tests {
    use super::*;

    fn units(said: &[&str]) -> Vec<Unit> {
        said.iter()
            .map(|each| Unit::parse(each).expect("a unit"))
            .collect()
    }

    fn covers(said: &[&str]) -> Vec<String> {
        cover(&units(said)).iter().map(Unit::to_string).collect()
    }

    #[test]
    fn a_cover_holds_each_wanted_unit_whatever_other_unit_holds_it() {
        assert_eq!(
            covers(&[
                "changes/git.example/jsama/tern/12",
                "changes/git.example/jsama/tern",
                "changes/git.example/jsama/tern/7",
                "changes/git.example/jsama/skiff/3",
            ]),
            [
                "changes/git.example/jsama/skiff/3",
                "changes/git.example/jsama/tern",
                "changes/git.example/jsama/tern/12",
                "changes/git.example/jsama/tern/7",
            ],
            "a change wanted by its number is read by it beside its repository wanted \
             whole, which is read as its open changes or refused as too many"
        );
        assert_eq!(
            covers(&[
                "changes/git.example/jsama",
                "changes/git.example/jsama/tern",
                "changes/git.example/jsama/tern/7",
            ]),
            [
                "changes/git.example/jsama",
                "changes/git.example/jsama/tern",
                "changes/git.example/jsama/tern/7",
            ],
            "and a unit too wide for its reader hides none beneath it"
        );
        assert_eq!(
            covers(&[
                "changes/git.example/jsama/tern/12",
                "changes/git.example/jsama/tern/7",
            ]),
            [
                "changes/git.example/jsama/tern/12",
                "changes/git.example/jsama/tern/7",
            ],
            "two changes are never widened to their repository"
        );
        assert_eq!(covers(&[]), [""; 0], "and nothing wanted reads nothing");
    }

    #[test]
    fn a_unit_many_cells_want_is_in_its_cover_once_however_they_are_said() {
        let one = covers(&[
            "changes/git.example/jsama/tern/12",
            "refs/git.example/jsama/tern/main",
            "changes/git.example/jsama/tern/12",
            "changes/git.example/jsama/tern/12",
        ]);
        let other = covers(&[
            "refs/git.example/jsama/tern/main",
            "changes/git.example/jsama/tern/12",
        ]);
        assert_eq!(
            one,
            [
                "changes/git.example/jsama/tern/12",
                "refs/git.example/jsama/tern/main",
            ],
            "each unit once, in the order units sort by"
        );
        assert_eq!(one, other, "whatever order and number they were said in");
    }

    #[test]
    fn a_cover_orders_units_by_their_source_and_then_part_by_part() {
        // As written, `changesx/...` and `change/...` sort around and
        // between the units of `changes`, and `tern-2/4` between
        // `tern` and `tern/4`; by source and by part each unit stands
        // just ahead of what it holds.
        assert_eq!(
            covers(&[
                "changes/git.example/jsama/tern/12",
                "changesx/git.example/jsama/tern",
                "change/git.example/jsama/tern/12",
                "changes/git.example/jsama/tern-2/4",
                "changes/git.example/jsama/tern",
                "refs/git.example/jsama/tern/main",
                "changes/git.example/jsama/tern.old/4",
                "changes/git.example/Jsama/tern/4",
            ]),
            [
                "change/git.example/jsama/tern/12",
                "changes/git.example/Jsama/tern/4",
                "changes/git.example/jsama/tern",
                "changes/git.example/jsama/tern/12",
                "changes/git.example/jsama/tern-2/4",
                "changes/git.example/jsama/tern.old/4",
                "changesx/git.example/jsama/tern",
                "refs/git.example/jsama/tern/main",
            ],
            "each source's units together, a repository ahead of its own changes and of \
             no other's, and one that differs by case apart"
        );
    }
}
