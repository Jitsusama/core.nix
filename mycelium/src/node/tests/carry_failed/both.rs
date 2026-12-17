//! What a node does of a carry of two sessions that failed before
//! any start was asked on the other machine: where each left and
//! comes back, where neither left, and where neither may be started
//! again as the agent that ordered the carry.

use super::*;

/// What the holder in `dir` is given once `failing` starts `session`
/// again: its words, each a line. The holder writes each start over
/// the last, so what it was given for another is passed over. Where
/// `failing` ends first, the node started `session` by no holder, and
/// this says so by its name.
async fn given_for(
    dir: &Path,
    session: &str,
    failing: &mut (impl Future<Output = ()> + Unpin),
) -> Vec<String> {
    let given = dir.join("given");
    let started = tokio::time::timeout(PATIENCE, async {
        loop {
            // Looked for again each hundredth of a second, within the
            // wait: the holder writes it once the node starts it.
            tokio::select! {
                () = &mut *failing => {
                    panic!("{session} is started again before the node is done with its carry")
                }
                () = tokio::time::sleep(Duration::from_millis(10)) => {}
            }
            // Written whole beside it and renamed, so read whole; one
            // not yet written is looked for again.
            let Ok(said) = fs::read_to_string(&given) else {
                continue;
            };
            if said.lines().last() == Some(session) {
                break said.lines().map(str::to_owned).collect();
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

/// Has skiff's node end the carry of `sessions` to tern that `by`
/// ordered, begun at `began`, as failed at `step`, which said `why`,
/// within the wait: no start it asks is held here, so it must end
/// with none waited on.
async fn fails_with_none_started(
    skiff: &Shared<Memory>,
    sessions: &[Session],
    (by, began): (&str, jiff::Timestamp),
    (step, why): (&str, &str),
) {
    let failed = (step.to_owned(), why.to_owned());
    let ended = Err(Some(&failed));
    let failing =
        skiff.carried_on_ended(skiff, sessions, (QUEST, "tern"), (by, None), began, ended);
    tokio::time::timeout(PATIENCE, Box::pin(failing))
        .await
        .expect("it ends with no start to wait on");
}

/// The one thing skiff's node told `address`, in its words.
fn told_once(skiff: &Shared<Memory>, address: &str) -> String {
    let said = said_to(skiff, address);
    let [told] = said.as_slice() else {
        panic!("{address} is told once: {said:?}");
    };
    told.text.clone()
}

/// Fails at its push the carry of HARBOR and BUSY01 that `laid` holds,
/// neither having left for it, each as `stood` says, and holds that
/// neither is started again or asked anything, that no word of a
/// failed carry is left for either, and that whoever ordered it hears
/// once how it failed and nothing of a session that runs again.
async fn neither_left_so_neither_is_started(
    dir: &Path,
    (skiff, sessions, began): (Shared<Memory>, [Session; 2], jiff::Timestamp),
    stood: &str,
) {
    let why = "pi-carry failed: the snapshot was refused";
    fails_with_none_started(&skiff, &sessions, ("WCJQSG", began), ("push", why)).await;
    assert!(
        !dir.join("given").exists(),
        "no holder is given anything to start"
    );
    assert_eq!(
        told_once(&skiff, "WCJQSG"),
        format!(
            "The carry of HARBOR, BUSY01 ({QUEST}) to tern that you ordered failed at its \
             push step, and skiff's node carries it no further: {why}."
        ),
        "its orderer hears how it failed, and nothing of a session {stood}"
    );
    for (session, address) in [("s-harbour", "HARBOR"), ("s-busy", "BUSY01")] {
        assert!(
            said_to(&skiff, address).is_empty(),
            "{address}, which never left and {stood}, is asked nothing"
        );
        assert_eq!(
            word_left(&skiff, session),
            None,
            "and no word of a failed carry is left for {address}"
        );
    }
    let records = skiff.carry_records();
    let stand = records
        .values()
        .map(|record| (&record["state"], &record["failed"]));
    assert_eq!(
        stand.collect::<Vec<_>>(),
        [(&json!("failed"), &json!("push")); 2],
        "each session's carry stands failed, at the step: {records:?}"
    );
}

// The carry fails as it pushes, before either session wrote a done
// file: neither left, and each runs on skiff as it did.
#[tokio::test]
async fn a_carry_of_two_sessions_that_fails_before_either_left_starts_neither_again() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let both = [("s-harbour", "HARBOR"), ("s-busy", "BUSY01")];
    let laid = begun::each_told(dir.path(), "WCJQSG", both, &json!({}));
    neither_left_so_neither_is_started(dir.path(), laid, "still running on skiff").await;
}

// The same, each session having ended on skiff since by no carry: no
// done file says it left, so it is none the failed carry brings back.
#[tokio::test]
async fn a_carry_of_two_sessions_that_ended_without_leaving_starts_neither_again() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let both = [("s-harbour", "HARBOR"), ("s-busy", "BUSY01")];
    let laid = begun::each_carried_on(dir.path(), "WCJQSG", both, (&json!({}), None));
    let scratch = laid.0.scratch.clone().expect("it shares a scratch");
    let handover = through::handover(&scratch, QUEST, &laid.0.hostname);
    for (session, _) in both {
        fs::remove_file(handover.join(format!("{session}.done.json"))).expect("it never left");
    }
    neither_left_so_neither_is_started(dir.path(), laid, "ended on skiff since").await;
}

// A fenced agent ordered the carry, and nothing on skiff declares how
// that fence runs a command, so the node may start neither session
// again as that agent. Whoever ordered it hears of each, and so does
// the cell that started both, which ordered nothing, of both at once.
#[tokio::test]
async fn a_failed_carry_of_two_an_agent_ordered_tells_its_orderer_and_their_starter_of_both() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let both = [("s-harbour", "HARBOR"), ("s-busy", "BUSY01")];
    let laid = (&json!({"starter": "KESTRL"}), None);
    let (mut skiff, sessions, began) = begun::each_carried_on(dir.path(), "OSPREY", both, laid);
    skiff.vouched = Some(Arc::new(Vouched {
        by: By::Agent(crate::declared::Kind::Fence),
        charged: None,
        unfenced: None,
        sprouted_from: None,
    }));
    let why = "tern hasn't said it holds the done files";
    fails_with_none_started(&skiff, &sessions, ("OSPREY", began), ("share", why)).await;
    assert!(
        !dir.path().join("given").exists(),
        "no holder is given anything to start"
    );
    let heard = [
        (
            "OSPREY",
            format!("The carry of HARBOR, BUSY01 ({QUEST}) to tern that you ordered failed"),
        ),
        (
            "KESTRL",
            format!(
                "You are told this as the cell that started HARBOR, BUSY01, whose carry \
                 ({QUEST}) to tern, ordered by OSPREY, failed"
            ),
        ),
    ];
    for (whom, carry) in heard {
        let told = told_once(&skiff, whom);
        let first = format!(
            "{carry} at its share step, and skiff's node carries it no further: {why}. \
             Nothing was started on tern, and HARBOR doesn't run again on skiff: this asks \
             as a fenced agent, "
        );
        assert!(
            told.starts_with(&first),
            "{whom} hears whose carry failed and how, and first of HARBOR: {told}"
        );
        for (_, address) in both {
            let not = format!(
                " Nothing was started on tern, and {address} doesn't run again on skiff: this \
                 asks as a fenced agent, so it starts only where that fence runs a command: "
            );
            assert_eq!(
                told.matches(&not).count(),
                1,
                "{whom} hears once that {address} doesn't run again, and why: {told}"
            );
        }
    }
    for (session, address) in both {
        assert!(
            said_to(&skiff, address).is_empty(),
            "{address}, closed, is asked nothing"
        );
        assert!(
            word_left(&skiff, session).is_some(),
            "the word is left for {address} all the same, so its log opens on skiff by hand"
        );
    }
}

// A fenced agent ordered the carry, and nothing on skiff declares how
// that fence runs a command, so the node may start neither session
// again as that agent. Whoever ordered it hears of each, and so does
// the cell that orchestrates the quest, which ordered nothing.
#[tokio::test]
async fn a_failed_carry_of_two_an_agent_ordered_tells_its_orderer_and_the_orchestrator_of_both() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let both = [("s-harbour", "HARBOR"), ("s-busy", "BUSY01")];
    let laid = (&json!({}), None);
    let (mut skiff, sessions, began) = begun::each_carried_on(dir.path(), "OSPREY", both, laid);
    orchestrated(&mut skiff, dir.path());
    skiff.vouched = Some(Arc::new(Vouched {
        by: By::Agent(crate::declared::Kind::Fence),
        charged: None,
        unfenced: None,
        sprouted_from: None,
    }));
    let why = "tern hasn't said it holds the done files";
    fails_with_none_started(&skiff, &sessions, ("OSPREY", began), ("share", why)).await;
    assert!(
        !dir.path().join("given").exists(),
        "no holder is given anything to start"
    );
    let heard = [
        (
            "OSPREY",
            format!("The carry of HARBOR, BUSY01 ({QUEST}) to tern that you ordered failed"),
        ),
        (
            "WCJQSG",
            format!(
                "The carry of HARBOR, BUSY01 ({QUEST}, which you orchestrate) to tern, ordered \
                 by OSPREY, failed"
            ),
        ),
    ];
    for (whom, carry) in heard {
        let told = told_once(&skiff, whom);
        let first = format!(
            "{carry} at its share step, and skiff's node carries it no further: {why}. \
             Nothing was started on tern, and HARBOR doesn't run again on skiff: this asks \
             as a fenced agent, "
        );
        assert!(
            told.starts_with(&first),
            "{whom} hears whose carry failed and how, and first of HARBOR: {told}"
        );
        for (_, address) in both {
            let not = format!(
                " Nothing was started on tern, and {address} doesn't run again on skiff: this \
                 asks as a fenced agent, so it starts only where that fence runs a command: "
            );
            assert_eq!(
                told.matches(&not).count(),
                1,
                "{whom} hears once that {address} doesn't run again, and why: {told}"
            );
        }
    }
    for (session, address) in both {
        assert!(
            said_to(&skiff, address).is_empty(),
            "{address}, closed, is asked nothing"
        );
        assert!(
            word_left(&skiff, session).is_some(),
            "the word is left for {address} all the same, so its log opens on skiff by hand"
        );
    }
}
