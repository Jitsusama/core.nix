//! A head is judged by its own rise in a held count against the room
//! at the main its gate was joined on.
//!
//! The check of held counts is built at what a head lands as on
//! origin's main as it stands, so it counts every line that landed
//! since the head's gate ran. On the night of 16 December main stood
//! two to four repeated lines under its figure. Heads green twice,
//! whose rise of eight or nine fitted the room when their gate was
//! joined on a main, were refused at the merge because other merges
//! had taken the room meanwhile, and each cost its writer a fold, a
//! new commit and a new gate. The ruling that night: a change is
//! judged by its own rise against the main its gate was joined on,
//! and `ready` does not judge the count again for lines that landed
//! since.
//!
//! So where the build at the merge fails, the other checks pass
//! there, built without this one, and this one built alone fails as
//! code-health ends for a count over its figure, each count over is
//! read three times: at the merge, at origin's main and at the main
//! the head's gate was joined on (`joined.rs`). The head's rise is
//! the merge's count less origin's main's, and the room is the figure
//! less what the gate's main counted. A head merges where each rise
//! fits its room, which is said beside its yes. One whose rise
//! doesn't fit is told the larger of the two rooms, that one or
//! origin's main's as it stands, and how many lines to fold.
//!
//! A count is read from the log of the check at its commit, and a
//! log names no line for a count that stands at its figure: such a
//! count is read as the figure, where the tree at that commit holds
//! the count at one (`tests/rules/held-counts.nix`).
//!
//! What this gives up: main may stand over a figure by the rises of
//! the heads in flight, each of which fitted the room at its own
//! gate's main, and two heads joined on one main each have that
//! main's whole room. A head joined on a main already over has no
//! room, and merges only by raising nothing. Main's own check then
//! fails from the merge that crossed the figure until a fold or the
//! figure's keeper brings it back under. That fold is the writer's
//! of the head that merged over the figure, which the line beside
//! its yes says: on 17 December a head's rise of 28 took main over
//! and its writer folded them within the hour, by a line that named
//! a fold and not whose it was.
//!
//! Nothing else the check holds is given up. A figure that differs at
//! any of the three commits, a count or a main that can't be read,
//! another check failing at the merge, or the check failing any other
//! way leaves the head refused as it was (`held.rs`).
//!
//! Such a head is told why its own rise wasn't weighed, in a line
//! before its refusal. The refusal ends with the room origin's main
//! has and how many lines to fold, which reads as a rise that fitted
//! no room: a writer who folds, commits and gates again for a main
//! nix couldn't read in time pays what the ruling was to spare. And
//! where a build of the weighing was stopped, killed or never begun,
//! nothing was learnt of the head, so its no is one that is written
//! over no yes (`ready/stands.rs`).

use std::path::Path;

use super::super::{Build, Ended, Unbuilt};
use super::{CHECK, Rise, count, over, roomed};
use crate::state::short;

/// How code-health ends where a count is over its figure, and the
/// builder of the check with it, which runs it last.
const OVER_ENDS: &str = "77";

/// Where the tree keeps the figures its counts are held at.
const FIGURES: &str = "tests/rules/held-counts.nix";

/// What is said before the builds that weigh a head's own rise.
const WEIGHS: &str = "the merge fails for a held count, so it is built there twice, once for \
                      the other checks without that one and once for that one alone, to \
                      weigh this head's own rise against the room at the main its gate was \
                      joined on";

/// What is said after the rises of a head that merges over a figure.
const AFTER: &str = "Main counts over a figure from this merge until a fold or the figure's \
                     keeper brings it back under, and the fold of what this head adds is its \
                     writer's to cut: put it up as a change after this merge";

/// How the line opens that says why a head's own rise wasn't weighed.
const UNWEIGHED: &str = "this head's own rise wasn't weighed against the room at the main its \
                         gate was joined on";

/// What the check of held counts said at a commit.
pub(super) struct There<'a> {
    /// The commit, by its whole name.
    pub at: &'a str,
    /// What the check said there: its log, or what nix echoed of it.
    pub said: &'a str,
}

/// The figure the tree at a commit holds a count at, asked with the
/// commit and the count's name.
pub(super) type Held<'a> = &'a dyn Fn(&str, &str) -> Option<u64>;

impl There<'_> {
    /// The count `name` and its figure there: as the check's line of
    /// it says, or, where the check counted and said no line of it,
    /// the figure `held` gives for both, since the check says nothing
    /// of a count at its figure. None where the check counted nothing.
    fn counts(&self, name: &str, held: Held) -> Option<(u64, u64)> {
        let mut counts = self.said.lines().filter_map(count).peekable();
        counts.peek()?;
        counts
            .find(|(named, _)| *named == name)
            .map(|(_, counted)| counted)
            .or_else(|| held(self.at, name).map(|figure| (figure, figure)))
    }
}

/// How a head stands by its own rise in each count over its figure
/// at the merge.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Judged {
    /// Each rise fits the room at the main its gate was joined on:
    /// what is said beside its yes.
    Fits(String),
    /// A rise fits no room: what its refusal goes on to say.
    Short(String),
    /// A count, a figure or a main couldn't be read, or the head
    /// raises nothing: it is refused as it was, and this is why its
    /// rise wasn't weighed.
    Unread(String),
}

