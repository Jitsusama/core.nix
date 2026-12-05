//! The cover of what cells want of a source: the fewest units whose
//! reading answers every sense of it.
//!
//! A receptor reads for every cell of its machine at once, so what it
//! is asked to read is never one line a sense: a unit another wanted
//! unit already holds is read with that one, and a unit two cells want
//! is read once. What is left is the cover, each unit in it held by no
//! other, and it is all a receptor is told: which units, never whose.

use super::Unit;

/// The cover of `wanted`: every unit of it that no other unit of it
/// holds, each once, in the order units sort by. Units of two sources
/// never hold each other, so the cover of several sources' wants is
/// each source's cover, one after another.
///
/// `wanted` is the units of senses already taken, each judged open to
/// its cell ([`super::Open::opens`]): the cover is all a receptor
/// reads, so a shut unit given here would be read, and one left to be
/// judged after it could stand in for an open unit beneath it.
#[must_use]
pub fn cover<'a>(wanted: impl IntoIterator<Item = &'a Unit>) -> Vec<Unit> {
    let mut sorted: Vec<&Unit> = wanted.into_iter().collect();
    sorted.sort_unstable();
    // A unit sorts just ahead of everything beneath it, so each one
    // already covered follows the unit that covers it, with nothing but
    // others it covers between. That holds because units order by their
    // source and then part by part, never by how they are written: as
    // written, `tern-2/4` would sort between `tern` and `tern/4` and
    // part them (`a_unit_covers_by_whole_parts_and_within_its_source_alone`).
    let mut cover: Vec<Unit> = Vec::new();
    for unit in sorted {
        if !cover.last().is_some_and(|last| last.holds(unit)) {
            cover.push(unit.clone());
        }
    }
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
