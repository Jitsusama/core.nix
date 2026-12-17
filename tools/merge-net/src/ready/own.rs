//! The steps of a head's own that stand before its merge, which no run
//! of changed-checks ends: its pull request no draft that says it
//! isn't to merge (any other the ask marks ready as it says its yes,
//! `draft.rs`), `needs` asked of the change, each VM test it named
//! passed as the head builds it, and, of a head that moves a folder with a gate
//! of its writers' own, that gate passed at it (`writers.rs`,
//! `harness.rs`), and each of its commits under the address main's own
//! bear (`address.rs`). `ready` asks them before it says a head may
//! merge, and says them beside a run it starts again (`stale.rs`). They
//! were a function in `main.rs` among calls to git and GitHub, whose
//! last line decides whether `ready` exits 0, and no case drove it:
//! rewritten on 7 December from early returns to one conjunction,
//! several one-line faults in it passed every case.
//!
//! Where no `needs` line names what the head runs, `ready` asks `needs`
//! itself before it refuses (`asks.rs`).

mod asks;
mod left;

use super::draft::{self, Draft, Lift};
use super::passes::Tests;
use crate::gated::Heard;
use crate::macs;
use crate::state::{State, short};

/// What the steps ask of `ready` and its machine.
pub trait Own {
    /// What this ask makes of the head's pull request as a draft, or
    /// why GitHub couldn't be asked.
    fn drafted(&self) -> Result<Draft, String>;
    /// What `needs` answered of the change, or what its writer is told
    /// where it was never asked.
    fn heard(&self) -> Result<Heard, String>;
    /// What the VM tests `heard` named came to at the head, saying why
    /// where a pass is owed.
    fn each_passed(&self, heard: &Heard) -> Tests;
    /// Whether the gate of its writers' own passed at the head, where
    /// the head moves a folder that has one, saying why where it is
    /// owed.
    fn gated(&self) -> Result<(), String>;
    /// Whether each commit the head brings bears main's own address,
    /// saying how they are written again where one doesn't.
    fn addressed(&self) -> Result<(), String>;
    /// Mark the head for the net to compare a Mac's checks at its
    /// merge.
    fn mark_macs(&self);
    /// Tell the writer `said`.
    fn tell(&self, said: &str);
}

/// What stands of a head's own steps before its merge, and whether its
/// writer was told to run something at the head.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Stands {
    /// Its pull request is a draft this ask left one, which its owner
    /// marks ready.
    pub draft: bool,
    /// Something is to be done at the head before it merges: `needs`
    /// or a VM test it named run, its writers' gate run, or its
    /// commits written again under main's address.
    pub owed: bool,
    /// Its writer was told to run something at the head.
    pub asked: bool,
    /// The draft its pull request is, by number, which this ask marks
    /// ready as it says a yes: it holds nothing.
    pub lifts: Option<u64>,
}

impl Stands {
    /// Whether no step stands.
    pub fn none(self) -> bool {
        !self.draft && !self.owed
    }
}

/// Whether each step of the head's own is done, saying what stands of
/// each: where it is, the draft to mark ready as the yes is said.
pub fn done(own: &dyn Own) -> Option<Lift> {
    let stands = standing(own);
    stands.none().then_some(Lift(stands.lifts))
}

/// What stands of the head's own steps, saying each.
pub fn standing(own: &dyn Own) -> Stands {
    // A draft left one is said whatever else stands: said only once
    // the VM tests had passed, it was found after them. One this ask
    // marks ready holds nothing, and is marked only as a yes is said
    // (`draft.rs`). GitHub failing to say reads as no draft, since it
    // merges none all the same, but is said: the ask goes to it up to
    // three times, and a failure of any hid a draft with no word.
    let drafted = own.drafted().unwrap_or_else(|why| {
        own.tell(&draft::unasked(&why));
        Draft::No
    });
    let (draft, lifts) = match drafted {
        Draft::No | Draft::Ready(_) => (false, None),
        Draft::Lifts(number) => (false, Some(number)),
        Draft::Held(said) => {
            own.tell(&said);
            (true, None)
        }
    };
    // Its writers' gate is said whatever else stands, so a writer
    // hears of it beside the VM tests and not after them.
    let ungated = own.gated().map_err(|owed| own.tell(&owed)).is_err();
    // So is the address its commits bear, which no run mends.
    let ungated = own
        .addressed()
        .map_err(|another| own.tell(&another))
        .is_err()
        || ungated;
    let heard = match own.heard() {
        Ok(heard) => heard,
        Err(unasked) => {
            own.tell(&unasked);
            return Stands {
                draft,
                owed: true,
                asked: true,
                lifts,
            };
        }
    };
    let tests = own.each_passed(&heard);
    let owed = ungated || tests == Tests::Owed;
    if !owed {
        own.mark_macs();
    }
    // A test main's quarantine excuses holds nothing, and is asked for
    // all the same, which is something to run.
    Stands {
        draft,
        owed,
        asked: ungated || tests != Tests::Passed,
        lifts,
    }
}

