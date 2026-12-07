//! Main's own red holds no head. While main failed the held count of
//! repeated lines for 25 minutes on 7 December, `ready` refused every
//! head behind it for a check that failed at main itself, and one green
//! on its own gate waited 16 of them for a fault that wasn't its. A
//! writer merges on the checks its change can break, and a red main is
//! fixed forward by its breaker while the rest go on merging (WCJQSG's
//! ruling of that evening, 47f7aee4).
//!
//! So where the checks fail at the merge and at main, each is built
//! alone at main to find which fail there, and the rest are built
//! together at what the head lands as. Where those pass the head
//! merges, and a line names main's red. What this gives up: a head that
//! adds a fault of its own to a check main already fails isn't seen
//! until main is mended, when the net, which checks main after each
//! merge, finds it. Each build alone costs an evaluation nix has kept
//! and, for a check that fails, its build once more; none of it is
//! paid while main is green, or where main passes what the merge fails.

use super::{Build, Ended, Unbuilt};
use crate::state::short;

/// Why main isn't known to fail a check, where it failed them together.
pub(super) const UNFOUND: &str = "they failed there together, and which fail alone wasn't found";

/// What building each check alone at main found.
#[derive(Debug, PartialEq)]
pub(super) enum Found<'a> {
    /// Main fails these, and the rest pass at what the head lands as.
    MainsAlone(Vec<&'a str>),
    /// Main fails these, and the rest don't build at what the head
    /// lands as, which said this.
    HeadsToo(Vec<&'a str>, Unbuilt),
    /// A build alone didn't end by itself, or no check failed alone.
    Unknown,
}

/// Which of `checks`, failing together at `main` and at `lands`, are
/// main's own red, and whether the rest hold the head, by `build`.
pub(super) fn mains_own<'a>(
    main: &str,
    lands: &str,
    checks: &[&'a str],
    build: Build,
) -> Found<'a> {
    let (mut red, mut rest) = (Vec::new(), Vec::new());
    for check in checks {
        match build(main, &[check]) {
            Ok(()) => rest.push(*check),
            Err(Unbuilt {
                ended: Ended::Itself,
                ..
            }) => red.push(*check),
            // A build stopped, killed or never begun says nothing of
            // its check, and the next would likely end the same way.
            Err(_) => return Found::Unknown,
        }
    }
    if red.is_empty() {
        return Found::Unknown;
    }
    if rest.is_empty() {
        return Found::MainsAlone(red);
    }
    match build(lands, &rest) {
        Ok(()) => Found::MainsAlone(red),
        Err(unbuilt) => Found::HeadsToo(red, unbuilt),
    }
}

/// The checks of `red`, named in a line.
pub(super) fn named(red: &[&str]) -> String {
    super::super::plainly(&red.join(", "))
}