/// Why a rise in `name`, held at `figure` at the merge, isn't weighed
/// by what the check said at `at`, which is `which` commit.
fn uncounted(name: &str, figure: u64, which: &str, at: &str) -> Judged {
    Judged::Unread(format!(
        "what the check of held counts said at {}, {which}, gives no count of {name} held \
         at {figure}, the figure the merge holds it at",
        short(at)
    ))
}

/// What the main a head's gate was joined on is called.
const ITS_JOIN: &str = "the main its gate was joined on";

/// How a head stands whose merge the check fails for a count alone,
/// saying `at_merge` there, by what the check said at origin's `main`
/// and at each of `joins`, the mains its gates were joined on, with
/// `held` giving a tree's figure for a count no line names.
pub(super) fn judged(at_merge: &str, main: &There, joins: &[There], held: Held) -> Judged {
    let (mut fits, mut short_of) = (Vec::new(), Vec::new());
    for (name, (merged, figure)) in over(at_merge) {
        // A head that moved the figure is weighed by no room of main's.
        let at_main = main
            .counts(name, held)
            .filter(|(_, mains)| *mains == figure);
        let Some((at_main, _)) = at_main else {
            return uncounted(name, figure, "origin's main", main.at);
        };
        // A count the head doesn't raise is main's own, over there too.
        let Some(by) = merged.checked_sub(at_main).filter(|by| *by > 0) else {
            continue;
        };
        // A head that moves both folders with a gate is held to the
        // lesser of the rooms at their two mains.
        let mut least: Option<(u64, u64, &str)> = None;
        for join in joins {
            let counts = join
                .counts(name, held)
                .filter(|(_, joins)| *joins == figure);
            let Some((counted, _)) = counts else {
                return uncounted(name, figure, ITS_JOIN, join.at);
            };
            let room = figure.saturating_sub(counted);
            if least.is_none_or(|(least, ..)| room < least) {
                least = Some((room, counted, join.at));
            }
        }
        let Some((room, counted, at)) = least else {
            return Judged::Unread(format!("no main was read as {ITS_JOIN}"));
        };
        let rise = Rise {
            name,
            by,
            at_main,
            at_merge: merged,
            figure,
        };
        let (opens, at) = (rise.counted(), short(at));
        if by <= room {
            fits.push(format!(
                "{opens}, {} over the figure {figure}, and merges all the same: its rise \
                 fits the room of {room} at {at}, {ITS_JOIN}, the \
                 figure less the {counted} counted there",
                merged.saturating_sub(figure)
            ));
        } else if room > figure.saturating_sub(at_main) {
            short_of.push(format!(
                "{opens}, and the room was {room} at {at}, the main its gate was joined \
                 on, the figure {figure} less the {counted} counted there: fold {} of \
                 what it adds, or more",
                by - room
            ));
        } else {
            short_of.push(rise.told());
        }
    }
    match (fits.is_empty(), short_of.is_empty()) {
        (_, false) => Judged::Short(short_of.join("; ")),
        (false, true) => Judged::Fits(format!("{}. {AFTER}", fits.join("; "))),
        (true, true) => {
            Judged::Unread("it raises no count that is over its figure at the merge".to_owned())
        }
    }
}

/// Whether nix, saying `said` of a build, names a builder that ended
/// as code-health does for a count over its figure.
pub(super) fn ended_over(said: &str) -> bool {
    said.lines()
        .map(str::trim_start)
        .filter(|line| {
            line.starts_with("Reason: builder failed") || line.starts_with("error: builder for '")
        })
        .filter_map(|line| line.split_once("failed with exit code "))
        .any(|(_, code)| {
            let code: String = code.chars().take_while(char::is_ascii_digit).collect();
            code == OVER_ENDS
        })
}

/// The figure `text`, a tree's file of figures, holds `name` at: the
/// first line that reads `name = N;`, as code-health reads the file.
fn figure_in(text: &str, name: &str) -> Option<u64> {
    text.lines().find_map(|line| {
        let figure = line.trim().strip_prefix(name)?.strip_prefix(" = ")?;
        figure.strip_suffix(';')?.parse().ok()
    })
}

/// The figure the tree at the commit `at` holds the count `name` at,
/// in the repository at `repo`: none where git shows no such file
/// there, or the file no such figure.
pub(super) fn held_in(repo: &Path, at: &str, name: &str) -> Option<u64> {
    figure_in(&crate::ready::text_at(repo, at, FIGURES).ok()?, name)
}

/// What weighing a head's own rise asks of the machine.
pub(super) struct Asks<'a> {
    /// Builds the checks it is given at the commit it is given.
    pub build: Build<'a>,
    /// What the check of held counts said at a commit, where nix says.
    pub logged: &'a dyn Fn(&str) -> Option<String>,
    /// The figure a commit's tree holds a count at.
    pub held: Held<'a>,
    /// The mains the head's gates were joined on, or why none is read.
    pub joined: &'a dyn Fn() -> Result<Vec<String>, String>,
    /// Says a line to whoever asked.
    pub say: &'a dyn Fn(&str),
    /// Marks the no in hand as one that learnt nothing of the head.
    pub unjudged: &'a dyn Fn(),
}

