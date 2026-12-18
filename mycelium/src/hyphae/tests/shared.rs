//! Whether its node still shares a hypha, as `hyphae show` draws it:
//! the record's own word of it, a boolean, said after the hypha's
//! status, priority and parent, and nothing where the record says
//! none, as a node from before the word answers.

use serde_json::{Value, json};

use crate::hyphae::shown;

/// A node's answer for a hypha whose record says `shared` of its
/// ledger, or nothing of it where `shared` is null.
fn answer(shared: &Value) -> Value {
    let mut record = json!({"id": "QEST-A", "title": "Dives", "status": "active"});
    if !shared.is_null() {
        record["shared"] = shared.clone();
    }
    json!({"record": record})
}

// A session on a worker machine can't read the folder its node keeps
// its ledgers in, so whether a hypha is still shared there was read
// by hand, as root. The record says it, and the command draws it as
// one word after the others the record says.
#[test]
fn a_hypha_shown_says_whether_its_node_shares_it_and_nothing_where_the_record_says_none() {
    let drawn = |shared: Value| shown(&answer(&shared), None).expect("a hypha shown");
    assert_eq!(
        drawn(json!(true)),
        "QEST-A  Dives\nstatus active  shared yes\n",
        "wanted a hypha its node keeps a ledger of drawn as shared"
    );
    assert_eq!(
        drawn(json!(false)),
        "QEST-A  Dives\nstatus active  shared no\n",
        "wanted a hypha its node keeps no ledger of drawn as not shared"
    );
    // A node from before the word says nothing of it, and so does one
    // that couldn't list its ledgers: neither is drawn as a no.
    assert_eq!(
        drawn(Value::Null),
        "QEST-A  Dives\nstatus active\n",
        "wanted a record that says nothing of it drawn with no word of it"
    );
    for odd in [json!("yes"), json!(1), json!({"shared": true})] {
        assert_eq!(
            drawn(odd.clone()),
            "QEST-A  Dives\nstatus active\n",
            "wanted a word that is no boolean drawn as none: {odd}"
        );
    }
    // The word stands by itself where the record says no other, and
    // under the machine a worker machine's node read the record from,
    // whose word it then is.
    let alone = json!({"record": {"id": "QEST-A", "title": "Dives", "shared": false}});
    assert_eq!(
        shown(&alone, None).expect("a hypha shown"),
        "QEST-A  Dives\nshared no\n",
        "wanted the word drawn where the record says no status"
    );
    let mut far = answer(&json!(true));
    far["from"] = json!("tern");
    assert_eq!(
        shown(&far, None).expect("a hypha shown"),
        "read from tern\nQEST-A  Dives\nstatus active  shared yes\n",
        "wanted the word of the machine the record was read from under its name"
    );
}