/// The line said beside the yes of a head only main's own red failed.
pub(super) fn said(red: &[&str], commit: &str, main: &str) -> String {
    format!(
        "main's own red: {} failed at origin's main, {}, as at what {} lands as, and holds \
         no head, so whoever broke main mends it; a fault this head adds there shows only \
         once main is mended",
        named(red),
        short(main),
        short(commit)
    )
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::fs;

    use super::super::tests::apart;
    use super::super::weighed_by;
    use super::*;

    const MAIN: &str = "main";
    const LANDS: &str = "lands";

    fn fails(ended: Ended) -> Result<(), Unbuilt> {
        Err(Unbuilt {
            said: "red".to_owned(),
            ended,
        })
    }

    /// Answers a build of these checks, at main or at the merge.
    type Answers<'a> = &'a dyn Fn(bool, &[&str]) -> Result<(), Unbuilt>;

    /// What `mains_own` finds of the checks a, b and c, with each build
    /// it asked for, where `build` answers one at main and the rest at
    /// what the head lands as.
    fn found(build: Answers) -> (Found<'static>, Vec<String>) {
        let asked = RefCell::new(Vec::new());
        let found = mains_own(MAIN, LANDS, &["a", "b", "c"], &|at, checks| {
            asked
                .borrow_mut()
                .push(format!("{at} {}", checks.join(" ")));
            build(at == MAIN, checks)
        });
        (found, asked.into_inner())
    }

    // As on 7 December: main failed one check, and a head that failed
    // nothing else was refused for it.
    #[test]
    fn a_check_main_fails_alone_is_mains_and_the_rest_are_built_at_the_merge() {
        let (found, asked) = found(&|at_main, checks| {
            if at_main && checks == ["b"] {
                return fails(Ended::Itself);
            }
            Ok(())
        });
        assert_eq!(
            (found, asked),
            (
                Found::MainsAlone(vec!["b"]),
                vec![
                    "main a".to_owned(),
                    "main b".to_owned(),
                    "main c".to_owned(),
                    "lands a c".to_owned()
                ]
            ),
            "each check wasn't built alone at main, then those main passes together at the \
             merge, or main's red wasn't the one that failed there"
        );
    }

    #[test]
    fn a_head_that_fails_what_main_passes_is_held_by_what_that_build_said() {
        let (found, _) = found(&|at_main, checks| {
            if at_main && checks != ["b"] {
                return Ok(());
            }
            fails(Ended::Itself)
        });
        assert_eq!(
            found,
            Found::HeadsToo(
                vec!["b"],
                Unbuilt {
                    said: "red".to_owned(),
                    ended: Ended::Itself
                }
            ),
            "a head failing a check main passes wasn't held for it beside main's red"
        );
    }

    #[test]
    fn a_main_that_fails_every_check_leaves_nothing_to_build_at_the_merge() {
        let (found, asked) = found(&|_, _| fails(Ended::Itself));
        assert_eq!(
            (found, asked.len()),
            (Found::MainsAlone(vec!["a", "b", "c"]), 3),
            "checks main fails each alone weren't all main's red, or more was built"
        );
    }

    #[test]
    fn a_build_alone_that_didnt_end_by_itself_or_none_that_fails_finds_nothing() {
        for ended in [Ended::Stopped, Ended::Killed, Ended::Unrun] {
            let (found, asked) = found(&|_, checks| match checks {
                ["b"] => fails(ended),
                _ => Ok(()),
            });
            assert_eq!(
                (found, asked.len()),
                (Found::Unknown, 2),
                "a build alone that ended {ended:?} was read as a check's word, or was \
                 followed by another"
            );
        }
        let (found, _) = found(&|_, _| Ok(()));
        assert_eq!(
            found,
            Found::Unknown,
            "checks that failed together and pass each alone were read as main's red"
        );
    }

    #[test]
    fn mains_red_is_named_with_both_commits_and_no_mark_a_terminal_obeys() {
        let said = said(
            &["a-check", "b\u{1b}[2J"],
            "0123456789abcdef0123",
            "fedcba9876543210fedc",
        );
        assert!(
            said.starts_with(
                "main's own red: a-check, b [2J failed at origin's main, fedcba987654, as at \
                 what 0123456789ab lands as, and holds no head,"
            ),
            "the line doesn't name main's red, main and the head plainly: {said}"
        );
    }

    // Through `weighed_by`: the refusal is the head's own, with main's
    // red named as what doesn't hold it and main's words left out.
    #[test]
    fn a_head_with_a_fault_of_its_own_beside_mains_red_is_refused_for_its_own() {
        let (repo, main, head) = apart("red-heads-too", ("m", "main's\n"), ("h", "the head's\n"));
        let weighed = weighed_by(&repo, &head, &main, &[], &|lands, checks| {
            if lands == main && checks.len() == 1 && checks != ["every-long-file-says-why"] {
                return Ok(());
            }
            fails(Ended::Itself)
        });
        fs::remove_dir_all(&repo).unwrap();
        let said = weighed.expect_err("a head failing a check main passes merged");
        let last = said.lines().last().unwrap_or_default();
        assert!(
            last.contains(
                "can't merge as it stands: where one of the checks failed, take origin/main \
                 in, mend it there and ask again;"
            ) && last.ends_with("; main's own red, every-long-file-says-why, isn't what holds it")
                && !said.contains("either"),
            "the refusal isn't the head's own with main's red set aside: {said}"
        );
    }
}
