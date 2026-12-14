//! What a node does of a carry of two sessions that failed before
//! any start was asked on the other machine.

use super::*;

/// What the holder in `dir` is given once `failing` starts `session`
/// again: its words, each a line. The holder writes each start over
/// the last, so what it was given for another is passed over.
async fn given_for(
    dir: &Path,
    session: &str,
    failing: &mut (impl Future<Output = ()> + Unpin),
) -> Vec<String> {
    let started = tokio::time::timeout(PATIENCE, async {
        loop {
            let given = holder_given(dir, failing).await;
            if given.last().is_some_and(|last| last == session) {
                break given;
            }
        }
    });
    let Ok(given) = started.await else {
        panic!("{session} is started again within the wait");
    };
    given
}

// One carry of two of a quest's sessions, as an orchestrator orders,
// fails at its share, before any start was asked on tern. Each
// session comes back to skiff and is asked to go on, and whoever
// ordered the carry hears of both at once, in the plural.
#[tokio::test]
async fn a_failed_carry_of_two_sessions_starts_each_again_and_tells_its_orderer_of_both_once() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let both = [("s-harbour", "HARBOR"), ("s-busy", "BUSY01")];
    let laid = (&json!({}), None);
    let (skiff, sessions, began) = begun::each_carried_on(dir.path(), "WCJQSG", both, laid);
    let failed = (
        "share".to_owned(),
        "tern hasn't said it holds the done files".to_owned(),
    );
    let places = (QUEST, "tern");
    let ended = Err(Some(&failed));
    let failing = skiff.carried_on_ended(&skiff, &sessions, places, ("WCJQSG", None), began, ended);
    let mut failing = Box::pin(failing);
    let mut let_go = LetGo::default();
    for (session, address) in both {
        let given = given_for(dir.path(), session, &mut failing).await;
        let resume = ["pi", "--session", session].map(str::to_owned);
        assert!(
            given.ends_with(&resume),
            "{address}'s holder is given pi's bare resume of it: {given:?}"
        );
        let (holder, program) =
            holds_for_real(&dir.path().join("held"), given_after(&given, "--id"));
        let_go.0.extend([holder, program]);
    }
    tokio::time::timeout(PATIENCE, failing)
        .await
        .expect("it ends once both starts are held");
    let said = said_to(&skiff, "WCJQSG");
    let [told] = said.as_slice() else {
        panic!("its orderer is told once: {said:?}");
    };
    assert_eq!(told.intent, Some(Intent::Finding), "as a finding");
    let of_both = " Nothing was started on tern, so HARBOR and BUSY01 run again on skiff and \
                   were asked to go on.";
    assert!(
        told.text.ends_with(of_both),
        "its orderer is told of both in one sentence, in the plural: {}",
        told.text
    );
    for (_, address) in both {
        let asked = said_to(&skiff, address);
        assert_eq!(
            asked.iter().map(|one| one.intent).collect::<Vec<_>>(),
            [Some(Intent::Question)],
            "{address} itself is asked to go on, once: {asked:?}"
        );
    }
    let records = skiff.carry_records();
    let stand = records
        .values()
        .map(|record| (&record["state"], &record["failed"]));
    assert_eq!(
        stand.collect::<Vec<_>>(),
        [(&json!("failed"), &json!("share")); 2],
        "each session's carry stands failed, at the step: {records:?}"
    );
}