/// The steps of `commit`, a head on `main` whose checks passed at
/// `passes`, its changed checks' last, and whose change is `files`.
pub struct At<'a> {
    pub commit: &'a str,
    pub main: &'a str,
    pub passes: &'a [&'a str],
    pub files: &'a [String],
}

/// What `needs` answered of `commit`, as its steps hear it
/// ([`Own::heard`]), for what weighs the head before they are said.
pub fn heard_at(commit: &str, main: &str, passes: &[&str], files: &[String]) -> Option<Heard> {
    let at = At {
        commit,
        main,
        passes,
        files,
    };
    at.heard().ok()
}

impl At<'_> {
    /// What a `needs` line kept here answers of the change.
    fn kept(&self) -> Result<Heard, String> {
        crate::needs_heard(self.commit, self.main, self.passes, self.files).ok_or_else(|| {
            format!(
                "merge-net needs wasn't asked at {}, nor at an earlier commit of the same \
                 change, with an answer that speaks for main's list as it is now \
                 (must-run.txt, as the merge-net asked was built with it and as the head's \
                 base holds it; for a lock change, lock-after.txt at its base), so no one has \
                 heard which VM tests run before it merges; run merge-net needs there, run \
                 what it names, and merge again; if needs was already asked there, main's \
                 list has named more for its files since, and asking again answers the same, \
                 so take main in first, push, and gate it again",
                short(self.commit)
            )
        })
    }

    /// The areas the line heard at `head` asked a VM test be sent
    /// through, where `ready` asked that `needs` itself and its writer
    /// has asked none since (`gated.rs`'s `unread_at`).
    fn unread(&self, head: &str) -> Vec<String> {
        let judge = crate::rules::heard::Judge::at(self.main, self.files);
        crate::gated::unread(&[head], &|head, list| judge.speaks(head, list))
    }
}

impl Own for At<'_> {
    fn drafted(&self) -> Result<Draft, String> {
        let branch =
            crate::git(&["symbolic-ref", "--quiet", "--short", "HEAD"]).unwrap_or_default();
        draft::asked(&branch, self.commit)
    }

    /// Where no line kept names what the head runs, `needs` is asked of
    /// it first, once in a run of `ready` (`asks.rs`).
    fn heard(&self) -> Result<Heard, String> {
        asks::once(self)
    }

    fn each_passed(&self, heard: &Heard) -> Tests {
        super::carried::before::each_passed((self.commit, self.main, self.files), heard)
    }

    /// What the head's runs left to the net is told (`own/left.rs`), then a pass
    /// that stands, with whose word the gate's copy is; each gate is asked whatever the other said.
    fn gated(&self) -> Result<(), String> {
        left::tell(self.commit, self.passes, &|left| self.tell(left));
        each_gate(
            gates(
                std::path::Path::new("."),
                (self.commit, self.main),
                self.files,
                &|word| std::env::var_os(word),
            ),
            &|passed| self.tell(passed),
        )
    }

    /// What the commits bear is told where they may merge.
    fn addressed(&self) -> Result<(), String> {
        self.tell(&super::address::here(self.commit, self.main)?);
        Ok(())
    }

    /// The mark is kept when a record speaking for the head, its own or
    /// one of its passes', kept a Mac's comparison skipped (`macs.rs`).
    /// A mark for a head that never merges is never read.
    fn mark_macs(&self) {
        let records: Vec<String> = self
            .passes
            .iter()
            .chain([&self.commit])
            .map(|at| super::record(at))
            .collect();
        let root = State::from_env().root;
        if let Err(error) = macs::keep(&root, self.commit, &records) {
            self.tell(&format!(
                "the Mac's skipped comparison at {} wasn't marked: {error}",
                self.commit
            ));
        }
    }

    fn tell(&self, said: &str) {
        eprintln!("merge-net: {said}");
    }
}

