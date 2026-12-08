//! What a node does of a carry it carried on that failed: it keeps the
//! failure beside the carry's line; where the step asked no start on
//! the other machine, it says so in the handover, brings back here
//! each session that ended for the carry and asks it, once, to go on;
//! and at any later step it starts nothing here and says so.

use super::*;

/// The quest HARBOR's session works on.
const QUEST: &str = "QEST-20261115-HARBOR";

/// Skiff holding HARBOR's session, whose carry to tern it carried on
/// for `by`: its line kept, told unfenced, its done file written
/// since, and its session ended here, as one that carried and closed
/// stands. What it
/// answers as, the session as the carry held it, and when the carry
/// began.
fn carried_on(dir: &Path, by: &str) -> (Shared<Memory>, Session, jiff::Timestamp) {
    let mut skiff = forking_skiff(dir, &[("s-harbour", "HARBOR", "skiff")], By::Person);
    skiff.carries = dir.join("carries.jsonl");
    let scratch = dir.join("scratch");
    skiff.scratch = Some(scratch.clone());
    let began = jiff::Timestamp::now();
    let carry = json!({"at": began.to_string(), "by": by, "session": "s-harbour",
                       "address": "HARBOR", "quest": QUEST, "from": "skiff",
                       "to": "tern", "why": "skiff is short of memory",
                       "fence": "none"});
    ordered::keep(&skiff.carries, &carry).expect("the carry is kept");
    let session = (skiff.lock().state.sessions().into_iter())
        .find(|one| one.id == "s-harbour")
        .expect("its session stands here as it is told");
    let handover = through::handover(&scratch, QUEST, &skiff.hostname);
    fs::create_dir_all(&handover).expect("its handover");
    let done = json!({"session": "s-harbour", "at": jiff::Timestamp::now().to_string()});
    fs::write(handover.join("s-harbour.done.json"), done.to_string()).expect("it left");
    let ended = json!({"session": "s-harbour", "addresses": ["HARBOR"], "fence": "none"});
    skiff.store.start_here("s-harbour", ended, false);
    skiff.read_sessions();
    (skiff, session, began)
}

/// What skiff does once the carry of `session` to tern that `by`
/// ordered, carried on from `began`, failed at `step`, which said
/// `why`.
async fn carry_fails(
    skiff: &Shared<Memory>,
    (session, began): (&Session, jiff::Timestamp),
    by: &str,
    (step, why): (&str, &str),
) {
    let failed = (step.to_owned(), why.to_owned());
    let sessions = std::slice::from_ref(session);
    skiff
        .carried_on_ended(
            skiff,
            sessions,
            (QUEST, "tern"),
            (by, None),
            began,
            Err(Some(&failed)),
        )
        .await;
}

/// The fence the start that brings `session` back to skiff declares,
/// where it declares one.
fn back_fence(skiff: &Shared<Memory>, session: &str) -> Option<FenceKind> {
    skiff.back_start(session).work.fence.map(|said| said.kind)
}

/// Each message skiff's node said to `address`, as its store holds
/// them.
fn said_to(skiff: &Shared<Memory>, address: &str) -> Vec<Message> {
    let group = format!("peer.{}", address.to_ascii_lowercase());
    (skiff.store.message_ids(0).iter())
        .filter_map(|id| skiff.store.message(id))
        .filter_map(|body| mesh::message(&body))
        .filter(|said| said.groups.iter().any(|one| one.to_string() == group))
        .collect()
}

/// The word skiff's node left in HARBOR's handover for `session`, where
/// it left one.
fn word_left(skiff: &Shared<Memory>, session: &str) -> Option<Value> {
    let scratch = skiff.scratch.as_ref().expect("it shares a scratch");
    let handover = through::handover(scratch, QUEST, &skiff.hostname);
    let word = fs::read(handover.join(format!("{session}.carry-failed.json"))).ok()?;
    Some(serde_json::from_slice(&word).expect("the word is JSON"))
}

