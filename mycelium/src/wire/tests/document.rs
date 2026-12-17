//! A hypha's document of a kind this build doesn't know, as an
//! answer that holds one is read and written on.

use crate::wire::Response;

// Our council 000102: a document's kinds had no catch-all, so an
// end that met one from a later build couldn't read the frame it
// rode in and ended its link there. One it doesn't know is read
// as a kind of its own, and is written on as that.
#[test]
fn a_document_of_a_kind_this_build_doesnt_know_is_read_and_said_as_otherwise() {
    let answered = |document: serde_json::Value| {
        let said = serde_json::json!({"Hypha": {"record": {"id": "QEST-20261116-KESTRL"}, "document": document}});
        serde_json::from_value::<Response>(said).map(|read| {
            serde_json::to_value(read).expect("an answer is written")["Hypha"]["document"].clone()
        })
    };
    for later in [
        serde_json::json!({"Later": {"cells": [], "more": false}}),
        serde_json::json!({"Later": null}),
        serde_json::json!("Later"),
        serde_json::json!("Otherwise"),
    ] {
        let read = answered(later.clone()).map_err(|error| error.to_string());
        assert_eq!(
            read,
            Ok(serde_json::json!("Otherwise")),
            "a kind from a later build is read, as none it knows: {later}"
        );
    }
    // The kinds it knows are read as they were.
    for known in [
        serde_json::json!({"Said": "what it says"}),
        serde_json::json!({"Kept": "Home"}),
        serde_json::json!({"Kept": "a later reason"}),
        serde_json::json!({"Open": {
            "summary": null, "documents": [], "holders": [], "home": false, "more": false,
        }}),
    ] {
        let read = answered(known.clone()).map_err(|error| error.to_string());
        let kind = known.as_object().and_then(|kind| kind.keys().next());
        assert!(
            read.as_ref()
                .is_ok_and(|read| read.get(kind.expect("a kind")).is_some()),
            "a kind it knows is read as that kind: {known} read as {read:?}"
        );
    }
    // And one it knows whose body it can't read still fails, as
    // does what is no kind at all.
    for unread in [
        serde_json::json!({"Said": 7}),
        serde_json::json!({"Open": "no view"}),
        serde_json::json!({"Said": "one", "Kept": "Home"}),
        serde_json::json!(7),
    ] {
        assert!(answered(unread.clone()).is_err(), "unread: {unread}");
    }
}
