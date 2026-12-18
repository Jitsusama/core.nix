//! A head is weighed by its own rise in a count main is already over.
//!
//! The check of held counts says each count on a line of its own: one
//! over its figure as `NAME: N now, held at F`, one under it as
//! `NAME: N now, under its held F`. While main is over a figure, a
//! head's log reads as main's only where every count is the same, so
//! `red.rs`, which tells main's red by the end of that log, refused a
//! head that raised nothing: on 16 December main stood eight repeated
//! lines over, and a head that added none was refused because it moved
//! the count of VM test lines, which was under its figure at both. It
//! merged by hand, as each such head would have until main was mended.
//!
//! So where a check main fails ends another way at the merge, the two
//! logs are read as counts: the head is main's red still where each
//! count over its figure at the merge is over the same figure at main
//! and no higher there, and every line that isn't a count reads as
//! main's does. A count under its figure is passed over at both, since
//! it fails nothing. A head that lowers a count main is over, without
//! bringing it under, merges too: it mends part of main's red.
//!
//! What this gives up: nothing the check held before. A head that
//! raises a count main is over is refused as it was, as is one that
//! moves a figure, puts a count over that main has under, or changes
//! any other line of the log.
//!
//! A head refused for a count is told its own rise and the room. The
//! refusal quoted nix, which names the count at the merge and its
//! figure and nothing of main: on 16 December main stood three under
//! the figure of repeated lines, a head that added 54 was refused, and
//! the line gave its writer 38166 against 38115 with no word of how
//! much of that was the head's. That day's rule for the figure is that
//! a head merges where its own rise fits the room, the figure less
//! main's count, so the refusal ends with both, and with how many
//! lines the head must fold (`roomed`). Main's count is read from
//! the log of main's own build of the check, and where nix says none
//! the refusal ends as it did.
//!
//! That room is main's as `ready` reads it while it weighs the head,
//! and no other. A rise that fitted the room at the main a head's
//! gate ran on, which other merges have taken from since, is refused
//! all the same: a head let in by that older room lands main over
//! its figure, where the check fails for every head after it until a
//! fold lands. So the refusal says that the rise is weighed against
//! that room alone, and ends on both ways through: a fold of the
//! head's own lines, or a fold that lands on main first.
//!
//! The check says nothing of a count that stands exactly at its
//! figure, so main's log names none for it, and a head refused over
//! such a main read nix's words alone. A count the log doesn't name
//! is read as standing at the figure main's tree holds it at
//! (`tests/rules/held-counts.nix`), where that is the figure at the
//! merge: the head is told its whole rise and that main has no room.
//! Where main's tree holds the count at another figure, or at none,
//! the head moved the figure or brought the count, and is told no
//! rise, as one whose figure the log shows moved is told none.

use std::collections::BTreeMap;
use std::path::Path;

use crate::SYSTEM;
use crate::state::short;

/// The check that says each held count, whose log at main says what
/// a head's own rise is counted from.
pub(crate) const CHECK: &str = "no-change-raises-a-held-count";

/// How long nix is given to say what the check said at a commit it
/// has built, in seconds: by its kept log, and then by building it
/// once more where a cache gave it and so no log is kept here.
const LOG_WITHIN: u64 = 120;

/// What separates a count from its figure where the count is over it.
const OVER: &str = " now, held at ";

/// What separates a count from its figure where the count is under it.
const UNDER: &str = " now, under its held ";

/// How code-health ends where a count is over its figure, and the
/// builder of the check with it, which runs it last.
const OVER_ENDS: &str = "77";

/// Where a tree keeps the figures its counts are held at.
pub(crate) const FIGURES: &str = "tests/rules/held-counts.nix";

/// What a refusal says of the room a head's rise is weighed against.
const WEIGHED: &str = "the rise is weighed against that room alone, not the room at the \
                       main the head's gate ran on";

