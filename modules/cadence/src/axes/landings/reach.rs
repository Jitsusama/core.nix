//! When one merge of core's reached the laptop, asked a merge at a time,
//! for the hour's count of the pieces Joel has seen. It is the reading
//! the bill for each change rests on, from the same sources: a change
//! reached him when the first update that built a core holding it
//! ended, and one that moved the harness's folder alone when his install
//! first moved to a commit holding it.

use std::path::Path;

use super::{Sources, built, gather_both, merges};

/// Core's sources and the harness's, as read from the machine once.
#[derive(Debug, Default)]
pub struct Reach {
    core: Sources,
    harness: Sources,
}

impl Reach {
    /// Reads both from the machine, as [`gather_both`] does: nothing is
    /// fetched, and a source that doesn't read holds nothing, so none of
    /// its merges reads as reached.
    #[must_use]
    pub fn read(folder: &Path, now: i64) -> Self {
        let runtime = super::super::readings::runtime_dir();
        let (core, harness) = gather_both(folder, &runtime, now);
        Reach { core, harness }
    }

    /// When the merge `sha` of core's main reached the laptop, in
    /// seconds; none where it hasn't, or the days read don't hold it.
    #[must_use]
    pub fn at(&self, sha: &str) -> Option<i64> {
        if self.core.beside.contains(sha) {
            first_built(&self.harness, sha)
        } else {
            first_built(&self.core, sha)
        }
    }
}

/// When the first of `s`'s looks to build the merge `sha`, or a later
/// commit of its main, ended. A look at a commit the main read doesn't
/// hold, as one built from a branch, says nothing of it.
fn first_built(s: &Sources, sha: &str) -> Option<i64> {
    // Newest first, so a commit holds every one at or after its place.
    let merges = merges(&s.main);
    let place = merges.iter().position(|(one, _, _)| *one == sha)?;
    s.looks
        .iter()
        .filter(|look| {
            merges
                .iter()
                .position(|(one, _, _)| built(look, one))
                .is_some_and(|held| held <= place)
        })
        .map(|look| look.at)
        .min()
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;
    use crate::records::Look;

    /// A sha of one hex digit forty times, so no two share a prefix.
    fn sha(n: u8) -> String {
        format!("{n:x}").repeat(40)
    }

    /// A main of so many merges, numbered from 1, oldest first, as its
    /// log gives them, newest first.
    fn main(merges: u8) -> String {
        let mut lines: Vec<String> = (1..=merges)
            .map(|n| {
                format!(
                    "{} {} Merge pull request #{n} from a/b",
                    sha(n),
                    1000 + i64::from(n)
                )
            })
            .collect();
        lines.reverse();
        lines.join("\n")
    }

    fn look(at: i64, core: &str) -> Look {
        Look {
            at,
            core: core.to_owned(),
            switched: true,
        }
    }

    #[test]
    fn a_merge_reached_him_at_the_first_look_that_built_it_or_a_later_one() {
        let reach = Reach {
            core: Sources {
                main: main(4),
                looks: vec![
                    look(9000, &sha(4)),
                    look(5000, &sha(1)),
                    look(7000, &sha(3)),
                    // Built from a branch: no commit of main's.
                    look(6000, &sha(9)),
                ],
                ..Sources::default()
            },
            harness: Sources::default(),
        };
        assert_eq!(reach.at(&sha(1)), Some(5000), "the look that built it");
        assert_eq!(reach.at(&sha(2)), Some(7000), "the first look past it");
        assert_eq!(reach.at(&sha(3)), Some(7000), "its own look, not a later");
        assert_eq!(reach.at(&sha(4)), Some(9000), "the newest, built last");
        assert_eq!(reach.at(&sha(9)), None, "a commit main doesn't hold");
    }

    #[test]
    fn a_merge_no_look_has_built_hasnt_reached_him() {
        let reach = Reach {
            core: Sources {
                main: main(3),
                looks: vec![look(5000, &sha(1))],
                ..Sources::default()
            },
            harness: Sources::default(),
        };
        assert_eq!(
            reach.at(&sha(2)),
            None,
            "a look at an older commit built it"
        );
        assert_eq!(Reach::default().at(&sha(1)), None, "nothing read");
    }

    #[test]
    fn a_merge_his_install_alone_brings_reached_him_when_the_install_moved() {
        // The second merge moved the harness's folder alone: an update
        // built past it at 5000, and his install moved to it at 8000,
        // named short as pi-packages names a version.
        let reach = Reach {
            core: Sources {
                main: main(3),
                beside: BTreeSet::from([sha(2)]),
                looks: vec![look(5000, &sha(3))],
                ..Sources::default()
            },
            harness: Sources {
                main: format!("{} 1002 Merge pull request #2 from a/b", sha(2)),
                looks: vec![look(8000, &sha(2)[..8])],
                ..Sources::default()
            },
        };
        assert_eq!(
            reach.at(&sha(2)),
            Some(8000),
            "by the install, not the update"
        );
        assert_eq!(reach.at(&sha(3)), Some(5000), "a merge an update brings");
        let unmoved = Reach {
            harness: Sources::default(),
            ..reach
        };
        assert_eq!(unmoved.at(&sha(2)), None, "an install that hasn't moved");
    }
}