/// A hold in skiff's folder of holds, as `id`, that the harness's join
/// of HARBOR's session runs in, naming it, with what lets it go.
fn joined(dir: &Path, id: &str) -> LetGo {
    let folder = dir.join("held");
    let (holder, program) = holds_for_real(&folder, id);
    let record = folder.join(format!("{id}.json"));
    let mut hold: Value =
        serde_json::from_slice(&fs::read(&record).expect("its record")).expect("a hold");
    hold["command"] = json!([
        "node",
        "carried-join.ts",
        "--session",
        "s-harbour",
        "--to",
        "tern"
    ]);
    fs::write(&record, hold.to_string()).expect("it runs the join");
    LetGo(vec![holder, program])
}

/// How HARBOR's carry stands as skiff's record of it says, and the
/// step it says it failed at.
fn stands_as(skiff: &Shared<Memory>) -> (Value, Value) {
    let records = skiff.carry_records();
    let [record] = records.values().collect::<Vec<_>>()[..] else {
        panic!("one carry is kept: {records:?}");
    };
    (record["state"].clone(), record["failed"].clone())
}

// The first real carry off a person's machine, 8 December 2026: the
// session carried itself and ended, its push then failed, and it sat
// closed at home with the failure told to an address nobody read.
#[tokio::test]
async fn a_session_whose_own_carry_fails_at_its_push_runs_here_again_and_is_asked_once() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, session, began) = carried_on(dir.path(), "HARBOR");
    assert!(
        skiff
            .carried_away()
            .expect("its carries read")
            .contains("s-harbour"),
        "until its carry fails it is away"
    );
    let why = "pi-carry failed: the snapshot was refused";
    let failing = carry_fails(&skiff, (&session, began), "HARBOR", ("push", why));
    tokio::pin!(failing);
    let given = holder_given(dir.path(), &mut failing).await;
    let word = word_left(&skiff, "s-harbour").expect("the word is left before any start");
    let held = given_after(&given, "--id").to_owned();
    let mut let_go = LetGo::default();
    let (holder, program) = holds_for_real(&dir.path().join("held"), &held);
    let_go.0.extend([holder, program]);
    tokio::time::timeout(PATIENCE, failing)
        .await
        .expect("it ends once its start is held");
    assert_eq!(
        given[given.len() - 3..],
        ["pi", "--session", "s-harbour"],
        "its holder is given pi's bare resume of it: {given:?}"
    );
    assert_eq!(
        (&word["session"], &word["to"], &word["step"]),
        (&json!("s-harbour"), &json!("tern"), &json!("push")),
        "naming the session, where it went and the step: {word}"
    );
    assert_eq!(
        word["carry"],
        json!(format!("s-harbour:{began}")),
        "and the carry, as its line is kept"
    );
    let scratch = skiff.scratch.clone().expect("it shares a scratch");
    let done =
        fs::read(through::handover(&scratch, QUEST, &skiff.hostname).join("s-harbour.done.json"))
            .expect("its done file stands");
    let done: Value = serde_json::from_slice(&done).expect("a done file");
    assert!(
        word["done"].is_string() && word["done"] == done["at"],
        "and the done file it answers, by the time that file says: {word}"
    );
    let said = said_to(&skiff, "HARBOR");
    let [asked] = said.as_slice() else {
        panic!("it is told once: {said:?}");
    };
    assert_eq!(asked.intent, Some(Intent::Question), "so its turn starts");
    assert_eq!(asked.from, "mycelium@skiff", "by its node");
    for words in [
        "failed at its push step, with nothing started on tern",
        why,
        "You run again here, on skiff, from your log",
        "go on with your work here",
        "Carry again only once what that step says is mended",
    ] {
        assert!(asked.text.contains(words), "{words}: {}", asked.text);
    }
    assert_eq!(
        stands_as(&skiff),
        (json!("failed"), json!("push")),
        "its carry stands failed, at the step"
    );
    assert!(
        !skiff
            .carried_away()
            .expect("its carries read")
            .contains("s-harbour"),
        "and it is no longer away"
    );
}

