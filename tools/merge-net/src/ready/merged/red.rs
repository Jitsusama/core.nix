//! Main's own red holds no head. While main failed the held count of
//! repeated lines for 25 minutes on 7 December, `ready` refused every
//! head behind it for a check that failed at main itself, and one green
//! on its own gate waited 16 of them for a fault that wasn't its. A
//! writer merges on the checks its change can break, and a red main is
//! fixed forward by its breaker while the rest go on merging (WCJQSG's
//! ruling of that evening, 47f7aee4).
//!
//! So where the checks fail at the merge and a builder fails at main,
//! each check is built alone at main to find which fail there, the
//! rest are built together at what the head lands as, and each of
//! main's is built alone there too. The head merges where the rest
//! pass and each of main's fails at the merge as it does at main, by
//! the end of the builder's log as nix echoes it; a line then names
//! main's red and quotes what nix said of it. A check of held counts
//! that ends another way there is main's still where no count is
//! above main's (`held.rs` says how that is read). Only nix saying a
//! builder failed is read as a check's failure: a nix that fails for
//! a reason of its own, as a full disk, fails every build, and read as
//! red it would pass every head unweighed.
//!
//! What this gives up: the head isn't weighed for main's red checks
//! at all, so a fault of its own there that leaves the end of the log
//! as it was shows only once main is mended, when the net, which
//! checks main after each merge, finds it. A head that changes what
//! such a check says adds to main's red or mends part of it, and waits
//! as every head did before. Each build alone costs an evaluation nix
//! has kept and, for a check that fails, its build once more: on 8
//! December a head behind a main failing one of the six whole-tree
//! checks was answered in 30 seconds. None of it is paid while main is
//! green, or where main passes what the merge fails.

use std::hash::{DefaultHasher, Hash, Hasher};
use std::time::Instant;

use super::{Build, Ended, Unbuilt, held};
use crate::state::short;

/// How long finding main's red may take over all its builds alone, in
/// seconds, before it is given up as unknown: each build alone has its
/// own limit, and an earlier pass may have named dozens of checks. The
/// build of the rest together isn't counted: it has the limit its
/// count is allowed, which may be longer, and one that passes late
/// has passed.
const WITHIN: u64 = super::AT_LEAST;

/// Why main isn't known to fail a check, where nix ended by itself and
/// named no builder that failed.
pub(super) const NIXS_OWN: &str =
    "nix failed there for a reason of its own, or in words that name no builder";

/// What building each check alone found.
#[derive(Debug, PartialEq)]
pub(super) enum Found<'a> {
    /// Main fails these, each quoted, the merge fails them the same
    /// way, and the rest pass at what the head lands as.
    MainsAlone(Vec<(&'a str, String)>),
    /// The head is held beside main's red: what the refusal says of
    /// that after its way out, and the build that holds it.
    Heads(String, Unbuilt),
    /// Main's red wasn't found, as this says.
    Unknown(String),
}

/// A mark of what a builder that failed said last, where nix, saying
/// `said`, ended for one with a code of its own: the lines of its log
/// nix echoes, each after `>`, with the hashes of store paths left out,
/// so one failure at two commits has one mark. Read from nix's words,
/// as `lacks` reads them: only a line that opens as nix's own error
/// counts, and words it changes read as no builder failing.
pub(super) fn builder(said: &str) -> Option<u64> {
    let mut lines = said.lines();
    let (mut failed, mut mark) = (false, DefaultHasher::new());
    while let Some(line) = lines.next() {
        if line.starts_with("error: Cannot build '") {
            failed |= lines.next().is_some_and(|why| {
                why.trim_start()
                    .starts_with("Reason: builder failed with exit code")
            });
        } else if line.starts_with("error: builder for '") {
            failed |= line.contains("' failed with exit code");
        } else if let Some(logged) = line.trim_start().strip_prefix('>') {
            unhashed(logged).hash(&mut mark);
        }
    }
    failed.then(|| mark.finish())
}

/// `line` with the hash of each store path left out.
fn unhashed(line: &str) -> String {
    let mut parts = line.split("/nix/store/");
    let mut plain = parts.next().unwrap_or_default().to_owned();
    for part in parts {
        plain.push_str("/nix/store/");
        plain.push_str(part.get(32..).unwrap_or_default());
    }
    plain
}

/// Which of `checks`, failing together at `main` and at `lands`, are
/// main's own red, and whether anything else holds the head, by
/// `build`.
pub(super) fn mains_own<'a>(
    main: &str,
    lands: &str,
    checks: &[&'a str],
    build: Build,
) -> Found<'a> {
    eprintln!(
        "merge-net: origin's main, {}, fails them too, so each is built alone there, to find \
         which are main's own red",
        short(main)
    );
    let began = Instant::now();
    mains_own_within(main, lands, checks, build, &|| began.elapsed().as_secs())
}

