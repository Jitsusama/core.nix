//! The held counts, made again for a yes kept past a move of main.
//!
//! A yes GitHub holds is kept, with nothing weighed, where main has
//! since moved no path of the head's but pages (`pull/still.rs`). The
//! checks that judge the whole tree were not built for it, the check
//! of held counts among them, and every merge moves what that one
//! reads. On 18 December a head was said yes to where what it landed
//! as counted 36943 repeated lines, at the figure. In the 59 seconds
//! before its merge main took nine more by other merges, none in a
//! path of the head's, so the yes was found kept, nothing was counted
//! and main stood nine over: the check failed there for every head
//! until a fold landed.
//!
//! So where a kept yes is found and main has moved since it was said,
//! that one check is built at what the head lands as on main as it
//! is, which takes seconds. Where it passes the yes stands. Where it
//! fails for a count over its figure, main's own count is read as a
//! refusal reads it (`held.rs`): a count the head raises over what
//! main alone counts lets the yes go, and the head is weighed as it
//! would have been, which refuses it with its rise and the room. A
//! count that is over and no higher than main's alone is main's own
//! red, which holds no head, and the yes stands.
//!
//! A count that can't be made leaves the yes standing, and is said:
//! a machine that builds none of the checks, a nix that doesn't run
//! or is stopped, a check that fails another way, a main whose own
//! count nix doesn't say. The run on the main that holds the merge
//! counts then, as it did for every kept yes before.
//!
//! The same count is made for a yes weighed here that would stand
//! past a move of main by paths, where the head moves the file of
//! figures or main moved it under the weighing (`weighed/apart.rs`).
//! What a count that can't be made does to that yes is said there:
//! it is given here apart from a yes that stands, up to why.

use std::collections::BTreeMap;
use std::path::Path;

use super::{CHECK, Main, at_main, count, over_alone};
use crate::SYSTEM;
use crate::state::short;

/// What the held counts, made again, say of a kept yes.
#[derive(Debug, PartialEq)]
pub(in crate::ready) enum Counted {
    /// The yes stands, and this is said of the count.
    Stands(String),
    /// The count couldn't be made, which is said up to why: what
    /// that does to the yes is its asker's to say after it.
    Unmade(String),
    /// The head raises a count that is over its figure where it
    /// lands, so its yes is let go for this.
    Crossed(String),
}

/// How a build of the check ended at what a head lands as.
#[derive(Debug, PartialEq)]
enum Built {
    /// It passed: no count is over its figure there.
    Under,
    /// It failed, nix saying this.
    Failed(String),
    /// It wasn't built, for this.
    Unmade(String),
}

/// The yes GitHub holds, as a count made again for it is said.
const KEPT: &str = "the yes GitHub holds on";

/// The yes weighed in this ask, as a count made again for it is said.
const WEIGHED: &str = "the yes weighed here for";

/// What follows a count that couldn't be made, said as `said`, where
/// the yes stands all the same.
pub(in crate::ready) fn uncounted(said: &str) -> String {
    format!(
        "{said}; the yes stands uncounted, and the run on the main that holds the merge \
         counts them"
    )
}

/// What the held counts say of the yes GitHub holds on `commit`,
/// made again at what it lands as on origin's `main`, which has
/// moved since that yes: built and read here, in the checkout `ready`
/// is asked in.
pub(in crate::ready) fn counted(commit: &str, main: &str) -> Counted {
    made(KEPT, commit, main)
}

/// [`counted`], of the yes weighed in this ask for `commit`, where
/// origin's `main` moved under the weighing.
pub(in crate::ready) fn counted_weighed(commit: &str, main: &str) -> Counted {
    made(WEIGHED, commit, main)
}

/// [`counted`], of the yes said as `yes`.
fn made(yes: &str, commit: &str, main: &str) -> Counted {
    let lands = crate::git(&["rev-parse", "--show-toplevel"]).and_then(|top| {
        if !super::super::builds_here() {
            return Err(format!("this machine builds no check for {SYSTEM}"));
        }
        let lands = super::super::lands_as(Path::new("."), main, commit)?;
        Ok((top, lands))
    });
    let (top, built) = match lands {
        Ok((top, lands)) => {
            eprintln!(
                "merge-net: origin's main has moved since {yes} {}, so \
                 {CHECK} is built alone at what it lands as there, {}, here",
                short(commit),
                short(&lands)
            );
            let built = built_at(&top, &lands);
            (top, built)
        }
        Err(why) => (String::new(), Built::Unmade(why)),
    };
    at_main(&top, main, |mains| {
        counted_by(yes, (commit, main), &built, mains)
    })
}

