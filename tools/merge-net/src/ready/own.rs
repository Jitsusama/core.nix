//! The steps of a head's own that stand before its merge, which no run
//! of changed-checks ends: its pull request no draft, `needs` asked of
//! the change, and each VM test it named passed at the head. `ready`
//! asks them before it says a head may merge, and says them beside a
//! run it starts again (`stale.rs`). They were a function in `main.rs`
//! among calls to git and GitHub, whose last line decides whether
//! `ready` exits 0, and no case drove it: rewritten on 7 December from
//! early returns to one conjunction, several one-line faults in it
//! passed every case.

use crate::gated::Heard;
use crate::state::{State, short};
use crate::{macs, pulls};

/// What the steps ask of `ready` and its machine.
pub trait Own {
    /// Why the head's pull request may not merge as a draft, if it is
    /// one.
    fn drafted(&self) -> Option<String>;
    /// What `needs` answered of the change, or what its writer is told
    /// where it was never asked.
    fn heard(&self) -> Result<Heard, String>;
    /// Whether each VM test `heard` named passed at the head, saying
    /// why not.
    fn each_passed(&self, heard: &Heard) -> bool;
    /// Mark the head for the net to compare a Mac's checks at its
    /// merge.
    fn mark_macs(&self);
    /// Tell the writer `said`.
    fn tell(&self, said: &str);
}

/// Whether each step of the head's own is done, saying what stands of
/// each.
pub fn done(own: &dyn Own) -> bool {
    // A draft is its owner's word that it isn't to land yet, and GitHub
    // merges none, so it isn't told it may merge. It is said whatever
    // else stands: said only once the VM tests had passed, it was found
    // after them.
    let drafted = own.drafted();
    if let Some(said) = &drafted {
        own.tell(said);
    }
    let heard = match own.heard() {
        Ok(heard) => heard,
        Err(unasked) => {
            own.tell(&unasked);
            return false;
        }
    };
    let tested = own.each_passed(&heard);
    if tested {
        own.mark_macs();
    }
    tested && drafted.is_none()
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
    fn drafted(&self) -> Option<String> {
        let branch =
            crate::git(&["symbolic-ref", "--quiet", "--short", "HEAD"]).unwrap_or_default();
        pulls::drafted(&branch, self.commit)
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

    fn each_passed(&self, heard: &Heard) -> bool {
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

    /// A head whose pull request is `drafted` or not, of which needs
    /// was `asked` or not, whose VM tests `passed` or not, and which
    /// keeps each thing done in turn.
    struct Head {
        drafted: bool,
        asked: bool,
        passed: bool,
        did: RefCell<Vec<String>>,
    }

    impl Head {
        /// One with each step done.
        fn whole() -> Self {
            Self {
                drafted: false,
                asked: true,
                passed: true,
                did: RefCell::default(),
            }
        }

        fn does(&self, what: &str) {
            self.did.borrow_mut().push(what.to_owned());
        }

        /// Whether its steps are done, and what asking did, in turn.
        fn asked(self) -> (bool, Vec<String>) {
            let done = done(&self);
            (done, self.did.into_inner())
        }
    }

    impl Own for Head {
        fn drafted(&self) -> Option<String> {
            self.drafted.then(|| "a draft".to_owned())
        }
        fn heard(&self) -> Result<Heard, String> {
            if self.asked {
                Ok(Heard {
                    head: "h".to_owned(),
                    named: None,
                })
            } else {
                Err("needs wasn't asked".to_owned())
            }
        }
        fn each_passed(&self, _: &Heard) -> bool {
            self.does("each passed");
            self.passed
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
            Head::whole().asked(),
            (true, did(&["each passed", "mark macs"])),
            "a head with each step of its own done wasn't passed, or wasn't marked for a Mac"
        );
    }

    #[test]
    fn a_draft_is_said_first_and_refused_though_its_tests_passed() {
        let head = Head {
            drafted: true,
            ..Head::whole()
        };
        assert_eq!(
            head.asked(),
            (false, did(&["tell: a draft", "each passed", "mark macs"])),
            "a draft whose tests passed was passed, or its draft wasn't said before them"
        );
    }

    #[test]
    fn a_head_needs_was_never_asked_of_is_refused_with_its_draft_said_too() {
        let head = Head {
            drafted: true,
            asked: false,
            ..Head::whole()
        };
        assert_eq!(
            head.asked(),
            (false, did(&["tell: a draft", "tell: needs wasn't asked"])),
            "a head needs was never asked of was passed, or told less than what stands"
        );
    }

    #[test]
    fn a_head_whose_tests_havent_passed_is_refused_and_marked_for_no_mac() {
        let head = Head {
            passed: false,
            ..Head::whole()
        };
        assert_eq!(
            head.asked(),
            (false, did(&["each passed"])),
            "a head whose VM tests hadn't passed was passed, or marked for a Mac"
        );
    }
}
