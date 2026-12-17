//! An ask of a machine's own sessions as a node hands it to a link:
//! put to no end whose hello never said it hands one on, and handed
//! to no link another machine dialled whose `Carry` never said it
//! carries one, each answered here in words.

use super::*;

// An ask of a machine's own sessions is a frame an end from before
// it skips unread, so its asker would wait on nothing: it is put
// only to an end whose hello says it hands one on.
#[test]
fn a_machines_own_sessions_are_asked_only_of_an_end_that_says_it_hands_the_ask_on() {
    use crate::link::membership::{Membership as _, Realm, VERSION};
    let carried: Carried = serde_json::from_value(json!("Sessions")).expect("the ask reads");
    let asked = carried.asked().0;
    let newer = Realm {
        name: "work".to_owned(),
        machine: "kestrel".to_owned(),
    }
    .hello();
    // Every word this build says but this ask's, so no other word
    // of a hello stands in for it.
    let mut older = serde_json::to_value(&newer).expect("a hello writes");
    assert_eq!(older["version"], json!(VERSION), "a hello of this version");
    let words = older.as_object_mut().expect("a hello's words");
    assert_eq!(
        words.remove("sessions"),
        Some(json!(true)),
        "this build says it"
    );
    let older = serde_json::from_value(older).expect("an older hello reads");
    assert_eq!(
        crate::link::cannot_carry(&asked, &newer),
        None,
        "this build's end says it hands one on"
    );
    assert_eq!(
        crate::link::cannot_carry(&asked, &older),
        Some("answer of its own sessions"),
        "an end whose hello lacks `sessions` would skip the frame unread, so it is asked \
         none, in these words"
    );
    assert_eq!(
        crate::link::cannot_carry(&Asked::Update, &older),
        None,
        "it is still asked to update"
    );
}

// A link's process from before the ask reads its line as none of a
// node's, and the node would wait thirty seconds on an answer that
// never comes.
#[test]
fn a_machines_own_sessions_are_handed_to_no_link_that_never_said_it_carries_the_ask() {
    let asked = || {
        let carried: Carried = serde_json::from_value(json!("Sessions")).expect("the ask reads");
        (carried, ())
    };
    let said_by = |line: Value| {
        let line: Request = serde_json::from_value(line).expect("the line reads");
        Carries::asked(&line).expect("a link's line").1
    };
    let older = said_by(json!({"Carry": {"machine": "tern", "stands": true}}));
    assert_eq!(
        older.reads(asked(), "tern").map(|_| ()),
        Err("tern's link here is too old to carry an ask of a machine's own sessions".to_owned()),
        "a link that never said `sessions` is handed none"
    );
    let newer = said_by(json!({"Carry": {"machine": "tern", "sessions": true}}));
    assert_eq!(
        newer.reads(asked(), "tern").map(|_| ()),
        Ok(()),
        "one that says it is handed the ask"
    );
}