/// The check of held counts, built at `lands`, a commit of the
/// checkout at `top`, within what a build of one check is given.
fn built_at(top: &str, lands: &str) -> Built {
    let of = format!("git+file://{top}?rev={lands}#checks.{SYSTEM}.{CHECK}");
    let within = super::super::within(1);
    let mut nix = super::super::bounded(within);
    match nix.args(["build", "--no-link", "-L", of.as_str()]).output() {
        Err(error) => Built::Unmade(format!("nix didn't run: {error}")),
        Ok(ran) if ran.status.success() => Built::Under,
        Ok(ran) if stopped(ran.status) => Built::Unmade(format!(
            "its build there was stopped, not done within {within} seconds"
        )),
        Ok(ran) => {
            let said = [ran.stdout, ran.stderr].concat();
            Built::Failed(String::from_utf8_lossy(&said).into_owned())
        }
    }
}

/// Whether a nix that ended as `ended` was stopped at its limit.
fn stopped(ended: std::process::ExitStatus) -> bool {
    ended
        .code()
        .is_some_and(|code| super::super::STOPPED.contains(&code))
}

/// [`made`], of a check that ended as `built` at what `commit`
/// lands as on origin's `main`, whose own counts `mains` reads.
fn counted_by(yes: &str, (commit, main): (&str, &str), built: &Built, mains: &Main) -> Counted {
    let opens = |made: &str| {
        format!(
            "the held counts {made} made again for {yes} {}, at what it \
             lands as on origin's main ({}), which has moved since",
            short(commit),
            short(main)
        )
    };
    let unmade = |why: &str| Counted::Unmade(format!("{}: {why}", opens("weren't")));
    let said = match built {
        Built::Under => {
            return Counted::Stands(format!(
                "{}: none is over its figure there, so the yes stands",
                opens("were")
            ));
        }
        Built::Unmade(why) => return unmade(why),
        Built::Failed(said) => said,
    };
    let Some(over) = over_alone(said) else {
        return unmade("the check failed there another way than by a count over its figure");
    };
    let Some(log) = (mains.logged)() else {
        return unmade("nix says nothing of what origin's main alone counts");
    };
    let alone: BTreeMap<&str, (u64, u64)> = log.lines().filter_map(count).collect();
    let (mut raised, mut mains_own) = (Vec::new(), Vec::new());
    for (name, &(landed, figure)) in &over {
        let there = format!("{name} counts {landed} there against the {figure} it is held at");
        let at_main = alone.get(name).copied();
        match at_main.or_else(|| (mains.held)(name).map(|held| (held, held))) {
            Some((apart, held)) if held == figure && landed <= apart => mains_own.push(format!(
                "{there}, no more than origin's main alone counts ({apart})"
            )),
            Some((apart, held)) if held == figure => raised.push(format!(
                "{there}, {} more than origin's main alone counts ({apart})",
                landed - apart
            )),
            _ => raised.push(format!(
                "{there}, which origin's main holds at another figure or at none"
            )),
        }
    }
    if raised.is_empty() {
        return Counted::Stands(format!(
            "{}: {}, so the head raises none and the yes stands; that red is main's own, \
             which a fold on main mends",
            opens("were"),
            mains_own.join("; ")
        ));
    }
    Counted::Crossed(format!(
        "main has since moved, and what the head lands as on it is over a held count the \
         head raises: {}; fold what the head adds to it, or ask again once a fold on main \
         leaves room",
        raised.join("; ")
    ))
}

#[cfg(test)]
mod tests {
    use super::super::tests::{UNDER_ITS, main_by, mains_log, nix_said};
    use super::*;

    const HEAD: &str = "0123456789abcdef0123456789abcdef01234567";
    const MAIN: &str = "aaaabbbbccccddddeeeeffff0000111122223333";

    /// What is said as the counts are made again, up to what they say.
    const MADE: &str = "the held counts were made again for the yes GitHub holds on \
                        0123456789ab, at what it lands as on origin's main (aaaabbbbcccc), \
                        which has moved since: ";

    /// What a kept yes is told where the check, built at what its
    /// head lands as, says `repeated` lines against the 38115 they
    /// are held at, and main's own log says `alone`.
    fn over(repeated: u32, alone: Option<u32>) -> Counted {
        let log = || alone.map(|alone| mains_log(alone, false));
        let built = Built::Failed(nix_said(repeated, 50645, UNDER_ITS));
        counted_by(KEPT, (HEAD, MAIN), &built, &main_by(&log))
    }

