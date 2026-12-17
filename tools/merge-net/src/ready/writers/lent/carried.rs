//! What a second step lent to a head carries of the lender's `needs`:
//! which of the files main has moved since the step is lent across.

use super::{LENT, Lent};
use crate::ready::which;

/// Each of `shared` that the second step this ask lent its head,
/// `lender`'s, is not lent across, or nothing where it lent none of
/// `lender`'s: a gate's lend says nothing of it. The step is lent
/// across each page of mycelium's, one the two are apart in and one
/// git merged with no conflict alike, since the head holds the
/// second as that merge, byte for byte; and across a note that is
/// apart or left out of both. A note git merged is not one: Rust
/// that takes it in makes it code, which is read only for a note
/// apart. Where none of `shared` is left, what `lender`'s run named
/// as moved is the head's to be read (`earlier/reads.rs`).
pub fn beyond(lender: &str, shared: &[String]) -> Option<Vec<String>> {
    LENT.with_borrow(|kept| {
        let steps = kept
            .iter()
            .filter(|lent| lent.log.is_none() && lent.lender == lender);
        let rest = |lent: &Lent| -> Vec<String> {
            let lends = |file: &String| {
                lent.pages.contains(file) || lent.notes.contains(file) || which::page(file)
            };
            shared.iter().filter(|file| !lends(file)).cloned().collect()
        };
        steps.map(rest).min_by_key(Vec::len)
    })
}

#[cfg(test)]
mod tests {
    use super::super::keep;
    use super::*;
    use crate::ready::Before;
    use crate::ready::writers::tests::change;

    #[test]
    fn a_step_is_lent_across_its_pages_its_notes_and_a_page_git_merged_and_no_other_file() {
        let (page, merged) = ("mycelium/RETRIES.md", "mycelium/PROTOCOL.md");
        let (note, other) = ("mycelium/src/README.md", "mycelium/tests/README.md");
        let code = "mycelium/src/lib.rs";
        let (stepped, gated) = ("0123456789abcdef0123", "fedcba9876543210fedc");
        let lent = |log: Option<&str>, lender: &str| Lent {
            log: log.map(str::to_owned),
            lender: lender.to_owned(),
            pages: change(&[page]),
            notes: change(&[note]),
            own: None,
            rows: Vec::new(),
        };
        keep(lent(None, stepped));
        keep(lent(Some("gate-fedcba98.log"), gated));
        let rest = |lender: &str, files: &[&str]| beyond(lender, &change(files));
        assert_eq!(
            [
                rest(stepped, &[page]),
                rest(stepped, &[note]),
                rest(stepped, &[merged]),
                rest(stepped, &[page, code, note, other, merged]),
                rest(gated, &[page]),
                rest("another", &[page]),
            ],
            [
                Some(Vec::new()),
                Some(Vec::new()),
                Some(Vec::new()),
                Some(change(&[code, other])),
                None,
                None,
            ],
            "a second step wasn't across a page it is apart in, a note left out or a page \
             git merged; or was across code or a note not left out; or a gate's lend or \
             another head's was read as that step"
        );

        let shares = |by: &str, files: &[&str]| Before::Shares(by.to_owned(), change(files));
        let said = |before: &Before, by_ready: bool| {
            let read = crate::earlier::reads::read(before)?;
            read.withheld("aaaabbbbccccddddeeee", by_ready)
        };
        assert_eq!(
            [
                said(&shares(stepped, &[page, code, other]), true).as_deref(),
                said(&shares(stepped, &[other]), false).as_deref(),
                said(&shares(stepped, &[page, note]), true).as_deref(),
                said(&shares(gated, &[code]), false).as_deref(),
                said(&Before::Clean(stepped.to_owned()), false).as_deref(),
            ],
            [
                Some(
                    "merge-net: aaaabbbbcccc is lent 0123456789ab's second step and not its \
                     `needs`: what origin's main moved since that head's base reaches \
                     mycelium/src/lib.rs and 1 more, which the step isn't lent across, so \
                     what moved is evaluated at aaaabbbbcccc, which `ready` never starts: \
                     ask `merge-net needs` at the head, then `ready` again"
                ),
                Some(
                    "merge-net: aaaabbbbcccc is lent 0123456789ab's second step and not its \
                     `needs`: what origin's main moved since that head's base reaches \
                     mycelium/tests/README.md, which the step isn't lent across, so this \
                     ask evaluates what moved at aaaabbbbcccc: let it answer, then ask \
                     `ready`"
                ),
                None,
                None,
                None,
            ],
            "a head lent a step and not its needs wasn't told which file the step isn't \
             lent across, in the words its asker can act on: ready's own ask, which is \
             refused, or one that goes on to evaluate; or one lent both, lent a gate \
             alone or lent nothing was told so"
        );
    }

    #[test]
    fn of_two_steps_one_head_lent_the_one_across_the_most_speaks() {
        let (note, other) = ("mycelium/src/README.md", "mycelium/tests/README.md");
        let lent = |lender: &str, notes: &[&str]| Lent {
            log: None,
            lender: lender.to_owned(),
            pages: Vec::new(),
            notes: change(notes),
            own: None,
            rows: Vec::new(),
        };
        // Kept in either order, so no place in the list picks the one
        // that speaks.
        for (lender, order) in [
            ("first", [&[note, other][..], &[note][..]]),
            ("last", [&[note][..], &[note, other][..]]),
        ] {
            for notes in order {
                keep(lent(lender, notes));
            }
        }
        let rest = |lender: &str| beyond(lender, &change(&[note, other]));
        assert_eq!(
            [rest("first"), rest("last")],
            [Some(Vec::new()), Some(Vec::new())],
            "a head lent two steps by one head wasn't read as across what either is"
        );
    }
}