/// [`mains_own`], given up once `spent` says more than [`WITHIN`]
/// seconds went by.
fn mains_own_within<'a>(
    main: &str,
    lands: &str,
    checks: &[&'a str],
    build: Build,
    spent: &dyn Fn() -> u64,
) -> Found<'a> {
    let late = |apart: u64| {
        (spent().saturating_sub(apart) > WITHIN).then(|| {
            Found::Unknown(format!(
                "finding which of them fail alone there took more than {WITHIN} seconds"
            ))
        })
    };
    let (mut red, mut rest) = (Vec::new(), Vec::new());
    for check in checks {
        if let Some(late) = late(0) {
            return late;
        }
        match build(main, &[check]) {
            Ok(()) => rest.push(*check),
            Err(Unbuilt {
                ended: Ended::Builder(mark),
                said,
            }) => red.push((*check, mark, said)),
            Err(Unbuilt {
                ended: Ended::Itself,
                ..
            }) => return Found::Unknown(NIXS_OWN.to_owned()),
            // A build stopped, killed or never begun says nothing of
            // its check, and the next would likely end the same way.
            Err(_) => {
                return Found::Unknown("a build alone there didn't end by itself".to_owned());
            }
        }
    }
    if red.is_empty() {
        return Found::Unknown("they failed there together, and none alone".to_owned());
    }
    let names: Vec<&str> = red.iter().map(|(check, _, _)| *check).collect();
    let before = spent();
    let rest_built = if rest.is_empty() {
        Ok(())
    } else {
        build(lands, &rest)
    };
    let apart = spent().saturating_sub(before);
    if let Err(unbuilt) = rest_built {
        let beside = format!("; main's own red, {}, isn't what holds it", named(&names));
        return Found::Heads(beside, unbuilt);
    }
    for (check, at_main, mains) in &red {
        if let Some(late) = late(apart) {
            return late;
        }
        match build(lands, &[check]) {
            Err(Unbuilt {
                ended: Ended::Builder(at_merge),
                said,
            }) if at_merge == *at_main || held::no_higher(&said, mains) => {}
            Err(unbuilt) => {
                let beside = format!(
                    "; {} fails at origin's main too, but not the same way, so this head \
                     adds to main's red or mends part of it, and waits for main's mend",
                    named(&[check])
                );
                return Found::Heads(beside, unbuilt);
            }
            Ok(()) => {
                return Found::Unknown(format!(
                    "{} fails there, and passed alone at the merge after failing there \
                     among the rest",
                    named(&[check])
                ));
            }
        }
    }
    Found::MainsAlone(
        red.into_iter()
            .map(|(check, _, said)| (check, said))
            .collect(),
    )
}

/// The checks of `red`, named in a line.
fn named(red: &[&str]) -> String {
    super::super::plainly(&red.join(", "))
}

