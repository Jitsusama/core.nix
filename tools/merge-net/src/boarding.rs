//! Whether a change that passed earlier boards the merge train, and what
//! `ready` says when it can't.
//!
//! The train merges a head as it stands, as a merge commit, and builds what
//! its riders moved over main in one run, so a head main moved beside
//! boards it whether it sits on main or behind it. On 20 November four
//! changes ready to merge were sent to rebase by hand and run again, three
//! of them missing their times, while main moved about every five minutes.
//! Only a head that can't board is sent to run again, or to rebase, and
//! told why, since a rebase alone fixes only some of the reasons.

use crate::state::short;
use crate::train::Offered;
use crate::train::manager::Failed;

/// Why a head can't board the merge train.
#[derive(Debug, PartialEq, Eq)]
pub enum Off {
    /// A reader of the terminal kit owed its turn goes first, as it says.
    KitFirst(String),
    /// No one heard which VM tests run before it merges.
    Unheard,
    /// A VM test needs named for it has no pass kept, as `passed` said.
    Unpassed,
    /// It waits for an earlier gate sharing its files, which `turn` said.
    Held,
    /// It can't merge with main as main stands.
    Conflicts,
    /// `ready` was asked from no branch, and the train merges a branch.
    NoBranch,
    /// Its pull request is a draft, as it says.
    Draft(String),
    /// The train didn't take it: it fell off at this head, as it says, or
    /// the train wouldn't start.
    Train(Option<String>),
    /// Whether the train goes isn't known: with what kept it so, a
    /// silence or a unit still stopping, which asking again ends, or
    /// every door's refusal, which it never does.
    NoManager(Failed),
    /// Every door refused, and the train's own files say it holds the
    /// right of way or runs: with the refusal and what the train does.
    /// A run of the head's own may well end held beside it.
    Beside(Failed, String),
    /// Its place on the train couldn't be written, as it says, so no
    /// train was asked of.
    Unwritten(String),
}

/// What `boarding` asks, each only once the one before it let the head
/// on, so a head held or unheard is never offered.
pub struct Asks<'a> {
    /// The kit reader that goes first, if one does.
    pub kit_first: &'a dyn Fn() -> Option<String>,
    /// Whether `merge-net needs` was heard for it.
    pub heard: &'a dyn Fn() -> bool,
    /// Whether each VM test needs named passed, saying which didn't.
    pub passed: &'a dyn Fn() -> bool,
    /// Whether an earlier gate on its files holds it.
    pub held: &'a dyn Fn() -> bool,
    /// Whether it conflicts with main.
    pub conflicts: &'a dyn Fn() -> bool,
    /// The branch `ready` was asked from, or nothing.
    pub branch: &'a dyn Fn() -> String,
    /// Why the branch's pull request is a draft, if it is.
    pub drafted: &'a dyn Fn(&str) -> Option<String>,
    /// How offering the head to the train ended.
    pub offer: &'a dyn Fn(&str) -> Offered,
    /// Why the head fell off the train, if it did.
    pub fell: &'a dyn Fn() -> Option<String>,
    /// What the train does that a change merging alone yields to, by
    /// its own files and with no manager asked, if it does.
    pub yields: &'a dyn Fn() -> Option<String>,
}

/// What the train said once the head boarded, or why it didn't.
pub fn boarding(asks: &Asks) -> Result<String, Off> {
    if let Some(first) = (asks.kit_first)() {
        return Err(Off::KitFirst(first));
    }
    if !(asks.heard)() {
        return Err(Off::Unheard);
    }
    if !(asks.passed)() {
        return Err(Off::Unpassed);
    }
    if (asks.held)() {
        return Err(Off::Held);
    }
    if (asks.conflicts)() {
        return Err(Off::Conflicts);
    }
    let branch = (asks.branch)();
    if branch.is_empty() {
        return Err(Off::NoBranch);
    }
    if let Some(said) = (asks.drafted)(&branch) {
        return Err(Off::Draft(said));
    }
    match (asks.offer)(&branch) {
        Offered::Rides(said) => Ok(said),
        Offered::Unheard(unheard) => {
            // The train's files bear on a refusal alone: a silence
            // has its own step whatever they say.
            let train = match unheard {
                Failed::Refused(_) => (asks.yields)(),
                Failed::Silent(_) | Failed::Stopping(_) => None,
            };
            Err(match train {
                Some(train) => Off::Beside(unheard, train),
                None => Off::NoManager(unheard),
            })
        }
        Offered::Unwritten(unwritten) => Err(Off::Unwritten(unwritten)),
        Offered::Off => Err(Off::Train((asks.fell)())),
    }
}

