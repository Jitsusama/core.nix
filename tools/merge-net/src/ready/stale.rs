//! What `ready` does with a head whose earlier pass main's moves left
//! stale, in the order it does it, which no case drove once the train's
//! went: the same steps ran from `main.rs` among calls to git, and four
//! edits to them left every case passing.
//!
//! A critical finding a round left undecided is said first, alone. A
//! head behind main has main taken in where its tree is `ready`'s to
//! move and its asker asked for that, and its run started at the head
//! that makes, which keeps the line its change counts (`brought.rs`).
//! Elsewhere it is told to take
//! main in, after why its tree was left where that is said, and
//! nothing runs or is kept for it: a run there would check it against
//! its old base. A tree that was moved and isn't as it was is told
//! that and nothing after it. A head
//! on main has its run started, after each step of its own that still
//! stands before the merge is said, so needs, a VM test it names or a
//! draft are its writer's to settle beside the run's 13 minutes, not
//! found out after them. Saying them asks nix how a VM test is built
//! where a pass of it is kept only at an earlier commit of the change,
//! once for a head (`carried/before/kept.rs`): seconds on a quiet
//! machine and up to nix's limit under load, and the run starts after
//! that. Those steps say to run things at the head, and
//! the run's line to start nothing in its tree, so where one was said
//! the writer is told where each is done, between the two: the run's
//! line stays the last, which lock-follows keeps as why its pull
//! request waits. A draft left one is marked ready and run nowhere,
//! so one alone has no such line, and one the ask marks ready at its
//! yes stands in nothing's way (`draft.rs`); a VM test main's quarantine excuses holds
//! nothing and is asked for all the same, so it has. A line saying it
//! was sent to run again is kept only where this ask sent it
//! (`rerun::Offered`).

use super::brought::Brought;
use super::own::Stands;

/// What a writer is told where something to run at the head was said
/// beside its run, between the two: the steps said to run things, and
/// the run's line to start nothing in its tree.
const WHERE: &str = "the steps above are the head's own and no part of the run said next: \
    where that run goes in this tree, do them in another tree at this head, or here once it \
    has ended";

/// What settling a stale head asks of `ready` and its machine.
pub trait Asks {
    /// What a review round left to decide before any merge, if it did.
    fn round(&self) -> Result<(), String>;
    /// Take main in at a head behind it, in the asking tree, and start
    /// its run at the head that makes, or leave the tree as it is.
    fn bring_up(&self) -> Brought;
    /// What a head behind main is told where its tree was left.
    fn take_main_in(&self) -> String;
    /// Say each step of the head's own that stands before its merge:
    /// what stands, and whether something to run was said.
    fn own_steps(&self) -> Stands;
    /// Start or find the head's run again: whether this ask sent it to
    /// run, and what its writer is told.
    fn run_again(&self) -> (bool, String);
    /// Keep the line that counts the head as sent to run again.
    fn keep(&self);
    /// Keep that line for `head`, which took main in.
    fn keep_at(&self, head: &str);
    /// Tell the writer `said`.
    fn tell(&self, said: &str);
}

