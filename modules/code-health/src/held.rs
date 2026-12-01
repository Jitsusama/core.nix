//! A measure held at a count at each change rather than judged each hour:
//! a repository whose count was ruled a ratchet holds it in its checks,
//! so a change raising it fails at its own review, said to its author,
//! rather than asked of a folder's owner the hour after it merged. A
//! count fallen under its figure passes, said, so the figure is lowered
//! to keep it.

use std::collections::BTreeMap;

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

/// Each held measure's count in `figures` against its figure; refused,
/// naming those it can, when one isn't counted in the tree read.
pub fn judge(figures: &BTreeMap<&str, f64>, held: &[(String, f64)]) -> Result<Held, String> {
    let mut judged = Held::default();
    for (measure, figure) in held {
        let count = *figures.get(measure.as_str()).ok_or_else(|| {
            let counted: Vec<&str> = figures.keys().copied().collect();
            format!(
                "{measure} isn't counted in this tree; held takes one of {}",
                counted.join(", ")
            )
        })?;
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
    fn a_measure_the_tree_doesnt_count_is_refused() {
        let figures = BTreeMap::from([("duplicated-lines", 1.0)]);
        let refused = judge(&figures, &held(&[("edit-to-merge", 30.0)])).unwrap_err();
        assert!(
            refused.starts_with("edit-to-merge isn't counted in this tree")
                && refused.ends_with("one of duplicated-lines"),
            "a measure not counted wasn't refused naming what is: {refused}"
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