#[tokio::test]
async fn whoever_ordered_a_carry_that_fails_at_its_share_hears_its_session_runs_here_again() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, session, began) = carried_on(dir.path(), "WCJQSG");
    let why = "tern hasn't said it holds the done file";
    let failing = carry_fails(&skiff, (&session, began), "WCJQSG", ("share", why));
    tokio::pin!(failing);
    let given = holder_given(dir.path(), &mut failing).await;
    let mut let_go = LetGo::default();
    let held = dir.path().join("held");
    let (holder, program) = holds_for_real(&held, given_after(&given, "--id"));
    let_go.0.extend([holder, program]);
    tokio::time::timeout(PATIENCE, failing)
        .await
        .expect("it ends once its start is held");
    let said = said_to(&skiff, "WCJQSG");
    let [told] = said.as_slice() else {
        panic!("its orderer is told once: {said:?}");
    };
    assert_eq!(told.intent, Some(Intent::Finding), "as a finding");
    for words in [
        "failed at its share step",
        why,
        "Nothing was started on tern, so HARBOR runs again here, on skiff, and was asked \
         to go on.",
    ] {
        assert!(told.text.contains(words), "{words}: {}", told.text);
    }
    let asked = said_to(&skiff, "HARBOR");
    assert_eq!(
        asked.iter().map(|one| one.intent).collect::<Vec<_>>(),
        [Some(Intent::Question)],
        "and the session itself is asked to go on, once: {asked:?}"
    );
}

// At its start step a start was asked on the other machine, and its
// answer may be lost: the session may run there, so none starts here.
#[tokio::test]
async fn a_carry_that_fails_at_its_start_starts_nothing_here_and_says_so() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, session, began) = carried_on(dir.path(), "WCJQSG");
    let before = crate::lines::said().len();
    let why = "the link to tern dropped before it answered";
    carry_fails(&skiff, (&session, began), "WCJQSG", ("start", why)).await;
    assert!(
        !dir.path().join("given").exists(),
        "no holder is given anything to start"
    );
    let said = said_to(&skiff, "WCJQSG");
    let [told] = said.as_slice() else {
        panic!("its orderer is told once: {said:?}");
    };
    for words in [
        "failed at its start step",
        why,
        "A start may have been asked on tern by that step, so this machine's node starts \
         nothing again here: `mycelium sessions` shows where each runs.",
    ] {
        assert!(told.text.contains(words), "{words}: {}", told.text);
    }
    assert!(said_to(&skiff, "HARBOR").is_empty(), "nobody else is told");
    assert_eq!(
        word_left(&skiff, "s-harbour"),
        None,
        "and no word is left that would open its log here"
    );
    let logged = crate::lines::said();
    assert!(
        logged[before..].iter().any(|line| line.contains(
            "a carry to tern failed at its start step, by which a start may have been asked \
             there, so this node starts nothing again here"
        )),
        "the log says so with the step: {:?}",
        &logged[before..]
    );
    assert_eq!(
        stands_as(&skiff),
        (json!("failed"), json!("start")),
        "its carry stands failed, at the step"
    );
    assert!(
        skiff
            .carried_away()
            .expect("its carries read")
            .contains("s-harbour"),
        "and it stays away, since it may run on tern"
    );
}

// The harness's join of a carried session holds the window it ran in,
// naming it, for minutes after its carry failed (home, 8 December
// 2026), and on the word gives the window back to the session: the
// node starts no second pi beside it.
#[tokio::test]
async fn a_session_its_own_holder_takes_back_on_the_word_is_started_by_nobody_and_asked_once() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, session, began) = carried_on(dir.path(), "HARBOR");
    let _join = joined(dir.path(), "5e551011");
    let why = "pi-carry failed: the snapshot was refused";
    let failing = carry_fails(&skiff, (&session, began), "HARBOR", ("push", why));
    tokio::pin!(failing);
    // Its holder takes it back once the word stands.
    tokio::time::timeout(PATIENCE, async {
        loop {
            tokio::select! {
                () = &mut failing => panic!("it ended before the word was seen"),
                () = tokio::time::sleep(Duration::from_millis(10)) => {}
            }
            if word_left(&skiff, "s-harbour").is_some() {
                break;
            }
        }
    })
    .await
    .expect("the word is left");
    present(&skiff, "s-harbour", "HARBOR");
    tokio::time::timeout(PATIENCE, failing)
        .await
        .expect("it ends once the session runs here again");
    assert!(
        !dir.path().join("given").exists(),
        "no holder is given a second pi to start"
    );
    let said = said_to(&skiff, "HARBOR");
    assert_eq!(
        said.iter().map(|one| one.intent).collect::<Vec<_>>(),
        [Some(Intent::Question)],
        "it is asked to go on, once: {said:?}"
    );
}