    // As on 18 December: a head's yes was said where it landed at the
    // figure, other merges took nine lines of main's room before its
    // merge, and the yes, found kept, landed main nine over.
    #[test]
    fn a_kept_yes_is_let_go_where_main_took_the_room_and_the_head_raises_the_count() {
        let crossed = |more: &str| {
            Counted::Crossed(format!(
                "main has since moved, and what the head lands as on it is over a held \
                 count the head raises: duplicated-lines counts 38124 there against the \
                 38115 it is held at, {more}; fold what the head adds to it, or ask again \
                 once a fold on main leaves room"
            ))
        };
        assert_eq!(
            [over(38124, Some(38119)), over(38124, Some(38115))],
            [
                crossed("5 more than origin's main alone counts (38119)"),
                crossed("9 more than origin's main alone counts (38115)"),
            ],
            "a kept yes whose head lands nine repeated lines over the figure, five of \
             them its own over a main four over, or all nine over a main at the figure \
             whose log names no such count, wasn't let go with the figures"
        );
    }

    #[test]
    fn a_kept_yes_stands_where_the_head_raises_no_count_that_is_over() {
        let passed = counted_by(KEPT, (HEAD, MAIN), &Built::Under, &main_by(&|| None));
        assert_eq!(
            [over(38124, Some(38124)), over(38120, Some(38124)), passed],
            [
                Counted::Stands(format!(
                    "{MADE}duplicated-lines counts 38124 there against the 38115 it is \
                     held at, no more than origin's main alone counts (38124), so the head \
                     raises none and the yes stands; that red is main's own, which a fold \
                     on main mends"
                )),
                Counted::Stands(format!(
                    "{MADE}duplicated-lines counts 38120 there against the 38115 it is \
                     held at, no more than origin's main alone counts (38124), so the head \
                     raises none and the yes stands; that red is main's own, which a fold \
                     on main mends"
                )),
                Counted::Stands(format!(
                    "{MADE}none is over its figure there, so the yes stands"
                )),
            ],
            "a kept yes was let go, or stood with the wrong words, where its head lands \
             over a figure by main's lines alone, lowers a count main is over, or lands \
             over no figure"
        );
    }

    #[test]
    fn a_count_that_cant_be_made_is_said_and_the_yes_stands() {
        let unmade = |why: &str| {
            Counted::Unmade(format!(
                "the held counts weren't made again for the yes GitHub holds on \
                 0123456789ab, at what it lands as on origin's main (aaaabbbbcccc), which \
                 has moved since: {why}"
            ))
        };
        let by = |built: Built| counted_by(KEPT, (HEAD, MAIN), &built, &main_by(&|| None));
        let stopped = "error: interrupted by the user\n".to_owned();
        assert_eq!(
            [
                by(Built::Unmade("nix didn't run: no such file".to_owned())),
                by(Built::Failed(stopped)),
                over(38124, None),
            ],
            [
                unmade("nix didn't run: no such file"),
                unmade("the check failed there another way than by a count over its figure"),
                unmade("nix says nothing of what origin's main alone counts"),
            ],
            "a count that couldn't be made wasn't said so, apart from a yes that stands, \
             where nix didn't run, the check ended another way than by a count, or nix \
             said nothing of main's own count"
        );
        assert_eq!(
            uncounted("the counts weren't made: no nix"),
            "the counts weren't made: no nix; the yes stands uncounted, and the run on the \
             main that holds the merge counts them",
            "a yes that stands past a count that couldn't be made isn't said to stand \
             uncounted, or not who counts then"
        );
    }

    #[test]
    fn a_count_made_again_for_a_yes_weighed_here_is_said_of_that_yes() {
        let by = |built: Built| counted_by(WEIGHED, (HEAD, MAIN), &built, &main_by(&|| None));
        let opens = |made: &str| {
            format!(
                "the held counts {made} made again for the yes weighed here for \
                 0123456789ab, at what it lands as on origin's main (aaaabbbbcccc), which \
                 has moved since: "
            )
        };
        assert_eq!(
            [
                by(Built::Under),
                by(Built::Unmade("nix didn't run: no such file".to_owned()))
            ],
            [
                Counted::Stands(format!(
                    "{}none is over its figure there, so the yes stands",
                    opens("were")
                )),
                Counted::Unmade(format!("{}nix didn't run: no such file", opens("weren't"))),
            ],
            "a count made again under a weighing is said of the yes GitHub holds, which \
             no status may yet say, or not of the head and the main it was made at"
        );
    }
}
