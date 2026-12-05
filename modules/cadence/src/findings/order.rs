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

    /// Whether this place covers a finding under `key` held by `owner`.
    fn holds(&self, key: Option<&str>, owner: Option<&str>) -> bool {
        self.covers.iter().any(|cover| {
            key.is_some_and(|k| k.starts_with(cover.as_str())) || owner == Some(cover.as_str())
        })
    }
}

/// The lines `late` gives, highest place in `order` first, each placed one
/// saying its place; one no place covers comes last, as everything else,
/// and lines of one place keep the order they came in.
#[must_use]
pub fn ranked(late: Vec<Late>, order: &[Place]) -> Vec<String> {
    let mut placed: Vec<(usize, String)> = late
        .into_iter()
        .map(|line| {
            order
                .iter()
                .enumerate()
                .find(|(_, p)| p.holds(line.key.as_deref(), line.owner.as_deref()))
                .map_or_else(
                    || (order.len(), line.text.clone()),
                    |(i, p)| {
                        (
                            i,
                            format!("{}, in Joel's order at {}: {}", line.text, i + 1, p.name),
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

    fn late(key: Option<&str>, owner: Option<&str>, text: &str) -> Late {
        Late {
            key: key.map(str::to_owned),
            owner: owner.map(str::to_owned),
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
                late(Some("crashes:chrome"), Some("C"), "Not on it: chrome"),
                late(Some("pain:x"), Some("RECEPT"), "Not on it: receptors"),
                late(Some("launcher.open.ms"), Some("L"), "Not on it: launcher"),
                late(None, None, "Not on it: 3 of the hour's red lines"),
                late(
                    Some("switch.minutes"),
                    Some("S"),
                    "Past its outside time: switch",
                ),
            ],
            &order,
        );
        assert_eq!(
            lines,
            [
                "Not on it: launcher, in Joel's order at 1: typing",
                "Past its outside time: switch, in Joel's order at 1: typing",
                "Not on it: receptors, in Joel's order at 2: receptors",
                "Not on it: chrome",
                "Not on it: 3 of the hour's red lines",
            ],
            "a line wasn't ranked by its place, by key prefix or owner, or the unplaced \
             weren't last in the order they came"
        );
    }

    #[test]
    fn with_no_order_the_lines_stay_as_they_came() {
        let lines = ranked(
            vec![
                late(Some("b"), None, "Not on it: b"),
                late(Some("a"), None, "Not on it: a"),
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
