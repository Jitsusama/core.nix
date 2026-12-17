//! A recall a link's end asks its node for another machine, as
//! the socket writes its words and reads them back.

use crate::wire::{Request, Response};

// A recall a link's end asks its node for the machine at the
// link's other end. Written as text, so the test reads as an
// end built before the ask would write it.
#[test]
fn a_recall_asked_for_another_machine_says_its_two_words_only_where_they_hold() {
    let read_back = |said: &str| {
        serde_json::from_str::<Request>(said)
            .map(|asked| serde_json::to_string(&asked).expect("it writes"))
            .map_err(|error| error.to_string())
    };
    let bare = r#"{"Recall":{"from":"kestrel","asked":{"sessions":[]}}}"#;
    assert_eq!(
        read_back(bare),
        Ok(bare.to_owned()),
        "one no key proved, of a machine that made nothing here, says neither word"
    );
    let whole =
        r#"{"Recall":{"from":"kestrel","asked":{"sessions":[]},"proven":true,"made":true}}"#;
    assert_eq!(
        read_back(whole),
        Ok(whole.to_owned()),
        "and one its maker asked over a link its key proved says both"
    );
    let answer =
        r#"{"Recalled":{"recalled":[],"unread":["s-a"],"unread_why":{"s-a":"no reader here"}}}"#;
    let read = serde_json::from_str::<Response>(answer)
        .map(|answered| serde_json::to_string(&answered).expect("it writes"));
    assert_eq!(
        read.map_err(|error| error.to_string()),
        Ok(answer.to_owned()),
        "and its answer is the recall's own, whole"
    );
}