/// Whether nix, saying `said` of a build, names a builder that ended
/// as code-health does for a count over its figure.
fn ended_over(said: &str) -> bool {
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

/// The lines of a builder's log nix echoes in `said`, each after `>`.
fn echoed(said: &str) -> impl Iterator<Item = &str> {
    said.lines()
        .filter_map(|line| line.trim_start().strip_prefix('>'))
        .map(str::trim)
}

/// Each count `said` names over its figure: its name, with the count
/// and the figure.
fn over(said: &str) -> BTreeMap<&str, (u64, u64)> {
    echoed(said)
        .filter_map(|line| {
            let (name, rest) = line.split_once(": ")?;
            let (count, rest) = rest.split_once(OVER)?;
            let figure: String = rest.chars().take_while(char::is_ascii_digit).collect();
            Some((name, (count.parse().ok()?, figure.parse().ok()?)))
        })
        .collect()
}

/// The echoed lines of `said` that name no count.
fn beside(said: &str) -> Vec<&str> {
    echoed(said)
        .filter(|line| !line.contains(OVER) && !line.contains(UNDER))
        .collect()
}

/// Whether what nix said of a check `at_merge` holds no count above
/// what it said `at_main`: each count over its figure at the merge is
/// over the same figure at main and no higher there, and the lines
/// beside the counts are main's.
pub(super) fn no_higher(at_merge: &str, at_main: &str) -> bool {
    let (merge, main) = (over(at_merge), over(at_main));
    !merge.is_empty()
        && beside(at_merge) == beside(at_main)
        && merge.iter().all(|(name, (count, figure))| {
            main.get(name)
                .is_some_and(|(mains, held)| count <= mains && figure == held)
        })
}

/// The count a line of the check's log names, over its figure or
/// under it: its name, with the count and the figure. A line nix
/// echoes as a build goes opens with the builder's name, which is
/// left out.
fn count(line: &str) -> Option<(&str, (u64, u64))> {
    let line = line.rsplit_once("> ").map_or(line, |(_, said)| said);
    let (name, rest) = line.trim().split_once(": ")?;
    let (count, rest) = rest.split_once(OVER).or_else(|| rest.split_once(UNDER))?;
    let figure: String = rest.chars().take_while(char::is_ascii_digit).collect();
    Some((name, (count.parse().ok()?, figure.parse().ok()?)))
}

/// Each count over its figure in `said`, what nix said of a build of
/// the check, where a builder ended in it as code-health does for a
/// count over its figure: its name, with the count and the figure.
/// None where the check failed any other way. The net reads main's
/// own failure by this (`watch/over.rs`), so it and `ready` call the
/// same failure a count over.
pub(crate) fn over_alone(said: &str) -> Option<BTreeMap<&str, (u64, u64)>> {
    let named = said.lines().filter(|line| line.contains(OVER));
    let over: BTreeMap<_, _> = named.filter_map(count).collect();
    (ended_over(said) && !over.is_empty()).then_some(over)
}

/// What a refusal reads of origin's main to say a head's own rise.
pub(super) struct Main<'a> {
    /// What the check of held counts said there, where nix says.
    pub logged: &'a dyn Fn() -> Option<String>,
    /// The figure its tree holds the count named at, where it holds
    /// one.
    pub held: &'a dyn Fn(&str) -> Option<u64>,
}

/// The figure `text`, a tree's file of figures, holds `name` at: the
/// first line that reads `name = N;`, as the check is given it.
fn figure_in(text: &str, name: &str) -> Option<u64> {
    text.lines().find_map(|line| {
        let figure = line.trim().strip_prefix(name)?.strip_prefix(" = ")?;
        figure.strip_suffix(';')?.parse().ok()
    })
}

/// What `refused`, a refusal that quotes what nix said at the merge,
/// goes on to say of each count over its figure there that this head
/// raises: its own rise, from the count at origin's `main`, the room,
/// and how many lines to fold. Main's count is the one its check's
/// log names, and where the log names none, the figure main's tree
/// holds it at: the check says nothing of a count that stands at its
/// figure. Nothing where the refusal names no count, the log can't
/// be had, the head moved the figure or brought the count, or it
/// raises no count.
fn rises(refused: &str, main: &Main) -> Option<String> {
    let merge = over(refused);
    if merge.is_empty() {
        return None;
    }
    let log = (main.logged)()?;
    let said: BTreeMap<&str, (u64, u64)> = log.lines().filter_map(count).collect();
    let rises: Vec<String> = merge
        .iter()
        .filter_map(|(name, (at_merge, figure))| {
            let (at_main, held) = match said.get(name) {
                Some(said) => *said,
                None => (main.held)(name).map(|held| (held, held))?,
            };
            let rise = at_merge.checked_sub(at_main)?;
            if rise == 0 || held != *figure {
                return None;
            }
            let rise = Rise {
                name,
                by: rise,
                at_main,
                at_merge: *at_merge,
                figure: *figure,
            };
            Some(rise.told())
        })
        .collect();
    (!rises.is_empty()).then(|| rises.join("; "))
}

