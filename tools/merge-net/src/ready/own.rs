//! The steps of a head's own that stand before its merge, which no run
//! of changed-checks ends: its pull request no draft that says it
//! isn't to merge (any other the ask marks ready, `pulls.rs`), `needs` asked of
//! the change, and each VM test it named passed at the head. `ready`
//! asks them before it says a head may merge, and says them beside a
//! run it starts again (`stale.rs`). They were a function in `main.rs`
//! among calls to git and GitHub, whose last line decides whether
//! `ready` exits 0, and no case drove it: rewritten on 7 December from
//! early returns to one conjunction, several one-line faults in it
//! passed every case.

use super::passes::Tests;
use crate::gated::Heard;
use crate::state::{State, short};
use crate::{macs, pulls};

/// What the steps ask of `ready` and its machine.
pub trait Own {
    /// Why the head's pull request may not merge as a draft, if it is
    /// one this ask left so, or what its writer is told where GitHub
    /// couldn't be asked.
    fn drafted(&self) -> Result<Option<String>, String>;
    /// What `needs` answered of the change, or what its writer is told
    /// where it was never asked.
    fn heard(&self) -> Result<Heard, String>;
    /// What the VM tests `heard` named came to at the head, saying why
    /// where a pass is owed.
    fn each_passed(&self, heard: &Heard) -> Tests;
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
    /// Something is to be run at the head before it merges: `needs`, or
    /// a VM test it named.
    pub owed: bool,
    /// Its writer was told to run something at the head.
    pub asked: bool,
}

impl Stands {
    /// Whether no step stands.
    pub fn none(self) -> bool {
        !self.draft && !self.owed
    }
}

/// Whether each step of the head's own is done, saying what stands of
/// each.
pub fn done(own: &dyn Own) -> bool {
    standing(own).none()
}

/// What stands of the head's own steps, saying each.
pub fn standing(own: &dyn Own) -> Stands {
    // A draft left one says it isn't to merge, or GitHub didn't mark
    // it ready, and GitHub merges none, so it isn't told it may merge.
    // It is said whatever
    // else stands: said only once the VM tests had passed, it was found
    // after them.
    // GitHub failing to say reads as no draft, since it merges none all
    // the same, but is said: the ask goes to it up to three times, and
    // a failure of any hid a draft with no word.
    let drafted = own.drafted().unwrap_or_else(|unasked| {
        own.tell(&unasked);
        None
    });
    if let Some(said) = &drafted {
        own.tell(said);
    }
    let draft = drafted.is_some();
    let heard = match own.heard() {
        Ok(heard) => heard,
        Err(unasked) => {
            own.tell(&unasked);
            return Stands {
                draft,
                owed: true,
                asked: true,
            };
        }
    };
    let tests = own.each_passed(&heard);
    let owed = tests == Tests::Owed;
    if !owed {
        own.mark_macs();
    }
    // A test main's quarantine excuses holds nothing, and is asked for
    // all the same, which is something to run.
    Stands {
        draft,
        owed,
        asked: tests != Tests::Passed,
    }
}

/// Why a head's pull request goes no further, as the draft this ask
/// left it; one the ask marked ready is told with `tell`, and holds
/// nothing.
fn left_a_draft(draft: pulls::Draft, tell: &dyn Fn(&str)) -> Option<String> {
    match draft {
        pulls::Draft::No => None,
        pulls::Draft::Lifted(said) => {
            tell(&said);
            None
        }
        pulls::Draft::Held(said) => Some(said),
    }
}

/// The steps of `commit`, a head on `main` whose checks passed at
/// `passes` and whose change is `files`.
pub struct At<'a> {
    pub commit: &'a str,
    pub main: &'a str,
    pub passes: &'a [&'a str],
    pub files: &'a [String],
}

impl Own for At<'_> {
    fn drafted(&self) -> Result<Option<String>, String> {
        let branch =
            crate::git(&["symbolic-ref", "--quiet", "--short", "HEAD"]).unwrap_or_default();
        let draft = pulls::drafted(&branch, self.commit)?;
        Ok(left_a_draft(draft, &|said| self.tell(said)))
    }

    fn heard(&self) -> Result<Heard, String> {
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

    fn each_passed(&self, heard: &Heard) -> Tests {
        super::passes::each_passed(self.commit, self.main, heard)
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn a_draft_the_ask_marked_ready_is_told_and_holds_nothing() {
        let told = RefCell::new(Vec::new());
        let tell = |said: &str| told.borrow_mut().push(said.to_owned());
        let came = [
            left_a_draft(pulls::Draft::No, &tell),
            left_a_draft(pulls::Draft::Lifted("marked ready".to_owned()), &tell),
            left_a_draft(pulls::Draft::Held("left a draft".to_owned()), &tell),
        ];
        assert_eq!(
            (came, told.into_inner()),
            (
                [None, None, Some("left a draft".to_owned())],
                vec!["marked ready".to_owned()]
            ),
            "a draft the ask marked ready held the head or went untold, or one left a \
             draft didn't hold it"
        );
    }

    /// A head whose pull request is `drafted` or not, where GitHub
    /// could be asked, of which needs was asked or not, whose VM
    /// tests came to `tests`, and which keeps each thing done in turn.
    struct Head {
        drafted: Result<bool, String>,
        needs_asked: bool,
        tests: Tests,
        did: RefCell<Vec<String>>,
    }

    impl Head {
        /// One with each step done.
        fn whole() -> Self {
            Self {
                drafted: Ok(false),
                needs_asked: true,
                tests: Tests::Passed,
                did: RefCell::default(),
            }
        }

        fn does(&self, what: &str) {
            self.did.borrow_mut().push(what.to_owned());
        }

        /// Whether its steps are done, and what asking did, in turn.
        fn judged(self) -> (bool, Vec<String>) {
            let done = done(&self);
            (done, self.did.into_inner())
        }

        /// What stands of its steps, and what asking did, in turn.
        fn stands(self) -> (Stands, Vec<String>) {
            let stands = standing(&self);
            (stands, self.did.into_inner())
        }
    }

    impl Own for Head {
        fn drafted(&self) -> Result<Option<String>, String> {
            let drafted = self.drafted.clone()?;
            Ok(drafted.then(|| "a draft".to_owned()))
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
                did(&["tell: GitHub wasn't reached", "each passed", "mark macs"])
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
                asked: false
            },
            "a draft alone was said to have something to run at the head"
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
                    asked: true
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
                    asked: true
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
                asked: true
            },
            "a head whose VM tests hadn't passed wasn't said to owe one, or to run it"
        );
    }
}
