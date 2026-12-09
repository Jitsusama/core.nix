//! A tree whose asker didn't ask for main to be taken in is left as it
//! is, and told how to ask.
//!
//! From 7 to 9 December `ready` merged main into any tree that was its
//! to move and started the head's run, whoever asked. On 9 December a
//! writer who asked only whether two changes could merge had main
//! merged into a branch and a run started, for a lock neither change
//! had a part in, and merged both by hand. A branch is its writer's:
//! what an ask moves on it, the writer asks for by name.
//!
//! The asker is told so last of all the causes a tree is left for
//! (`bring`), so only one whose tree would have been moved is sent to
//! ask again, and a program's own clone, which is told nothing, is
//! told nothing still.

use std::ffi::OsString;

use crate::ready::plainly;

/// What an asker sets to `1` to have `ready` take main in itself, in a
/// tree that is its to move, and start the run at the head that makes.
pub const TAKES: &str = "MERGE_NET_TAKES_MAIN_IN";

/// Whether an asker whose environment holds `value` under [`TAKES`]
/// asked for main to be taken in. Only `1` asks: a branch moves on no
/// word that may mean no, as one set to nothing or to `0` does.
pub fn takes(value: Option<&OsString>) -> bool {
    value.is_some_and(|value| value == "1")
}

/// What a writer who didn't ask is told of a tree on `branch` that
/// `ready` would have moved, before how the head takes main in by
/// hand.
pub fn unasked(branch: &str) -> String {
    format!(
        "this tree is left as it is, since merge-net moves no branch it wasn't asked to: \
         asked again with {TAKES}=1 set, merge-net ready takes origin's main in here \
         itself, on {}, and starts the run at the head that makes",
        plainly(branch)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_one_asks_for_main_to_be_taken_in() {
        let asked = ["1", "", "0", "true", "1 ", "no"].map(|value| takes(Some(&value.into())));
        assert_eq!(
            (asked, takes(None)),
            ([true, false, false, false, false, false], false),
            "an asker that set nothing, or a word other than 1, was taken to ask for its \
             branch to be moved, or one that set 1 wasn't"
        );
    }

    #[test]
    fn a_writer_who_didnt_ask_is_told_the_setting_that_asks_and_the_branch() {
        assert_eq!(
            unasked("a\nchange"),
            "this tree is left as it is, since merge-net moves no branch it wasn't asked \
             to: asked again with MERGE_NET_TAKES_MAIN_IN=1 set, merge-net ready takes \
             origin's main in here itself, on a change, and starts the run at the head \
             that makes",
            "a writer whose tree was left unasked wasn't told how to ask, or a branch's \
             name began a line of its own"
        );
    }
}