/// The next step for a head kept off by what neither a rebase nor a run
/// again ends, said whether it sits on main or behind it: a hold, a draft,
/// a kit reader going first, unheard needs, an unpassed test, no branch,
/// a manager that gave no answer, a unit still stopping, a place on the
/// train that couldn't be written, or every door's refusal beside a
/// train that yields. Nothing for the rest, which a rebase or a run
/// again does end: a shell no door reaches the manager from is among
/// them while no train yields, as it has always run its own.
pub fn own_step(off: &Off) -> Option<String> {
    match off {
        Off::Draft(said) | Off::KitFirst(said) => Some(said.clone()),
        Off::Held => Some("it waits for that gate, so merge again once it ends".to_owned()),
        Off::Unheard => Some(
            "merge-net needs wasn't heard for it, so run merge-net needs there, run the VM \
             tests it names, and merge again; if needs was already asked there, main's \
             list has named more for its files since, and asking again answers the same, so \
             take main in first, push, and gate it again"
                .to_owned(),
        ),
        // Round 1 of #8124: a rider whose test had no pass was told
        // needs wasn't heard, and to take main in and gate again.
        Off::Unpassed => Some(
            "a VM test merge-net needs named for it has no pass kept, as said above, so do \
             as that says and merge again"
                .to_owned(),
        ),
        Off::NoBranch => Some(
            "ready was asked from no branch, so ask it again from the pull request's branch"
                .to_owned(),
        ),
        // A manager slow for five seconds, as it is while a run
        // builds, read as a train that wouldn't start: a head behind
        // main was told to rebase and push, which sends it to the back,
        // and one on main began a run alone the train would have taken.
        Off::NoManager(unheard @ (Failed::Silent(_) | Failed::Stopping(_))) => Some(format!(
            "{}, so whether the merge train goes isn't known and it boarded none \
             ({unheard}): {}, and neither rebase nor push meanwhile",
            unheard.of_the_manager(),
            unheard.step()
        )),
        // A shell no door reaches runs its own, but beside a train
        // that holds the right of way or runs, that run may end held
        // until a shell that reaches the manager asks: a head behind
        // main rebased, pushed and ran, and only then was told so,
        // where that shell would have boarded it as it stood.
        Off::Beside(refused, train) => Some(format!(
            "{} ({refused}), and the merge train {train}, by its own files, so a run of \
             its own may well end held beside it, where a shell that reaches the manager \
             boards it as it stands: {}, and neither rebase nor push meanwhile",
            refused.of_the_manager(),
            refused.step()
        )),
        Off::Unwritten(unwritten) => Some(format!(
            "its place on the merge train couldn't be written ({unwritten}), so it boarded \
             none and no train was asked of: ask merge-net ready again once that folder \
             can be written, and neither rebase nor push meanwhile"
        )),
        Off::Conflicts | Off::Train(_) | Off::NoManager(Failed::Refused(_)) => None,
    }
}