/// A count a head raises, over its figure at the merge.
struct Rise<'a> {
    /// The count's name.
    name: &'a str,
    /// How much higher it is at the merge than at origin's main.
    by: u64,
    /// What origin's main counts.
    at_main: u64,
    /// What the merge counts.
    at_merge: u64,
    /// The figure it is held at.
    figure: u64,
}

impl Rise<'_> {
    /// The rise, as each line of it opens.
    fn counted(&self) -> String {
        format!(
            "{} rises by {} with this head, from {} at origin's main to {} at the merge",
            self.name, self.by, self.at_main, self.at_merge
        )
    }

    /// What its head is told of it, held to the room origin's main
    /// has as `ready` read it: the rise, the room, that no other room
    /// is weighed, and the two ways through, a fold of its own lines
    /// or a fold that lands on main first.
    fn told(&self) -> String {
        let (counted, figure, by) = (self.counted(), self.figure, self.by);
        let fold = match figure.saturating_sub(self.at_main) {
            0 => format!(
                "that main has no room, its count being at the figure {figure} or over \
                 it: {WEIGHED}, so fold all {by} of what it adds and ask again"
            ),
            room => format!(
                "that main's room is {room}, the figure {figure} less its count: \
                 {WEIGHED}, so fold {} of what it adds, or more, and ask again",
                by.saturating_sub(room)
            ),
        };
        format!("{counted}, and {fold}, or ask again once a fold on main leaves room for {by}")
    }
}

/// `refused` with the head's own rise and the room after it, where
/// [`rises`] finds them.
fn roomed(refused: String, main: &Main) -> String {
    match rises(&refused, main) {
        Some(rises) => format!("{refused}; {rises}"),
        None => refused,
    }
}

/// What a weighing at the merge that ended as `built` answers: its
/// yes, main's own red said where that is all the merge failed, or
/// its refusal, ended with each rise of the head's own ([`roomed`]).
/// A refusal is answered as one whatever it says and whatever room
/// `main` or any other has: nothing here makes a yes of it.
fn answered_by(built: Result<Option<String>, String>, main: &Main) -> Result<(), String> {
    built
        .map(|red| red.iter().for_each(|red| eprintln!("merge-net: {red}")))
        .map_err(|refused| roomed(refused, main))
}

/// [`answered_by`], of a head weighed on `main`, a commit of the
/// checkout at `top`, read as nix and git give it there.
pub(super) fn answered(
    built: Result<Option<String>, String>,
    top: &str,
    main: &str,
) -> Result<(), String> {
    at_main(top, main, |main| answered_by(built, main))
}

/// What `read` makes of origin's `main`, a commit of the checkout at
/// `top`, as nix and git give it there.
fn at_main<T>(top: &str, main: &str, read: impl FnOnce(&Main) -> T) -> T {
    let held = |name: &str| {
        let figures = crate::ready::text_at(Path::new(top), main, FIGURES).ok()?;
        figure_in(&figures, name)
    };
    read(&Main {
        logged: &|| logged(top, main),
        held: &held,
    })
}

/// Whether `said`, what nix said where it was asked what the check
/// counted at a commit, is believed: it names a count, and nix ended
/// `well` or, building the check for the `first` time, named a
/// builder that ended as code-health does for a count over its
/// figure, which says its counts as it fails. A build that failed any
/// other way, one stopped at its limit among them, may have said one
/// count and not another, and a head is told a rise only of a count
/// main's log names.
fn believed(said: &str, well: bool, first: bool) -> bool {
    let counted = said.lines().any(|line| count(line).is_some());
    counted && (well || (first && ended_over(said)))
}

