//! The words of a presence that may stand behind in a far session's
//! file, as the node's own store lists them
//! (`src/store/folders/lagged.rs`): those the lead ruled may, and no
//! other. Every other word is written as it moves, one a presence
//! comes to say later among them, since this machine's sessions read
//! a peer's file for what they act on. So a word joins the list only
//! with this case changed beside it, which is the place to say whose
//! ruling let it.

use super::src;

/// The words ruled to stand behind, as the list orders them.
const RULED: &str = "began busy carryLeaves changed code doing events footer landings load \
                     mission questInfo shares since state step stepDetail strip title trees \
                     usage waits worksOn";

#[test]
fn the_words_a_far_file_may_lack_are_those_ruled_and_no_other() {
    // Read as an empty list where the file isn't there, so the case
    // says which words are missing and not that a read failed.
    let store = std::fs::read_to_string(src().join("store/folders/lagged.rs")).unwrap_or_default();
    let list = store
        .split_once("const LAGS:")
        .and_then(|(_, after)| after.split_once("];"))
        .map_or("", |(list, _)| list);
    let named: Vec<&str> = list.split('"').skip(1).step_by(2).collect();
    assert_eq!(
        named.join(" "),
        RULED,
        "the words the store may leave out of a far session's file"
    );
}