/// What is said beside the yes of a head only main's own red failed:
/// a line naming it, then what nix said of each at main.
pub(super) fn said(red: &[(&str, String)], commit: &str, main: &str) -> String {
    let names: Vec<&str> = red.iter().map(|(check, _)| *check).collect();
    let mut lines = vec![format!(
        "main's own red: {} failed at origin's main, {}, and the same way, or by a held \
         count no higher, at what {} lands as, which holds no head: nothing those checks \
         hold is weighed for this one, and whoever broke main mends it",
        named(&names),
        short(main),
        short(commit)
    )];
    for (check, nix) in red {
        lines.push(format!("{} at origin's main: {nix}", named(&[check])));
    }
    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::fs;

    use super::super::tests::apart;
    use super::super::{checks, weighed_by};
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

    /// What `mains_own_within` finds of the checks a, b and c, with
    /// each build it asked for, where `build` answers one at main or
    /// at what the head lands as and no time went by.
    fn found(build: Answers) -> (Found<'static>, Vec<String>) {
        found_after(0, build)
    }

    /// [`found`], `spent` seconds having gone by.
    fn found_after(spent: u64, build: Answers) -> (Found<'static>, Vec<String>) {
        let asked = RefCell::new(Vec::new());
        let found = mains_own_within(
            MAIN,
            LANDS,
            &["a", "b", "c"],
            &|at, checks| {
                asked
                    .borrow_mut()
                    .push(format!("{at} {}", checks.join(" ")));
                build(at == MAIN, checks)
            },
            &|| spent,
        );
        (found, asked.into_inner())
    }

    fn unknown(why: &str) -> Found<'static> {
        Found::Unknown(why.to_owned())
    }

    // As on 7 December: main failed one check, and a head that failed
    // nothing else was refused for it.
    #[test]
    fn a_check_main_fails_is_mains_where_the_rest_pass_and_it_fails_the_same_at_the_merge() {
        let (found, asked) = found(&|_, checks| match checks {
            ["b"] => fails(Ended::Builder(1)),
            _ => Ok(()),
        });
        assert_eq!(
            (found, asked.join(", ")),
            (
                Found::MainsAlone(vec![("b", "red".to_owned())]),
                "main a, main b, main c, lands a c, lands b".to_owned()
            ),
            "each check wasn't built alone at main, then those main passes together and \
             main's red alone at the merge, or main's red wasn't the one that failed"
        );
    }

    #[test]
    fn a_head_that_fails_what_main_passes_is_held_by_what_that_build_said() {
        let (found, asked) = found(&|at_main, checks| {
            if at_main && checks != ["b"] {
                return Ok(());
            }
            fails(Ended::Builder(1))
        });
        assert_eq!(
            (found, asked.len()),
            (
                Found::Heads(
                    "; main's own red, b, isn't what holds it".to_owned(),
                    Unbuilt {
                        said: "red".to_owned(),
                        ended: Ended::Builder(1)
                    }
                ),
                4
            ),
            "a head failing a check main passes wasn't held for it beside main's red, or \
             main's red was built at the merge all the same"
        );
    }

    // While main is over a held count, a head that raises it further
    // fails the same check, and the breaker's mend would fall short.
    #[test]
    fn a_head_that_fails_mains_red_another_way_is_held_for_adding_to_it() {
        for at_merge in [Ended::Builder(2), Ended::Itself, Ended::Stopped] {
            let (found, _) = found(&|at_main, checks| match (at_main, checks) {
                (true, ["b"]) => fails(Ended::Builder(1)),
                (false, ["b"]) => fails(at_merge),
                _ => Ok(()),
            });
            let Found::Heads(beside, unbuilt) = found else {
                panic!("a head failing main's red as {at_merge:?} wasn't held: {found:?}");
            };
            assert_eq!(
                (beside.as_str(), unbuilt.ended),
                (
                    "; b fails at origin's main too, but not the same way, so this head adds \
                     to main's red or mends part of it, and waits for main's mend",
                    at_merge
                ),
                "the refusal doesn't say the head changes main's red, with the merge's build"
            );
        }
        let (found, _) = found(&|at_main, checks| match (at_main, checks) {
            (true, ["b"]) => fails(Ended::Builder(1)),
            _ => Ok(()),
        });
        assert_eq!(
            found,
            unknown(
                "b fails there, and passed alone at the merge after failing there among the rest"
            ),
            "a check that passes alone at the merge was named as failing there"
        );
    }

    // As on 16 December: main was over the held count of repeated
    // lines, and a head that raised none ended that check another way.
    #[test]
    fn a_head_that_fails_mains_held_count_no_higher_is_weighed_as_mains_red() {
        let hash = "0".repeat(32);
        for (at_merge, mains) in [(10776, true), (10770, true), (10777, false)] {
            let (found, _) = found(&|at_main, checks| match (at_main, checks) {
                (true, ["b"]) => Err(Unbuilt {
                    said: nix_said(&hash, 10776),
                    ended: Ended::Builder(1),
                }),
                (false, ["b"]) => Err(Unbuilt {
                    said: format!(
                        "{}       > vm-test-lines: 9 now, under its held 12.\n",
                        nix_said(&hash, at_merge)
                    ),
                    ended: Ended::Builder(2),
                }),
                _ => Ok(()),
            });
            assert_eq!(
                matches!(found, Found::MainsAlone(_)),
                mains,
                "a head counting {at_merge} behind a main counting 10776 was weighed \
                 wrongly: {found:?}"
            );
        }
    }

    #[test]
    fn a_main_that_fails_every_check_has_each_built_alone_at_the_merge_and_no_rest() {
        let (found, asked) = found(&|_, _| fails(Ended::Builder(1)));
        let red = |check| (check, "red".to_owned());
        assert_eq!(
            (found, asked.len()),
            (Found::MainsAlone(vec![red("a"), red("b"), red("c")]), 6),
            "checks main fails each alone weren't all main's red, or a rest was built"
        );
    }

    // A nix that fails for its own reasons fails every build: read as
    // red, every check was main's and every head passed unweighed.
    #[test]
    fn a_build_alone_that_names_no_builder_or_didnt_end_by_itself_finds_nothing() {
        let unended = "a build alone there didn't end by itself";
        for (ended, why) in [
            (Ended::Itself, NIXS_OWN),
            (Ended::Stopped, unended),
            (Ended::Killed, unended),
            (Ended::Unrun, unended),
        ] {
            let (found, asked) = found(&|_, checks| match checks {
                ["b"] => fails(ended),
                _ => Ok(()),
            });
            assert_eq!(
                (found, asked.len()),
                (unknown(why), 2),
                "a build alone that ended {ended:?} was read as a check's word, or was \
                 followed by another"
            );
        }
        let (found, _) = found(&|_, _| Ok(()));
        assert_eq!(
            found,
            unknown("they failed there together, and none alone"),
            "checks that failed together and pass each alone were read as main's red"
        );
    }

    #[test]
    fn finding_mains_red_is_given_up_once_its_time_is_spent() {
        let (found, asked) = found_after(WITHIN + 1, &|_, _| fails(Ended::Builder(1)));
        assert_eq!(
            (found, asked),
            (
                unknown(&format!(
                    "finding which of them fail alone there took more than {WITHIN} seconds"
                )),
                Vec::<String>::new()
            ),
            "a build alone was begun after the time for all of them was spent"
        );
    }

    /// What is found where the clock passes [`WITHIN`] as the build
    /// `long` names is asked for: `true` for the rest together at the
    /// merge, `false` for the second check alone at main.
    fn found_as_the_time_passes(long: bool) -> Found<'static> {
        let clock = std::cell::Cell::new(0);
        mains_own_within(
            MAIN,
            LANDS,
            &["a", "b", "c"],
            &|at, checks| {
                if (at == LANDS && checks.len() > 1) == long && *checks != ["a"] {
                    clock.set(WITHIN + 1);
                }
                match checks {
                    ["b"] => fails(Ended::Builder(1)),
                    _ => Ok(()),
                }
            },
            &|| clock.get(),
        )
    }

    // 8 December: a build of the rest is allowed thirty seconds a
    // check, so 74 of them may pass after this hunt's fifteen minutes.
    #[test]
    fn the_rest_built_together_spend_none_of_the_time_for_finding_mains_red() {
        assert_eq!(
            (
                found_as_the_time_passes(true),
                found_as_the_time_passes(false)
            ),
            (
                Found::MainsAlone(vec![("b", "red".to_owned())]),
                unknown(&format!(
                    "finding which of them fail alone there took more than {WITHIN} seconds"
                )),
            ),
            "a build of the rest that passed late had its pass given up as unknown, or \
             the builds alone at main weren't held to their time"
        );
    }

    /// What nix 2.35 said on 8 December of the held count failing,
    /// with `hash` as its store paths' and `count` as the figure.
    fn nix_said(hash: &str, count: u32) -> String {
        format!(
            "error: Cannot build '/nix/store/{hash}-no-change-raises-a-held-count.drv'.\n       \
             Reason: builder failed with exit code 77.\n       Last 2 log lines:\n       > \
             duplicated-lines: {count} now, held at 10768, by /nix/store/{hash}-tree\n       > \
             a count is above the figure it's held at\n       For full logs, run:\n"
        )
    }

    #[test]
    fn a_builder_that_failed_is_told_from_nix_failing_and_marked_by_what_it_said() {
        let (one, other) = ("p6f7x7gs0fsgxa9xim8yzgr0k4qvngcw", "0".repeat(32));
        let mark = builder(&nix_said(one, 10776));
        assert!(
            mark.is_some() && mark == builder(&nix_said(&other, 10776)),
            "one failure under two store hashes isn't a builder's with one mark: {mark:?}"
        );
        assert_ne!(
            mark,
            builder(&nix_said(one, 10790)),
            "a count the head raised further is marked as main's own was"
        );
        assert!(
            builder("error: builder for '/nix/store/a.drv' failed with exit code 1;\n").is_some(),
            "an older nix's words for a failed builder aren't read"
        );
        for nixs_own in [
            "error: attribute 'checks.x86_64-linux.a' missing\n",
            "error: writing to file: No space left on device\n",
            "error: Cannot build '/nix/store/a.drv'.\n       Reason: builder failed due to \
             signal 9 (Killed).\n",
            // A check's log can't forge it: its lines are echoed after a mark.
            "error: evaluation aborted\n       > error: Cannot build '/nix/store/a.drv'.\n       \
             > Reason: builder failed with exit code 1.\n",
        ] {
            assert_eq!(
                builder(nixs_own),
                None,
                "nix failing for its own reasons was read as a builder failing: {nixs_own}"
            );
        }
    }

    #[test]
    fn mains_red_is_named_with_both_commits_and_quoted_with_no_mark_a_terminal_obeys() {
        let said = said(
            &[
                ("a-check", "one".to_owned()),
                ("b\u{1b}[2J", "two".to_owned()),
            ],
            "0123456789abcdef0123",
            "fedcba9876543210fedc",
        );
        assert_eq!(
            said,
            "main's own red: a-check, b [2J failed at origin's main, fedcba987654, and the \
             same way, or by a held count no higher, at what 0123456789ab lands as, which \
             holds no head: nothing those checks hold is weighed for this one, and whoever \
             broke main mends it\na-check at origin's main: one\nb [2J at origin's main: two",
            "the lines don't name main's red, main and the head plainly, with what nix said"
        );
    }

    #[test]
    fn a_merge_that_fails_only_what_main_fails_too_merges_with_mains_red_named() {
        // While main failed a check every head behind it was refused, for
        // 25 minutes on 7 December, each for a fault that wasn't its.
        let (repo, main, head) = apart("main-red", ("m", "main's\n"), ("h", "the head's\n"));
        let asked = RefCell::new(Vec::new());
        let weighed = weighed_by(&repo, &head, &main, &[], &|lands, checks| {
            asked.borrow_mut().push((lands == main, checks.len()));
            Err(Unbuilt {
                said: "red".to_owned(),
                ended: Ended::Builder(7),
            })
        });
        let all = checks().len();
        let mut alone = vec![(false, all), (false, all), (true, all), (true, all)];
        alone.resize(4 + all, (true, 1));
        alone.resize(4 + 2 * all, (false, 1));
        assert_eq!(
            asked.into_inner(),
            alone,
            "the merge and then main weren't each built twice, then each check once alone \
             at main and alone at the merge"
        );
        let said = weighed
            .expect("a head that fails only what main fails was refused")
            .unwrap_or_default();
        assert!(
            said.starts_with(&format!(
                "main's own red: {} failed at origin's main, {}, and the same way, or by a \
                 held count no higher, at what {} lands as,",
                checks().join(", "),
                short(&main),
                short(&head)
            )),
            "the yes doesn't come with main's red, main and the head named: {said}"
        );
        fs::remove_dir_all(&repo).unwrap();
    }

    // Through `weighed_by`, with a check an earlier pass named: the
    // refusal is the head's own, quoting the merge's build and none of
    // main's, with main's red named as what doesn't hold it.
    #[test]
    fn a_head_with_a_fault_of_its_own_beside_mains_red_is_refused_for_its_own() {
        let (repo, main, head) = apart("red-heads-too", ("m", "main's\n"), ("h", "the head's\n"));
        let also = ["a-crates-own".to_owned()];
        let weighed = weighed_by(&repo, &head, &main, &also, &|lands, checks| {
            if lands == main && checks.len() == 1 && checks != ["every-long-file-says-why"] {
                return Ok(());
            }
            let said = match (lands == main, checks.contains(&"every-long-file-says-why")) {
                (true, _) => "mains-words",
                (false, true) => "with main's red",
                (false, false) => "the head's own",
            };
            Err(Unbuilt {
                said: said.to_owned(),
                ended: Ended::Builder(1),
            })
        });
        fs::remove_dir_all(&repo).unwrap();
        let said = weighed.expect_err("a head failing a check main passes merged");
        let last = said.lines().last().unwrap_or_default();
        assert!(
            said.contains("lands as: the head's own\n")
                && last.contains(
                    "can't merge as it stands: where one of the checks failed, take \
                     origin/main in, mend it there and ask again; where nix itself failed, \
                     ask again once it builds; main's own red, every-long-file-says-why, \
                     isn't what holds it; or take origin/main in and gate that head,"
                ),
            "the refusal isn't the head's own, with main's red set aside: {said}"
        );
        for mains in ["mains-words", "either", "isn't known"] {
            assert!(
                !said.contains(mains),
                "the head's own refusal speaks of main's build ({mains}): {said}"
            );
        }
    }
}
