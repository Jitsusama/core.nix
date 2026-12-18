//! Whether a carry of the whole hypha runs `pi-carry` for what no
//! session held, once each session it told has carried.
//!
//! A session at rest is packed by a run its machine's node asks,
//! which carries the hypha's own work beside the session's where
//! the node asks it whole. The carry that node then carries on
//! would run `pi-carry` once more for what that run carried, the
//! seconds a move at rest is to save. So it asks its hands whether
//! the rest went ([`Hands::rest_went`]), which is that node's word
//! of the run it asked, and runs none where it did. An own done
//! file an earlier carry left says nothing of this one, so where
//! one stands the rest is carried again, whatever the node says.
//! Either way the carry's push says which, and its last look at
//! the handover is judged as ever.

use super::*;

/// What a carry says as it passes the rest's run over.
const WENT: &str = "what no session of QEST-20261107-HARBOR held was carried by the run skiff's \
                    node asked, which it read as ended well, so this carry runs none for it";

/// What it says as it runs the rest all the same.
const AGAIN: &str = "skiff's node read the run it asked as ended well, but \
                     QEST-20261107-HARBOR's own done file in the handover is from before this \
                     carry, so what no session held is carried again";

/// The realm once BUSY01 carried its own work, whose node says, as
/// `went`, whether what no session held went with it.
fn packed(went: bool) -> Realm {
    let mut realm = Realm {
        rest_went: (went, 0),
        ..realm()
    };
    let _ = itself(&mut realm, "s-busy01");
    realm
}

/// What the push step of a carry said as it went on, in order.
fn pushing(lines: &[Value]) -> Vec<&str> {
    (lines.iter())
        .filter(|line| line["step"] == "push" && line["state"] == "doing")
        .filter_map(|line| line["said"].as_str())
        .collect()
}

#[test]
fn a_rest_its_node_says_went_is_carried_by_no_run_of_the_carrys() {
    // The run wrote the hypha's own done file beside its session's,
    // or none, as of a hypha with no tree of its own.
    for (own, arrive) in [(true, vec!["s-busy01", QUEST]), (false, vec!["s-busy01"])] {
        let mut realm = packed(true);
        if own {
            realm.write(QUEST);
        }
        let (done, lines) = told(&mut realm, "s-busy01", true, "BUSY01");
        done.expect("carried");
        assert_eq!(
            realm.rest, None,
            "`pi-carry` runs for nothing the node's run carried: {lines:?}"
        );
        assert_eq!(realm.rest_went.1, 1, "its node asked once: {lines:?}");
        assert_eq!(
            arrivals(&realm.started),
            arrive,
            "and what that run left starts as it stands: {lines:?}"
        );
        assert_eq!(
            pushing(&lines),
            [WENT],
            "the push says the rest went, and by whose word: {lines:?}"
        );
    }
    let mut realm = packed(true);
    let (done, lines) = told(&mut realm, "s-busy01", false, "BUSY01");
    done.expect("carried");
    assert_eq!(
        (realm.rest_went.1, realm.rest.as_deref()),
        (0, None),
        "a carry of less than the whole hypha asks nothing of the rest: {lines:?}"
    );
}

#[test]
fn a_rest_is_carried_again_where_an_earlier_carrys_own_done_file_stands() {
    let mut realm = packed(true);
    realm.write(QUEST);
    realm.earlier = vec![QUEST.to_owned()];
    let (done, lines) = told(&mut realm, "s-busy01", true, "BUSY01");
    done.expect("carried");
    assert_eq!(
        realm.rest.as_deref(),
        Some("QEST-20261107-HARBOR tern"),
        "nothing starts from an earlier carry's leavings: {lines:?}"
    );
    assert_eq!(
        pushing(&lines),
        [AGAIN],
        "the push says the rest is carried again, and why: {lines:?}"
    );
    assert_eq!(
        arrivals(&realm.started),
        ["s-busy01", QUEST],
        "the own done file written anew is what starts: {lines:?}"
    );

    let mut realm = packed(false);
    let (done, lines) = told(&mut realm, "s-busy01", true, "BUSY01");
    done.expect("carried");
    assert_eq!(
        (realm.rest_went.1, realm.rest.as_deref()),
        (1, Some("QEST-20261107-HARBOR tern")),
        "a node that doesn't say the rest went has it carried: {lines:?}"
    );
    assert_eq!(
        pushing(&lines),
        [""; 0],
        "and the push says nothing it didn't before: {lines:?}"
    );
}

// The last look at the handover is judged whichever way the rest
// went: a run that wrote an own done file nothing starts from left
// the hypha's own trees behind, and a carry said whole without them
// would end its session here with those trees nowhere.
#[test]
fn an_own_done_file_that_starts_nothing_stops_a_carry_whose_rest_went() {
    let mut realm = packed(true);
    realm.unfit = vec![left_out(QUEST, "it names no tree")];
    let (done, lines) = told(&mut realm, "s-busy01", true, "BUSY01");
    assert_eq!(
        done,
        Err(Failed { step: Step::Push }),
        "failed at its push: {lines:?}"
    );
    assert_eq!(realm.rest, None, "having run nothing for it: {lines:?}");
    let said = last_said(&lines);
    assert!(
        said.starts_with(
            "QEST-20261107-HARBOR's own done file, which names the trees no session held, \
             starts nothing, since it names no tree"
        ),
        "saying which done file starts nothing, and why: {said}"
    );
    assert_eq!(
        arrivals(&realm.started),
        [""; 0],
        "and nothing is started there: {lines:?}"
    );
}
