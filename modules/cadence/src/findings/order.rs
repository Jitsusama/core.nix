//! Joel's order of importance, which ranks what the day says is not on it.
//! He ruled on 4 December that no date is a target: each lane works the
//! most important thing it holds, so what an orchestrator is told first is
//! what sits highest in his order, never what is most overdue.

use crate::findings::hubs::Late;

/// One place in the order, highest first: its name, and what it covers,
/// each either a prefix of a finding's key or an owner's address.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Place {
    pub name: String,
    pub covers: Vec<String>,
}

impl Place {
    /// Reads `name=cover,cover` as the day's `--place` gives it, or none
    /// when it names no place or covers nothing.
    #[must_use]
    pub fn parse(flag: &str) -> Option<Self> {
        let (name, covers) = flag.split_once('=')?;
        let covers: Vec<String> = covers
            .split(',')
            .map(str::trim)
            .filter(|c| !c.is_empty())
            .map(str::to_owned)
            .collect();
        (!name.trim().is_empty() && !covers.is_empty()).then(|| Self {
            name: name.trim().to_owned(),
            covers,
        })
    }

    /// Whether this place covers any of `keys`, by a prefix, or any of
    /// `owners`, by address in either case, as addresses are read
    /// elsewhere.
    fn holds(&self, keys: &[String], owners: &[String]) -> bool {
        self.covers.iter().any(|cover| {
            keys.iter().any(|k| k.starts_with(cover.as_str()))
                || owners.iter().any(|o| o.eq_ignore_ascii_case(cover))
        })
    }
}

/// The lines `late` gives, highest place in `order` first, each placed one
/// opening with its place; one no place covers comes last, as everything
/// else, and lines of one place keep the order they came in. A line is in
/// the highest place any of its keys or owners takes, so the hour's red
/// count goes as high as its highest red line. A finding whose owner left
/// is placed by its key, or by the owner a hub round first took it from.
#[must_use]
pub fn ranked(late: Vec<Late>, order: &[Place]) -> Vec<String> {
    let mut placed: Vec<(usize, String)> = late
        .into_iter()
        .map(|line| {
            order
                .iter()
                .enumerate()
                .find(|(_, p)| p.holds(&line.keys, &line.owners))
                .map_or_else(
                    || (order.len(), line.text.clone()),
                    |(i, p)| {
                        (
                            i,
                            format!(
                                "Place {} of Joel's order ({}): {}",
                                i + 1,
                                p.name,
                                line.text
                            ),
                        )
                    },
                )
        })
        .collect();
    placed.sort_by_key(|(at, _)| *at);
    placed.into_iter().map(|(_, text)| text).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn late(keys: &[&str], owners: &[&str], text: &str) -> Late {
        Late {
            keys: keys.iter().map(|k| (*k).to_owned()).collect(),
            owners: owners.iter().map(|o| (*o).to_owned()).collect(),
            text: text.to_owned(),
        }
    }

    #[test]
    fn a_place_reads_its_name_and_covers_or_none() {
        assert_eq!(
            [
                Place::parse("typing=switch., LAUNCH1"),
                Place::parse("no-covers= , "),
                Place::parse("=switch."),
                Place::parse(" =switch."),
                Place::parse("no-equals"),
            ],
            [
                Some(Place {
                    name: "typing".to_owned(),
                    covers: vec!["switch.".to_owned(), "LAUNCH1".to_owned()],
                }),
                None,
                None,
                None,
                None,
            ],
            "a place lost its name or a cover, or one naming nothing was read"
        );
    }

    #[test]
    fn what_is_not_on_it_goes_highest_place_first_and_the_unplaced_last() {
        let order = [
            Place::parse("typing=switch.,launcher.").unwrap_or_default(),
            Place::parse("receptors=RECEPT").unwrap_or_default(),
        ];
        let lines = ranked(
            vec![
                late(&["crashes:chrome"], &["C"], "Not on it: chrome"),
                late(&["pain:x"], &["recept"], "Not on it: receptors"),
                late(&["launcher.open.ms"], &["L"], "Not on it: launcher"),
                late(&["units"], &[], "Not on it: an owner gone"),
                late(&["switch.minutes"], &["S"], "Past its outside time: switch"),
            ],
            &order,
        );
        assert_eq!(
            lines,
            [
                "Place 1 of Joel's order (typing): Not on it: launcher",
                "Place 1 of Joel's order (typing): Past its outside time: switch",
                "Place 2 of Joel's order (receptors): Not on it: receptors",
                "Not on it: chrome",
                "Not on it: an owner gone",
            ],
            "a line wasn't ranked by its place, by key prefix or owner in any case, or the \
             unplaced weren't last in the order they came"
        );
    }

    /// A line two places cover goes to the higher, whichever of its keys
    /// or owners takes it there, as the hour's red count does with its
    /// red lines; an owner a hub round took it from still places it.
    #[test]
    fn a_line_two_places_cover_takes_the_higher() {
        let order = [
            Place::parse("typing=switch.").unwrap_or_default(),
            Place::parse("receptors=RECEPT,pain:units").unwrap_or_default(),
        ];
        let lines = ranked(
            vec![
                late(&["pain:x"], &["H", "RECEPT"], "Not on it: moved"),
                // Both places cover it, the lower first among its keys.
                late(
                    &["pain:units", "switch.minutes"],
                    &["U"],
                    "Not on it: 2 of the hour's red lines",
                ),
            ],
            &order,
        );
        assert_eq!(
            lines,
            [
                "Place 1 of Joel's order (typing): Not on it: 2 of the hour's red lines",
                "Place 2 of Joel's order (receptors): Not on it: moved",
            ],
            "a line wasn't placed by the highest place any of its keys or owners takes"
        );
    }

    #[test]
    fn with_no_order_the_lines_stay_as_they_came() {
        let lines = ranked(
            vec![
                late(&["b"], &[], "Not on it: b"),
                late(&["a"], &[], "Not on it: a"),
            ],
            &[],
        );
        assert_eq!(
            lines,
            ["Not on it: b", "Not on it: a"],
            "no order still moved a line"
        );
    }
}