/// What the check of held counts said at `main`, a commit of the
/// checkout at `top`: the log nix kept of its build, or, where a
/// cache gave the check and so no log is kept here, what it says built
/// once more, each within [`LOG_WITHIN`]. Or, where this machine
/// never built it, what it says built for the first time, which is
/// said before it. A refused head's main is built here before this
/// is asked (`merged.rs`), but as one build of every check, which
/// nix ends at the first that fails: a main red for another check
/// may never have come to this one, and one over a figure keeps no
/// output to build once more. That first build runs that commit's
/// own code-health, built first where the store lacks it, so it has
/// the time a build of one check has at the merge; a build stopped
/// sooner keeps nothing, and the next ask would be stopped at the
/// same place. None where nix says none of them that is believed
/// ([`believed`]).
fn logged(top: &str, main: &str) -> Option<String> {
    let of = format!("git+file://{top}?rev={main}#checks.{SYSTEM}.{CHECK}");
    let of = of.as_str();
    let asks: [(&[&str], u64, bool); 3] = [
        (&["log", of], LOG_WITHIN, false),
        (
            &["build", "--no-link", "--rebuild", "-L", of],
            LOG_WITHIN,
            false,
        ),
        (&["build", "--no-link", "-L", of], super::within(1), true),
    ];
    asks.iter().find_map(|(asked, within, first)| {
        if *first {
            eprintln!(
                "merge-net: building {CHECK} alone at {}, here, for the first time, to \
                 read what it counted there",
                short(main)
            );
        }
        let ran = super::bounded(*within).args(*asked).output().ok()?;
        let stopped = ran
            .status
            .code()
            .is_some_and(|code| super::STOPPED.contains(&code));
        if *first && stopped {
            eprintln!("merge-net: that build was stopped, not done within {within} seconds");
        }
        let said = [ran.stdout, ran.stderr].concat();
        let said = String::from_utf8_lossy(&said).into_owned();
        believed(&said, ran.status.success(), *first).then_some(said)
    })
}

