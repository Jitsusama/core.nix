//! A measure held at a count at each change rather than judged each hour:
//! a repository whose count was ruled a ratchet holds it in its checks,
//! so a change raising it fails at its own review, said to its author,
//! rather than asked of a folder's owner the hour after it merged. A
//! count fallen under its figure passes, said, so the figure is lowered
//! to keep it.

use std::collections::BTreeMap;

use crate::measure::COUNTED;

/// What a tree's counts say against the figures each measure is held at.
#[derive(Debug, Default, PartialEq)]
pub struct Held {
    /// Each count above its figure, said for the change's author.
    pub raised: Vec<String>,
    /// Each count under its figure, said so the figure is lowered.
    pub fallen: Vec<String>,
}

/// Each `MEASURE=FIGURE` given, as the measure and its figure, a whole
/// count; refused when it isn't one, or names a measure twice.
pub fn given(said: &[String]) -> Result<Vec<(String, f64)>, String> {
    let mut held: Vec<(String, f64)> = Vec::new();
    for one in said {
        let (measure, figure) = one
            .split_once('=')
            .ok_or_else(|| format!("held wants MEASURE=FIGURE, not {one}"))?;
        let figure: u32 = figure
            .parse()
            .map_err(|_| format!("{measure} is held at {figure}, which isn't a whole count"))?;
        if held.iter().any(|(named, _)| named == measure) {
            return Err(format!("{measure} is held twice"));
        }
        held.push((measure.to_owned(), f64::from(figure)));
    }
    if held.is_empty() {
        return Err("held wants a MEASURE=FIGURE to hold".to_owned());
    }
    Ok(held)
}

