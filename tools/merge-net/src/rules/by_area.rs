//! Which VM tests a change owes by their subtests, which of them it is
//! told to run whole instead, and which area of `must-run.txt` named
//! each of the rest, for which of its files: what `needs` says such
//! tests under, since none of them owns a file of the change.

use super::{Area, Needs, matches};

/// An area marked `subtests` that a change touches: its name, the
/// `files` of the change that touch it and the `tests` it names for
/// them, as `needs` says them together.
#[derive(Debug, PartialEq, Eq)]
pub struct ByArea<'a> {
    pub area: &'a str,
    pub files: &'a [String],
    pub tests: Vec<&'a str>,
}

impl Needs {
    /// The VM tests owed by the subtests that reach the change: those
    /// `owning` a file of it and those an area marked `subtests` names,
    /// sorted, each once. `ready` holds a pass against each, so one a
    /// pattern alone runs whole stays among them.
    pub fn by_subtests(&self, owning: &[String]) -> Vec<String> {
        let mut owed: Vec<String> = owning.iter().chain(&self.subtests).cloned().collect();
        owed.sort();
        owed.dedup();
        owed
    }

    /// Whether `test` is told to run whole: an area that runs its tests
    /// whole names it, by a pattern where no names of checks were known.
    /// Such a test is said whole alone wherever the tests are said, so
    /// none is given two ways to run. Round 53 on #13909: each place
    /// asked this its own way, and two of the three didn't ask.
    pub fn runs_whole(&self, test: &str) -> bool {
        self.tests.iter().any(|whole| matches(whole, test))
    }

    /// Each area of `areas` marked `subtests` that the change touches,
    /// with those of its tests owed, less each said another way: one of
    /// the `owners` of a file of the change is said as its owner, which
    /// tells the writer more, and one that runs whole has no subtests
    /// to pick. An area left no test is left out, and a test two areas
    /// name is said under each, since each names other files to pick
    /// its subtests by. An area is found again by its name, which
    /// `parse` lets no two share.
    pub fn by_area<'a>(&'a self, areas: &[Area], owners: &[String]) -> Vec<ByArea<'a>> {
        let said = |test: &&String| owners.contains(test) || self.runs_whole(test);
        let named = |(name, files): &'a (String, Vec<String>)| {
            let area = areas
                .iter()
                .find(|area| area.subtests && &area.name == name)?;
            let runs = |test: &&String| area.tests.iter().any(|pattern| matches(pattern, test));
            let tests: Vec<&str> = self
                .subtests
                .iter()
                .filter(|test| !said(test))
                .filter(runs)
                .map(String::as_str)
                .collect();
            (!tests.is_empty()).then_some(ByArea {
                area: name,
                files,
                tests,
            })
        };
        self.touched.iter().filter_map(named).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rules::{needs, parse};

    fn words(text: &str) -> Vec<String> {
        text.split_whitespace().map(str::to_owned).collect()
    }

    #[test]
    fn a_test_owed_by_subtests_is_said_under_each_area_that_names_it() {
        let areas = parse(
            "rows: rows/src/* => vm-rows vm-looks subtests\n\
             boot: boot/* => vm-boot-*\n\
             pages: pages/src/* => vm-looks vm-pages subtests\n",
        )
        .unwrap();
        let known = words("vm-boot-a vm-looks vm-pages vm-rows");
        let source = words("rows/src/a.rs");
        let found = needs(&areas, &source, Some(&known));
        // Said with the area and files that named them, but for a test
        // said as the owner of a file; an area left none isn't said.
        assert_eq!(
            found.by_area(&areas, &words("vm-z vm-looks")),
            [ByArea {
                area: "rows",
                files: &source,
                tests: vec!["vm-rows"],
            }],
            "a test that owns a file of the change was said under an area as well"
        );
        assert_eq!(
            found.by_area(&areas, &words("vm-looks vm-rows")),
            Vec::<ByArea>::new()
        );
        // A change touching two such areas owes the tests of both, and
        // each area is said with its own alone, a test both name under
        // each, with that area's files; one that runs whole is no such
        // area.
        let (rows, pages) = (words("rows/src/a.rs"), words("pages/src/b.rs"));
        let found = needs(
            &areas,
            &words("boot/a pages/src/b.rs rows/src/a.rs"),
            Some(&known),
        );
        assert_eq!(
            found.by_area(&areas, &[]),
            [
                ByArea {
                    area: "rows",
                    files: &rows,
                    tests: vec!["vm-looks", "vm-rows"],
                },
                ByArea {
                    area: "pages",
                    files: &pages,
                    tests: vec!["vm-looks", "vm-pages"],
                },
            ],
            "an area was said with a test another names, or one that runs whole was said"
        );
        // A test another area runs whole is told whole, and once.
        let whole = parse(
            "rows: rows/src/* => vm-rows vm-looks subtests\n\
             looks: looks/* => vm-looks\n",
        )
        .unwrap();
        let found = needs(&whole, &words("looks/a rows/src/a.rs"), Some(&known));
        assert_eq!(
            found.by_area(&whole, &[]),
            [ByArea {
                area: "rows",
                files: &rows,
                tests: vec!["vm-rows"],
            }],
            "a test told to run whole was told by its subtests under an area as well"
        );
        // With no names of checks known, the whole area's pattern is what
        // tells it whole, and the test is still said the one way.
        let whole = parse(
            "rows: rows/src/* => vm-rows vm-looks subtests\n\
             looks: looks/* => vm-look*\n",
        )
        .unwrap();
        let found = needs(&whole, &words("looks/a rows/src/a.rs"), None);
        assert!(
            found.runs_whole("vm-looks") && !found.runs_whole("vm-rows"),
            "a pattern that runs a test whole isn't read as telling it whole"
        );
        assert_eq!(
            found.by_area(&whole, &[]),
            [ByArea {
                area: "rows",
                files: &rows,
                tests: vec!["vm-rows"],
            }],
            "a test a pattern runs whole was told by its subtests under an area as well"
        );
        // What `ready` holds a pass against keeps it: no pass is held
        // against a pattern, so taken off here it would be held nowhere.
        assert_eq!(found.by_subtests(&[]), words("vm-looks vm-rows"));
    }
}
