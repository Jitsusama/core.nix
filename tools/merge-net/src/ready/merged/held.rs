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

use std::collections::BTreeMap;

use crate::SYSTEM;

/// The check that says each held count, whose log at main says what
/// a head's own rise is counted from.
const CHECK: &str = "no-change-raises-a-held-count";

/// How long nix is given to say what the check said at main, in
/// seconds, by its kept log and then by building it once more.
const LOG_WITHIN: u64 = 120;

/// What separates a count from its figure where the count is over it.
const OVER: &str = " now, held at ";

/// What separates a count from its figure where the count is under it.
const UNDER: &str = " now, under its held ";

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

/// What `refused`, a refusal that quotes what nix said at the merge,
/// goes on to say of each count over its figure there that this head
/// raises: its own rise, from main's count as the check's log `mains`
/// gives it, the room, and how many lines to fold. Nothing where the
/// refusal names no count, the log can't be had, the head moved the
/// figure or it raises no count.
fn rises(refused: &str, mains: &dyn Fn() -> Option<String>) -> Option<String> {
    let merge = over(refused);
    if merge.is_empty() {
        return None;
    }
    let log = mains()?;
    let main: BTreeMap<&str, (u64, u64)> = log.lines().filter_map(count).collect();
    let rises: Vec<String> = merge
        .iter()
        .filter_map(|(name, (at_merge, figure))| {
            let (at_main, held) = main.get(name)?;
            let rise = at_merge.checked_sub(*at_main)?;
            if rise == 0 || held != figure {
                return None;
            }
            let counted = format!(
                "{name} rises by {rise} with this head, from {at_main} at origin's main to \
                 {at_merge} at the merge"
            );
            Some(match figure.saturating_sub(*at_main) {
                0 => format!(
                    "{counted}, and there is no room, main's count being at the figure \
                     {figure} or over it: fold all {rise}"
                ),
                room => format!(
                    "{counted}, and the room is {room}, the figure {figure} less main's \
                     count: fold {} of what it adds, or more",
                    rise.saturating_sub(room)
                ),
            })
        })
        .collect();
    (!rises.is_empty()).then(|| rises.join("; "))
}

/// `refused` with the head's own rise and the room after it, where
/// [`rises`] finds them.
pub(super) fn roomed(refused: String, mains: &dyn Fn() -> Option<String>) -> String {
    match rises(&refused, mains) {
        Some(rises) => format!("{refused}; {rises}"),
        None => refused,
    }
}

/// What the check of held counts said at `main`, a commit of the
/// checkout at `top`: the log nix kept of its build, or, where a
/// cache gave the check and so no log is kept here, what it says built
/// once more. None where nix says neither within [`LOG_WITHIN`].
pub(super) fn logged(top: &str, main: &str) -> Option<String> {
    let of = format!("git+file://{top}?rev={main}#checks.{SYSTEM}.{CHECK}");
    let of = of.as_str();
    let asks: [&[&str]; 2] = [&["log", of], &["build", "--no-link", "--rebuild", "-L", of]];
    asks.iter().find_map(|asked| {
        let ran = super::bounded(LOG_WITHIN).args(*asked).output().ok()?;
        let said = [ran.stdout, ran.stderr].concat();
        let said = String::from_utf8_lossy(&said).into_owned();
        let counted = said.lines().any(|line| count(line).is_some());
        (ran.status.success() && counted).then_some(said)
    })
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use super::*;

    /// What nix said on 16 December of the held counts, with `repeated`
    /// lines against 38115 and `vm` test lines, said as `vm_said`.
    fn nix_said(repeated: u32, vm: u32, vm_said: &str) -> String {
        format!(
            "error: Cannot build '/nix/store/a-no-change-raises-a-held-count.drv'.\n       \
             Reason: builder failed with exit code 77.\n       Last 4 log lines:\n       > \
             duplicated-lines: {repeated} now, held at 38115. Fold what this change adds to \
             it.\n       > vm-test-lines: {vm} now, {vm_said} 51414.\n       > \u{2715} a count \
             is above the figure it's held at\n       >   each is named above\n"
        )
    }

    const UNDER_ITS: &str = "under its held";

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

    /// A refusal that quotes what nix said of `repeated` lines at the
    /// merge, as `weighed_by` ends one.
    fn refusal(repeated: u32) -> String {
        format!(
            "the checks that judge the whole tree weren't built at what aaaaaaaaaaaa merged \
             into origin's main, bbbbbbbbbbbb, lands as: exit status: 1, saying:\n{}\n\
             aaaaaaaaaaaa can't merge as it stands: where one of the checks failed, take \
             origin/main in, mend it there and ask again",
            nix_said(repeated, 50645, UNDER_ITS)
        )
    }

    /// The check's log at a main with `repeated` lines, said as
    /// `said`, as nix keeps it and as it echoes it built once more.
    fn mains_log(repeated: u32, said: &str, echoed: bool) -> String {
        let by = if echoed {
            "no-change-raises-a-held-count> "
        } else {
            ""
        };
        format!(
            "{by}duplicated-lines: {repeated} now, {said} 38115. Lower the figure.\n\
             {by}vm-test-lines: 50645 now, under its held 51414.\n"
        )
    }

    // As on 16 December: main stood three under the figure, and a head
    // that added 54 was refused with no word of its rise or the room.
    #[test]
    fn a_head_refused_for_a_count_is_told_its_own_rise_and_the_room() {
        for echoed in [false, true] {
            let told = roomed(refusal(38166), &|| {
                Some(mains_log(38112, UNDER_ITS, echoed))
            });
            assert_eq!(
                told,
                format!(
                    "{}; duplicated-lines rises by 54 with this head, from 38112 at origin's \
                     main to 38166 at the merge, and the room is 3, the figure 38115 less \
                     main's count: fold 51 of what it adds, or more",
                    refusal(38166)
                ),
                "a head 54 over a main three under its figure isn't told so"
            );
        }
        let over = roomed(refusal(38130), &|| Some(mains_log(38123, "held at", false)));
        assert!(
            over.ends_with(
                "mend it there and ask again; duplicated-lines rises by 7 with this head, \
                 from 38123 at origin's main to 38130 at the merge, and there is no room, \
                 main's count being at the figure 38115 or over it: fold all 7"
            ),
            "a head that raises a count main is over isn't told to fold its rise: {over}"
        );
    }

    #[test]
    fn a_refusal_that_names_no_rise_of_the_heads_ends_as_it_did() {
        let asked = Cell::new(0);
        let unasked = || {
            asked.set(asked.get() + 1);
            Some(mains_log(38112, UNDER_ITS, false))
        };
        let plain = "git couldn't merge aaaaaaaaaaaa into origin's main".to_owned();
        assert_eq!(
            (roomed(plain.clone(), &unasked), asked.get()),
            (plain, 0),
            "a refusal that names no count was added to, or main's log was read for it"
        );
        let moved = mains_log(38112, UNDER_ITS, false).replace("38115", "38200");
        for (why, log) in [
            ("whose main's log nix didn't say", None),
            (
                "whose main's log names no count",
                Some("built\n".to_owned()),
            ),
            ("that moved the figure", Some(moved)),
            (
                "that raises nothing over main",
                Some(mains_log(38166, "held at", false)),
            ),
            (
                "that lowers a count main is over",
                Some(mains_log(38170, "held at", false)),
            ),
        ] {
            assert_eq!(
                roomed(refusal(38166), &|| log.clone()),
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
}