/// What `ready` says of `commit`, behind origin's main at `main`, which
/// since moved `shared` of its files unseen by its run at `checked`, once
/// it boarded or didn't. A run again at a head behind main would check it
/// against the same old base, so one that can't board must rebase, unless
/// what keeps it off is something a rebase doesn't end, as `own_step`
/// lists: each says its own next step, after which it boards as it
/// stands.
pub fn behind_said(
    commit: &str,
    main: &str,
    checked: &str,
    shared: &[String],
    boarded: &Result<String, Off>,
) -> String {
    let moved = format!(
        "the same change passed at {}, but origin's main, {}, has since moved {}",
        short(checked),
        short(main),
        shared.join(", ")
    );
    let off = match boarded {
        Ok(said) => return format!("{moved}; {said}"),
        Err(off) => off,
    };
    if let Some(step) = own_step(off) {
        return format!("{moved}; {step}");
    }
    let why = match off {
        Off::Train(Some(fell)) => fell.clone(),
        Off::Train(None) => "the train wouldn't start".to_owned(),
        Off::NoManager(refused) => format!(
            "{}, so none could be started for it ({refused})",
            refused.of_the_manager()
        ),
        _ => "it conflicts with main".to_owned(),
    };
    format!(
        "{moved}, which its run didn't see, and it can't board the merge train, as {why}; \
         {} must rebase onto origin/main, push, and merge again",
        short(commit)
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::{Cell, RefCell};

    fn nothing() -> Option<String> {
        None
    }

    fn yes() -> bool {
        true
    }

    fn no() -> bool {
        false
    }

    fn branch() -> String {
        "main-w".to_owned()
    }

    fn not_drafted(_: &str) -> Option<String> {
        None
    }

    /// Asks that let a head on at every step, from `main-w`, to `offer`.
    fn on(offer: &dyn Fn(&str) -> Offered) -> Asks<'_> {
        Asks {
            kit_first: &nothing,
            heard: &yes,
            passed: &yes,
            held: &no,
            conflicts: &no,
            branch: &branch,
            drafted: &not_drafted,
            offer,
            fell: &nothing,
            yields: &nothing,
        }
    }

    #[test]
    fn a_head_that_passes_every_ask_boards_from_its_branch() {
        let offered = Cell::new(false);
        let offer = |branch: &str| {
            offered.set(true);
            Offered::Rides(format!("on the train from {branch}"))
        };
        assert_eq!(
            boarding(&on(&offer)),
            Ok("on the train from main-w".to_owned())
        );
        assert!(
            offered.get(),
            "a head kept off by nothing was never offered"
        );
    }

    // A hold is found before a conflict, since the gate it waits for can
    // move its files again and a rebase before it ends would be one of
    // two, and nothing is offered before every other ask lets it on.
    #[test]
    fn every_ask_is_asked_in_order() {
        let asked = RefCell::new(Vec::new());
        let note = |ask: &'static str| asked.borrow_mut().push(ask);
        let offer = |_: &str| {
            note("offer");
            Offered::Rides(String::new())
        };
        let asks = Asks {
            kit_first: &|| {
                note("kit_first");
                None
            },
            heard: &|| {
                note("heard");
                true
            },
            passed: &|| {
                note("passed");
                true
            },
            held: &|| {
                note("held");
                false
            },
            conflicts: &|| {
                note("conflicts");
                false
            },
            branch: &|| {
                note("branch");
                branch()
            },
            drafted: &|_| {
                note("drafted");
                None
            },
            offer: &offer,
            fell: &nothing,
            yields: &nothing,
        };
        assert_eq!(boarding(&asks), Ok(String::new()));
        assert_eq!(
            *asked.borrow(),
            [
                "kit_first",
                "heard",
                "passed",
                "held",
                "conflicts",
                "branch",
                "drafted",
                "offer"
            ]
        );
    }

    #[test]
    fn a_head_kept_off_is_never_offered_and_says_why() {
        let offered = Cell::new(false);
        let offer = |_: &str| {
            offered.set(true);
            Offered::Rides(String::new())
        };
        let kept: [(Asks, Off); 7] = [
            (
                Asks {
                    kit_first: &|| Some("a reader goes first".to_owned()),
                    ..on(&offer)
                },
                Off::KitFirst("a reader goes first".to_owned()),
            ),
            (
                Asks {
                    heard: &no,
                    ..on(&offer)
                },
                Off::Unheard,
            ),
            (
                Asks {
                    passed: &no,
                    ..on(&offer)
                },
                Off::Unpassed,
            ),
            (
                Asks {
                    held: &yes,
                    ..on(&offer)
                },
                Off::Held,
            ),
            (
                Asks {
                    conflicts: &yes,
                    ..on(&offer)
                },
                Off::Conflicts,
            ),
            (
                Asks {
                    branch: &String::new,
                    ..on(&offer)
                },
                Off::NoBranch,
            ),
            (
                Asks {
                    drafted: &|_| Some("it's a draft".to_owned()),
                    ..on(&offer)
                },
                Off::Draft("it's a draft".to_owned()),
            ),
        ];
        for (asks, off) in kept {
            assert_eq!(boarding(&asks), Err(off));
        }
        assert!(!offered.get(), "a head kept off was offered");
    }

    #[test]
    fn a_head_the_train_refuses_says_why_it_fell() {
        let refused = |_: &str| Offered::Off;
        let fell = Asks {
            fell: &|| Some("it fell off the merge train: it conflicts".to_owned()),
            ..on(&refused)
        };
        assert_eq!(
            boarding(&fell),
            Err(Off::Train(Some(
                "it fell off the merge train: it conflicts".to_owned()
            )))
        );
        assert_eq!(boarding(&on(&refused)), Err(Off::Train(None)));
    }

    // A manager that gave no answer has not said the train wouldn't
    // start. On 20 November four changes were sent to rebase by hand;
    // a head behind main whose manager was slow for five seconds was
    // sent the same way, by a reason that wasn't true, and its push
    // would have put it at the back. It is told to ask again and to
    // rebase nothing, whether it sits on main or behind it.
    #[test]
    fn a_head_whose_manager_gave_no_answer_is_told_to_ask_again_and_never_to_rebase() {
        let silent = Failed::Silent("systemctl gave no answer in time and was stopped".to_owned());
        let offer = |_: &str| Offered::Unheard(silent.clone());
        let boarded = boarding(&on(&offer));
        assert_eq!(boarded, Err(Off::NoManager(silent.clone())));
        let on_main = boarded.as_ref().err().and_then(own_step);
        for said in [on_main.unwrap_or_default(), said(&boarded)] {
            assert!(
                said.contains("the user's manager gave no answer")
                    && said.contains("systemctl gave no answer in time and was stopped")
                    && said.ends_with(
                        "ask merge-net ready again, and neither rebase nor push meanwhile"
                    )
                    && !said.contains("must rebase")
                    && !said.contains("wouldn't start"),
                "a head whose manager gave no answer wasn't told to ask again: {said}"
            );
        }
    }

    // A shell no door reaches the manager from is another matter, as
    // asking again from it never ends: it has always run its own, so a
    // head on main is left to (no step of its own keeps it from a run
    // again), and one behind main rebases as it did, told the reason
    // that is true, in the door's own words, and not that a train
    // wouldn't start.
    #[test]
    fn a_head_no_door_reaches_the_manager_for_runs_its_own_as_it_did_and_says_why() {
        let refused = Failed::Refused("Failed to connect to user scope bus".to_owned());
        let offer = |_: &str| Offered::Unheard(refused.clone());
        let boarded = boarding(&on(&offer));
        assert_eq!(boarded.as_ref().err().and_then(own_step), None);
        let said = said(&boarded);
        assert!(
            said.contains("as no door reached the user's manager from this shell")
                && said.contains("(Failed to connect to user scope bus)")
                && said.ends_with("must rebase onto origin/main, push, and merge again")
                && !said.contains("wouldn't start")
                && !said.contains("gave no answer"),
            "a head no door reached the manager for wasn't told why it rebases: {said}"
        );
    }

    // A shell no door reaches runs its own, but beside a train that
    // holds the right of way or runs, that run ends held: `ready`
    // then refuses the merge until a shell that reaches the manager
    // asks. A head behind main was told to rebase, push and run, and
    // only then to ask from another shell, from which it would have
    // boarded as it stood. Where the train's own files say it yields,
    // it is told that step at once, and neither to rebase nor to run
    // its own. The files are read for a refusal alone.
    #[test]
    fn a_head_no_door_reaches_beside_a_train_that_yields_is_sent_to_a_shell_that_does() {
        let refused = Failed::Refused("Failed to connect to user scope bus".to_owned());
        let offer = |_: &str| Offered::Unheard(refused.clone());
        let beside = Asks {
            yields: &|| Some("runs with 2 riders aboard".to_owned()),
            ..on(&offer)
        };
        let boarded = boarding(&beside);
        let on_main = boarded.as_ref().err().and_then(own_step);
        for said in [on_main.unwrap_or_default(), said(&boarded)] {
            assert!(
                said.contains("no door reached the user's manager from this shell")
                    && said.contains("(Failed to connect to user scope bus)")
                    && said.contains("the merge train runs with 2 riders aboard, by its own files")
                    && said.ends_with(
                        "ask merge-net ready from a shell that reaches the user's manager, \
                         and neither rebase nor push meanwhile"
                    )
                    && !said.contains("must rebase"),
                "a head no door reached, beside a train that yields, wasn't sent to a shell \
                 that reaches the manager: {said}"
            );
        }
        let silent = Failed::Silent("systemctl gave no answer in time and was stopped".to_owned());
        let offer = |_: &str| Offered::Unheard(silent.clone());
        let unread = Asks {
            yields: &|| panic!("the train's files were read for a manager that gave no answer"),
            ..on(&offer)
        };
        assert_eq!(boarding(&unread), Err(Off::NoManager(silent.clone())));
    }

    // A place on the train that couldn't be written, and a unit still
    // stopping, say nothing of whether the train takes the head: read
    // as a train that wouldn't start, a head behind main was sent to
    // rebase and one on main began a run alone. Each is told its own
    // step, and to rebase nothing.
    #[test]
    fn a_head_with_no_place_written_or_a_unit_still_stopping_is_told_its_step_and_no_rebase() {
        let unwritten = "/net/train/riders: No space left on device";
        let stopping = Failed::Stopping("merge-net-train.service reads deactivating".to_owned());
        let no_place = |_: &str| Offered::Unwritten(unwritten.to_owned());
        let still_stopping = |_: &str| Offered::Unheard(stopping.clone());
        let unread = || -> Option<String> { panic!("the train's files were read for no refusal") };
        for (offer, why, step) in [
            (
                &no_place as &dyn Fn(&str) -> Offered,
                "couldn't be written (/net/train/riders: No space left on device)",
                "ask merge-net ready again once that folder can be written, and neither rebase \
                 nor push meanwhile",
            ),
            (
                &still_stopping,
                "the user's manager showed the unit still stopping",
                "ask merge-net ready again, and neither rebase nor push meanwhile",
            ),
        ] {
            let boarded = boarding(&Asks {
                yields: &unread,
                ..on(offer)
            });
            let on_main = boarded.as_ref().err().and_then(own_step);
            for said in [on_main.unwrap_or_default(), said(&boarded)] {
                assert!(
                    said.contains(why)
                        && said.ends_with(step)
                        && !said.contains("must rebase")
                        && !said.contains("wouldn't start")
                        && !said.contains("gave no answer"),
                    "a head kept off by what passes wasn't told its own step: {said}"
                );
            }
        }
    }

    /// What `behind_said` says of a head behind main, `boarded` so.
    fn said(boarded: &Result<String, Off>) -> String {
        let shared = ["flake.nix".to_owned()];
        behind_said("a".repeat(40).as_str(), "main", "checked", &shared, boarded)
    }

    // On 20 November a head behind main was sent to rebase though the
    // train would have merged it as it stood.
    #[test]
    fn a_head_behind_main_that_boards_isnt_told_to_rebase() {
        let words = said(&Ok("merge-net put it on the merge train".to_owned()));
        assert!(
            words.contains("merge-net put it on the merge train"),
            "{words}"
        );
        assert!(!words.contains("rebase"), "{words}");
    }

    #[test]
    fn a_head_behind_main_kept_off_by_what_a_rebase_doesnt_end_is_told_its_own_step() {
        for (off, step) in [
            (Off::Held, "merge again once it ends"),
            (Off::Draft("mark it ready".to_owned()), "mark it ready"),
            (
                Off::KitFirst("merge again once it has merged".to_owned()),
                "merge again once it has merged",
            ),
            (Off::Unheard, "run the VM tests it names"),
            // A needs asked again from a tree behind main's list answers
            // as it did, so the step that ends it is named too.
            (Off::Unheard, "take main in first"),
            (Off::Unpassed, "has no pass kept"),
            (Off::NoBranch, "from the pull request's branch"),
        ] {
            let words = said(&Err(off));
            assert!(words.contains(step), "{words}");
            assert!(!words.contains("rebase"), "{words}");
        }
    }

    // A head on main off for one of these was sent to run again, which
    // ended none of them; only a conflict, the train's refusal and a
    // shell no door answers, beside no train that yields, are.
    #[test]
    fn only_a_conflict_the_train_or_a_shell_no_door_answers_has_no_step_of_its_own() {
        for off in [
            Off::Held,
            Off::Draft(String::new()),
            Off::KitFirst(String::new()),
            Off::Unheard,
            Off::Unpassed,
            Off::NoBranch,
            Off::NoManager(Failed::Silent(String::new())),
            Off::NoManager(Failed::Stopping(String::new())),
            Off::Beside(Failed::Refused(String::new()), String::new()),
            Off::Unwritten(String::new()),
        ] {
            assert!(own_step(&off).is_some(), "{off:?} would run again");
        }
        for off in [
            Off::Conflicts,
            Off::Train(None),
            Off::Train(Some(String::new())),
            Off::NoManager(Failed::Refused(String::new())),
        ] {
            assert!(own_step(&off).is_none(), "{off:?} wouldn't run again");
        }
    }

    #[test]
    fn a_head_behind_main_that_cant_board_is_told_why_and_to_rebase() {
        for (off, why) in [
            (Off::Conflicts, "it conflicts with main"),
            (Off::Train(Some("it fell off".to_owned())), "it fell off"),
            (Off::Train(None), "the train wouldn't start"),
        ] {
            let words = said(&Err(off));
            assert!(words.contains(why), "{words}");
            assert!(words.contains("must rebase onto origin/main"), "{words}");
        }
    }
}
