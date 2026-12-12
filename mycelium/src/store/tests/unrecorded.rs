//! A machine with no record here, as one long gone leaves behind: its
//! sessions out of reach over a day are let go, so they no longer read
//! out of reach for good.

use std::collections::BTreeSet;

use super::tern_carrying;
use crate::store::{Store, UNRECORDED_KEPT, let_go_unrecorded, memory};

/// A session carried from a machine with no record here, out of reach
/// over a day, is let go, kept among those gone. One out of reach less,
/// one of a machine with a record, and one of a machine a link claims
/// stay.
#[test]
fn a_machine_with_no_record_has_its_sessions_out_of_reach_a_day_let_go() {
    let store = memory::Memory::default();
    tern_carrying(&store, true);
    let now = 10 * UNRECORDED_KEPT;
    let (long, lately) = (now - UNRECORDED_KEPT - 1, now - UNRECORDED_KEPT + 1);
    let carry = |session: &str, machine: &str, since: i64| {
        let body = serde_json::json!({"session": session, "addresses": [], "groups": [],
                                      "state": "listening"});
        store.put_presence(session, machine, &body).expect("kept");
        store
            .mark_unreachable(session, machine, since, Some(since), i64::MAX)
            .expect("marked out of reach");
    };
    carry("s-wren-long", "wren", long);
    carry("s-wren-lately", "wren", lately);
    carry("s-kestrel", "kestrel", long);
    store
        .mark_unreachable("s-tern", "tern", long, Some(long), i64::MAX)
        .expect("marked out of reach");
    let linked = store
        .claim("kestrel")
        .expect("claimed")
        .expect("free to claim");

    assert_eq!(
        let_go_unrecorded(&store, now),
        ["wren"],
        "only wren has no record and no link"
    );
    let carried: BTreeSet<String> = store
        .presences()
        .into_iter()
        .map(|one| one.session)
        .collect();
    assert_eq!(
        carried,
        BTreeSet::from(["s-kestrel", "s-tern", "s-wren-lately"].map(str::to_owned)),
        "its session out of reach a day goes, and nothing else"
    );
    assert!(
        store.gone().iter().any(|one| one.session == "s-wren-long"),
        "it is kept among those gone"
    );

    drop(linked);
    assert_eq!(
        let_go_unrecorded(&store, now),
        ["kestrel"],
        "once no link holds it"
    );
}