// KP0L6A's bound (77071556): a hold that still names it once the wait
// is over is never started beside, nor tried again.
#[tokio::test]
async fn a_session_a_hold_still_names_is_started_by_nobody_and_its_orderer_hears_which_hold() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, session, began) = carried_on(dir.path(), "WCJQSG");
    let _join = joined(dir.path(), "5e551011");
    let why = "pi-carry failed: the snapshot was refused";
    tokio::time::timeout(
        PATIENCE,
        carry_fails(&skiff, (&session, began), "WCJQSG", ("push", why)),
    )
    .await
    .expect("it ends once its wait is over");
    assert!(
        !dir.path().join("given").exists(),
        "no holder is given anything to start"
    );
    assert!(
        word_left(&skiff, "s-harbour").is_some(),
        "the word is left all the same, for its holder to act on"
    );
    let said = said_to(&skiff, "WCJQSG");
    let [told] = said.as_slice() else {
        panic!("its orderer is told once: {said:?}");
    };
    for words in [
        "Nothing was started on tern, and HARBOR doesn't run again here, on skiff: the hold \
         5e551011 here still names it",
        "so nothing is started; `mycelium holds 5e551011 end` ends that hold.",
    ] {
        assert!(told.text.contains(words), "{words}: {}", told.text);
    }
    assert!(
        said_to(&skiff, "HARBOR").is_empty(),
        "and it is asked nothing"
    );
}

// What the push carried at rest has a done file this carry pushed
// too, one an earlier carry left among them, and the harness would
// refuse its next start here as carried away. One nothing starts from
// any more, or that says no time a word could answer, has none.
#[tokio::test]
async fn every_done_file_a_failed_carry_pushed_has_the_word_left_for_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, session, began) = carried_on(dir.path(), "WCJQSG");
    let scratch = skiff.scratch.clone().expect("it shares a scratch");
    let handover = through::handover(&scratch, QUEST, &skiff.hostname);
    let now = jiff::Timestamp::now();
    let before = began - jiff::SignedDuration::from_hours(2);
    let rest = [
        ("s-rested", Some(now)),
        (QUEST, Some(now)),
        ("s-earlier", Some(before)),
        ("s-started", Some(before)),
        ("s-timeless", None),
    ];
    for (rested, at) in rest {
        let mut done = json!({"session": rested});
        if let Some(at) = at {
            done["at"] = json!(at.to_string());
        }
        fs::write(
            handover.join(format!("{rested}.done.json")),
            done.to_string(),
        )
        .expect("a done file");
    }
    fs::write(handover.join("s-started.started"), "s-started\n").expect("its start is marked");
    let failing = carry_fails(&skiff, (&session, began), "WCJQSG", ("share", "it failed"));
    tokio::pin!(failing);
    let given = holder_given(dir.path(), &mut failing).await;
    let pushed = ["s-harbour", "s-rested", QUEST, "s-earlier"].map(|one| {
        word_left(&skiff, one).map(|word| (word["session"].clone(), word["carry"].clone()))
    });
    let carry = json!(format!("s-harbour:{began}"));
    assert_eq!(
        pushed,
        ["s-harbour", "s-rested", QUEST, "s-earlier"].map(|one| Some((json!(one), carry.clone()))),
        "each this carry pushed, before any start"
    );
    assert_eq!(
        word_left(&skiff, "s-earlier").map(|word| word["done"].clone()),
        Some(json!(before.to_string())),
        "one an earlier carry left is answered by the time its file says"
    );
    assert_eq!(
        ["s-started", "s-timeless"].map(|one| word_left(&skiff, one)),
        [None, None],
        "none for one already started from, nor for one that says no time"
    );
    let mut let_go = LetGo::default();
    let held = dir.path().join("held");
    let (holder, program) = holds_for_real(&held, given_after(&given, "--id"));
    let_go.0.extend([holder, program]);
    tokio::time::timeout(PATIENCE, failing)
        .await
        .expect("it ends once its start is held");
    assert_eq!(
        given[given.len() - 3..],
        ["pi", "--session", "s-harbour"],
        "and only the session it was told is started: {given:?}"
    );
}