/// How a build of `asks` that learnt nothing of its checks `ended`,
/// which is marked as learning nothing of the head; else `failed`,
/// where it ended by itself, a check having failed or nix having
/// said why it built none.
fn ended_as(ended: Ended, failed: &'static str, asks: &Asks) -> &'static str {
    let how = match ended {
        Ended::Itself | Ended::Builder(_) => return failed,
        Ended::Stopped => "was stopped at its limit",
        Ended::Killed => "was ended by a signal",
        Ended::Unrun => "wasn't begun, nix not having run here",
    };
    (asks.unjudged)();
    how
}

/// What the check of held counts said, built alone at `lands` after
/// the `rest` of a head's checks were built there without it, where
/// those pass and it fails as code-health ends for a count over its
/// figure: else why the head's rise isn't weighed.
fn alone_at(lands: &str, rest: &[&str], asks: &Asks) -> Result<String, String> {
    if let Some(Err(unbuilt)) = (!rest.is_empty()).then(|| (asks.build)(lands, rest)) {
        let failed = "failed, so a count isn't all it fails for";
        let how = ended_as(unbuilt.ended, failed, asks);
        return Err(format!("the build of the other checks at the merge {how}"));
    }
    let how = match (asks.build)(lands, &[CHECK]) {
        Err(Unbuilt {
            ended: Ended::Builder(_),
            said,
        }) if ended_over(&said) => return Ok(said),
        Ok(()) => "passed",
        Err(unbuilt) => {
            let failed = "failed another way than for a count over its figure";
            ended_as(unbuilt.ended, failed, asks)
        }
    };
    Err(format!(
        "the build of the check of held counts alone at the merge {how}"
    ))
}

/// What the check of held counts said at each of `joins`, the mains
/// a head's gates were joined on, as `asks` reads it: else why the
/// head's rise isn't weighed, which is marked as learning nothing of
/// the head, nix having said nothing in the time it had.
fn logs_of(joins: &[String], asks: &Asks) -> Result<Vec<String>, String> {
    joins
        .iter()
        .map(|join| {
            (asks.logged)(join).ok_or_else(|| {
                (asks.unjudged)();
                format!(
                    "nix said nothing of the check of held counts at {}, {ITS_JOIN}, by \
                     its kept log or by building it there",
                    short(join)
                )
            })
        })
        .collect()
}

/// `refused`, the refusal of a head at `lands`, what it lands on
/// origin's `main` as, where `checks` were built: taken back, with
/// what is said beside the yes, where the merge fails for a held
/// count alone and each rise of the head's own fits the room at the
/// main its gate was joined on; else ended as [`roomed`] ends it, or
/// with the room at that main where it is the larger. Where the rise
/// couldn't be weighed against that room, why is said first.
pub(super) fn fitted_by(
    refused: String,
    (lands, main): (&str, &str),
    checks: &[&str],
    asks: &Asks,
) -> Result<(), String> {
    if over(&refused).is_empty() {
        return Err(refused);
    }
    let mains = (asks.logged)(main);
    let Some(at_main) = mains.as_deref() else {
        return Err(refused);
    };
    let as_it_was = |refused: String, why: &str| {
        (asks.say)(&format!("{UNWEIGHED}: {why}"));
        roomed(refused, &|| mains.clone())
    };
    let joins = match (asks.joined)() {
        Ok(joins) => joins,
        Err(why) => return Err(as_it_was(refused, &why)),
    };
    // A head whose gate was joined on origin's main as it stands has
    // that main's room, which the merge has just been found over: it
    // is weighed, as it was, and so told nothing more.
    if joins.iter().all(|join| join == main) {
        return Err(roomed(refused, &|| mains.clone()));
    }
    (asks.say)(WEIGHS);
    let rest: Vec<&str> = checks
        .iter()
        .copied()
        .filter(|check| *check != CHECK)
        .collect();
    let at_merge = match alone_at(lands, &rest, asks) {
        Ok(at_merge) => at_merge,
        Err(why) => return Err(as_it_was(refused, &why)),
    };
    let logs = match logs_of(&joins, asks) {
        Ok(logs) => logs,
        Err(why) => return Err(as_it_was(refused, &why)),
    };
    let theres: Vec<There> = joins
        .iter()
        .zip(&logs)
        .map(|(at, said)| There { at, said })
        .collect();
    let main = There {
        at: main,
        said: at_main,
    };
    match judged(&at_merge, &main, &theres, asks.held) {
        Judged::Fits(told) => {
            (asks.say)(&told);
            Ok(())
        }
        Judged::Short(told) => Err(format!("{refused}; {told}")),
        Judged::Unread(why) => Err(as_it_was(refused, &why)),
    }
}

#[cfg(test)]
#[path = "fits_tests.rs"]
mod tests;
