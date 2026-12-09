//! A tree whose asker didn't ask for main to be taken in is left as it
//! is.
//!
//! From 7 to 9 December `ready` merged main into any tree that was its
//! to move and started the head's run, whoever asked. On 9 December a
//! writer who asked only whether two changes could merge had main
//! merged into a branch and a run started, for a lock neither change
//! had a part in, and merged both by hand. A branch is its writer's:
//! what an ask moves on it, the writer asks for by name.

use super::{Asked, Brought, left};

/// What an asker sets to have `ready` take main in itself, in a tree
/// that is its to move, and start the run at the head that makes.
pub const TAKES: &str = "MERGE_NET_TAKES_MAIN_IN";

/// What a writer who didn't set it is told, before how the head takes
/// main in by hand.
const UNASKED: &str = "merge-net moves no branch it wasn't asked to: ask merge-net ready \
    again with MERGE_NET_TAKES_MAIN_IN=1 set and it takes origin's main in here itself, \
    where this tree is its to move, and starts the run at the head that makes, or take \
    main in by hand";

/// The tree `asked` names, left as it is, with its writer told how to
/// ask for more. What stands in the way of a merge by hand there is
/// said as of any tree left for a cause (`left`); a tree whose head
/// git can't say is told the one thing.
pub fn unasked(asked: &Asked) -> Brought {
    match crate::git_at(asked.folder, &["rev-parse", "HEAD"]) {
        Ok(head) => left(asked, &head, Some(UNASKED.to_owned())),
        Err(_) => Brought::Left(Some(UNASKED.to_owned())),
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::{ignore, tree};
    use super::*;
    use crate::tests::git_in;
    use std::fs;
    use std::path::Path;

    #[test]
    fn a_tree_nobody_asked_to_move_is_left_as_it_is_and_told_how_to_ask() {
        let (repo, head, main) = tree("brought-unasked", "ours", "theirs");
        let asked = Asked {
            folder: &repo,
            commit: &head,
            main: &main,
            going: false,
            leaves: false,
        };
        let clear = unasked(&asked);
        let stands = [
            git_in(&repo, &["rev-parse", "HEAD"]),
            git_in(&repo, &["rev-list", "--all", "--merges", "--count"]),
        ];
        // A file git ignores where the merge writes is lost to a merge
        // by hand, so it is said last, as of any tree left.
        fs::write(repo.join("theirs"), "nobody's\n").unwrap();
        ignore(&repo, "theirs\n");
        let in_the_way = unasked(&asked);
        let nowhere = unasked(&Asked {
            folder: Path::new("/nowhere"),
            ..asked
        });
        let _ = fs::remove_dir_all(&repo);
        assert_eq!(
            (clear, nowhere, stands),
            (
                Brought::Left(Some(UNASKED.to_owned())),
                Brought::Left(Some(UNASKED.to_owned())),
                [head.clone(), "0".to_owned()]
            ),
            "a tree its asker didn't ask to have moved, or one git reads no head of, \
             wasn't told how to ask, or was moved or had a merge made in it"
        );
        assert!(
            matches!(&in_the_way, Brought::Stuck(said)
                if said.starts_with(UNASKED) && said.contains("theirs")),
            "a tree left unasked wasn't told last of the file a merge by hand would \
             write over: {in_the_way:?}"
        );
        assert!(
            UNASKED.contains(TAKES),
            "what a writer is told names another setting than the one read"
        );
    }
}
