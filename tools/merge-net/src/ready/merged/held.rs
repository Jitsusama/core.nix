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

use std::collections::BTreeMap;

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

#[cfg(test)]
mod tests {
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