// The start that brings a session back is asked as who asked its
// carry was judged while it ran, never as the node: a fenced agent's
// is refused here, where nothing declares how that fence runs a
// command, as that agent's own start would be.
#[tokio::test]
async fn a_session_is_brought_back_only_as_who_asked_its_carry_may_start_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, session, began) = carried_on(dir.path(), "WCJQSG");
    skiff.vouched = Some(Arc::new(Vouched {
        by: By::Agent(crate::declared::Kind::Fence),
        charged: None,
        unfenced: None,
        sprouted_from: None,
    }));
    carry_fails(&skiff, (&session, began), "WCJQSG", ("push", "it failed")).await;
    assert!(
        !dir.path().join("given").exists(),
        "no holder is given anything to start"
    );
    let said = said_to(&skiff, "WCJQSG");
    let [told] = said.as_slice() else {
        panic!("its orderer is told once: {said:?}");
    };
    let words = "Nothing was started on tern, and HARBOR doesn't run again here, on skiff: \
                 this asks as a fenced agent";
    assert!(told.text.contains(words), "{words}: {}", told.text);
    assert!(
        said_to(&skiff, "HARBOR").is_empty(),
        "and its session, closed, is asked nothing"
    );
    assert!(
        word_left(&skiff, "s-harbour").is_some(),
        "the word is left all the same, so its log opens here by hand"
    );
}

// The harness's join starts nothing, since a window's holder would
// start the session outside the fence it ran in (PPXNM0, 8 December
// 2026), so the node's start is the only one and must be no looser.
#[tokio::test]
async fn a_session_comes_back_in_no_looser_a_fence_than_its_carry_was_told_in() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, session, began) = carried_on(dir.path(), "WCJQSG");
    runs_commands(&mut skiff, dir.path());
    declares_agent_fence(&skiff.declared, |_| {});
    assert_eq!(
        back_fence(&skiff, "s-harbour"),
        None,
        "told unfenced, it comes back as its asker's start is judged"
    );
    let told_in = |fence: Value| {
        let mut carry = json!({"at": jiff::Timestamp::now().to_string(), "by": "WCJQSG",
                               "session": "s-harbour", "address": "HARBOR", "quest": QUEST,
                               "from": "skiff", "to": "tern", "why": "again"});
        if !fence.is_null() {
            carry["fence"] = fence;
        }
        ordered::keep(&skiff.carries, &carry).expect("the carry is kept");
    };
    told_in(json!("fence"));
    assert_eq!(
        back_fence(&skiff, "s-harbour"),
        Some(FenceKind::Fence),
        "told fenced, its start declares that fence, though the person asked its carry"
    );
    let failing = carry_fails(&skiff, (&session, began), "WCJQSG", ("push", "it failed"));
    tokio::pin!(failing);
    let given = holder_given(dir.path(), &mut failing).await;
    let mut let_go = LetGo::default();
    let held = dir.path().join("held");
    let (holder, program) = holds_for_real(&held, given_after(&given, "--id"));
    let_go.0.extend([holder, program]);
    tokio::time::timeout(PATIENCE, failing)
        .await
        .expect("it ends once its start is held");
    assert!(
        given_after(&given, "--within").contains("\"PI_SANDBOX=fence\""),
        "so its holder is given it within that fence: {given:?}"
    );
    assert_eq!(
        given[given.len() - 3..],
        ["pi", "--session", "s-harbour"],
        "as pi's bare resume of it: {given:?}"
    );
    told_in(Value::Null);
    assert_eq!(
        back_fence(&skiff, "s-harbour"),
        Some(FenceKind::Strict),
        "and strict where its newest carry kept no fence that can be read"
    );
}
