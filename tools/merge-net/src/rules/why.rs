//! Why no `needs` spoke for a change, and the step that ends each cause.
//!
//! Until 5 December `ready` said one thing whatever kept an answer from
//! speaking: main's list had named more for the change's files, so take
//! main in and gate it again. That was the step for two causes of eight.
//! A head asked with a build that named no list was sent to take main in
//! and run its gate when asking again with a newer build was enough, and
//! a head on main asked with a machine's older build was sent to take
//! main in, which changed nothing, and was refused in the same words
//! each time it tried (#8100's council, F28, F36, F45 and F50).

/// Why no `needs` line speaks for a change.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unheard {
    /// No line is kept for the head, nor for an earlier commit of its
    /// change.
    Unasked,
    /// The line names no list, as a build from before lines did writes
    /// it, and as one git gave no name for its list does.
    NoList,
    /// The line names a list git doesn't hold here.
    ListNotHeld,
    /// Main's list couldn't be read.
    MainsUnread,
    /// The build that answered holds a list that doesn't name all main's
    /// does for the files.
    BuildBehind,
    /// The list at the head's merge base with main couldn't be read.
    BaseUnread,
    /// The list at the head's merge base doesn't name all main's does
    /// for the files.
    BaseBehind,
    /// `lock-after.txt` at the head's merge base names other inputs
    /// than main's.
    LockBehind,
}

/// The step for an answer whose build is the cause: one built from main
/// answers from main's list, which the head's base is then held to.
const ASK_WITH_MAINS: &str = "ask merge-net needs there again with a merge-net built from \
                              origin's main, run what it names, and merge again";

/// The step for a head whose base is the cause. `needs` is asked again
/// since each line is held to the base of the head it was asked at.
const TAKE_MAIN_IN: &str = "take main in, push, gate it again, ask merge-net needs at the \
                            new head, run what it names, and merge again";

impl Unheard {
    /// The cause, as a clause that follows the head's name.
    pub fn cause(self) -> &'static str {
        match self {
            Self::Unasked => {
                "merge-net needs wasn't asked there, nor at an earlier commit of the same \
                 change, so no one has heard which VM tests run before it merges"
            }
            Self::NoList => {
                "the merge-net that answered needs there didn't say which must-run.txt it \
                 was built with, so what it knew can't be held against main's"
            }
            Self::ListNotHeld => {
                "the merge-net that answered needs there was built with a must-run.txt git \
                 doesn't hold in this clone, so what it knew can't be held against main's"
            }
            Self::MainsUnread => {
                "must-run.txt couldn't be read at origin's main, so no answer of needs can \
                 be held against it"
            }
            Self::BuildBehind => {
                "the merge-net that answered needs there was built with a must-run.txt that \
                 doesn't name all main's does for this change's files, and asking the same \
                 build again answers the same"
            }
            Self::BaseUnread => {
                "must-run.txt couldn't be read at the commit it and origin's main both come \
                 from, so what the head holds of main's VM tests can't be told"
            }
            Self::BaseBehind => {
                "the main it was cut from holds a must-run.txt that doesn't name all main's \
                 does for this change's files, so the head may lack a VM test main names"
            }
            Self::LockBehind => {
                "the main it was cut from lets other inputs' locks move alone than main's \
                 lock-after.txt does, so needs judged its lock by another list"
            }
        }
    }

    /// The step that ends the cause.
    pub fn step(self) -> &'static str {
        match self {
            Self::Unasked => "run merge-net needs there, run what it names, and merge again",
            Self::NoList | Self::ListNotHeld | Self::BuildBehind => ASK_WITH_MAINS,
            Self::MainsUnread | Self::BaseUnread => {
                "fetch origin's main and merge again; if it says this again, the clone \
                 can't read main's tools/merge-net/must-run.txt, which git show says why"
            }
            Self::BaseBehind | Self::LockBehind => TAKE_MAIN_IN,
        }
    }

    /// The cause and its step, as `ready` says them after the head's name.
    pub fn said(self) -> String {
        format!("{}; {}", self.cause(), self.step())
    }
}

/// Of two reasons no line spoke, the one a session can act on: `own`,
/// from the lines kept at the head and where its checks passed, unless
/// none was kept there, when `earlier`, from the lines kept at earlier
/// commits of the same change, says more.
pub fn nearer(own: Unheard, earlier: Unheard) -> Unheard {
    if own == Unheard::Unasked {
        earlier
    } else {
        own
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: [Unheard; 8] = [
        Unheard::Unasked,
        Unheard::NoList,
        Unheard::ListNotHeld,
        Unheard::MainsUnread,
        Unheard::BuildBehind,
        Unheard::BaseUnread,
        Unheard::BaseBehind,
        Unheard::LockBehind,
    ];

    #[test]
    fn only_a_base_behind_mains_is_sent_to_take_main_in() {
        // #8100's council, F28: three causes of four were sent to take
        // main in and gate again for nothing.
        let sent: Vec<Unheard> = ALL
            .into_iter()
            .filter(|why| why.step().contains("take main in"))
            .collect();
        assert_eq!(
            sent,
            [Unheard::BaseBehind, Unheard::LockBehind],
            "the causes whose step is to take main in"
        );
    }

    #[test]
    fn an_answer_whose_build_is_the_cause_is_asked_again_with_mains() {
        // F36 and F50: a head on main asked with a machine's older build
        // was told asking again answers the same and to take main in,
        // which did nothing, and looped.
        let asked: Vec<Unheard> = ALL
            .into_iter()
            .filter(|why| why.step().contains("built from origin's main"))
            .collect();
        assert_eq!(
            asked,
            [Unheard::NoList, Unheard::ListNotHeld, Unheard::BuildBehind],
            "the causes whose step is to ask with a merge-net built from main"
        );
    }

    #[test]
    fn a_head_taking_main_in_is_told_to_ask_needs_at_its_new_head() {
        // F50: each line is held to the base of the head it was asked
        // at, so the old head's line is refused again after main is in.
        for why in [Unheard::BaseBehind, Unheard::LockBehind] {
            assert!(
                why.step().contains("ask merge-net needs at the new head"),
                "{why:?} ends at the gate, and is refused again: {}",
                why.step()
            );
        }
    }

    #[test]
    fn no_two_causes_read_alike() {
        let mut causes: Vec<&str> = ALL.into_iter().map(Unheard::cause).collect();
        causes.sort_unstable();
        causes.dedup();
        assert_eq!(causes.len(), ALL.len(), "two causes say the same thing");
    }

    #[test]
    fn an_unasked_head_is_told_what_an_earlier_commits_line_lacked() {
        assert_eq!(
            [
                nearer(Unheard::Unasked, Unheard::NoList),
                nearer(Unheard::BaseBehind, Unheard::NoList),
                nearer(Unheard::Unasked, Unheard::Unasked),
            ],
            [Unheard::NoList, Unheard::BaseBehind, Unheard::Unasked],
            "none at the head, one at the head, none anywhere"
        );
    }
}