/// What each gate of a folder's own says of `commit`, whose change
/// past `main` is `files`: mycelium's writers' gate, then the
/// harness's, each read from the folder its own word names in
/// `named`, this ask's environment, then mycelium's counts, asked of
/// main's copy of their script (`lists.rs`), then the rows of the
/// lists that only shrink, held to main's (`lists/rows.rs`), then which road a head
/// of mycelium's is on where main moved under it, told and owing nothing (`which/`),
/// and whether a run made before it moved stands, which owes a merge's tree that
/// compiles where that is checked, as it is only once none before it refused (`which/past.rs`).
/// The last five read main in the repository at `repo`.
fn gates(
    repo: &std::path::Path,
    (commit, main): (&str, &str),
    files: &[String],
    named: &dyn Fn(&str) -> Option<std::ffi::OsString>,
) -> [Result<Option<String>, String>; 6] {
    let writers = named(super::writers::FOLDER);
    let mut gates = [
        super::writers::here(commit, main, files, writers.as_deref()),
        super::harness::here(repo, commit, main, files, named),
        super::lists::here(repo, commit, main, files),
        super::lists::rows::here(repo, commit, main),
        Ok(super::which::here(repo, commit, main, files)),
        Ok(None),
    ];
    let stands = gates.iter().all(Result::is_ok);
    gates[5] = super::which::past::here(repo, (commit, main), files, named, stands);
    gates
}

