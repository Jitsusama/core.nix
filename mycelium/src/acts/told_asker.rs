//! The cases of a row that says its act is told its asker (`asker`):
//! read as an act, alone or beside the most input it is fed, and run
//! for no ask, its asker told what mends it, where it says the hosts
//! or the folders of a word too.

use serde_json::json;

use super::tests::{declarers, declaring};
use super::{TELLS, asked};

// A session is to act on the desktop the person sits at, and the
// first such act is of the asking session itself: its own window
// brought to the front. An act took nothing of its asker's and was
// told nothing of it, and a word the asker sent would name any
// session. So a row says its act is told who asks, and stays an act.
#[test]
fn a_row_that_says_its_act_is_told_its_asker_is_read_as_an_act() {
    let folder = tempfile::tempdir().expect("a temporary folder");
    let file = declaring(
        folder.path(),
        &json!({
            "raises-a-window": {"runs": ["/bin/true"], "asker": true},
            "raises-fed": {"runs": ["/bin/true"], "asker": true, "takes": {"input": 64}},
            "says-no": {"runs": ["/bin/true"], "asker": false},
        }),
    );
    for name in ["raises-a-window", "raises-fed", "says-no"] {
        assert_eq!(
            asked(&file, name, &declarers(), "kestrel").map(|act| act.runs),
            Ok(vec!["/bin/true".to_owned()]),
            "{name}: a row that says whether its act is told its asker is an act, its \
             words those it declares, and so is one that is fed beside it"
        );
    }
}

// An act's program is handed one word. A row that says both would
// have two, or the node would choose between them: the asker's word
// in the place its address was read from is the harm the key keeps
// out. So it runs for no ask, and says so.
#[test]
fn a_row_told_its_asker_that_takes_a_word_too_runs_for_no_ask_and_says_what_mends_it() {
    let folder = tempfile::tempdir().expect("a temporary folder");
    let file = declaring(
        folder.path(),
        &json!({"raises-a-window": {
            "runs": ["/bin/true"],
            "asker": true,
            "takes": {"https": ["pages.example"]},
        }}),
    );
    assert_eq!(
        asked(&file, "raises-a-window", &declarers(), "kestrel"),
        Err(format!(
            "kestrel's act raises-a-window says it is told its asker and takes a word of \
             that asker too, and an act is handed one word, so it is run for no ask. What \
             mends it is its declaration leaving out \"asker\" or the \"https\" of its \
             \"takes\", in kestrel's configuration, which is for whoever keeps kestrel to \
             bring about. No ask runs raises-a-window there until then: {TELLS}"
        )),
        "a row that is told its asker and takes a word names what mends it, whose that \
         is and who is told"
    );
}

// A path is a word of the asker's as an address is: a row that says
// the folders of one beside `asker` would hand its program two
// words too. So it runs for no ask the same way, and what mends it
// names the key the row holds.
#[test]
fn a_row_told_its_asker_that_takes_a_path_too_runs_for_no_ask_and_says_what_mends_it() {
    let folder = tempfile::tempdir().expect("a temporary folder");
    let file = declaring(
        folder.path(),
        &json!({"raises-a-window": {
            "runs": ["/bin/true"],
            "asker": true,
            "takes": {"path": ["/srv/pages"]},
        }}),
    );
    assert_eq!(
        asked(&file, "raises-a-window", &declarers(), "kestrel"),
        Err(format!(
            "kestrel's act raises-a-window says it is told its asker and takes a word of \
             that asker too, and an act is handed one word, so it is run for no ask. What \
             mends it is its declaration leaving out \"asker\" or the \"path\" of its \
             \"takes\", in kestrel's configuration, which is for whoever keeps kestrel to \
             bring about. No ask runs raises-a-window there until then: {TELLS}"
        )),
        "a row that is told its asker and takes a path names the key that mends it, \
         whose that is and who is told"
    );
}
