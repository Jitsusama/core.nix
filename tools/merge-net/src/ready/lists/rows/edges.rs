//! The cases of the lists' rows at their edges: a list that refuses
//! beside one that can't be read, a list's folder made a link, and a
//! head that holds the lists as main does and clashes with it
//! elsewhere.

use super::tests::{lay, stood};
use super::{LISTS, here};
use crate::tests::git_in;

#[test]
fn a_list_made_a_link_a_rise_beside_an_unread_row_and_a_clash_elsewhere() {
    let (repo, _, main) = stood("rows-edges");
    let (plain, dated) = (LISTS[0].0, LISTS[1].0);
    git_in(&repo, &["checkout", "-q", &main]);
    lay(&repo, &format!("{plain}c.ts.nix"), "{ \"c.ts\" = 1; }\n");
    let mixed = lay(
        &repo,
        &format!("{dated}c.ts.nix"),
        "{ \"c.ts\" = 2 - 1; }\n",
    );
    // The plain list's folder made a link to rows kept elsewhere,
    // one of them raised.
    git_in(&repo, &["checkout", "-q", &main]);
    let folder = plain.trim_end_matches('/');
    git_in(&repo, &["mv", folder, "kept"]);
    std::os::unix::fs::symlink("kept", repo.join(folder)).unwrap();
    let linked = lay(&repo, "kept/c.ts.nix", "{ \"c.ts\" = 9; }\n");
    // A main and a head past it that hold the lists alike and clash
    // in a file of neither.
    git_in(&repo, &["checkout", "-q", &main]);
    let ours = lay(&repo, "elsewhere.txt", "Main's.\n");
    git_in(&repo, &["checkout", "-q", &main]);
    let theirs = lay(&repo, "elsewhere.txt", "The head's.\n");
    let said = [
        here(&repo, &mixed, &main),
        here(&repo, &linked, &main),
        here(&repo, &theirs, &ours),
    ];
    std::fs::remove_dir_all(&repo).unwrap();
    assert!(
        said[0]
            .as_ref()
            .is_err_and(|why| why.contains("hold 1 lines where main holds 0")
                && why.contains("is no row as its list writes one")),
        "a head that raises one list and writes a row of the other as a sum wasn't \
         told of both in one ask: {:?}",
        said[0]
    );
    assert!(
        said[1]
            .as_ref()
            .is_err_and(|why| why.contains("as the head lands is no folder")),
        "a head that made a list's folder a link to rows kept elsewhere wasn't \
         refused as unweighed: {:?}",
        said[1]
    );
    assert_eq!(
        said[2],
        Ok(None),
        "a head that holds the lists as main does was weighed, and its clash with \
         main elsewhere told as the lists'"
    );
}