/// Each held measure's count in `figures` against its figure, one
/// `measure` counts but left out read as none, since a repository keeping
/// none of what it counts has none; refused, naming those it can, when
/// one isn't counted from a tree at all.
pub fn judge(figures: &BTreeMap<&str, f64>, held: &[(String, f64)]) -> Result<Held, String> {
    let mut judged = Held::default();
    for (measure, figure) in held {
        let count = match figures.get(measure.as_str()) {
            Some(count) => *count,
            None if COUNTED.contains(&measure.as_str()) => 0.0,
            None => {
                return Err(format!(
                    "{measure} isn't counted from a tree; held takes one of {}",
                    COUNTED.join(", ")
                ));
            }
        };
        if count > *figure {
            judged.raised.push(format!(
                "{measure}: {count} now, held at {figure}. Fold what this change adds to it, \
                 or raise the figure where the check is given it, saying why, for its \
                 reviewer to weigh."
            ));
        } else if count < *figure {
            judged.fallen.push(format!(
                "{measure}: {count} now, under its held {figure}. Lower the figure to {count} \
                 to keep it."
            ));
        }
    }
    Ok(judged)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn held(pairs: &[(&str, f64)]) -> Vec<(String, f64)> {
        pairs
            .iter()
            .map(|(measure, figure)| ((*measure).to_owned(), *figure))
            .collect()
    }

    #[test]
    fn a_count_above_its_figure_is_raised_and_one_under_it_fallen() {
        let figures = BTreeMap::from([
            ("duplicated-lines", 10769.0),
            ("suppressions", 560.0),
            ("long-files", 57.0),
        ]);
        let judged = judge(
            &figures,
            &held(&[
                ("duplicated-lines", 10761.0),
                ("suppressions", 564.0),
                ("long-files", 57.0),
            ]),
        )
        .unwrap();
        assert_eq!(judged.raised.len(), 1, "raised: {:?}", judged.raised);
        assert!(
            judged.raised[0].starts_with("duplicated-lines: 10769 now, held at 10761."),
            "a raised count didn't say its count and figure: {:?}",
            judged.raised
        );
        assert_eq!(judged.fallen.len(), 1, "fallen: {:?}", judged.fallen);
        assert!(
            judged.fallen[0].ends_with("Lower the figure to 560 to keep it."),
            "a fallen count didn't say what to lower its figure to: {:?}",
            judged.fallen
        );
    }

    #[test]
    fn a_count_at_its_figure_says_nothing() {
        let figures = BTreeMap::from([("duplicated-lines", 10761.0)]);
        let judged = judge(&figures, &held(&[("duplicated-lines", 10761.0)])).unwrap();
        assert_eq!(judged, Held::default(), "a count at its figure was said");
    }

    #[test]
    fn a_measure_no_tree_counts_is_refused_and_one_left_out_reads_none() {
        let figures = BTreeMap::from([("duplicated-lines", 1.0)]);
        let refused = judge(&figures, &held(&[("edit-to-merge", 30.0)])).unwrap_err();
        assert!(
            refused.starts_with("edit-to-merge isn't counted from a tree")
                && refused.contains("one of long-files, suppressions,"),
            "a measure not counted wasn't refused naming what is: {refused}"
        );
        let judged = judge(&figures, &held(&[("vm-test-lines", 40.0)])).unwrap();
        assert_eq!(
            judged.fallen,
            ["vm-test-lines: 0 now, under its held 40. Lower the figure to 0 to keep it."],
            "a measure left out where there's none of it didn't read as none"
        );
    }

    #[test]
    fn the_measures_held_takes_are_those_a_tree_holding_each_is_counted_for() {
        // A tree keeping a quarantine, a VM test, a daemon's waiting point
        // a list of each thing it owes core and one of names it is to stop
        // saying, so the measures left out where there's none are counted.
        let files: Vec<crate::measure::File> = [
            ("modules/a/lib.rs", "fn main() {}\n"),
            ("tools/net/quarantine.json", "{}\n"),
            (
                "tests/vm/boot-vm-test.py",
                "machine.wait_for_unit(\"boot\")\n",
            ),
            (
                "tests/rules/daemons-agree-waiting/a.nix",
                "{ a = [ \"ready\" ]; }\n",
            ),
            (
                "every-module-says-whose-it-is-waiting/modules+a.nix",
                "{ \"modules/a\" = [ \"says\" ]; }\n",
            ),
            (
                "core-is-read-by-its-outputs-waiting/flake.nix.nix",
                "{ \"flake.nix\" = 1; }\n",
            ),
            (
                "tests/repository/stands-alone-waiting/a.ts.nix",
                "{ \"a.ts\" = 1; }\n",
            ),
        ]
        .into_iter()
        .map(|(path, text)| crate::measure::File {
            path: path.to_owned(),
            text: text.to_owned(),
        })
        .collect();
        let paths: Vec<String> = files.iter().map(|file| file.path.clone()).collect();
        let health = crate::measure::measure(&paths, &files, &[]);
        let counted: Vec<&str> = health.figures.keys().copied().collect();
        let mut taken = COUNTED.to_vec();
        taken.sort_unstable();
        assert_eq!(
            counted, taken,
            "the measures held reads as none when left out aren't those counted"
        );
        // The merge net reads a count over its figure by its name here,
        // and one of any other make as a check that failed another way:
        // the make is `plain` and `NAMED` in
        // `tools/merge-net/src/watch/over.rs`, and this moves with them.
        let made = |letter: char| letter.is_ascii_lowercase() || letter.is_ascii_digit();
        let plain = |name: &&str| name.chars().all(|letter| made(letter) || letter == '-');
        assert!(
            counted
                .iter()
                .all(|name| !name.is_empty() && name.len() <= 64 && plain(name)),
            "a measure is named outside lower-case letters, digits and hyphens, or past 64 \
             bytes, so the merge net would hold main for a count `ready` merged over: \
             {counted:?}"
        );
    }

    #[test]
    fn a_figure_given_is_a_whole_count_once_for_each_measure() {
        let said = |words: &[&str]| -> Vec<String> {
            words.iter().map(|word| (*word).to_owned()).collect()
        };
        assert_eq!(
            given(&said(&["duplicated-lines=10761", "suppressions=564"])).unwrap(),
            held(&[("duplicated-lines", 10761.0), ("suppressions", 564.0)]),
            "the figures given weren't read"
        );
        for (words, refused) in [
            (
                vec!["duplicated-lines"],
                "held wants MEASURE=FIGURE, not duplicated-lines",
            ),
            (
                vec!["suppressions=56.4"],
                "suppressions is held at 56.4, which isn't a whole count",
            ),
            (
                vec!["suppressions=-1"],
                "suppressions is held at -1, which isn't a whole count",
            ),
            (
                vec!["suppressions=1", "suppressions=2"],
                "suppressions is held twice",
            ),
            (vec![], "held wants a MEASURE=FIGURE to hold"),
        ] {
            assert_eq!(
                given(&said(&words)),
                Err(refused.to_owned()),
                "{words:?} wasn't refused as it should be"
            );
        }
    }
}