pub(in crate::ready) mod recount;

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use super::*;

    /// What nix said on 16 December of the held counts, with `repeated`
    /// lines against 38115 and `vm` test lines, said as `vm_said`.
    pub(super) fn nix_said(repeated: u32, vm: u32, vm_said: &str) -> String {
        format!(
            "error: Cannot build '/nix/store/a-no-change-raises-a-held-count.drv'.\n       \
             Reason: builder failed with exit code 77.\n       Last 4 log lines:\n       > \
             duplicated-lines: {repeated} now, held at 38115. Fold what this change adds to \
             it.\n       > vm-test-lines: {vm} now, {vm_said} 51414.\n       > \u{2715} a count \
             is above the figure it's held at\n       >   each is named above\n"
        )
    }

    pub(super) const UNDER_ITS: &str = "under its held";

    // As on 16 December: main was eight repeated lines over, and a head
    // that added none but four VM test lines was refused.
    #[test]
    fn a_head_that_raises_no_count_main_is_over_is_mains_red_still() {
        let main = nix_said(38123, 50645, UNDER_ITS);
        for (repeated, vm) in [(38123, 50649), (38096, 50645), (38123, 50645)] {
            assert!(
                no_higher(&nix_said(repeated, vm, UNDER_ITS), &main),
                "a head with {repeated} repeated lines and {vm} VM test lines was held \
                 behind a main with 38123 and 50645"
            );
        }
    }

    /// A refusal that quotes `said`, what nix said at the merge, as
    /// `weighed_by` ends one.
    fn refusal_of(said: &str) -> String {
        format!(
            "the checks that judge the whole tree weren't built at what aaaaaaaaaaaa merged \
             into origin's main, bbbbbbbbbbbb, lands as: exit status: 1, saying:\n{said}\n\
             aaaaaaaaaaaa can't merge as it stands: where one of the checks failed, take \
             origin/main in, mend it there and ask again"
        )
    }

    /// A refusal that quotes what nix said of `repeated` lines at the
    /// merge.
    fn refusal(repeated: u32) -> String {
        refusal_of(&nix_said(repeated, 50645, UNDER_ITS))
    }

    /// The line the check says of the count `name` at `count`, held at
    /// `figure`, as code-health words it: none where the count stands
    /// at its figure.
    fn line_of(name: &str, count: u32, figure: u32) -> String {
        match count.cmp(&figure) {
            std::cmp::Ordering::Greater => format!(
                "{name}: {count} now, held at {figure}. Fold what this change adds to it, or \
                 raise the figure where the check is given it, saying why, for its reviewer \
                 to weigh.\n"
            ),
            std::cmp::Ordering::Less => format!(
                "{name}: {count} now, under its held {figure}. Lower the figure to {count} \
                 to keep it.\n"
            ),
            std::cmp::Ordering::Equal => String::new(),
        }
    }

    /// The check's log at a main with `repeated` lines against 38115
    /// and `vm` test lines against 51414, as nix keeps it and as it
    /// echoes it built once more.
    fn mains_said(repeated: u32, vm: u32, echoed: bool) -> String {
        let by = if echoed {
            "no-change-raises-a-held-count> "
        } else {
            ""
        };
        let lines = [
            line_of("duplicated-lines", repeated, 38115),
            line_of("vm-test-lines", vm, 51414),
        ];
        let said = lines.iter().filter(|line| !line.is_empty());
        said.flat_map(|line| [by, line.as_str()]).collect()
    }

    /// [`mains_said`] at a main with 50645 VM test lines.
    pub(super) fn mains_log(repeated: u32, echoed: bool) -> String {
        mains_said(repeated, 50645, echoed)
    }

    /// The figures the tree of the main in these cases holds.
    fn held_at(name: &str) -> Option<u64> {
        match name {
            "duplicated-lines" => Some(38115),
            "vm-test-lines" => Some(51414),
            _ => None,
        }
    }

    /// Origin's main as a refusal reads it, its check's log by `logged`.
    pub(super) fn main_by(logged: &dyn Fn() -> Option<String>) -> Main<'_> {
        Main {
            logged,
            held: &held_at,
        }
    }

    // As on 16 December: main stood three under the figure, and a head
    // that added 54 was refused with no word of its rise or the room.
    #[test]
    fn a_head_refused_for_a_count_is_told_its_own_rise_and_the_room() {
        for echoed in [false, true] {
            let logged = || Some(mains_log(38112, echoed));
            let told = roomed(refusal(38166), &main_by(&logged));
            assert_eq!(
                told,
                format!(
                    "{}; duplicated-lines rises by 54 with this head, from 38112 at origin's \
                     main to 38166 at the merge, and that main's room is 3, the figure 38115 \
                     less its count: {WEIGHED}, so fold 51 of what it adds, or more, and ask \
                     again, or ask again once a fold on main leaves room for 54",
                    refusal(38166)
                ),
                "a head 54 over a main three under its figure isn't told so, with both \
                 ways through"
            );
        }
        let logged = || Some(mains_log(38123, false));
        let over = roomed(refusal(38130), &main_by(&logged));
        assert!(
            over.ends_with(
                format!(
                    "mend it there and ask again; duplicated-lines rises by 7 with this head, \
                     from 38123 at origin's main to 38130 at the merge, and that main has no \
                     room, its count being at the figure 38115 or over it: {WEIGHED}, so \
                     fold all 7 of what it adds and ask again, or ask again once a fold on \
                     main leaves room for 7"
                )
                .as_str()
            ),
            "a head that raises a count main is over isn't told to fold its rise, or to \
             wait for a fold: {over}"
        );
    }

    /// What a refusal says of the room a rise is weighed against, word
    /// for word, so a change of the words fails a case.
    const WEIGHED: &str = "the rise is weighed against that room alone, not the room at the \
                           main the head's gate ran on";

    // The check says nothing of a count that stands at its figure, so
    // the log of a main that stands there names none for it.
    #[test]
    fn a_head_refused_over_a_main_that_stands_at_its_figure_is_told_its_rise_and_no_room() {
        let logged = || Some(mains_log(38115, false));
        assert_eq!(
            logged().as_deref(),
            Some(
                "vm-test-lines: 50645 now, under its held 51414. Lower the figure to 50645 \
                 to keep it.\n"
            ),
            "the log of a main at its figure names that count, which the check never does"
        );
        let told = roomed(refusal(38130), &main_by(&logged));
        let rise = format!(
            "; duplicated-lines rises by 15 with this head, from 38115 at origin's main to \
             38130 at the merge, and that main has no room, its count being at the figure \
             38115 or over it: {WEIGHED}, so fold all 15 of what it adds and ask again, or \
             ask again once a fold on main leaves room for 15"
        );
        assert_eq!(
            told.strip_prefix(refusal(38130).as_str()),
            Some(rise.as_str()),
            "a head refused over a main that stands at its figure isn't told its rise, \
             that main has no room and both ways through"
        );
        for (why, held) in [
            ("whose main holds the count at another figure", Some(38100)),
            ("whose main holds no such count", None),
        ] {
            let main = Main {
                logged: &logged,
                held: &|_| held,
            };
            assert_eq!(
                roomed(refusal(38130), &main),
                refusal(38130),
                "a head {why} was told a rise from the merge's figure"
            );
        }
    }

    // A rise of 37 that fitted a room of 49 somewhere, weighed on a
    // main other merges had left room for seven on: what the weighing
    // answers is a refusal, and a yes stays a yes.
    #[test]
    fn a_merge_that_fails_for_a_held_count_is_answered_as_a_refusal_whatever_rooms_there_are() {
        let asked = Cell::new(0);
        let weighed_on = || {
            asked.set(asked.get() + 1);
            Some(mains_log(38108, false))
        };
        let main = main_by(&weighed_on);
        let rise = format!(
            "; duplicated-lines rises by 37 with this head, from 38108 at origin's main to \
             38145 at the merge, and that main's room is 7, the figure 38115 less its \
             count: {WEIGHED}, so fold 30 of what it adds, or more, and ask again, or ask \
             again once a fold on main leaves room for 37"
        );
        assert_eq!(
            (answered_by(Err(refusal(38145)), &main), asked.get()),
            (Err(format!("{}{rise}", refusal(38145))), 1),
            "a merge that fails for a held count alone wasn't answered as a refusal with \
             its rise and main's room, or main's count was read more than once"
        );
        // Over a main with no room at all, and where nothing can be
        // said of the rise, it is a refusal still.
        for (why, log) in [
            ("over a main with no room", Some(mains_log(38140, false))),
            ("whose main's log nix didn't say", None),
        ] {
            let logged = || log.clone();
            let answer = answered_by(Err(refusal(38145)), &main_by(&logged));
            assert!(
                answer.is_err_and(|said| said.starts_with(refusal(38145).as_str())),
                "a merge that fails for a held count, {why}, wasn't answered as a refusal"
            );
        }
        for red in [None, Some("main's own red".to_owned())] {
            assert_eq!(
                (answered_by(Ok(red), &main), asked.get()),
                (Ok(()), 1),
                "a yes wasn't answered as one, or main's count was read for it"
            );
        }
    }

    // A head is told each count it raises, in the order of their
    // names, and none that stands at the merge where main has it.
    #[test]
    fn a_head_is_told_each_count_it_raises_and_none_that_is_mains_own() {
        let both = refusal_of(&nix_said(38166, 51500, "held at"));
        let repeated = format!(
            "duplicated-lines rises by 54 with this head, from 38112 at origin's main to \
             38166 at the merge, and that main's room is 3, the figure 38115 less its \
             count: {WEIGHED}, so fold 51 of what it adds, or more, and ask again, or ask \
             again once a fold on main leaves room for 54"
        );
        let vm = format!(
            "vm-test-lines rises by 100 with this head, from 51400 at origin's main to \
             51500 at the merge, and that main's room is 14, the figure 51414 less its \
             count: {WEIGHED}, so fold 86 of what it adds, or more, and ask again, or ask \
             again once a fold on main leaves room for 100"
        );
        for (why, vm_at_main, rises) in [
            ("that raises two counts", 51400, format!("{repeated}; {vm}")),
            (
                "that raises one beside one main is over",
                51500,
                repeated.clone(),
            ),
        ] {
            let logged = || Some(mains_said(38112, vm_at_main, false));
            assert_eq!(
                roomed(both.clone(), &main_by(&logged)),
                format!("{both}; {rises}"),
                "a head {why} isn't told each rise of its own and no other"
            );
        }
    }

    #[test]
    fn a_refusal_that_names_no_rise_of_the_heads_ends_as_it_did() {
        let asked = Cell::new(0);
        let unasked = || {
            asked.set(asked.get() + 1);
            Some(mains_log(38112, false))
        };
        let plain = "git couldn't merge aaaaaaaaaaaa into origin's main".to_owned();
        assert_eq!(
            (roomed(plain.clone(), &main_by(&unasked)), asked.get()),
            (plain, 0),
            "a refusal that names no count was added to, or main's log was read for it"
        );
        let moved = mains_log(38112, false).replace("38115", "38200");
        for (why, log) in [
            ("whose main's log nix didn't say", None),
            ("that moved the figure", Some(moved)),
            (
                "that raises nothing over main",
                Some(mains_log(38166, false)),
            ),
            (
                "that lowers a count main is over",
                Some(mains_log(38170, false)),
            ),
        ] {
            let logged = || log.clone();
            assert_eq!(
                roomed(refusal(38166), &main_by(&logged)),
                refusal(38166),
                "a head {why} was told a rise"
            );
        }
    }

    #[test]
    fn a_head_that_raises_a_count_or_changes_what_else_is_said_is_held() {
        let main = nix_said(38123, 50645, UNDER_ITS);
        let figure_moved = main.replace("held at 38115", "held at 38200");
        let said_more = format!("{main}       > a figure names no measure\n");
        for (why, at_merge) in [
            (
                "raised a count main is over",
                nix_said(38124, 50645, UNDER_ITS),
            ),
            ("put a count over", nix_said(38123, 51500, "held at")),
            ("moved a figure", figure_moved),
            ("said a line main didn't", said_more),
            ("named no count", "       > a test failed\n".to_owned()),
        ] {
            assert!(
                !no_higher(&at_merge, &main),
                "a head that {why} was read as main's red: {at_merge}"
            );
        }
    }

    #[test]
    fn only_a_builder_that_ends_as_code_health_does_for_a_count_failed_for_one() {
        let over = nix_said(38421, 50645, UNDER_ITS);
        let older = "error: builder for '/nix/store/a-b.drv' failed with exit code 77;\n";
        let echoed = "       > Reason: builder failed with exit code 77.\n";
        for (said, ended) in [
            (over.clone(), true),
            (older.to_owned(), true),
            (over.replace("exit code 77", "exit code 1"), false),
            (over.replace("exit code 77", "exit code 770"), false),
            (echoed.to_owned(), false),
        ] {
            assert_eq!(
                ended_over(&said),
                ended,
                "a build was read as failing for a count over, or as not, wrongly: {said}"
            );
        }
    }

    // A head is told a rise only of a count main's log names, so what
    // a build said is believed only where it says every count it has.
    #[test]
    fn what_nix_said_of_the_counts_at_a_commit_is_believed_only_where_it_says_them_all() {
        let under = "duplicated-lines: 38100 now, under its held 38115.\n";
        let echoed = format!("no-change-raises-a-held-count> {under}");
        let over = nix_said(38123, 50645, UNDER_ITS);
        let another_way = over.replace("exit code 77", "exit code 1");
        for (why, said, well, first, believes) in [
            ("a kept log", under, true, false, true),
            (
                "a first build that passed",
                echoed.as_str(),
                true,
                true,
                true,
            ),
            (
                "a first build that failed for a count over its figure",
                over.as_str(),
                false,
                true,
                true,
            ),
            (
                "a build once more that failed",
                over.as_str(),
                false,
                false,
                false,
            ),
            (
                "a first build that failed another way, a count said",
                another_way.as_str(),
                false,
                true,
                false,
            ),
            (
                "a first build stopped at its limit, a count said",
                echoed.as_str(),
                false,
                true,
                false,
            ),
            ("a log that names no count", "built\n", true, false, false),
        ] {
            assert_eq!(
                believed(said, well, first),
                believes,
                "{why} was believed, or wasn't, wrongly"
            );
        }
    }
}
