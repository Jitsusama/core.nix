//! What a watch asks, as the socket reads the ask and writes it back.

use crate::wire::Request;

#[test]
fn a_watch_naming_no_groups_hears_only_sessions() {
    let sessions_only = Request::Watch {
        groups: None,
        recent: 0,
    };
    for said in [
        r#"{"Watch":{}}"#,
        r#"{"Watch":{"groups":null}}"#,
        r#"{"Watch":{"recent":0}}"#,
    ] {
        assert_eq!(
            serde_json::from_str::<Request>(said).expect("a watch reads"),
            sessions_only,
            "{said}"
        );
    }
    assert_eq!(
        serde_json::to_string(&sessions_only).expect("a watch writes"),
        r#"{"Watch":{"recent":0}}"#,
        "a watch naming no groups says none"
    );
    assert!(
        serde_json::from_str::<Request>(r#"{"Watch":{"groups":[]}}"#).is_err(),
        "a pattern is one string, never a list"
    );
}
