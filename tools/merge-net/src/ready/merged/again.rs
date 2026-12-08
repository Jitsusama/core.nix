//! A check that fails once is built again before anything is made of
//! it.
//!
//! On 8 December a change to the terminal kit was refused 52 minutes
//! after it asked. A test of one module failed by chance at the merge,
//! and a test of another at main, so main was read as failing the
//! checks too, and each was built alone there, some fifty seconds
//! apiece, until the fifteen minutes that hunt has were spent. Both
//! tests pass when run again, and neither was the change's.
//!
//! So where a builder fails, the same checks are built once more at
//! the same commit. What passed is in nix's store, so only what
//! failed is built, beside an evaluation. Checks that pass then
//! failed by chance, which is said with what the failure said, for
//! the test's owner to hear; a failure that comes again is taken as
//! one. Nix failing for a reason of its own isn't asked again, nor a
//! build stopped or never begun: neither says anything of a check.

use super::{Build, Ended, Unbuilt};
use crate::state::short;

/// What `build` says of `checks` at the commit `at`, asked once more
/// where a builder failed.
pub(super) fn built(build: Build, at: &str, checks: &[&str]) -> Result<(), Unbuilt> {
    built_saying(build, at, checks, &|line| eprintln!("merge-net: {line}"))
}

/// [`built`], saying its lines with `say`.
fn built_saying(
    build: Build,
    at: &str,
    checks: &[&str],
    say: &dyn Fn(&str),
) -> Result<(), Unbuilt> {
    let Err(first) = build(at, checks) else {
        return Ok(());
    };
    if !matches!(first.ended, Ended::Builder(_)) {
        return Err(first);
    }
    say(&format!(
        "a builder failed at {}, so the checks are built once more there: what passed is \
         kept, and a test that fails by chance passes then",
        short(at)
    ));
    build(at, checks).inspect(|()| {
        say(&format!(
            "built again at {}, each passes, so what failed did so by chance, which its \
             owner should hear of: {}",
            short(at),
            first.said
        ));
    })
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::fs;

    use super::super::tests::apart;
    use super::super::weighed_by;
    use super::*;

    fn unbuilt(said: &str, ended: Ended) -> Unbuilt {
        Unbuilt {
            said: said.to_owned(),
            ended,
        }
    }

    /// What `built_saying` answers where the builds asked for answer
    /// as `answers` in turn, with how many were asked for and what was
    /// said.
    fn asked(answers: &[Result<(), Unbuilt>]) -> (Result<(), Unbuilt>, usize, Vec<String>) {
        let (count, said) = (RefCell::new(0), RefCell::new(Vec::new()));
        let build = |at: &str, checks: &[&str]| {
            assert_eq!(
                (at, checks),
                ("0123abcd0123abcd", &["one", "two"][..]),
                "a build was asked for at another commit, or of other checks"
            );
            *count.borrow_mut() += 1;
            answers[*count.borrow() - 1].clone()
        };
        let answer = built_saying(&build, "0123abcd0123abcd", &["one", "two"], &|line| {
            said.borrow_mut().push(line.to_owned());
        });
        (answer, count.into_inner(), said.into_inner())
    }

    #[test]
    fn a_builder_that_fails_once_and_passes_when_asked_again_failed_by_chance() {
        let (answer, count, said) =
            asked(&[Err(unbuilt("a test's words", Ended::Builder(7))), Ok(())]);
        assert_eq!(
            (answer, count),
            (Ok(()), 2),
            "checks that passed when built again were refused, or weren't built again"
        );
        assert_eq!(
            said,
            [
                "a builder failed at 0123abcd0123, so the checks are built once more there: \
                 what passed is kept, and a test that fails by chance passes then",
                "built again at 0123abcd0123, each passes, so what failed did so by chance, \
                 which its owner should hear of: a test's words",
            ],
            "a chance failure isn't said with the commit and what the failure said"
        );
    }

    #[test]
    fn a_builder_that_fails_twice_is_refused_by_what_the_second_said() {
        let (answer, count, said) = asked(&[
            Err(unbuilt("first", Ended::Builder(7))),
            Err(unbuilt("second", Ended::Builder(8))),
        ]);
        assert_eq!(
            (answer, count, said.len()),
            (Err(unbuilt("second", Ended::Builder(8))), 2, 1),
            "a failure that came again wasn't the answer, was built a third time, or was \
             said as chance"
        );
    }

    #[test]
    fn only_a_builders_failure_is_asked_again() {
        let mut came = Vec::new();
        for ended in [Ended::Itself, Ended::Stopped, Ended::Killed, Ended::Unrun] {
            let (answer, count, said) = asked(&[Err(unbuilt("once", ended)), Ok(())]);
            came.push((answer.is_err(), count, said.len()));
        }
        let (answer, count, said) = asked(&[Ok(()), Ok(())]);
        came.push((answer.is_err(), count, said.len()));
        assert_eq!(
            came,
            [
                (true, 1, 0),
                (true, 1, 0),
                (true, 1, 0),
                (true, 1, 0),
                (false, 1, 0)
            ],
            "a build that nix failed of itself, that was stopped, killed or never begun, \
             or that passed, was asked again or said something"
        );
    }

    /// Each build asked for: whether at main, and of how many checks.
    type Asked = Vec<(bool, usize)>;

    /// What `weighed_by` answers a head whose builds at the merge
    /// answer as `at_merge` in turn and at main as `at_main`, with
    /// each build asked for.
    fn weighed(
        name: &str,
        at_merge: &[Result<(), Unbuilt>],
        at_main: &[Result<(), Unbuilt>],
    ) -> (Result<Option<String>, String>, Asked) {
        let (repo, main, head) = apart(name, ("m", "main's\n"), ("h", "the head's\n"));
        let asked = RefCell::new(Vec::new());
        let weighed = weighed_by(&repo, &head, &main, &[], &|lands, checks| {
            let mains = lands == main;
            asked.borrow_mut().push((mains, checks.len()));
            let so_far = asked.borrow().iter().filter(|(at, _)| *at == mains).count();
            let answers = if mains { at_main } else { at_merge };
            answers[so_far - 1].clone()
        });
        fs::remove_dir_all(&repo).unwrap();
        (weighed, asked.into_inner())
    }

    #[test]
    fn a_merge_that_fails_once_by_chance_passes_and_main_is_never_built() {
        let chance = Err(unbuilt("a test's words", Ended::Builder(7)));
        let (weighed, asked) = weighed("chance", &[chance, Ok(())], &[]);
        let all = super::super::checks().len();
        assert_eq!(
            (weighed, asked),
            (Ok(None), vec![(false, all), (false, all)]),
            "a head whose checks passed when built again was refused, or main was built"
        );
    }

    #[test]
    fn a_main_that_fails_once_by_chance_isnt_read_as_failing_the_checks_too() {
        // The head's failure came twice, so it is one; main's came
        // once, and it passes the checks.
        let heads = || Err(unbuilt("the head's own", Ended::Builder(7)));
        let chance = Err(unbuilt("main's test's words", Ended::Builder(9)));
        let (weighed, asked) = weighed("chance-main", &[heads(), heads()], &[chance, Ok(())]);
        let all = super::super::checks().len();
        let said = weighed.expect_err("a head that fails what main passes merged");
        assert_eq!(
            asked,
            [(false, all), (false, all), (true, all), (true, all)],
            "the merge and main weren't each built twice and nothing alone"
        );
        assert!(
            said.contains("lands as: the head's own\n") && !said.contains("either"),
            "a main that failed once by chance was said to fail the checks too: {said}"
        );
    }
}