/// What a head's `gates` come to together: each pass that stands is
/// handed to `tell`, and each one owed is said, the head refused if
/// any is. A head that owes several so hears of each in one ask.
fn each_gate(
    gates: impl IntoIterator<Item = Result<Option<String>, String>>,
    tell: &dyn Fn(&str),
) -> Result<(), String> {
    let mut owed = Vec::new();
    for gate in gates {
        match gate {
            Ok(passed) => passed.iter().for_each(|passed| tell(passed)),
            Err(why) => owed.push(why),
        }
    }
    if owed.is_empty() {
        Ok(())
    } else {
        Err(owed.join("; and "))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn each_gate_reads_the_folder_its_own_word_names_and_no_other() {
        let repo = crate::tests::scratch("own-gates");
        std::fs::write(repo.join("w"), "").unwrap();
        crate::tests::git_in(&repo, &["add", "w"]);
        let head = crate::tests::commit(&repo, "a");
        let at = (head.as_str(), head.as_str());
        let moves = |file: &str| vec![file.to_owned()];
        let only = |word: &'static str| {
            move |asked: &str| (asked == word).then(|| "/no/such/folder".into())
        };
        let [writers, harness, ..] = gates(
            &repo,
            at,
            &moves("harness/a/b.ts"),
            &only("HARNESS_GATE_OUT"),
        );
        assert!(
            writers == Ok(None)
                && harness.as_ref().is_err_and(|why| why
                    .contains("the folder HARNESS_GATE_OUT names, /no/such/folder, is no pass")),
            "a harness head with its folder named wasn't asked the harness's gate of that \
             folder alone: {writers:?} {harness:?}"
        );
        let [writers, harness, counts, rows, road, past] = gates(
            &repo,
            at,
            &moves("harness/a/b.ts"),
            &only("WRITERS_GATE_OUT"),
        );
        assert_eq!(
            [counts, rows, road, past],
            [Ok(None), Ok(None), Ok(None), Ok(None)],
            "a head moving nothing under mycelium/ and no row of a list that only shrinks \
             was asked of its counts or its rows, or told its road or of a run past"
        );
        assert!(
            writers == Ok(None)
                && harness
                    .as_ref()
                    .is_err_and(|why| why.contains("HARNESS_GATE_OUT names no folder here")),
            "the writers' folder was read as the harness's: {writers:?} {harness:?}"
        );
        let [writers, harness, counts, _, road, _] = gates(
            &repo,
            at,
            &moves("mycelium/src/main.rs"),
            &only("HARNESS_GATE_OUT"),
        );
        std::fs::remove_dir_all(&repo).unwrap();
        assert!(
            matches!(&road, Ok(Some(told)) if told.contains("and with it none of the 1 file ")),
            "a head moving mycelium/ over the main it sits on wasn't told its road: {road:?}"
        );
        assert!(
            matches!(&counts, Ok(Some(told)) if told.contains("are unjudged here")),
            "a head moving mycelium/ over a main with no script wasn't said to be \
             unjudged by its counts: {counts:?}"
        );
        assert!(
            writers
                .as_ref()
                .is_err_and(|why| !why.contains("/no/such/folder"))
                && harness == Ok(None),
            "the harness's folder was read as the writers': {writers:?} {harness:?}"
        );
    }

    #[test]
    fn a_head_that_lays_a_row_of_a_list_that_only_shrinks_is_owed_by_its_gate() {
        let repo = crate::tests::scratch("own-rows");
        std::fs::write(repo.join("w"), "").unwrap();
        crate::tests::git_in(&repo, &["add", "w"]);
        let main = crate::tests::commit(&repo, "a");
        let row = "tests/repository/stands-alone-waiting/x.nix";
        std::fs::create_dir_all(repo.join(row).parent().unwrap()).unwrap();
        std::fs::write(repo.join(row), "{ \"x\" = 1; }\n").unwrap();
        crate::tests::git_in(&repo, &["add", row]);
        let head = crate::tests::commit(&repo, "b");
        let [.., rows, _, _] = gates(&repo, (&head, &main), &[row.to_owned()], &|_| None);
        std::fs::remove_dir_all(&repo).unwrap();
        assert!(
            rows.as_ref()
                .is_err_and(|why| why.contains("hold 1 lines where main holds 0")),
            "a head that lays a row of a list that only shrinks wasn't owed by the \
             gates `ready` asks: {rows:?}"
        );
    }

    #[test]
    fn each_gate_is_heard_whatever_the_other_said() {
        let told = RefCell::new(Vec::new());
        let tell = |said: &str| told.borrow_mut().push(said.to_owned());
        let pass = |of: &str| Ok(Some(of.to_owned()));
        let owed = |of: &str| Err(of.to_owned());
        let said = [
            each_gate([pass("a"), Ok(None)], &tell),
            each_gate([owed("b"), pass("c")], &tell),
            each_gate([pass("d"), owed("e")], &tell),
            each_gate([owed("f"), owed("g")], &tell),
        ];
        let refused = |why: &str| Err(why.to_owned());
        assert_eq!(
            (said, told.borrow().join(" ")),
            (
                [Ok(()), refused("b"), refused("e"), refused("f; and g")],
                "a c d".to_owned(),
            ),
            "a gate owed let the head by, hid the other's pass or the other's refusal, or \
             a gate not asked for was told"
        );
    }

    /// A head whose pull request is `drafted` or not, where GitHub
    /// could be asked, a draft this ask `lifts` where it is one, of
    /// which needs was asked or not, whose VM tests came to `tests`,
    /// and which keeps each thing done in turn.
    struct Head {
        drafted: Result<bool, String>,
        lifts: Option<u64>,
        needs_asked: bool,
        tests: Tests,
        ungated: bool,
        another_address: bool,
        did: RefCell<Vec<String>>,
    }

    impl Head {
        /// One with each step done.
        fn whole() -> Self {
            Self {
                drafted: Ok(false),
                lifts: None,
                needs_asked: true,
                tests: Tests::Passed,
                ungated: false,
                another_address: false,
                did: RefCell::default(),
            }
        }

        fn does(&self, what: &str) {
            self.did.borrow_mut().push(what.to_owned());
        }

        /// Whether its steps are done, and what asking did, in turn.
        fn judged(self) -> (bool, Vec<String>) {
            let done = done(&self).is_some();
            (done, self.did.into_inner())
        }

        /// What stands of its steps, and what asking did, in turn.
        fn stands(self) -> (Stands, Vec<String>) {
            let stands = standing(&self);
            (stands, self.did.into_inner())
        }
    }

    impl Own for Head {
        fn drafted(&self) -> Result<Draft, String> {
            Ok(match (self.drafted.clone()?, self.lifts) {
                (false, _) => Draft::Ready(7),
                (true, Some(number)) => Draft::Lifts(number),
                (true, None) => Draft::Held("a draft".to_owned()),
            })
        }
        fn heard(&self) -> Result<Heard, String> {
            if self.needs_asked {
                Ok(Heard {
                    head: "h".to_owned(),
                    named: None,
                })
            } else {
                Err("needs wasn't asked".to_owned())
            }
        }
        fn each_passed(&self, _: &Heard) -> Tests {
            self.does("each passed");
            self.tests
        }
        fn gated(&self) -> Result<(), String> {
            if self.ungated {
                Err("its writers' gate is owed".to_owned())
            } else {
                Ok(())
            }
        }
        fn addressed(&self) -> Result<(), String> {
            if self.another_address {
                Err("its commits bear another address".to_owned())
            } else {
                Ok(())
            }
        }
        fn mark_macs(&self) {
            self.does("mark macs");
        }
        fn tell(&self, said: &str) {
            self.does(&format!("tell: {said}"));
        }
    }

    /// The things done, as the cases write them.
    fn did(things: &[&str]) -> Vec<String> {
        things.iter().map(|&thing| thing.to_owned()).collect()
    }

    #[test]
    fn a_head_with_each_step_done_may_merge_and_is_marked_for_a_mac() {
        assert_eq!(
            Head::whole().judged(),
            (true, did(&["each passed", "mark macs"])),
            "a head with each step of its own done wasn't passed, or wasn't marked for a Mac"
        );
        assert_eq!(
            Head::whole().stands().0,
            Stands::default(),
            "a head with each step done was said to have something to run"
        );
    }

    #[test]
    fn a_head_whose_writers_gate_is_owed_is_refused_and_still_hears_its_tests() {
        let ungated = || Head {
            ungated: true,
            ..Head::whole()
        };
        assert_eq!(
            ungated().judged(),
            (
                false,
                did(&["tell: its writers' gate is owed", "each passed"])
            ),
            "a head whose writers' gate is owed was passed, wasn't told, was marked for \
             a Mac, or didn't hear of its VM tests beside it"
        );
        assert_eq!(
            ungated().stands().0,
            Stands {
                owed: true,
                asked: true,
                ..Stands::default()
            },
            "a head whose writers' gate is owed wasn't said to have something to run"
        );
        let unasked = Head {
            needs_asked: false,
            ..ungated()
        };
        assert_eq!(
            unasked.judged(),
            (
                false,
                did(&[
                    "tell: its writers' gate is owed",
                    "tell: needs wasn't asked"
                ])
            ),
            "a head that owes its writers' gate and never asked needs wasn't told both"
        );
    }

    #[test]
    fn a_head_under_another_address_is_refused_beside_whatever_else_it_owes() {
        let another = || Head {
            another_address: true,
            ..Head::whole()
        };
        assert_eq!(
            another().judged(),
            (
                false,
                did(&["tell: its commits bear another address", "each passed"])
            ),
            "a head whose commits bear another address was passed, wasn't told, was \
             marked for a Mac, or didn't hear of its VM tests beside it"
        );
        let both = Head {
            ungated: true,
            ..another()
        };
        assert_eq!(
            both.stands(),
            (
                Stands {
                    owed: true,
                    asked: true,
                    ..Stands::default()
                },
                did(&[
                    "tell: its writers' gate is owed",
                    "tell: its commits bear another address",
                    "each passed"
                ])
            ),
            "a head that owes its writers' gate and bears another address wasn't told \
             both, the gate first"
        );
    }

    #[test]
    fn a_draft_github_couldnt_be_asked_of_is_said_and_holds_nothing() {
        // Since the draft step asks by commit, three calls can fail it
        // where one could, and a failure read as no draft with no word.
        let head = Head {
            drafted: Err("GitHub wasn't reached".to_owned()),
            ..Head::whole()
        };
        assert_eq!(
            head.judged(),
            (
                true,
                did(&[
                    "tell: GitHub couldn't be asked whether the head's pull request is a \
                     draft, so that isn't said here; GitHub merges no draft all the same: \
                     GitHub wasn't reached",
                    "each passed",
                    "mark macs"
                ])
            ),
            "a draft step GitHub couldn't be asked of went unsaid, or held the head"
        );
    }

    #[test]
    fn a_test_main_excuses_that_was_asked_for_all_the_same_counts_as_said_to_run() {
        // `ready` says to run it all the same, and that line reads as a
        // step said beside the run a stale head has started again.
        let head = Head {
            tests: Tests::Excused,
            ..Head::whole()
        };
        assert_eq!(
            head.stands(),
            (
                Stands {
                    asked: true,
                    ..Stands::default()
                },
                did(&["each passed", "mark macs"])
            ),
            "a head told to run a test main excuses wasn't counted as told to run one"
        );
        let excused = Head {
            tests: Tests::Excused,
            ..Head::whole()
        };
        assert!(
            excused.judged().0,
            "a head whose only test with no pass is one main excuses was refused"
        );
    }

    #[test]
    fn a_draft_is_said_first_and_refused_though_its_tests_passed() {
        let head = Head {
            drafted: Ok(true),
            ..Head::whole()
        };
        assert_eq!(
            head.judged(),
            (false, did(&["tell: a draft", "each passed", "mark macs"])),
            "a draft whose tests passed was passed, or its draft wasn't said before them"
        );
        let alone = Head {
            drafted: Ok(true),
            ..Head::whole()
        };
        assert_eq!(
            alone.stands().0,
            Stands {
                draft: true,
                owed: false,
                asked: false,
                lifts: None
            },
            "a draft alone was said to have something to run at the head"
        );
    }

    #[test]
    fn a_draft_this_ask_marks_ready_holds_nothing_and_goes_with_the_yes_alone() {
        let lifting = || Head {
            drafted: Ok(true),
            lifts: Some(7),
            ..Head::whole()
        };
        let whole = lifting();
        let goes = done(&whole);
        assert_eq!(
            (goes, whole.did.into_inner()),
            (Some(Lift(Some(7))), did(&["each passed", "mark macs"])),
            "a draft this ask marks ready held the head, was said to stand, or didn't \
             go with what is done as the yes is said"
        );
        let owing = Head {
            tests: Tests::Owed,
            ..lifting()
        };
        assert_eq!(
            (done(&owing), done(&Head::whole())),
            (None, Some(Lift(None))),
            "a head that owes a test had its draft go with a yes, or one with no draft \
             had one to mark"
        );
        assert_eq!(
            lifting().stands().0,
            Stands {
                lifts: Some(7),
                ..Stands::default()
            },
            "a draft this ask marks ready was said to stand, or isn't kept for the yes"
        );
    }

    #[test]
    fn a_head_needs_was_never_asked_of_is_refused_with_its_draft_said_too() {
        let head = Head {
            drafted: Ok(true),
            needs_asked: false,
            ..Head::whole()
        };
        assert_eq!(
            head.stands(),
            (
                Stands {
                    draft: true,
                    owed: true,
                    asked: true,
                    lifts: None
                },
                did(&["tell: a draft", "tell: needs wasn't asked"])
            ),
            "a head needs was never asked of was passed, or told less than what stands"
        );
    }

    #[test]
    fn a_head_needs_was_never_asked_of_owes_a_step_to_run_though_no_draft() {
        // The draft beside it refused the case above whatever needs
        // came to, so nothing held that needs unasked refuses alone.
        let head = Head {
            needs_asked: false,
            ..Head::whole()
        };
        assert_eq!(
            head.stands(),
            (
                Stands {
                    draft: false,
                    owed: true,
                    asked: true,
                    lifts: None
                },
                did(&["tell: needs wasn't asked"])
            ),
            "a head needs was never asked of, and no draft, owed nothing to run"
        );
        let unasked = Head {
            needs_asked: false,
            ..Head::whole()
        };
        assert!(
            !unasked.judged().0,
            "a head needs was never asked of passed"
        );
    }

    #[test]
    fn a_head_whose_tests_havent_passed_is_refused_and_marked_for_no_mac() {
        let head = Head {
            tests: Tests::Owed,
            ..Head::whole()
        };
        assert_eq!(
            head.judged(),
            (false, did(&["each passed"])),
            "a head whose VM tests hadn't passed was passed, or marked for a Mac"
        );
        let owing = Head {
            tests: Tests::Owed,
            ..Head::whole()
        };
        assert_eq!(
            owing.stands().0,
            Stands {
                draft: false,
                owed: true,
                asked: true,
                lifts: None
            },
            "a head whose VM tests hadn't passed wasn't said to owe one, or to run it"
        );
    }
}