/// Settle a stale head, `behind` main or on it. It may not merge either
/// way, so nothing is answered.
pub fn settle(behind: bool, asks: &dyn Asks) {
    if let Err(held) = asks.round() {
        asks.tell(&held);
        return;
    }
    if behind {
        match asks.bring_up() {
            Brought::Taken { head, sent, said } => {
                if sent {
                    asks.keep_at(&head);
                }
                asks.tell(&said);
            }
            Brought::Left(why) => {
                if let Some(why) = why {
                    asks.tell(&why);
                }
                asks.tell(&asks.take_main_in());
            }
            // Taking main in is no step for a tree in an unknown state.
            Brought::Stuck(said) => asks.tell(&said),
        }
        return;
    }
    // The run starts whatever they say.
    if asks.own_steps().asked {
        asks.tell(WHERE);
    }
    let (sent, said) = asks.run_again();
    if sent {
        asks.keep();
    }
    asks.tell(&said);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    /// A head whose round says `round`, whose run again was `sent` by
    /// this ask or not, of whose own steps `stands` what does, and
    /// which keeps each thing done in turn.
    struct Head {
        round: Result<(), String>,
        sent: bool,
        stands: Stands,
        brought: Brought,
        did: RefCell<Vec<String>>,
    }

    impl Head {
        fn new(round: Result<(), String>, sent: bool) -> Self {
            Self {
                round,
                sent,
                stands: Stands::default(),
                brought: Brought::Left(None),
                did: RefCell::default(),
            }
        }

        fn does(&self, what: &str) {
            self.did.borrow_mut().push(what.to_owned());
        }

        /// What settling it did, in turn.
        fn settled(self, behind: bool) -> Vec<String> {
            settle(behind, &self);
            self.did.into_inner()
        }
    }

    impl Asks for Head {
        fn round(&self) -> Result<(), String> {
            self.does("round");
            self.round.clone()
        }
        fn bring_up(&self) -> Brought {
            self.does("bring up");
            self.brought.clone()
        }
        fn take_main_in(&self) -> String {
            "take main in".to_owned()
        }
        fn own_steps(&self) -> Stands {
            self.does("own steps");
            self.stands
        }
        fn run_again(&self) -> (bool, String) {
            self.does("run again");
            (self.sent, "it runs".to_owned())
        }
        fn keep(&self) {
            self.does("keep");
        }
        fn keep_at(&self, head: &str) {
            self.does(&format!("keep at {head}"));
        }
        fn tell(&self, said: &str) {
            self.does(&format!("tell: {said}"));
        }
    }

    #[test]
    fn a_head_behind_main_whose_tree_is_left_is_told_to_take_main_in_and_nothing_is_kept() {
        assert_eq!(
            Head::new(Ok(()), true).settled(true),
            ["round", "bring up", "tell: take main in"],
            "a stale head behind main whose tree was left wasn't told to take main in, \
             and that alone"
        );
        let told = Head {
            brought: Brought::Left(Some("the tree is on no branch".to_owned())),
            ..Head::new(Ok(()), true)
        };
        assert_eq!(
            told.settled(true),
            [
                "round",
                "bring up",
                "tell: the tree is on no branch",
                "tell: take main in"
            ],
            "a head whose tree was left wasn't told why, or to take main in last"
        );
        let stuck = Head {
            brought: Brought::Stuck("the tree isn't as it was".to_owned()),
            ..Head::new(Ok(()), true)
        };
        assert_eq!(
            stuck.settled(true),
            ["round", "bring up", "tell: the tree isn't as it was"],
            "a head whose tree was moved and isn't as it was wasn't told that alone, \
             with no step said for a tree in an unknown state"
        );
    }

    #[test]
    fn a_head_behind_main_that_had_main_taken_in_is_counted_at_the_head_that_made() {
        let taken = |sent| Head {
            brought: Brought::Taken {
                head: "new".to_owned(),
                sent,
                said: "main was taken in".to_owned(),
            },
            ..Head::new(Ok(()), true)
        };
        assert_eq!(
            taken(true).settled(true),
            [
                "round",
                "bring up",
                "keep at new",
                "tell: main was taken in"
            ],
            "a head that had main taken in wasn't counted at the head that made, or was \
             told to take main in all the same"
        );
        assert_eq!(
            taken(false).settled(true),
            ["round", "bring up", "tell: main was taken in"],
            "a head whose run this ask didn't send was counted as sent again"
        );
    }

    #[test]
    fn a_head_on_main_hears_its_own_steps_then_has_its_run_started_and_counted() {
        assert_eq!(
            Head::new(Ok(()), true).settled(false),
            ["round", "own steps", "run again", "keep", "tell: it runs"],
            "a stale head on main wasn't told its own steps, run again and counted, in turn"
        );
    }

    #[test]
    fn a_head_whose_run_this_ask_didnt_send_keeps_no_line() {
        assert_eq!(
            Head::new(Ok(()), false).settled(false),
            ["round", "own steps", "run again", "tell: it runs"],
            "a head whose run was found going, or sent no start, was counted as sent again"
        );
    }

    /// What a head on main whose run this ask sent does, in turn, told
    /// where its own steps are done.
    fn told_where() -> Vec<String> {
        let told = format!("tell: {WHERE}");
        let did = [
            "round",
            "own steps",
            &told,
            "run again",
            "keep",
            "tell: it runs",
        ];
        did.map(str::to_owned).to_vec()
    }

    // The steps said tell the writer to run things at the head, and the
    // run's line that follows to start no other run in its tree. Where
    // to do them is said between the two: lock-follows keeps `ready`'s
    // last line as why its pull request waits, and said last, where to
    // do steps it never does stood in place of the run's line.
    #[test]
    fn a_head_owing_a_step_of_its_own_is_told_where_to_do_it_before_its_runs_line() {
        let head = Head {
            stands: Stands {
                owed: true,
                asked: true,
                ..Stands::default()
            },
            ..Head::new(Ok(()), true)
        };
        assert_eq!(
            head.settled(false),
            told_where(),
            "a head owing a step beside its run wasn't told where the step is done, or its \
             run's line wasn't the last"
        );
    }

    #[test]
    fn a_head_whose_only_step_is_its_draft_is_told_of_no_other_tree() {
        // A draft is marked ready, and nothing of it is run in a tree.
        let head = Head {
            stands: Stands {
                draft: true,
                ..Stands::default()
            },
            ..Head::new(Ok(()), true)
        };
        assert_eq!(
            head.settled(false),
            ["round", "own steps", "run again", "keep", "tell: it runs"],
            "a head whose only step is its draft was told where to do steps it doesn't have"
        );
    }

    #[test]
    fn a_head_told_to_run_a_test_main_excuses_is_told_where_too() {
        // Such a test holds no merge, so the steps counted as done, and
        // "run it all the same" stood beside a run that says to start
        // nothing in its tree, with no word of where.
        let head = Head {
            stands: Stands {
                asked: true,
                ..Stands::default()
            },
            ..Head::new(Ok(()), true)
        };
        assert_eq!(
            head.settled(false),
            told_where(),
            "a head told to run a test main excuses wasn't told where beside its run"
        );
    }

    #[test]
    fn a_critical_finding_is_said_before_anything_runs_on_main_or_behind_it() {
        for behind in [true, false] {
            assert_eq!(
                Head::new(Err("a finding stands".to_owned()), true).settled(behind),
                ["round", "tell: a finding stands"],
                "a head a round holds was told more than that, or had a run started"
            );
        }
    }
}
