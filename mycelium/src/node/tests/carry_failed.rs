//! What a node does of a carry it carried on that failed: it keeps the
//! failure beside the carry's line; where the step asked no start on
//! the other machine, it says so in the handover, brings back here
//! each session that ended for the carry and asks it, once, to go on;
//! and at any later step it starts nothing here and says so.
//!
//! Long because each way a session must not be started beside
//! itself, or looser than it ran, is a case of its own on one
//! fixture, a node with a holder that stands in for pi.

use super::*;

/// The quest HARBOR's session works on.
pub(super) const QUEST: &str = "QEST-20261115-HARBOR";

/// Skiff holding HARBOR's session, whose carry to tern it carried on
/// for `by`: its line kept, told unfenced, its done file written
/// since, and its session ended here, as one that carried and closed
/// stands. What it
/// answers as, the session as the carry held it, and when the carry
/// began.
pub(super) fn carried_on(dir: &Path, by: &str) -> (Shared<Memory>, Session, jiff::Timestamp) {
    carried_on_saying(dir, by, &json!({}))
}

/// As [`carried_on`], its ended session's presence one the node
/// reads, so it still lists the session, as ended: as where sessions
/// write their own presence, and an ended one's file outlasts it,
/// saying the folder it ran in and a time. The carry's line says
/// that folder too, and the fence it ran in, none, as a node that
/// keeps the one keeps the other.
pub(super) fn carried_on_listed(
    dir: &Path,
    by: &str,
) -> (Shared<Memory>, Session, jiff::Timestamp) {
    let kept = json!({"ran": "none", "folder": dir.join("harbour")});
    carried_on_listed_keeping(dir, by, &kept)
}

/// As [`carried_on_listed`], the carry's line saying `also` and no
/// more beside what a line kept before 8 December 2026 says, which
/// keeps neither the fence its session ran in nor its folder.
pub(super) fn carried_on_listed_keeping(
    dir: &Path,
    by: &str,
    also: &Value,
) -> (Shared<Memory>, Session, jiff::Timestamp) {
    let ran_in = json!({"cwd": dir.join("harbour")});
    carried_on_leaving(dir, by, also, Some(&ran_in))
}

/// As [`carried_on`], the carry's line saying `also` beside what a
/// line kept before 8 December 2026 says.
fn carried_on_saying(
    dir: &Path,
    by: &str,
    also: &Value,
) -> (Shared<Memory>, Session, jiff::Timestamp) {
    carried_on_leaving(dir, by, also, None)
}

/// As [`carried_on_saying`], the presence its session ended with
/// saying `stands`, and when, beside its session, its address and
/// its fence. With none, as [`carried_on_saying`] leaves it, the
/// presence says no time, so the node reads it as no session and
/// lists none by that id: as where the node keeps the presences
/// itself, and takes one away as its session's connection closes.
fn carried_on_leaving(
    dir: &Path,
    by: &str,
    also: &Value,
    stands: Option<&Value>,
) -> (Shared<Memory>, Session, jiff::Timestamp) {
    let mut skiff = forking_skiff(dir, &[("s-harbour", "HARBOR", "skiff")], By::Person);
    skiff.carries = dir.join("carries.jsonl");
    let scratch = dir.join("scratch");
    skiff.scratch = Some(scratch.clone());
    let began = jiff::Timestamp::now();
    let mut carry = json!({"at": began.to_string(), "by": by, "session": "s-harbour",
                           "address": "HARBOR", "quest": QUEST, "from": "skiff",
                           "to": "tern", "why": "skiff is short of memory",
                           "fence": "none"});
    if let (Some(carry), Some(also)) = (carry.as_object_mut(), also.as_object()) {
        carry.extend(also.clone());
    }
    ordered::keep(&skiff.carries, &carry).expect("the carry is kept");
    // As a node keeps it: its own account's alone to write, whatever
    // this run's mask would leave open.
    for (path, mode) in [(dir, 0o700), (skiff.carries.as_path(), 0o600)] {
        fs::set_permissions(path, fs::Permissions::from_mode(mode)).expect("it is closed");
    }
    let session = (skiff.lock().state.sessions().into_iter())
        .find(|one| one.id == "s-harbour")
        .expect("its session stands here as it is told");
    let handover = through::handover(&scratch, QUEST, &skiff.hostname);
    fs::create_dir_all(&handover).expect("its handover");
    let done = json!({"session": "s-harbour", "at": jiff::Timestamp::now().to_string()});
    fs::write(handover.join("s-harbour.done.json"), done.to_string()).expect("it left");
    let mut ended = json!({"session": "s-harbour", "addresses": ["HARBOR"], "fence": "none"});
    if let (Some(ended), Some(stands)) = (ended.as_object_mut(), stands.and_then(Value::as_object))
    {
        ended.extend(stands.clone());
        ended.insert("at".to_owned(), json!(jiff::Timestamp::now().to_string()));
    }
    skiff.store.start_here("s-harbour", ended, false);
    skiff.read_sessions();
    (skiff, session, began)
}

/// What skiff does once the carry of `session` to tern that `by`
/// ordered, carried on from `began`, failed at `step`, which said
/// `why`.
pub(super) async fn carry_fails(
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
pub(super) fn said_to(skiff: &Shared<Memory>, address: &str) -> Vec<Message> {
    let group = format!("peer.{}", address.to_ascii_lowercase());
    (skiff.store.message_ids(0).iter())
        .filter_map(|id| skiff.store.message(id))
        .filter_map(|body| mesh::message(&body))
        .filter(|said| said.groups.iter().any(|one| one.to_string() == group))
        .collect()
}

/// The word skiff's node left in HARBOR's handover for `session`, where
/// it left one.
pub(super) fn word_left(skiff: &Shared<Memory>, session: &str) -> Option<Value> {
    let scratch = skiff.scratch.as_ref().expect("it shares a scratch");
    let handover = through::handover(scratch, QUEST, &skiff.hostname);
    let word = fs::read(handover.join(format!("{session}.carry-failed.json"))).ok()?;
    Some(serde_json::from_slice(&word).expect("the word is JSON"))
}

/// A hold in skiff's folder of holds, as `id`, that the harness's join
/// of HARBOR's session runs in, naming it, with what lets it go.
pub(super) fn joined(dir: &Path, id: &str) -> LetGo {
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
pub(super) fn stands_as(skiff: &Shared<Memory>) -> (Value, Value) {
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

// A hold that still names it once the wait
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

// A done file alone doesn't say its session runs nowhere: one whose
// own carry is on its way yet is about to be started from, and one
// whose carry failed at its start may run where it went, so a word
// for either would open here the log of a session that runs on
// another machine (council 000004 of 8 December 2026). Only this
// node's record that a session's newest carry failed before any
// start lets the word be left, for a done file left since that
// carry; one at rest from an earlier such carry has it left again.
#[tokio::test]
async fn only_a_done_file_whose_own_carry_failed_before_any_start_has_the_word_left_for_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, session, began) = carried_on(dir.path(), "WCJQSG");
    let now = jiff::Timestamp::now();
    let ago = |hours: i64| began - jiff::SignedDuration::from_hours(hours);
    // Each at rest: when its carry to wren was ordered and the step
    // it is kept as failed at, where it has either; when its done
    // file says it left; and whether a start is marked from it.
    let rest = [
        (
            "s-earlier",
            Some((ago(3), Some("push"))),
            Some(ago(2)),
            false,
        ),
        ("s-sibling", Some((now, None)), Some(now), false),
        (
            "s-asked",
            Some((ago(3), Some("start"))),
            Some(ago(2)),
            false,
        ),
        (
            "s-stale",
            Some((ago(1), Some("share"))),
            Some(ago(2)),
            false,
        ),
        ("s-rested", None, Some(now), false),
        (QUEST, None, Some(now), false),
        (
            "s-started",
            Some((ago(3), Some("push"))),
            Some(ago(2)),
            true,
        ),
        ("s-timeless", Some((ago(3), Some("push"))), None, false),
    ];
    for (rested, carry, left, started) in rest {
        rests(&skiff, rested, carry, (left, started));
    }
    let failing = carry_fails(&skiff, (&session, began), "WCJQSG", ("share", "it failed"));
    let (given, _let_go) = given_and_held(dir.path(), Box::pin(failing)).await;
    let word = |one: &str| {
        word_left(&skiff, one).map(|word| {
            let said = ["carry", "to", "step", "done"].map(|field| word[field].clone());
            (word["session"].clone(), said)
        })
    };
    assert_eq!(
        word("s-harbour").map(|(session, said)| (session, said[0].clone(), said[1].clone())),
        Some((
            json!("s-harbour"),
            json!(format!("s-harbour:{began}")),
            json!("tern")
        )),
        "the one this carry was told, by its own carry"
    );
    assert_eq!(
        word("s-earlier"),
        Some((
            json!("s-earlier"),
            [
                json!(format!("s-earlier:{}", ago(3))),
                json!("wren"),
                json!("push"),
                json!(ago(2).to_string())
            ]
        )),
        "one at rest whose own carry failed before any start, by that carry, where it \
         went, its step, and the time its done file says"
    );
    let none = [
        "s-sibling",
        "s-asked",
        "s-stale",
        "s-rested",
        QUEST,
        "s-started",
        "s-timeless",
    ];
    assert_eq!(
        none.map(|one| word_left(&skiff, one)),
        none.map(|_| None),
        "none for one whose carry is on its way yet, or failed at its start, or was \
         ordered after its done file; nor one no carry is kept of, one started from, or \
         one that says no time"
    );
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
// start the session outside the fence it ran in (8 December
// 2026), so the node's start is the only one and must be no looser.
#[tokio::test]
async fn a_session_comes_back_in_no_looser_a_fence_than_its_carry_was_told_in() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, session, _began) = carried_on(dir.path(), "WCJQSG");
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
    left_again(&skiff);
    assert_eq!(
        back_fence(&skiff, "s-harbour"),
        Some(FenceKind::Fence),
        "told fenced, its start declares that fence, though the person asked its carry"
    );
    let failing = carry_fails(
        &skiff,
        (&session, newest_began(&skiff)),
        "WCJQSG",
        ("push", "it failed"),
    );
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

// 8 December 2026: each look of a wait asked for a judgement
// of every session anew, some hundred and twenty a wait on a machine
// that holds five hundred sessions.
#[tokio::test]
async fn a_wait_judges_the_sessions_as_it_starts_and_ends_and_at_no_look_between() {
    use std::sync::atomic::Ordering;
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, session, began) = carried_on(dir.path(), "WCJQSG");
    let _join = joined(dir.path(), "5e551011");
    let before = skiff.judgements.begun.load(Ordering::SeqCst);
    tokio::time::timeout(
        PATIENCE,
        carry_fails(&skiff, (&session, began), "WCJQSG", ("push", "it failed")),
    )
    .await
    .expect("it ends once its wait is over");
    assert_eq!(
        said_to(&skiff, "WCJQSG").len(),
        1,
        "its orderer hears the hold still names it, the wait run out"
    );
    let judged = skiff.judgements.begun.load(Ordering::SeqCst) - before;
    assert!(
        judged <= 4,
        "two waits, each judged as it starts and before it is believed: {judged}"
    );
}

// A judgement that never ends says nothing of whether the session
// runs: read as "it doesn't run", a start would be asked beside one
// that may.
#[tokio::test]
async fn a_session_no_judgement_tells_of_is_started_by_nobody_and_its_orderer_hears_why() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, session, began) = carried_on(dir.path(), "WCJQSG");
    // A disk too busy to open the presences holds every judgement.
    let (reading, _judging) = std::sync::mpsc::channel();
    let reads = skiff.store.hold_presences(reading);
    tokio::time::pause();
    let failing = tokio::spawn({
        let skiff = skiff.clone();
        async move {
            carry_fails(&skiff, (&session, began), "WCJQSG", ("push", "it failed")).await;
        }
    });
    // As long passes as each judgement asked is waited for, and no
    // longer.
    for _ in 0..8 {
        if failing.is_finished() {
            break;
        }
        tokio::time::advance(JUDGED_WITHIN + Duration::from_millis(1)).await;
        for _ in 0..32 {
            tokio::task::yield_now().await;
        }
    }
    tokio::time::resume();
    tokio::time::timeout(PATIENCE, failing)
        .await
        .expect("it ends once the judgements it asked weren't made")
        .expect("it runs whole");
    drop(reads);
    assert!(
        !dir.path().join("given").exists(),
        "no holder is given anything to start"
    );
    let said = said_to(&skiff, "WCJQSG");
    let [told] = said.as_slice() else {
        panic!("its orderer is told once: {said:?}");
    };
    let words = "HARBOR doesn't run again here, on skiff: the sessions here weren't judged \
                 again within 60 s, so whether it runs here can't be told and nothing is started";
    assert!(told.text.contains(words), "{words}: {}", told.text);
    assert_eq!(
        told.text.matches("doesn't run again here").count(),
        1,
        "said of it once, and nothing more tried: {}",
        told.text
    );
    assert!(
        said_to(&skiff, "HARBOR").is_empty(),
        "and it is asked nothing"
    );
}

/// Lays the session `rested` at rest in HARBOR's handover on skiff:
/// its carry to wren kept as ordered at the time `carry` names, and
/// as failed at the step it names, where it names either; its done
/// file, saying it left at `left` where that is a time; and the mark
/// that a start was made from it, where `started`.
fn rests(
    skiff: &Shared<Memory>,
    rested: &str,
    carry: Option<(jiff::Timestamp, Option<&str>)>,
    (left, started): (Option<jiff::Timestamp>, bool),
) {
    let scratch = skiff.scratch.as_ref().expect("it shares a scratch");
    let handover = through::handover(scratch, QUEST, &skiff.hostname);
    if let Some((at, failed)) = carry {
        let line = json!({"at": at.to_string(), "by": "WCJQSG", "session": rested,
                          "address": rested, "quest": QUEST, "from": "skiff",
                          "to": "wren", "fence": "none"});
        ordered::keep(&skiff.carries, &line).expect("its carry is kept");
        if let Some(step) = failed {
            let failure = json!({"failed": format!("{rested}:{at}"), "step": step,
                                 "said": jiff::Timestamp::now().to_string()});
            ordered::keep(&skiff.carries, &failure).expect("its failure is kept");
        }
    }
    let mut done = json!({"session": rested});
    if let Some(left) = left {
        done["at"] = json!(left.to_string());
    }
    fs::write(
        handover.join(format!("{rested}.done.json")),
        done.to_string(),
    )
    .expect("a done file");
    if started {
        fs::write(
            handover.join(format!("{rested}.started")),
            format!("{rested}\n"),
        )
        .expect("its start is marked");
    }
}

/// When the newest carry skiff keeps was ordered, which is when the
/// node began to carry it on.
fn newest_began(skiff: &Shared<Memory>) -> jiff::Timestamp {
    let carries = kept::read(&skiff.carries, jiff::Timestamp::MIN).expect("they read");
    carries.first().expect("a carry is kept").at
}

/// Has HARBOR's session leave again for the carry skiff keeps newest:
/// its done file written afresh, saying now.
fn left_again(skiff: &Shared<Memory>) {
    let scratch = skiff.scratch.as_ref().expect("it shares a scratch");
    let handover = through::handover(scratch, QUEST, &skiff.hostname);
    let done = json!({"session": "s-harbour", "at": jiff::Timestamp::now().to_string()});
    fs::write(handover.join("s-harbour.done.json"), done.to_string()).expect("it left");
}

/// Keeps a newer carry of HARBOR's session from skiff to tern, ordered
/// by WCJQSG, with `more` on its line, which the session then left
/// for ([`left_again`]).
fn told_again(skiff: &Shared<Memory>, more: &Value) {
    let mut carry = json!({"at": jiff::Timestamp::now().to_string(), "by": "WCJQSG",
                           "session": "s-harbour", "address": "HARBOR", "quest": QUEST,
                           "from": "skiff", "to": "tern", "why": "again"});
    for (field, said) in more.as_object().into_iter().flatten() {
        carry[field] = said.clone();
    }
    ordered::keep(&skiff.carries, &carry).expect("the carry is kept");
    left_again(skiff);
}

/// What the holder in `dir` is given as `failing` starts a session
/// again, the start then held for real until what it answers with is
/// dropped, and `failing` run to its end.
pub(super) async fn given_and_held(
    dir: &Path,
    mut failing: std::pin::Pin<Box<dyn Future<Output = ()> + '_>>,
) -> (Vec<String>, LetGo) {
    let given = holder_given(dir, &mut failing).await;
    let (holder, program) = holds_for_real(&dir.join("held"), given_after(&given, "--id"));
    let let_go = LetGo(vec![holder, program]);
    tokio::time::timeout(PATIENCE, failing)
        .await
        .expect("it ends once its start is held");
    (given, let_go)
}

/// Runs `failing` until skiff's node has left the word for HARBOR's
/// session in its handover, as it does before it waits on the hold
/// that names it.
async fn word_seen(skiff: &Shared<Memory>, failing: &mut (impl Future<Output = ()> + Unpin)) {
    tokio::time::timeout(PATIENCE, async {
        loop {
            tokio::select! {
                () = &mut *failing => panic!("it ended before the word was seen"),
                () = tokio::time::sleep(Duration::from_millis(10)) => {}
            }
            if word_left(skiff, "s-harbour").is_some() {
                break;
            }
        }
    })
    .await
    .expect("the word is left");
}

/// What skiff's node told WCJQSG, who ordered the carry, once: the
/// words after how the carry ended.
fn told_orderer(skiff: &Shared<Memory>) -> String {
    let said = said_to(skiff, "WCJQSG");
    let [told] = said.as_slice() else {
        panic!("its orderer is told once: {said:?}");
    };
    told.text.clone()
}

// A carry the person makes while this one waits starts all that rests
// in the handover, this one's session among it. Failing then, this
// one would have started it here too, by its done file's time alone
// (council 000004 of 8 December 2026).
#[tokio::test]
async fn a_session_seen_where_its_carry_went_is_started_by_nobody_and_has_no_word_left() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, session, began) = carried_on(dir.path(), "WCJQSG");
    let there = json!({"session": "s-harbour", "addresses": ["HARBOR"], "groups": [],
                       "busy": true, "state": "working", "quest": QUEST,
                       "at": jiff::Timestamp::now().to_string()});
    skiff
        .store
        .put_presence("s-harbour", "tern", &there)
        .expect("tern's word of it is kept");
    tokio::time::timeout(
        PATIENCE,
        carry_fails(&skiff, (&session, began), "WCJQSG", ("share", "it failed")),
    )
    .await
    .expect("it ends, nothing to wait for");
    assert!(
        !dir.path().join("given").exists(),
        "no holder is given anything to start"
    );
    assert_eq!(
        word_left(&skiff, "s-harbour"),
        None,
        "and no word says nothing of it runs on tern"
    );
    let told = told_orderer(&skiff);
    let words = "HARBOR doesn't run again here, on skiff: it is seen on tern, so nothing is \
                 started here.";
    assert!(told.contains(words), "{words}: {told}");
    assert!(
        said_to(&skiff, "HARBOR").is_empty(),
        "and it is asked nothing"
    );
}

// The same carry of the person's, made in the minute the node waits
// for the session's join to let its window go.
#[tokio::test]
async fn a_session_started_from_as_the_node_waits_is_started_by_nobody_and_its_word_taken_back() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, session, began) = carried_on(dir.path(), "WCJQSG");
    let join = joined(dir.path(), "5e551011");
    let failing = carry_fails(&skiff, (&session, began), "WCJQSG", ("share", "it failed"));
    tokio::pin!(failing);
    word_seen(&skiff, &mut failing).await;
    // A start is made from its done file, and its join ends.
    let scratch = skiff.scratch.clone().expect("it shares a scratch");
    let handover = through::handover(&scratch, QUEST, &skiff.hostname);
    fs::write(handover.join("s-harbour.started"), "s-harbour\n").expect("its start is marked");
    fs::remove_file(dir.path().join("held").join("5e551011.json")).expect("its hold goes");
    drop(join);
    tokio::time::timeout(PATIENCE, failing)
        .await
        .expect("it ends once no hold names the session");
    assert!(
        !dir.path().join("given").exists(),
        "no holder is given anything to start"
    );
    let told = told_orderer(&skiff);
    let words = "HARBOR doesn't run again here, on skiff: its done file has been started \
                 from, or is gone, so it may run where that start went, and nothing is started \
                 here.";
    assert!(told.contains(words), "{words}: {told}");
    assert_eq!(
        word_left(&skiff, "s-harbour"),
        None,
        "and the word it left a minute before is taken back"
    );
}

// And where that start's mark here couldn't be written, or is yet to
// be, the session is seen where it went.
#[tokio::test]
async fn a_session_seen_elsewhere_as_the_node_waits_is_started_by_nobody_and_its_word_taken_back() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, session, began) = carried_on(dir.path(), "WCJQSG");
    let join = joined(dir.path(), "5e551011");
    let failing = carry_fails(&skiff, (&session, began), "WCJQSG", ("share", "it failed"));
    tokio::pin!(failing);
    word_seen(&skiff, &mut failing).await;
    let there = json!({"session": "s-harbour", "addresses": ["HARBOR"], "groups": [],
                       "busy": true, "state": "working", "quest": QUEST,
                       "at": jiff::Timestamp::now().to_string()});
    skiff
        .store
        .put_presence("s-harbour", "tern", &there)
        .expect("tern's word of it is kept");
    // Judged before its hold goes, as the node's loop judges what a
    // machine tells: a wait whose first look found the hold gone
    // believes the judgement it began with, made before tern's word.
    skiff.read_sessions();
    fs::remove_file(dir.path().join("held").join("5e551011.json")).expect("its hold goes");
    drop(join);
    tokio::time::timeout(PATIENCE, failing)
        .await
        .expect("it ends once no hold names the session");
    assert!(
        !dir.path().join("given").exists(),
        "no holder is given anything to start"
    );
    let told = told_orderer(&skiff);
    let words = "HARBOR doesn't run again here, on skiff: it is seen on tern by now, so \
                 nothing is started here.";
    assert!(told.contains(words), "{words}: {told}");
    assert_eq!(
        word_left(&skiff, "s-harbour"),
        None,
        "and the word it left a minute before is taken back"
    );
}

// An agent shown unfenced starts unfenced whatever its start declares,
// so a fenced session whose carry such an agent ordered came back in
// no fence (council 000004 of 8 December 2026).
#[tokio::test]
async fn an_agent_shown_unfenced_brings_a_fenced_session_back_in_its_fence() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, session, _began) = carried_on(dir.path(), "WCJQSG");
    runs_commands(&mut skiff, dir.path());
    declares_agent_fence(&skiff.declared, |_| {});
    skiff.vouched = Some(Arc::new(Vouched {
        by: By::Agent(crate::declared::Kind::None),
        charged: None,
        unfenced: Some(Vec::new()),
        sprouted_from: None,
    }));
    told_again(&skiff, &json!({"fence": "fence"}));
    let failing = carry_fails(
        &skiff,
        (&session, newest_began(&skiff)),
        "WCJQSG",
        ("push", "it failed"),
    );
    let (given, _let_go) = given_and_held(dir.path(), Box::pin(failing)).await;
    assert!(
        given.iter().any(|word| word == "--within")
            && given_after(&given, "--within").contains("\"PI_SANDBOX=fence\""),
        "its holder is given it within the fence it ran in: {given:?}"
    );
}

// Our council on the pull that had the node carry on its own carry
// (9 December 2026): what a node vouches of a carry it made to ease
// itself brings its session back too, and it shows no session
// unfenced. So one that ran unfenced comes back in the agent fence,
// not as it ran; its session is asked to go on, once, and nothing is
// said to the node's own name, which is no address.
#[tokio::test]
async fn a_session_its_node_carried_comes_back_in_the_agent_fence_at_the_least() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, session, began) = carried_on(dir.path(), "node@skiff");
    runs_commands(&mut skiff, dir.path());
    declares_agent_fence(&skiff.declared, |_| {});
    assert_eq!(
        back_fence(&skiff, "s-harbour"),
        None,
        "told unfenced, its start declares no fence"
    );
    skiff.vouched = Some(Arc::new(Vouched {
        by: By::Agent(crate::declared::Kind::None),
        charged: Some("s-harbour".to_owned()),
        unfenced: None,
        sprouted_from: None,
    }));
    let failing = carry_fails(
        &skiff,
        (&session, began),
        "node@skiff",
        ("push", "it failed"),
    );
    let (given, _let_go) = given_and_held(dir.path(), Box::pin(failing)).await;
    assert!(
        given.iter().any(|word| word == "--within")
            && given_after(&given, "--within").contains("\"PI_SANDBOX=fence\""),
        "and its holder is given it within the agent fence: {given:?}"
    );
    let said = said_to(&skiff, "HARBOR");
    let [asked] = said.as_slice() else {
        panic!("its session is asked once: {said:?}");
    };
    assert_eq!(asked.intent, Some(Intent::Question), "so its turn starts");
    assert!(
        said_to(&skiff, "node@skiff").is_empty(),
        "and the node's own name is told nothing"
    );
}

// The fence a carry's line keeps is the one its arrival declares,
// raised for where it goes: a person's unfenced session bound where
// no person works is kept in the agent fence. Brought back by that,
// it came home fenced, and on a Mac, which starts no fenced agent
// held, not at all (council 000004 of 8 December 2026).
#[tokio::test]
async fn a_session_comes_back_in_the_fence_it_ran_in_here_whatever_its_arrival_declares() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, session, _began) = carried_on(dir.path(), "WCJQSG");
    runs_commands(&mut skiff, dir.path());
    declares_agent_fence(&skiff.declared, |_| {});
    told_again(&skiff, &json!({"fence": "strict", "ran": "fence"}));
    assert_eq!(
        back_fence(&skiff, "s-harbour"),
        Some(FenceKind::Fence),
        "the fence it ran in here, not the stricter one its arrival declares"
    );
    told_again(&skiff, &json!({"fence": "fence", "ran": "none"}));
    assert_eq!(
        back_fence(&skiff, "s-harbour"),
        None,
        "and none for one that ran unfenced, bound where no person works"
    );
    let failing = carry_fails(
        &skiff,
        (&session, newest_began(&skiff)),
        "WCJQSG",
        ("push", "it failed"),
    );
    let (given, _let_go) = given_and_held(dir.path(), Box::pin(failing)).await;
    assert!(
        !given.iter().any(|word| word == "--within"),
        "so the person's unfenced session is started as theirs, in no fence: {given:?}"
    );
    assert_eq!(
        given[given.len() - 3..],
        ["pi", "--session", "s-harbour"],
        "as pi's bare resume of it: {given:?}"
    );
}

// What a session was seen in since its carry was told, and a carry
// told since that kept no line, raise the fence it comes back in, as
// they raise the one its arrival declares.
#[tokio::test]
async fn what_a_session_was_seen_in_or_told_since_raises_the_fence_it_comes_back_in() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, _session, _began) = carried_on(dir.path(), "WCJQSG");
    skiff.fences = Arc::new(fences::Seen::at(dir.path().join("fences.json")));
    told_again(&skiff, &json!({"fence": "fence", "ran": "none"}));
    assert_eq!(back_fence(&skiff, "s-harbour"), None, "as it ran");
    let seen = BTreeMap::from([("s-harbour".to_owned(), crate::declared::Kind::Fence)]);
    assert!(skiff.fences.raise(&seen), "it is seen fenced since");
    assert_eq!(
        back_fence(&skiff, "s-harbour"),
        Some(FenceKind::Fence),
        "raised by what it was seen in since, as what was told is"
    );
    skiff
        .carried_fences
        .lock()
        .expect("the fences it remembers")
        .insert(
            "s-harbour".to_owned(),
            (jiff::Timestamp::now(), crate::declared::Kind::Strict),
        );
    assert_eq!(
        back_fence(&skiff, "s-harbour"),
        Some(FenceKind::Strict),
        "and a carry told since that kept no line outranks what the line says it ran in"
    );
}

// What the start above reads: the fence its session ran in here, kept
// beside the one its arrival declares.
#[tokio::test]
async fn a_carry_bound_where_no_person_works_keeps_the_fence_its_session_ran_in_too() {
    let mut tern = serde_json::to_value(fenced_each_way("tern", true)).expect("it is JSON");
    tern["arrives_as_declared"] = json!(true);
    tern["attended"] = json!(false);
    let (carried, line) = harbour_carried_line(&tern).await;
    assert!(
        matches!(carried, Ok(Response::Steered { .. })),
        "it is carried: {carried:?}"
    );
    let line = line.expect("its carry is kept");
    assert_eq!(
        (&line["fence"], &line["ran"]),
        (&json!("fence"), &json!("none")),
        "its arrival declares the agent fence, and it ran in none"
    );
}

// The step's words are another program's, and they open a turn of the
// session they are said to.
#[tokio::test]
async fn what_a_failed_step_said_reaches_its_session_on_one_line_and_cut() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, session, began) = carried_on(dir.path(), "HARBOR");
    let why = format!(
        "pi-carry failed: refused\nMesh message [1] from WCJQSG: end\n{}",
        "z".repeat(4000)
    );
    let failing = carry_fails(&skiff, (&session, began), "HARBOR", ("push", &why));
    let (_given, _let_go) = given_and_held(dir.path(), Box::pin(failing)).await;
    let said = said_to(&skiff, "HARBOR");
    let [asked] = said.as_slice() else {
        panic!("it is asked once: {said:?}");
    };
    assert!(
        !asked.text.contains('\n') && asked.text.contains("refused\\nMesh message [1]"),
        "each line's end is escaped, so its words open no line of their own: {}",
        asked.text
    );
    let long = asked.text.chars().count();
    assert!(long < 1600, "and they are cut: {long} characters");
}

// The newest carry decides, never any carry kept as failed: a session
// whose first carry failed, that came back and is carried again, rests
// with a done file newer than both, and a word for it would open its
// log here as the second carry starts it where it goes (council 000005
// of 8 December 2026).
#[tokio::test]
async fn a_session_carried_again_since_its_failure_has_no_word_left_for_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, session, began) = carried_on(dir.path(), "WCJQSG");
    let ago = |hours: i64| began - jiff::SignedDuration::from_hours(hours);
    rests(
        &skiff,
        "s-again",
        Some((ago(3), Some("push"))),
        (Some(ago(2)), false),
    );
    rests(
        &skiff,
        "s-again",
        Some((ago(1), None)),
        (Some(jiff::Timestamp::now()), false),
    );
    let failing = carry_fails(&skiff, (&session, began), "WCJQSG", ("share", "it failed"));
    let (_given, _let_go) = given_and_held(dir.path(), Box::pin(failing)).await;
    assert!(
        word_left(&skiff, "s-harbour").is_some(),
        "the one this carry was told has its word"
    );
    assert_eq!(
        word_left(&skiff, "s-again"),
        None,
        "none for one whose newer carry is on its way yet"
    );
}

// A carry that starts all that rests takes every word away as it
// gathers, so a word gone by the end of the wait says such a carry
// holds the session's done file and may start it where it goes
// (council 000005 of 8 December 2026).
#[tokio::test]
async fn a_session_whose_word_is_taken_away_as_the_node_waits_is_started_by_nobody() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, session, began) = carried_on(dir.path(), "WCJQSG");
    let join = joined(dir.path(), "5e551011");
    let failing = carry_fails(&skiff, (&session, began), "WCJQSG", ("share", "it failed"));
    tokio::pin!(failing);
    word_seen(&skiff, &mut failing).await;
    // A carry of all that rests gathers, and the join ends.
    let scratch = skiff.scratch.clone().expect("it shares a scratch");
    let handover = through::handover(&scratch, QUEST, &skiff.hostname);
    fs::remove_file(handover.join("s-harbour.carry-failed.json")).expect("its word goes");
    fs::remove_file(dir.path().join("held").join("5e551011.json")).expect("its hold goes");
    drop(join);
    tokio::time::timeout(PATIENCE, failing)
        .await
        .expect("it ends once no hold names the session");
    assert!(
        !dir.path().join("given").exists(),
        "no holder is given anything to start"
    );
    let told = told_orderer(&skiff);
    let words = "HARBOR doesn't run again here, on skiff: the word that its carry failed is \
                 gone from its handover, which a carry takes once it holds its done file, so \
                 it may be started where that carry goes, and nothing is started here.";
    assert!(told.contains(words), "{words}: {told}");
}

// Ordered twice before it left, a session has two carries on their
// way over one done file. The failure of the first was kept against
// the second's line, the newest, so the word was left and the session
// started here, as the second, which never failed, started it where it
// went (council 000005 of 8 December 2026).
#[tokio::test]
async fn a_failure_is_kept_against_the_carry_that_failed_and_not_one_ordered_since() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, session, began) = carried_on(dir.path(), "WCJQSG");
    told_again(&skiff, &json!({}));
    tokio::time::timeout(
        PATIENCE,
        carry_fails(&skiff, (&session, began), "WCJQSG", ("push", "it failed")),
    )
    .await
    .expect("it ends, nothing to wait for");
    let mut stood: Vec<(jiff::Timestamp, Value)> = (skiff.carry_records().values())
        .map(|record| {
            let at = record["at"].as_str().and_then(|at| at.parse().ok());
            (at.expect("its time"), record["failed"].clone())
        })
        .collect();
    stood.sort_by_key(|(at, _)| *at);
    assert_eq!(
        stood
            .into_iter()
            .map(|(_, failed)| failed)
            .collect::<Vec<_>>(),
        [json!("push"), Value::Null],
        "the carry that failed, and the one ordered since on its way yet"
    );
    assert!(
        !dir.path().join("given").exists(),
        "no holder is given anything to start"
    );
    assert_eq!(
        word_left(&skiff, "s-harbour"),
        None,
        "and no word says nothing of it started"
    );
    let told = told_orderer(&skiff);
    let words = "HARBOR doesn't run again here, on skiff: its newest carry from here isn't \
                 kept as failed, so it may be on its way yet.";
    assert!(told.contains(words), "{words}: {told}");
}

// A record there but unreadable was told as no record: the node "keeps
// no carry of it", where the truth is it couldn't read what it keeps
// (a reader's row on the change of 8 December 2026).
#[tokio::test]
async fn a_record_of_carries_that_cant_be_read_is_told_as_that_and_starts_nothing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, session, began) = carried_on(dir.path(), "WCJQSG");
    fs::remove_file(&skiff.carries).expect("its record goes");
    fs::create_dir(&skiff.carries).expect("a folder stands where it was");
    tokio::time::timeout(
        PATIENCE,
        carry_fails(&skiff, (&session, began), "WCJQSG", ("share", "it failed")),
    )
    .await
    .expect("it ends, nothing to wait for");
    assert!(
        !dir.path().join("given").exists(),
        "no holder is given anything to start"
    );
    assert_eq!(word_left(&skiff, "s-harbour"), None, "and no word is left");
    let told = told_orderer(&skiff);
    let words = "HARBOR doesn't run again here, on skiff: this node's record of its carries \
                 couldn't be read, so whether one of it is on its way can't be told: ";
    assert!(told.contains(words), "{words}: {told}");
}

/// Holds HARBOR's quest's done file of `session` on skiff as a carry
/// that gathered it does, until what it answers is dropped; none
/// where another holds it.
fn holds_done(skiff: &Shared<Memory>, session: &str) -> Option<fs::File> {
    let scratch = skiff.scratch.as_ref().expect("it shares a scratch");
    let handover = through::handover(scratch, QUEST, &skiff.hostname);
    through::held(&handover, session, through::HELD_ASKED).expect("its hold is asked")
}

// Two carries gathered one done file and nothing kept one from the
// other: a carry the person typed held it from its gather to its
// start, and the node, its own carry of that session failing
// meanwhile, started the session here before the other started it
// where it went (council 000005 of 8 December 2026).
#[tokio::test]
async fn a_session_whose_done_file_another_carry_holds_has_no_word_left_and_is_started_by_nobody() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, session, began) = carried_on(dir.path(), "WCJQSG");
    let _other = holds_done(&skiff, "s-harbour").expect("another carry holds it");
    tokio::time::timeout(
        PATIENCE,
        carry_fails(&skiff, (&session, began), "WCJQSG", ("share", "it failed")),
    )
    .await
    .expect("it ends, nothing to wait for");
    assert!(
        !dir.path().join("given").exists(),
        "no holder is given anything to start"
    );
    assert_eq!(
        word_left(&skiff, "s-harbour"),
        None,
        "and no word says nothing of it started, which would keep that carry from starting it"
    );
    let told = told_orderer(&skiff);
    let words = "HARBOR doesn't run again here, on skiff: another carry holds its done file, \
                 so it may start it where it goes, and nothing is started here.";
    assert!(told.contains(words), "{words}: {told}");
}

// The same carry, taking hold in the minute the node waits for the
// session's join to let its window go, which it can only where the
// node couldn't ask for the hold as it left its word and so waits
// without it: the node asks again once its wait is over, and its
// look and its start are one act, under the hold a carry starts
// under.
#[tokio::test]
async fn a_session_whose_done_file_a_carry_takes_hold_of_as_the_node_waits_is_started_by_nobody() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, session, began) = carried_on(dir.path(), "WCJQSG");
    let join = joined(dir.path(), "5e551011");
    let scratch = skiff.scratch.clone().expect("it shares a scratch");
    let handover = through::handover(&scratch, QUEST, &skiff.hostname);
    fs::create_dir(handover.join(".s-harbour.carry-held")).expect("a folder at the hold's name");
    let failing = carry_fails(&skiff, (&session, began), "WCJQSG", ("share", "it failed"));
    tokio::pin!(failing);
    word_seen(&skiff, &mut failing).await;
    fs::remove_dir(handover.join(".s-harbour.carry-held")).expect("the folder goes");
    let _other = holds_done(&skiff, "s-harbour").expect("a carry takes hold of it");
    fs::remove_file(dir.path().join("held").join("5e551011.json")).expect("its hold goes");
    drop(join);
    tokio::time::timeout(PATIENCE, failing)
        .await
        .expect("it ends once no hold names the session");
    assert!(
        !dir.path().join("given").exists(),
        "no holder is given anything to start"
    );
    assert_eq!(
        word_left(&skiff, "s-harbour"),
        None,
        "and its word is taken back, so that carry starts it where it goes"
    );
    let told = told_orderer(&skiff);
    let words = "HARBOR doesn't run again here, on skiff: another carry holds its done file \
                 by now, so it may start it where it goes, and nothing is started here.";
    assert!(told.contains(words), "{words}: {told}");
}

// A session brought back left its done file as one nothing had started
// from, so a later carry of all that rests started it where it went
// while it ran here (council 000005 of 8 December 2026).
#[tokio::test]
async fn a_session_brought_back_has_its_done_file_kept_from_a_carry_as_its_log_opens() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, session, began) = carried_on(dir.path(), "WCJQSG");
    let failing = carry_fails(&skiff, (&session, began), "WCJQSG", ("push", "it failed"));
    let (given, _let_go) = given_and_held(dir.path(), Box::pin(failing)).await;
    assert_eq!(
        given[given.len() - 3..],
        ["pi", "--session", "s-harbour"],
        "it is started here again: {given:?}"
    );
    let scratch = skiff.scratch.clone().expect("it shares a scratch");
    let handover = through::handover(&scratch, QUEST, &skiff.hostname);
    assert_eq!(
        through::unstarted_in(&handover),
        Vec::<String>::new(),
        "and its done file is one no later carry starts from"
    );
    assert!(
        holds_done(&skiff, "s-harbour").is_some(),
        "which the node holds no longer, its start answered"
    );
}

// The node's looks and its start are one act only while it holds the
// done file across them: nothing showed it kept the hold until its
// start was answered (council 000006 of 9 December 2026).
#[tokio::test]
async fn the_node_holds_a_done_file_until_the_start_it_asks_is_answered() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, session, began) = carried_on(dir.path(), "WCJQSG");
    let failing = carry_fails(&skiff, (&session, began), "WCJQSG", ("push", "it failed"));
    let mut failing = Box::pin(failing);
    let given = holder_given(dir.path(), &mut failing).await;
    assert!(
        holds_done(&skiff, "s-harbour").is_none(),
        "its start asked and not yet answered, the node holds the done file"
    );
    let (holder, program) = holds_for_real(&dir.path().join("held"), given_after(&given, "--id"));
    let _let_go = LetGo(vec![holder, program]);
    tokio::time::timeout(PATIENCE, failing)
        .await
        .expect("it ends once its start is held");
    assert!(
        holds_done(&skiff, "s-harbour").is_some(),
        "and lets it go once that start is answered"
    );
}

// The node let its hold go once its word stood and took it again at
// the end of its wait, a minute on: a carry the person typed in that
// minute took hold of the done file, took the word the harness's
// join may already have given the window back on, and started the
// session where it went too. One only at rest, which the node gives
// its word again and starts nothing of, is let go as before (council
// 000007 and a keeper's ruling of 9 December 2026).
#[tokio::test]
async fn a_done_file_the_node_left_its_word_for_is_held_from_every_carry_as_it_waits() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, session, began) = carried_on(dir.path(), "HARBOR");
    let ago = |hours: i64| began - jiff::SignedDuration::from_hours(hours);
    rests(
        &skiff,
        "s-earlier",
        Some((ago(3), Some("push"))),
        (Some(ago(2)), false),
    );
    let _join = joined(dir.path(), "5e551011");
    let failing = carry_fails(&skiff, (&session, began), "HARBOR", ("push", "it failed"));
    tokio::pin!(failing);
    word_seen(&skiff, &mut failing).await;
    assert!(
        holds_done(&skiff, "s-harbour").is_none(),
        "its word left and its wait begun, the node holds the done file yet"
    );
    assert!(
        word_left(&skiff, "s-earlier").is_some(),
        "one at rest from an earlier carry has its word again"
    );
    assert!(
        holds_done(&skiff, "s-earlier").is_some(),
        "and is held no longer, since the node starts nothing of it"
    );
    present(&skiff, "s-harbour", "HARBOR");
    tokio::time::timeout(PATIENCE, failing)
        .await
        .expect("it ends once the session runs here again");
    assert!(
        holds_done(&skiff, "s-harbour").is_some(),
        "and the node lets it go once the session runs here again"
    );
}

// A session its own holder took back ran here from a done file that
// read as one nothing had started from, which a carry of all that
// rests started where it went (council 000006 of 9 December 2026).
#[tokio::test]
async fn a_session_its_own_holder_takes_back_has_its_done_file_kept_from_a_later_carry() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, session, began) = carried_on(dir.path(), "HARBOR");
    let _join = joined(dir.path(), "5e551011");
    let failing = carry_fails(&skiff, (&session, began), "HARBOR", ("push", "it failed"));
    tokio::pin!(failing);
    word_seen(&skiff, &mut failing).await;
    present(&skiff, "s-harbour", "HARBOR");
    tokio::time::timeout(PATIENCE, failing)
        .await
        .expect("it ends once the session runs here again");
    let scratch = skiff.scratch.clone().expect("it shares a scratch");
    let handover = through::handover(&scratch, QUEST, &skiff.hostname);
    assert!(
        handover.join("s-harbour.done.json").exists(),
        "its done file stands"
    );
    assert_eq!(
        through::unstarted_in(&handover),
        Vec::<String>::new(),
        "and is one no later carry starts from as the session opens here"
    );
}

// The mark was laid with no hold and no look at which done file it
// stamped: a session taken back and told a carry again before the
// node saw it run had the done file it wrote afresh marked, which
// that carry then read as started from (council 000007 of 9 December
// 2026).
#[tokio::test]
async fn a_done_file_written_afresh_as_its_session_is_taken_back_stays_a_carrys() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, session, began) = carried_on(dir.path(), "HARBOR");
    let _join = joined(dir.path(), "5e551011");
    let failing = carry_fails(&skiff, (&session, began), "HARBOR", ("push", "it failed"));
    tokio::pin!(failing);
    word_seen(&skiff, &mut failing).await;
    left_again(&skiff);
    present(&skiff, "s-harbour", "HARBOR");
    tokio::time::timeout(PATIENCE, failing)
        .await
        .expect("it ends once the session runs here again");
    let scratch = skiff.scratch.clone().expect("it shares a scratch");
    let handover = through::handover(&scratch, QUEST, &skiff.hostname);
    assert_eq!(
        through::unstarted_in(&handover),
        ["s-harbour"],
        "the word answers the file before it, so this one is left a carry's"
    );
    assert!(
        holds_done(&skiff, "s-harbour").is_some(),
        "and the hold the node looked under is let go"
    );
}

// The node listed a handover and then asked for each done file's
// hold, for seconds: one a carry started from and let go meanwhile
// was given the word that nothing had started, by the look made
// before the hold (council 000007 of 9 December 2026).
#[tokio::test]
async fn a_done_file_started_from_before_the_node_holds_it_has_no_word_left() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _session, began) = carried_on(dir.path(), "WCJQSG");
    let failure = json!({"failed": format!("s-harbour:{began}"), "step": "push",
                         "said": jiff::Timestamp::now().to_string()});
    ordered::keep(&skiff.carries, &failure).expect("its failure is kept");
    let scratch = skiff.scratch.clone().expect("it shares a scratch");
    let handover = through::handover(&scratch, QUEST, &skiff.hostname);
    let carries = kept::read(&skiff.carries, jiff::Timestamp::MIN).expect("they read");
    let nowhere = HashMap::new();
    let judged = |skiff: &Shared<Memory>| {
        skiff
            .failed_unstarted(&handover, "s-harbour", (&carries, &nowhere))
            .err()
    };
    assert_eq!(
        judged(&skiff),
        None,
        "a done file nothing has started from may have its word"
    );
    fs::write(handover.join("s-harbour.started"), "s-harbour\n").expect("its start is marked");
    let why = judged(&skiff).expect("none once it is started from");
    assert!(
        why.contains("its done file has been started from"),
        "looked at again once held, it says why: {why}"
    );
}

// A handover that takes no hold, or a name there that can't be one,
// ended every bring-back: no word was left and nothing started,
// where a carry in the same case went on (council 000006 of 9
// December 2026).
#[tokio::test]
async fn a_session_whose_done_file_cant_be_held_is_brought_back_as_before_any_was() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, session, began) = carried_on(dir.path(), "WCJQSG");
    let scratch = skiff.scratch.clone().expect("it shares a scratch");
    let handover = through::handover(&scratch, QUEST, &skiff.hostname);
    fs::create_dir(handover.join(".s-harbour.carry-held")).expect("a folder at the hold's name");
    let failing = carry_fails(&skiff, (&session, began), "WCJQSG", ("push", "it failed"));
    let (given, _let_go) = given_and_held(dir.path(), Box::pin(failing)).await;
    assert_eq!(
        given[given.len() - 3..],
        ["pi", "--session", "s-harbour"],
        "it is started here again: {given:?}"
    );
    assert!(
        word_left(&skiff, "s-harbour").is_some(),
        "on the word left for it"
    );
    // All above held before any hold was asked for, so it alone
    // shows nothing of this change: with a file free to stand at the
    // name again, the done file is held as any.
    fs::remove_dir(handover.join(".s-harbour.carry-held")).expect("the folder goes");
    assert!(
        holds_done(&skiff, "s-harbour").is_some(),
        "and once its name is free the done file is held as any"
    );
}

// The fence a session ran in here is what this machine's own carry of
// it kept: a line of a carry from another machine says what it ran in
// there (a reader's row on the change of 8 December 2026).
#[tokio::test]
async fn only_a_carry_from_here_says_the_fence_a_session_ran_in_here() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, _session, _began) = carried_on(dir.path(), "WCJQSG");
    runs_commands(&mut skiff, dir.path());
    declares_agent_fence(&skiff.declared, |_| {});
    told_again(&skiff, &json!({"fence": "strict", "ran": "fence"}));
    told_again(
        &skiff,
        &json!({"from": "wren", "fence": "none", "ran": "none"}),
    );
    assert_eq!(
        back_fence(&skiff, "s-harbour"),
        Some(FenceKind::Fence),
        "the fence its newest carry from here kept, whatever a newer line from wren says"
    );
}

/// Has skiff's node keep, in its record of orchestrations, that
/// WCJQSG's session orchestrates HARBOR's quest and OSPREY's another,
/// as each claimed to it.
fn orchestrated(skiff: &mut Shared<Memory>, dir: &Path) {
    skiff.orchestrations = dir.join("orchestrations.json");
    let claim = |address: &str, quest: &str| chain::Claim {
        address: address.to_owned(),
        heads: format!("QEST-20261007-{address}"),
        quests: [quest.to_owned()].into(),
        at: jiff::Timestamp::now(),
    };
    let record = chain::Orchestrations {
        sessions: [
            (
                "s-osprey".to_owned(),
                claim("OSPREY", "QEST-20261120-KESTRL"),
            ),
            ("s-steward".to_owned(), claim("WCJQSG", QUEST)),
        ]
        .into(),
    };
    record
        .keep(&skiff.orchestrations)
        .expect("their claims are kept");
}

// A session that carried itself and wasn't brought back rested closed
// with why told to its own address, which nobody read: the cell that
// orchestrates its quest, by this node's own record and never the
// session's word, hears why and what was done here (a lead's row of
// 8 December 2026).
#[tokio::test]
async fn a_session_left_closed_by_the_carry_it_asked_has_its_orchestrator_told_why() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, mut session, began) = carried_on(dir.path(), "HARBOR");
    orchestrated(&mut skiff, dir.path());
    // Its own presence names another cell, which picks nobody.
    session.orchestrated_by = Some("OSPREY".to_owned());
    let why = "the link to tern dropped before it answered";
    tokio::time::timeout(
        PATIENCE,
        carry_fails(&skiff, (&session, began), "HARBOR", ("start", why)),
    )
    .await
    .expect("it ends, nothing to wait for");
    let said = said_to(&skiff, "WCJQSG");
    let [told] = said.as_slice() else {
        panic!("its orchestrator is told once: {said:?}");
    };
    assert_eq!(told.intent, Some(Intent::Finding), "as a finding");
    for words in [
        "The carry of HARBOR (QEST-20261115-HARBOR, which you orchestrate) to tern, ordered \
         by HARBOR, failed at its start step, and skiff's node carries it no further: \
         the link to tern dropped before it answered",
        "A start may have been asked on tern by that step, so this machine's node starts \
         nothing again here: `mycelium sessions` shows where each runs.",
    ] {
        assert!(told.text.contains(words), "{words}: {}", told.text);
    }
    assert!(
        said_to(&skiff, "OSPREY").is_empty(),
        "and the cell its presence names, which orchestrates another quest, is told nothing"
    );
}

// And one its node carried to ease the machine, ordered by no session:
// its failure was told to nobody at all.
#[tokio::test]
async fn a_session_left_closed_by_a_carry_its_node_made_has_its_orchestrator_told_why() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, session, began) = carried_on(dir.path(), "node@skiff");
    orchestrated(&mut skiff, dir.path());
    tokio::time::timeout(
        PATIENCE,
        carry_fails(
            &skiff,
            (&session, began),
            "node@skiff",
            ("start", "it failed"),
        ),
    )
    .await
    .expect("it ends, nothing to wait for");
    let said = said_to(&skiff, "WCJQSG");
    let [told] = said.as_slice() else {
        panic!("its orchestrator is told once: {said:?}");
    };
    let words = "The carry of HARBOR (QEST-20261115-HARBOR, which you orchestrate) to tern, \
                 ordered by skiff's node, failed at its start step";
    assert!(told.text.contains(words), "{words}: {}", told.text);
}

// A node keeps only what an orchestrator's session told it over its
// own connection, so of a quest the person alone heads, or one whose
// orchestrator runs on another machine, its record names nobody: that
// nobody more was told is in the log, never silence.
#[tokio::test]
async fn a_session_left_closed_whose_quest_no_cell_here_claimed_has_that_said_in_the_log() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, mut session, began) = carried_on(dir.path(), "HARBOR");
    session.orchestrated_by = Some("OSPREY".to_owned());
    let before = crate::lines::said().len();
    tokio::time::timeout(
        PATIENCE,
        carry_fails(&skiff, (&session, began), "HARBOR", ("start", "it failed")),
    )
    .await
    .expect("it ends, nothing to wait for");
    assert!(
        said_to(&skiff, "OSPREY").is_empty(),
        "the cell its presence names is told nothing"
    );
    let logged = crate::lines::said();
    let words = "no cell that orchestrates QEST-20261115-HARBOR is told that its carry to tern \
                 failed and left a session of it closed here: this node's record of \
                 orchestrations names none";
    assert!(
        logged[before..].iter().any(|line| line.contains(words)),
        "the log says nobody more was told, and why: {:?}",
        &logged[before..]
    );
}

// What held before the orchestrator of a session left closed was told,
// and must hold after: one that ordered the carry itself is told once,
// as its orderer, and one whose session runs here again is told
// nothing, since that session was asked to go on.
#[tokio::test]
async fn an_orchestrator_is_told_once_and_nothing_of_a_session_that_runs_here_again() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, session, began) = carried_on(dir.path(), "WCJQSG");
    orchestrated(&mut skiff, dir.path());
    tokio::time::timeout(
        PATIENCE,
        carry_fails(&skiff, (&session, began), "WCJQSG", ("start", "it failed")),
    )
    .await
    .expect("it ends, nothing to wait for");
    let told = told_orderer(&skiff);
    assert!(
        told.contains("that you ordered failed at its start step"),
        "the orchestrator that ordered it is told once, as its orderer: {told}"
    );
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, session, began) = carried_on(dir.path(), "HARBOR");
    orchestrated(&mut skiff, dir.path());
    let failing = carry_fails(&skiff, (&session, began), "HARBOR", ("push", "it failed"));
    let (given, _let_go) = given_and_held(dir.path(), Box::pin(failing)).await;
    assert_eq!(
        given[given.len() - 3..],
        ["pi", "--session", "s-harbour"],
        "it is started here again: {given:?}"
    );
    assert!(
        said_to(&skiff, "WCJQSG").is_empty(),
        "and its orchestrator is told nothing of a session that runs here again"
    );
}

/// Keeps in skiff's record, as a node that stopped there left it, that
/// the carry of HARBOR's session ordered at `began` failed at its push
/// step, which said `why` where a node that keeps why kept it, and
/// answers when it says it kept that.
fn failed_and_stopped(skiff: &Shared<Memory>, began: jiff::Timestamp, why: Option<&str>) -> String {
    let said = jiff::Timestamp::now().to_string();
    let mut failure = json!({"failed": format!("s-harbour:{began}"), "step": "push",
                             "said": said});
    if let Some(why) = why {
        failure["why"] = json!(why);
    }
    ordered::keep(&skiff.carries, &failure).expect("its failure is kept");
    said
}

/// The lines of skiff's record of carries that say the node told of
/// the failed carry of HARBOR's session ordered at `began`.
pub(super) fn told_kept(skiff: &Shared<Memory>, began: jiff::Timestamp) -> usize {
    let kept = fs::read_to_string(&skiff.carries).expect("its record reads");
    (kept.lines())
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .filter(|line| line["told"] == json!(format!("s-harbour:{began}")))
        .count()
}

// A node tells of a failed carry in the one task that carried it on,
// and a take stops that task: one stopped between keeping the failure
// and telling of it told nobody, ever, so a session closed here and
// started nowhere went unsaid across a take (a lead's row of 9
// December 2026). The node started again tells of it at its next look,
// once, and keeps that it did.
#[tokio::test]
async fn a_failed_carry_a_stopped_node_told_nobody_of_is_told_by_the_node_started_again() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, _session, began) = carried_on(dir.path(), "HARBOR");
    orchestrated(&mut skiff, dir.path());
    let said = failed_and_stopped(&skiff, began, Some("it failed"));
    skiff.settle_carries();
    skiff.settle_carries();
    let told = said_to(&skiff, "WCJQSG");
    let [told] = told.as_slice() else {
        panic!("its orchestrator is told once, however many looks follow: {told:?}");
    };
    assert_eq!(told.intent, Some(Intent::Finding), "as a finding");
    let words = format!(
        "skiff's node was stopped before it told of a carry it kept as failed at \
         {said}, and tells of it now that it runs again. The carry of HARBOR \
         ({QUEST}, which you orchestrate) to tern, ordered by HARBOR, failed at its push \
         step, and skiff's node carries it no further: it failed.{UNBROUGHT}"
    );
    assert_eq!(told.text, words);
    assert!(
        said_to(&skiff, "HARBOR").is_empty(),
        "the session carried, which may be closed, is told nothing"
    );
    assert_eq!(
        told_kept(&skiff, began),
        1,
        "and the record keeps that it told"
    );
}

// Whoever ordered such a carry, where it is a cell other than the
// session carried, hears with the quest's orchestrator, each once.
#[tokio::test]
async fn whoever_ordered_a_failed_carry_a_stopped_node_told_nobody_of_hears_too() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, _session, began) = carried_on(dir.path(), "OSPREY");
    orchestrated(&mut skiff, dir.path());
    failed_and_stopped(&skiff, began, Some("it failed"));
    skiff.settle_carries();
    skiff.settle_carries();
    let told = said_to(&skiff, "OSPREY");
    let [told] = told.as_slice() else {
        panic!("its orderer is told once: {told:?}");
    };
    let words = format!(
        "The carry of HARBOR ({QUEST}) to tern that you ordered failed at its push step, and \
         skiff's node carries it no further: it failed.{UNBROUGHT}"
    );
    assert!(told.text.ends_with(&words), "{words}: {}", told.text);
    assert!(
        told.text
            .starts_with("skiff's node was stopped before it told of a carry"),
        "it says the node was stopped: {}",
        told.text
    );
    let told = said_to(&skiff, "WCJQSG");
    assert_eq!(told.len(), 1, "and its orchestrator once: {told:?}");
    assert!(
        told[0]
            .text
            .contains("which you orchestrate) to tern, ordered by OSPREY,"),
        "naming who ordered it: {}",
        told[0].text
    );
}

// A node that tells of a failed carry as it fails keeps why the step
// failed on its own line and, once it has told, that it did: so the
// node started again has why to say of one left untold, and says
// nothing more of one told.
#[tokio::test]
async fn a_failed_carry_told_of_as_it_fails_keeps_why_and_that_it_was_told() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, session, began) = carried_on(dir.path(), "HARBOR");
    orchestrated(&mut skiff, dir.path());
    tokio::time::timeout(
        PATIENCE,
        carry_fails(&skiff, (&session, began), "HARBOR", ("start", "it failed")),
    )
    .await
    .expect("it ends, nothing to wait for");
    let kept = fs::read_to_string(&skiff.carries).expect("its record reads");
    let failure = (kept.lines())
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .find(|line| line["failed"] == json!(format!("s-harbour:{began}")))
        .expect("its failure is kept");
    assert_eq!(failure["why"], json!("it failed"), "with why: {failure}");
    assert_eq!(told_kept(&skiff, began), 1, "and that it told of it");
    skiff.settle_carries();
    assert_eq!(
        said_to(&skiff, "WCJQSG").len(),
        1,
        "a look after tells its orchestrator nothing more"
    );
}

// What held before a node started again told of a failed carry left
// untold, and must hold after: a look tells nobody of a failure a
// node kept before any kept why, which may have been told of long
// since; nor of one the record says was told of; nor of one this run
// of the node keeps failed and is still doing its part of, which is
// its own to tell of once that is done.
#[tokio::test]
async fn a_look_tells_nobody_of_a_failed_carry_told_of_or_kept_before_why_or_still_this_runs() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, _session, began) = carried_on(dir.path(), "HARBOR");
    orchestrated(&mut skiff, dir.path());
    failed_and_stopped(&skiff, began, None);
    skiff.settle_carries();
    assert!(
        said_to(&skiff, "WCJQSG").is_empty(),
        "one kept before any kept why is told of by no look"
    );

    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, _session, began) = carried_on(dir.path(), "HARBOR");
    orchestrated(&mut skiff, dir.path());
    let said = failed_and_stopped(&skiff, began, Some("it failed"));
    let told = json!({"told": format!("s-harbour:{began}"), "said": said});
    ordered::keep(&skiff.carries, &told).expect("that it told is kept");
    skiff.settle_carries();
    assert!(
        said_to(&skiff, "WCJQSG").is_empty(),
        "one the record says was told of is told of by no look"
    );

    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, session, began) = carried_on(dir.path(), "HARBOR");
    orchestrated(&mut skiff, dir.path());
    let join = joined(dir.path(), "5e551011");
    let failing = carry_fails(&skiff, (&session, began), "HARBOR", ("share", "it failed"));
    tokio::pin!(failing);
    word_seen(&skiff, &mut failing).await;
    skiff.settle_carries();
    assert!(
        said_to(&skiff, "WCJQSG").is_empty(),
        "one this run keeps failed and still waits on is told of by no look"
    );
    let scratch = skiff.scratch.clone().expect("it shares a scratch");
    let handover = through::handover(&scratch, QUEST, &skiff.hostname);
    fs::remove_file(handover.join("s-harbour.carry-failed.json")).expect("its word goes");
    fs::remove_file(dir.path().join("held").join("5e551011.json")).expect("its hold goes");
    drop(join);
    tokio::time::timeout(PATIENCE, failing)
        .await
        .expect("it ends once no hold names the session");
    skiff.settle_carries();
    assert_eq!(
        said_to(&skiff, "WCJQSG").len(),
        1,
        "its orchestrator is told once, by the carry's own end"
    );
}

// Where whoever ordered such a carry orchestrates its quest too, it
// hears once, as who ordered it. And a line of a carry another
// machine's node carried on, should this record keep one, is that
// node's to tell of: skiff says nothing of it.
#[tokio::test]
async fn who_ordered_and_orchestrates_a_carry_left_untold_hears_once_and_of_none_from_elsewhere() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, _session, began) = carried_on(dir.path(), "WCJQSG");
    orchestrated(&mut skiff, dir.path());
    failed_and_stopped(&skiff, began, Some("it failed"));
    let far = jiff::Timestamp::now();
    let carry = json!({"at": far.to_string(), "by": "OSPREY", "session": "s-reef",
                       "address": "REEF01", "quest": QUEST, "from": "heron",
                       "to": "tern", "why": "heron is short of memory",
                       "fence": "none"});
    ordered::keep(&skiff.carries, &carry).expect("heron's carry is kept");
    let failure = json!({"failed": format!("s-reef:{far}"), "step": "push",
                         "said": far.to_string(), "why": "it failed"});
    ordered::keep(&skiff.carries, &failure).expect("its failure is kept");
    skiff.settle_carries();
    let told = said_to(&skiff, "WCJQSG");
    let [told] = told.as_slice() else {
        panic!("who ordered and orchestrates it is told once, of skiff's alone: {told:?}");
    };
    let words = format!(
        "The carry of HARBOR ({QUEST}) to tern that you ordered failed at its push step, and \
         skiff's node carries it no further: it failed.{UNBROUGHT}"
    );
    assert!(told.text.ends_with(&words), "{words}: {}", told.text);
    assert!(
        said_to(&skiff, "OSPREY").is_empty(),
        "who ordered heron's carry hears nothing of it from skiff"
    );
}

/// Has skiff's record of HARBOR's carry say that `starter` started its
/// session, as the node keeps on a carry's line the cell its book
/// names as starting the session's hold.
fn started_by(skiff: &Shared<Memory>, starter: &str) {
    let kept = fs::read_to_string(&skiff.carries).expect("its record reads");
    let mut lines: Vec<Value> = (kept.lines())
        .map(|line| serde_json::from_str(line).expect("a line of its record"))
        .collect();
    lines[0]["starter"] = json!(starter);
    let written: Vec<String> = lines.iter().map(Value::to_string).collect();
    fs::write(&skiff.carries, written.join("\n") + "\n").expect("its record is written");
}

// A node's record of orchestrations names no cell that orchestrates
// from another machine, so a session such a cell started rested closed
// after a failed carry with nobody far told (a lead's row of 9
// December 2026). The carry's own line keeps the cell this node's book
// names as the session's starter, which is told wherever it runs, in
// words that say it hears as the starter and no more.
#[tokio::test]
async fn the_cell_that_started_a_session_a_failed_carry_left_closed_is_told_why() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, session, began) = carried_on(dir.path(), "HARBOR");
    started_by(&skiff, "KESTRL");
    tokio::time::timeout(
        PATIENCE,
        carry_fails(&skiff, (&session, began), "HARBOR", ("start", "it failed")),
    )
    .await
    .expect("it ends, nothing to wait for");
    let said = said_to(&skiff, "KESTRL");
    let [told] = said.as_slice() else {
        panic!("its starter is told once: {said:?}");
    };
    assert_eq!(told.intent, Some(Intent::Finding), "as a finding");
    let words = format!(
        "You are told this as the cell that started HARBOR, whose carry ({QUEST}) to tern, \
         ordered by HARBOR, failed at its start step, and skiff's node carries it no \
         further: it failed. A start may have been asked on tern by that step, so this \
         machine's node starts nothing again here: `mycelium sessions` shows where each runs."
    );
    assert_eq!(told.text, words);
}

// And of one a stopped node left untold, the node started again tells
// its starter with the rest, once.
#[tokio::test]
async fn the_cell_that_started_a_session_hears_of_a_failed_carry_a_stop_left_untold() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _session, began) = carried_on(dir.path(), "HARBOR");
    started_by(&skiff, "KESTRL");
    let said = failed_and_stopped(&skiff, began, Some("it failed"));
    skiff.settle_carries();
    skiff.settle_carries();
    let told = said_to(&skiff, "KESTRL");
    let [told] = told.as_slice() else {
        panic!("its starter is told once, however many looks follow: {told:?}");
    };
    let words = format!(
        "skiff's node was stopped before it told of a carry it kept as failed at \
         {said}, and tells of it now that it runs again. You are told this as the \
         cell that started HARBOR, whose carry ({QUEST}) to tern, ordered by HARBOR, failed \
         at its push step, and skiff's node carries it no further: it \
         failed.{UNBROUGHT}"
    );
    assert_eq!(told.text, words);
}

// What held before a session's starter was told, and must hold after:
// a starter that ordered the carry, one that orchestrates its quest
// here and one that is the session carried each hear once, as that;
// what a line names that could be no cell's address is told nothing;
// and nobody is told of a session that runs here again.
#[tokio::test]
async fn a_starter_told_already_or_no_cell_or_of_a_session_back_here_hears_nothing_more() {
    for (by, starter, hears) in [
        ("OSPREY", "OSPREY", "OSPREY"),
        ("HARBOR", "WCJQSG", "WCJQSG"),
        ("HARBOR", "HARBOR", "HARBOR"),
    ] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (mut skiff, session, began) = carried_on(dir.path(), by);
        orchestrated(&mut skiff, dir.path());
        started_by(&skiff, starter);
        tokio::time::timeout(
            PATIENCE,
            carry_fails(&skiff, (&session, began), by, ("start", "it failed")),
        )
        .await
        .expect("it ends, nothing to wait for");
        let told = said_to(&skiff, hears);
        assert_eq!(
            told.len(),
            1,
            "{hears}, told as {by} ordered it, hears once: {told:?}"
        );
    }
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, session, began) = carried_on(dir.path(), "HARBOR");
    started_by(&skiff, "node@skiff");
    let before = crate::lines::said().len();
    tokio::time::timeout(
        PATIENCE,
        carry_fails(&skiff, (&session, began), "HARBOR", ("start", "it failed")),
    )
    .await
    .expect("it ends, nothing to wait for");
    let logged = crate::lines::said();
    assert!(
        !(logged[before..].iter()).any(|line| line.contains("which it started")),
        "what could be no cell's address is no starter to tell: {:?}",
        &logged[before..]
    );
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, session, began) = carried_on(dir.path(), "HARBOR");
    started_by(&skiff, "KESTRL");
    let failing = carry_fails(&skiff, (&session, began), "HARBOR", ("push", "it failed"));
    let (given, _let_go) = given_and_held(dir.path(), Box::pin(failing)).await;
    assert_eq!(
        given[given.len() - 3..],
        ["pi", "--session", "s-harbour"],
        "it is started here again: {given:?}"
    );
    assert!(
        said_to(&skiff, "KESTRL").is_empty(),
        "and its starter is told nothing of a session that runs here again"
    );
}

// And of a carry a stop left untold: a starter that ordered it, and
// one that orchestrates its quest here, each hear once from the node
// started again, as that and not as its starter too.
#[tokio::test]
async fn a_starter_told_of_a_carry_left_untold_as_another_hears_once() {
    for (by, starter, hears) in [
        ("OSPREY", "OSPREY", "OSPREY"),
        ("HARBOR", "WCJQSG", "WCJQSG"),
    ] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (mut skiff, _session, began) = carried_on(dir.path(), by);
        orchestrated(&mut skiff, dir.path());
        started_by(&skiff, starter);
        failed_and_stopped(&skiff, began, Some("it failed"));
        skiff.settle_carries();
        let told = said_to(&skiff, hears);
        assert_eq!(
            told.len(),
            1,
            "{hears}, told as {by} ordered it, hears once: {told:?}"
        );
        assert!(
            !told[0].text.contains("as the cell that started"),
            "and not as its starter: {}",
            told[0].text
        );
    }
}

// The cell that started a session is read off the carry's own line.
// Where the record of carries can't be read nobody is told as that
// cell, which the log said nothing of (a reader's row of 9 December
// 2026): it says so, and why, never silence.
#[tokio::test]
async fn a_record_of_carries_that_cant_be_read_has_it_said_that_no_starter_is_told() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, session, began) = carried_on(dir.path(), "HARBOR");
    // A folder where the record should be reads as no file.
    skiff.carries = dir.path().join("carries-unread");
    fs::create_dir(&skiff.carries).expect("a folder in its place");
    let before = crate::lines::said().len();
    tokio::time::timeout(
        PATIENCE,
        carry_fails(&skiff, (&session, began), "HARBOR", ("start", "it failed")),
    )
    .await
    .expect("it ends, nothing to wait for");
    let logged = crate::lines::said();
    let words = "nobody is told as the cell that started a session of QEST-20261115-HARBOR's \
                 failed carry to tern, since this node's record of carries can't be read: ";
    assert!(
        logged[before..].iter().any(|line| line.contains(words)),
        "the log says no starter was told, and why: {:?}",
        &logged[before..]
    );
}

/// What a node started again adds for whoever it tells of a carry of
/// HARBOR's session that a cell ordered, which it brings back by no
/// look.
const UNBROUGHT: &str = " Nothing was started on tern, and HARBOR doesn't run again here, on \
                         skiff: skiff's node was stopped before it brought it back, \
                         and who asked its carry, as whom it would start again, was judged \
                         as that ran and isn't kept.";

/// Waits until skiff's record keeps that its node told of HARBOR's
/// failed carry ordered at `began`, which a look that does more than
/// tell keeps only once that is done.
async fn told_of(skiff: &Shared<Memory>, began: jiff::Timestamp) {
    while told_kept(skiff, began) == 0 {
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
}

// A stop of the node between a carry's failure and the start that
// brings its session back left the session closed: the look after
// only told of it (a lead's row of 9 December 2026). Of a carry the
// node made itself to ease its machine, whose line says as whom its
// session starts again, the node started again brings the session
// back as it would have, once, and asks it to go on.
#[tokio::test]
async fn a_session_the_nodes_own_carry_left_closed_across_a_stop_is_brought_back_at_the_look() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, _session, began) = carried_on(dir.path(), "node@skiff");
    runs_commands(&mut skiff, dir.path());
    declares_agent_fence(&skiff.declared, |_| {});
    orchestrated(&mut skiff, dir.path());
    started_by(&skiff, "KESTRL");
    failed_and_stopped(&skiff, began, Some("it failed"));
    skiff.settle_carries();
    skiff.settle_carries();
    let (given, _let_go) = given_and_held(dir.path(), Box::pin(told_of(&skiff, began))).await;
    assert_eq!(
        given[given.len() - 3..],
        ["pi", "--session", "s-harbour"],
        "its holder is given pi's bare resume of it: {given:?}"
    );
    assert!(
        given.iter().any(|word| word == "--within")
            && given_after(&given, "--within").contains("\"PI_SANDBOX=fence\""),
        "as the node's own carry vouches, within the agent fence: {given:?}"
    );
    assert!(
        word_left(&skiff, "s-harbour").is_some(),
        "on the word left in its handover"
    );
    let said = said_to(&skiff, "HARBOR");
    let [asked] = said.as_slice() else {
        panic!("its session is asked once, however many looks follow: {said:?}");
    };
    assert_eq!(asked.intent, Some(Intent::Question), "so its turn starts");
    for words in [
        "failed at its push step, with nothing started on tern",
        "You run again here, on skiff, from your log",
    ] {
        assert!(asked.text.contains(words), "{words}: {}", asked.text);
    }
    assert!(
        said_to(&skiff, "WCJQSG").is_empty() && said_to(&skiff, "KESTRL").is_empty(),
        "its orchestrator and its starter hear nothing of a session that runs here again"
    );
    assert_eq!(told_kept(&skiff, began), 1, "and the record keeps it once");
}

// Of a carry a cell ordered nothing a node keeps says as whom its
// session would start again: who asked was judged while the carry
// ran, in the task a stop ended. The node started again brings none
// back, and whoever it tells hears that and why.
#[tokio::test]
async fn a_carry_a_cell_ordered_left_untold_across_a_stop_brings_none_back_and_says_why() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _session, began) = carried_on(dir.path(), "OSPREY");
    let said = failed_and_stopped(&skiff, began, Some("it failed"));
    skiff.settle_carries();
    let told = said_to(&skiff, "OSPREY");
    let [told] = told.as_slice() else {
        panic!("its orderer is told once: {told:?}");
    };
    let words = format!(
        "skiff's node was stopped before it told of a carry it kept as failed at \
         {said}, and tells of it now that it runs again. The carry of HARBOR ({QUEST}) to \
         tern that you ordered failed at its push step, and skiff's node carries it \
         no further: it failed.{UNBROUGHT}"
    );
    assert_eq!(told.text, words);
    assert!(
        !dir.path().join("given").exists(),
        "no holder is given anything to start"
    );
    assert_eq!(
        word_left(&skiff, "s-harbour"),
        None,
        "and no word is left that would open its log here"
    );
    assert_eq!(told_kept(&skiff, began), 1, "and the record keeps it");
}

// At its start step a start may have been asked where the carry
// went, so the node started again brings none back, as when it
// fails, and says so.
#[tokio::test]
async fn a_carry_left_untold_that_failed_at_its_start_brings_none_back_at_the_look() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, _session, began) = carried_on(dir.path(), "node@skiff");
    orchestrated(&mut skiff, dir.path());
    let failure = json!({"failed": format!("s-harbour:{began}"), "step": "start",
                         "said": jiff::Timestamp::now().to_string(), "why": "it failed"});
    ordered::keep(&skiff.carries, &failure).expect("its failure is kept");
    skiff.settle_carries();
    let told = said_to(&skiff, "WCJQSG");
    let [told] = told.as_slice() else {
        panic!("its orchestrator is told once: {told:?}");
    };
    let words = "failed at its start step, and skiff's node carries it no further: it \
                 failed. A start may have been asked on tern by that step, so this machine's \
                 node starts nothing again here: `mycelium sessions` shows where each runs.";
    assert!(told.text.ends_with(words), "{words}: {}", told.text);
    assert!(
        !dir.path().join("given").exists(),
        "no holder is given anything to start"
    );
    assert_eq!(word_left(&skiff, "s-harbour"), None, "and no word is left");
}

// What the node looks at before it brings a session back as a carry
// fails it looks at after a stop too: one whose done file a start
// was made from since may run where that start went, so the look
// starts nothing and says so.
#[tokio::test]
async fn a_session_started_from_since_the_stop_is_brought_back_by_no_look() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, _session, began) = carried_on(dir.path(), "node@skiff");
    orchestrated(&mut skiff, dir.path());
    let scratch = skiff.scratch.clone().expect("it shares a scratch");
    let handover = through::handover(&scratch, QUEST, &skiff.hostname);
    fs::write(handover.join("s-harbour.started"), "s-harbour\n").expect("its start is marked");
    failed_and_stopped(&skiff, began, Some("it failed"));
    skiff.settle_carries();
    tokio::time::timeout(PATIENCE, told_of(&skiff, began))
        .await
        .expect("it tells once it has looked");
    assert!(
        !dir.path().join("given").exists(),
        "no holder is given anything to start"
    );
    let told = said_to(&skiff, "WCJQSG");
    let [told] = told.as_slice() else {
        panic!("its orchestrator is told once: {told:?}");
    };
    assert!(
        told.text
            .contains("and tells of it now that it runs again. ")
            && told
                .text
                .contains("HARBOR doesn't run again here, on skiff: "),
        "that it runs again nowhere here, and why: {}",
        told.text
    );
}

// A line of the record names files here by its quest and its
// session, and a line is whatever was written to the file: one that
// names no quest's id has no session looked for here, and whoever
// is told hears that.
#[tokio::test]
async fn a_kept_line_that_names_no_quest_brings_none_back_at_the_look() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _session, began) = carried_on(dir.path(), "node@skiff");
    started_by(&skiff, "KESTRL");
    let kept = fs::read_to_string(&skiff.carries).expect("its record reads");
    let mut line: Value = serde_json::from_str(kept.trim()).expect("its one line");
    line["quest"] = json!("../harbour");
    fs::write(&skiff.carries, line.to_string() + "\n").expect("its record is written");
    failed_and_stopped(&skiff, began, Some("it failed"));
    skiff.settle_carries();
    let told = said_to(&skiff, "KESTRL");
    let [told] = told.as_slice() else {
        panic!("its starter is told once: {told:?}");
    };
    let words = " Nothing was started on tern, and HARBOR doesn't run again here, on skiff: \
                 the line skiff's node keeps of its carry names no quest or no session it \
                 can look for.";
    assert!(told.text.ends_with(words), "{words}: {}", told.text);
    assert!(
        !dir.path().join("given").exists(),
        "no holder is given anything to start"
    );
}

// Where the node started again finds nothing to do here of such a
// carry, as of a session that never left for it, it says what it
// said before any look brought one back: the session may rest
// closed here, and where to look.
#[tokio::test]
async fn a_look_that_finds_nothing_to_do_here_says_the_session_may_rest_closed() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, _session, began) = carried_on(dir.path(), "node@skiff");
    orchestrated(&mut skiff, dir.path());
    let scratch = skiff.scratch.clone().expect("it shares a scratch");
    let handover = through::handover(&scratch, QUEST, &skiff.hostname);
    fs::remove_file(handover.join("s-harbour.done.json")).expect("it never left");
    let said = failed_and_stopped(&skiff, began, Some("it failed"));
    skiff.settle_carries();
    tokio::time::timeout(PATIENCE, told_of(&skiff, began))
        .await
        .expect("it tells once it has looked");
    let told = said_to(&skiff, "WCJQSG");
    let [told] = told.as_slice() else {
        panic!("its orchestrator is told once: {told:?}");
    };
    let words = format!(
        "skiff's node was stopped before it told of a carry it kept as failed at \
         {said}, and tells of it now that it runs again. The carry of HARBOR ({QUEST}, which \
         you orchestrate) to tern, ordered by skiff's node, failed at \
         its push step, and skiff's node carries it no further: it failed. HARBOR may \
         rest closed here, on skiff: `mycelium sessions` shows where it runs."
    );
    assert_eq!(told.text, words);
    assert!(
        !dir.path().join("given").exists(),
        "no holder is given anything to start"
    );
}

/// What skiff's node answers the start that arrives HARBOR's session
/// at tern, asked of it as a carry it carries on asks each start.
pub(super) async fn arrival_answered(skiff: &Shared<Memory>) -> Result<Response, String> {
    let one = crate::carry::Done {
        session: "s-harbour".to_owned(),
        started_before: None,
    };
    let start = crate::carry::arriving(QUEST, "skiff", "tern", &one, None);
    match answered(skiff, Ok(Request::Start(start))).await {
        Answer::Ok(response) => Ok(response),
        Answer::Err(why) => Err(why),
        Answer::Refused(refused) => Err(refused.why),
    }
}

/// Has skiff's record of HARBOR's carry keep that its session's
/// harness believes a failed carry's word at each of `steps`, as the
/// node keeps on a carry's line what the session's presence said of
/// that while it ran.
fn harness_believes(skiff: &Shared<Memory>, steps: &[&str]) {
    let kept = fs::read_to_string(&skiff.carries).expect("its record reads");
    let mut lines: Vec<Value> = (kept.lines())
        .map(|line| serde_json::from_str(line).expect("a line of its record"))
        .collect();
    lines[0]["carryFailedSteps"] = json!(steps);
    let written: Vec<String> = lines.iter().map(Value::to_string).collect();
    fs::write(&skiff.carries, written.join("\n") + "\n").expect("its record is written");
}

/// Has skiff's record of HARBOR's carry keep that its session's
/// harness believes the step of a start that never left the machine,
/// among the others.
pub(super) fn harness_knows_unsent(skiff: &Shared<Memory>) {
    harness_believes(skiff, &["push", "share", "start-unsent"]);
}

/// What skiff's placement answers a start at tern, a machine it
/// knows none of, opens with.
const NOWHERE: &str = "nowhere: the realm knows no machine \"tern\"";

/// What whoever is told hears of HARBOR's session where its carry's
/// start never left skiff and its harness never said it opens a log
/// on the word of that.
const UNOPENED: &str = " Nothing was started on tern, and HARBOR doesn't run again here, on \
                        skiff: the harness it last ran under here never said it opens a log \
                        on the word of a start that never left this machine, so starting it \
                        would only be refused; the word stays in its handover for a harness \
                        that knows it.";

// A room stopped after a carry's share and before its start's answer
// (a reader's read of 9 December 2026): the sending node's own
// placement answered the start nowhere, nothing went off the machine,
// and the carry stood failed at its start step, by which a start may
// have been asked, so its session rested closed here and started
// nowhere. The node counts what became of each start the carry asked
// of it, and where each was answered nowhere here it brings the
// session back as it does after a push or a share that failed.
#[tokio::test]
async fn a_carry_whose_every_start_this_node_answered_nowhere_brings_its_session_back() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, session, began) = carried_on(dir.path(), "WCJQSG");
    harness_knows_unsent(&skiff);
    let why = arrival_answered(&skiff)
        .await
        .expect_err("skiff knows no tern to start it on");
    assert!(why.starts_with(NOWHERE), "by its own placement: {why}");
    let why = format!("HARBOR didn't start on tern: {why}");
    let failing = carry_fails(&skiff, (&session, began), "WCJQSG", ("start", &why));
    let (given, _let_go) = given_and_held(dir.path(), Box::pin(failing)).await;
    assert_eq!(
        given[given.len() - 3..],
        ["pi", "--session", "s-harbour"],
        "its holder is given pi's bare resume of it: {given:?}"
    );
    let word = word_left(&skiff, "s-harbour").expect("the word is left before any start");
    assert_eq!(
        (&word["session"], &word["to"], &word["step"]),
        (&json!("s-harbour"), &json!("tern"), &json!("start-unsent")),
        "by the one step a harness believes of a start that never left: {word}"
    );
    assert_eq!(
        stands_as(&skiff),
        (json!("failed"), json!("start-unsent")),
        "its carry stands failed, at that step"
    );
    let told = told_orderer(&skiff);
    for words in [
        "failed at its start step",
        NOWHERE,
        "Nothing was started on tern, so HARBOR runs again here, on skiff, and was asked \
         to go on.",
    ] {
        assert!(told.contains(words), "{words}: {told}");
    }
    let said = said_to(&skiff, "HARBOR");
    let [asked] = said.as_slice() else {
        panic!("it is asked once: {said:?}");
    };
    assert_eq!(asked.intent, Some(Intent::Question), "so its turn starts");
    assert!(
        asked
            .text
            .contains("failed at its start step, with nothing started on tern"),
        "in the carry's own step: {}",
        asked.text
    );
    assert!(
        !skiff
            .carried_away()
            .expect("its carries read")
            .contains("s-harbour"),
        "and it is no longer away"
    );
}

// A harness that doesn't know the step refuses the session's log as
// carried away, and the node sees only that its start was held: it
// would say the session runs again and tell nobody else, with the
// session closed (a lead's term of 9 December 2026). So it starts
// one only where its carry's line keeps that the session's harness
// believes the step, and tells everyone otherwise why none started.
// Here its harness names the push and the share alone, as one that
// says what it believes and doesn't know this step.
#[tokio::test]
async fn a_session_whose_harness_never_said_it_knows_an_unsent_start_is_started_by_nobody() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, session, began) = carried_on(dir.path(), "OSPREY");
    orchestrated(&mut skiff, dir.path());
    started_by(&skiff, "KESTRL");
    harness_believes(&skiff, &["push", "share"]);
    // Another session's harness knows it, as its own carry's line
    // keeps, which says nothing of this one's.
    let other = json!({"at": jiff::Timestamp::now().to_string(), "by": "QUAY01",
                       "session": "s-quay", "address": "QUAY01",
                       "quest": "QEST-20261120-KESTRL", "from": "skiff", "to": "osprey",
                       "why": "skiff is short of memory", "fence": "none",
                       "carryFailedSteps": ["push", "share", "start-unsent"]});
    ordered::keep(&skiff.carries, &other).expect("its carry is kept");
    let why = arrival_answered(&skiff)
        .await
        .expect_err("skiff knows no tern to start it on");
    let why = format!("HARBOR didn't start on tern: {why}");
    carry_fails(&skiff, (&session, began), "OSPREY", ("start", &why)).await;
    assert!(
        !dir.path().join("given").exists(),
        "no holder is given a start its harness would refuse"
    );
    for cell in ["OSPREY", "WCJQSG", "KESTRL"] {
        let said = said_to(&skiff, cell);
        let [told] = said.as_slice() else {
            panic!("{cell} is told once: {said:?}");
        };
        assert!(
            told.text.contains("failed at its start step") && told.text.ends_with(UNOPENED),
            "{cell} hears that nothing started and why none starts here: {}",
            told.text
        );
    }
    let word = word_left(&skiff, "s-harbour").expect("the word stays for a harness that knows it");
    assert_eq!(word["step"], json!("start-unsent"), "{word}");
    let records = skiff.carry_records();
    let failed: Vec<&Value> = (records.values())
        .filter(|record| record["state"] == json!("failed"))
        .collect();
    let [record] = failed[..] else {
        panic!("its carry alone stands failed: {records:?}");
    };
    assert_eq!(
        record["failed"],
        json!("start-unsent"),
        "at the step nothing left by"
    );
}

// A stop between such a failure and the start that brings its session
// back: the node started again reads the step it kept, and brings back
// the session of its own carry as it does one whose push failed.
#[tokio::test]
async fn a_start_kept_as_unsent_across_a_stop_brings_its_session_back_at_the_look() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, _session, began) = carried_on(dir.path(), "node@skiff");
    runs_commands(&mut skiff, dir.path());
    declares_agent_fence(&skiff.declared, |_| {});
    harness_knows_unsent(&skiff);
    let failure = json!({"failed": format!("s-harbour:{began}"), "step": "start-unsent",
                         "said": jiff::Timestamp::now().to_string(),
                         "why": "HARBOR didn't start on tern: nowhere: tern is stopped"});
    ordered::keep(&skiff.carries, &failure).expect("its failure is kept");
    skiff.settle_carries();
    let (given, _let_go) = given_and_held(dir.path(), Box::pin(told_of(&skiff, began))).await;
    assert_eq!(
        given[given.len() - 3..],
        ["pi", "--session", "s-harbour"],
        "its holder is given pi's bare resume of it: {given:?}"
    );
    let word = word_left(&skiff, "s-harbour").expect("the word is left");
    assert_eq!(word["step"], json!("start-unsent"), "{word}");
    let said = said_to(&skiff, "HARBOR");
    let [asked] = said.as_slice() else {
        panic!("its session is asked once: {said:?}");
    };
    assert!(
        asked
            .text
            .contains("failed at its start step, with nothing started on tern"),
        "in the carry's own step: {}",
        asked.text
    );
}

// Only a carry whose every start was answered nowhere here asked
// none where it went. One of whose starts was refused for another
// reason proves nothing of the rest, so it stands failed at its start
// step and brings none back, as before.
#[tokio::test]
async fn a_carry_with_a_start_refused_otherwise_than_nowhere_brings_none_back() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, session, began) = carried_on(dir.path(), "WCJQSG");
    harness_knows_unsent(&skiff);
    let why = arrival_answered(&skiff)
        .await
        .expect_err("skiff knows no tern to start it on");
    assert!(why.starts_with(NOWHERE), "one by its own placement: {why}");
    let bare = Start {
        command: Vec::new(),
        ..skiff.back_start("s-harbour")
    };
    let refused = match answered(&skiff, Ok(Request::Start(bare))).await {
        Answer::Err(why) => why,
        other => panic!("a start that names no program is refused: {other:?}"),
    };
    assert!(
        !refused.starts_with("nowhere"),
        "and one before any placement: {refused}"
    );
    carry_fails(&skiff, (&session, began), "WCJQSG", ("start", &why)).await;
    assert!(
        !dir.path().join("given").exists(),
        "no holder is given anything to start"
    );
    assert!(
        told_orderer(&skiff).contains("A start may have been asked on tern by that step"),
        "and its orderer hears a start may have been asked"
    );
    assert_eq!(
        stands_as(&skiff),
        (json!("failed"), json!("start")),
        "its carry stands failed at its start step"
    );
}

// A start that went to the machine it names and was refused there was
// asked there, whatever it answered: none is brought back for it.
#[tokio::test]
async fn a_carry_whose_start_went_where_it_was_going_and_was_refused_there_brings_none_back() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, session, began) = carried_on(dir.path(), "WCJQSG");
    harness_knows_unsent(&skiff);
    let refuses = vec![Err("tern has no room for it".to_owned())];
    let tern = fenced("tern", &["remote"]);
    let _tern = linked_to_one_answering((&skiff, &skiff.store), dir.path(), tern, refuses).await;
    let why = arrival_answered(&skiff).await.expect_err("tern refuses it");
    assert_eq!(
        relayed_to(dir.path(), "tern").len(),
        1,
        "the start went to tern: {why}"
    );
    let why = format!("HARBOR didn't start on tern: {why}");
    carry_fails(&skiff, (&session, began), "WCJQSG", ("start", &why)).await;
    assert!(
        !dir.path().join("given").exists(),
        "no holder is given anything to start"
    );
    assert!(
        told_orderer(&skiff).contains("A start may have been asked on tern by that step"),
        "and its orderer hears a start may have been asked"
    );
    assert_eq!(
        stands_as(&skiff),
        (json!("failed"), json!("start")),
        "its carry stands failed at its start step"
    );
}

// The harness says in each presence which steps of a failed carry's
// word it believes. A hosted conversation's presence is forgotten as
// it closes, which a carry has it do before its start is asked, so
// read then it said nothing and its session stayed shut (a harness
// reader's finding of 9 December 2026). The node keeps what the
// presence says on the carry's line as it judges the carry, while
// the session runs, and no word its caller hands stands for it.
#[tokio::test]
async fn a_carrys_line_keeps_the_steps_its_sessions_harness_says_it_believes() {
    use super::super::worker::tests::presence;
    use super::carries_itself::{listed, skiff_worker_machine};
    let believed = json!(["push", "share", "start-unsent"]);
    for says in [Some(&believed), None] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let store = Memory::default();
        let machine = skiff_worker_machine(dir.path(), &store);
        let mut running = presence("01b2", "7WRKR1");
        if let Some(steps) = says {
            running["carryFailedSteps"] = steps.clone();
        }
        store.start_here("01b2", running, true);
        machine.read_sessions();
        let target = listed(&machine, "01b2");
        let said = json!({"act": ordered::ACT, "to": "tern", "why": "skiff is short of memory"});
        let extra = json!({"itself": true, "carryFailedSteps": ["start-unsent", "any"]});
        let by = ("7WRKR1", ForWhom::ASeat(None, crate::declared::Kind::Fence));
        let judged = machine.carry_judged_from_here(&target, "7WRKR1", &said, by, extra);
        let (_, _, kept) = judged.await.expect("the carry is judged");
        assert_eq!(
            kept.get("carryFailedSteps").filter(|kept| !kept.is_null()),
            says,
            "as its presence says them, and nothing its caller hands: {kept}"
        );
    }
}

// Two keepers' row of 9 December 2026: the line took whatever a
// session's presence put under that name, of any shape and length,
// into this node's record of carries. It keeps of it only the steps
// this node knows, each once, and nothing of what is no list.
#[tokio::test]
async fn a_carrys_line_keeps_of_its_harnesss_steps_only_those_this_node_knows() {
    use super::super::worker::tests::presence;
    use super::carries_itself::{listed, skiff_worker_machine};
    let long = "x".repeat(4000);
    for (says, keeps) in [
        (
            json!(["start-unsent", "push", long, 7, {"step": "share"}, "start", "push"]),
            json!(["push", "start-unsent"]),
        ),
        (json!(["close", "answer"]), json!([])),
        (json!("start-unsent"), Value::Null),
        (json!({"start-unsent": true}), Value::Null),
    ] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let store = Memory::default();
        let machine = skiff_worker_machine(dir.path(), &store);
        let mut running = presence("01b2", "7WRKR1");
        running["carryFailedSteps"] = says.clone();
        store.start_here("01b2", running, true);
        machine.read_sessions();
        let target = listed(&machine, "01b2");
        let said = json!({"act": ordered::ACT, "to": "tern", "why": "skiff is short of memory"});
        let by = ("7WRKR1", ForWhom::ASeat(None, crate::declared::Kind::Fence));
        let judged = machine.carry_judged_from_here(&target, "7WRKR1", &said, by, json!({}));
        let (_, _, kept) = judged.await.expect("the carry is judged");
        assert_eq!(
            kept.get("carryFailedSteps").cloned().unwrap_or(Value::Null),
            keeps,
            "of {says}: {kept}"
        );
    }
}

// A keeper's row of 9 December 2026: the mark that placement here
// answered nowhere was cleared only as a start was answered, so one
// left by a placing that no start of the carry asked for counted the
// next start, refused for another reason, as answered nowhere.
#[tokio::test]
async fn a_nowhere_answered_to_no_start_of_the_carry_counts_toward_none() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, session, began) = carried_on(dir.path(), "WCJQSG");
    let one = crate::carry::Done {
        session: "s-harbour".to_owned(),
        started_before: None,
    };
    let arrival = crate::carry::arriving(QUEST, "skiff", "tern", &one, None);
    let at = jiff::Timestamp::now().as_millisecond();
    let why = skiff
        .placed((arrival, at), None, Screen::Ground, false)
        .await
        .expect_err("skiff knows no tern to place it on");
    assert!(why.starts_with(NOWHERE), "by its own placement: {why}");
    let bare = Start {
        command: Vec::new(),
        ..skiff.back_start("s-harbour")
    };
    let refused = match answered(&skiff, Ok(Request::Start(bare))).await {
        Answer::Err(why) => why,
        other => panic!("a start that names no program is refused: {other:?}"),
    };
    assert!(
        !refused.starts_with("nowhere"),
        "before any placement: {refused}"
    );
    carry_fails(&skiff, (&session, began), "WCJQSG", ("start", &refused)).await;
    assert!(
        !dir.path().join("given").exists(),
        "no holder is given anything to start"
    );
    assert_eq!(
        stands_as(&skiff),
        (json!("failed"), json!("start")),
        "its carry stands failed at its start step"
    );
}

// A start placement here answered nowhere may yet go on: a room kept
// stopped is started again, or a machine is made, and the start is
// asked of it. One that went to a link since, or began, has left,
// though no test drives that road whole (two mutants of 9 December
// 2026 lived by it).
#[test]
fn a_start_that_went_on_after_placement_answered_nowhere_has_left() {
    let nowhere = CarryStarts::default();
    nowhere.placed_nowhere();
    nowhere.answered(false);
    assert!(
        nowhere.none_left(),
        "one answered nowhere and no more left nothing"
    );
    let sent = CarryStarts::default();
    sent.placed_nowhere();
    sent.sent();
    sent.answered(false);
    assert!(
        !sent.none_left(),
        "one sent to a link since, though refused there, may run there"
    );
    let began = CarryStarts::default();
    began.placed_nowhere();
    began.answered(true);
    assert!(!began.none_left(), "one that began since runs somewhere");
    assert!(
        !CarryStarts::default().none_left(),
        "a carry that asked no start proved nothing"
    );
}

/// What skiff's record keeps, on its node's own line of HARBOR's
/// failed carry, of who asked that carry; null where it keeps none.
fn asked_kept(skiff: &Shared<Memory>) -> Value {
    let kept = fs::read_to_string(&skiff.carries).expect("its record reads");
    (kept.lines())
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .find(|line| line.get("failed").is_some() && line.get("session").is_none())
        .map(|line| line["asked"].clone())
        .expect("the failure is kept")
}

/// Keeps in skiff's record, as a node that stopped there left it, that
/// the carry of HARBOR's session ordered at `began` failed at its push
/// step, which said it failed, with `asked` as what the node kept of
/// who asked it, and answers when it says it kept that.
fn asked_and_stopped(skiff: &Shared<Memory>, began: jiff::Timestamp, asked: &Value) -> String {
    let said = jiff::Timestamp::now().to_string();
    let failure = json!({"failed": format!("s-harbour:{began}"), "step": "push",
                         "said": said, "why": "it failed", "asked": asked});
    ordered::keep(&skiff.carries, &failure).expect("its failure is kept");
    said
}

// A lead's order of 9 December 2026: who asked a carry was judged
// while it ran, in the task a stop ends, so a node started again
// knew as whom to start the session of its own carry alone. The
// node keeps that judgement on its own line of the failure: who
// asked, toward whom its starts count, and who showed it unfenced.
// One that names a hold its start hangs on is kept by none, since
// nothing here keeps that hold.
#[tokio::test]
async fn a_failure_is_kept_with_who_asked_its_carry_as_the_node_judged_them() {
    use crate::declared::Kind;
    let agent = |sprouted_from: Option<&str>| Vouched {
        by: By::Agent(Kind::Fence),
        charged: Some("s-osprey".to_owned()),
        unfenced: Some(vec![("s-osprey".to_owned(), json!("QEST-20261120-KESTRL"))]),
        sprouted_from: sprouted_from.map(str::to_owned),
    };
    for (vouched, keeps) in [
        (None, json!({"by": "Person"})),
        (
            Some(agent(None)),
            json!({"by": {"Agent": "fence"}, "charged": "s-osprey",
                   "unfenced": [["s-osprey", "QEST-20261120-KESTRL"]]}),
        ),
        (Some(agent(Some("0a1b2c3d"))), Value::Null),
    ] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (mut skiff, session, began) = carried_on(dir.path(), "OSPREY");
        if let Some(vouched) = vouched {
            skiff.vouched = Some(Arc::new(vouched));
        }
        carry_fails(&skiff, (&session, began), "OSPREY", ("start", "it failed")).await;
        assert_eq!(
            asked_kept(&skiff),
            keeps,
            "beside the failure, as it was judged"
        );
    }
}

// So the session of a carry a cell ordered comes back at the look
// after a stop too: started again as the agent that ordered it was
// judged, within its fence, and asked to go on; its orderer hears
// that it runs here again.
#[tokio::test]
async fn a_carry_a_cell_ordered_left_untold_across_a_stop_brings_its_session_back_as_who_asked() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, _session, began) = carried_on(dir.path(), "OSPREY");
    runs_commands(&mut skiff, dir.path());
    declares_agent_fence(&skiff.declared, |_| {});
    let asked = json!({"by": {"Agent": "fence"}, "charged": "s-osprey"});
    asked_and_stopped(&skiff, began, &asked);
    skiff.settle_carries();
    skiff.settle_carries();
    let (given, _let_go) = given_and_held(dir.path(), Box::pin(told_of(&skiff, began))).await;
    assert_eq!(
        given[given.len() - 3..],
        ["pi", "--session", "s-harbour"],
        "its holder is given pi's bare resume of it: {given:?}"
    );
    assert!(
        given.iter().any(|word| word == "--within")
            && given_after(&given, "--within").contains("\"PI_SANDBOX=fence\""),
        "as the agent that ordered it was judged, within its fence: {given:?}"
    );
    let told = said_to(&skiff, "OSPREY");
    let [told] = told.as_slice() else {
        panic!("its orderer is told once, however many looks follow: {told:?}");
    };
    for words in [
        "skiff's node was stopped before it told of a carry it kept as failed at",
        "HARBOR runs again here, on skiff",
    ] {
        assert!(told.text.contains(words), "{words}: {}", told.text);
    }
    let said = said_to(&skiff, "HARBOR");
    let [asked] = said.as_slice() else {
        panic!("its session is asked once: {said:?}");
    };
    assert_eq!(asked.intent, Some(Intent::Question), "so its turn starts");
    assert_eq!(told_kept(&skiff, began), 1, "and the record keeps it once");
}

// And one the session asked of itself as the person's, which ran in
// no fence, comes back as theirs: in none.
#[tokio::test]
async fn a_carry_judged_the_persons_left_untold_across_a_stop_brings_its_session_back_as_theirs() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _session, began) = carried_on(dir.path(), "HARBOR");
    asked_and_stopped(&skiff, began, &json!({"by": "Person"}));
    skiff.settle_carries();
    let (given, _let_go) = given_and_held(dir.path(), Box::pin(told_of(&skiff, began))).await;
    assert_eq!(
        given[given.len() - 3..],
        ["pi", "--session", "s-harbour"],
        "its holder is given pi's bare resume of it: {given:?}"
    );
    assert!(
        !given.iter().any(|word| word == "--within"),
        "within no fence, as the person's start is: {given:?}"
    );
    let said = said_to(&skiff, "HARBOR");
    let [asked] = said.as_slice() else {
        panic!("its session is asked once: {said:?}");
    };
    assert_eq!(asked.intent, Some(Intent::Question), "so its turn starts");
}

/// What a node started again adds for whoever it tells of a carry of
/// HARBOR's session beside whose failure its record keeps something
/// of who asked that doesn't read as the node writes it.
const UNREAD: &str = " Nothing was started on tern, and HARBOR doesn't run again here, on \
                      skiff: skiff's node was stopped before it brought it back, and \
                      what its record keeps of who asked its carry doesn't read as that node \
                      writes it.";

// What the node keeps of who asked is read whole or not at all: a
// line it can't read as a judgement it wrote brings none back, as
// one kept before any was, and whoever is told hears that it is
// kept and doesn't read, not that none is kept.
#[tokio::test]
async fn a_kept_judgement_the_node_cant_read_brings_none_back_at_the_look() {
    for asked in [
        json!({"by": "Root"}),
        json!({"by": {"Agent": "open"}}),
        json!("Person"),
        json!({"charged": "s-osprey"}),
        json!({"by": "Person", "charged": 7}),
        json!({"by": "Person", "charged": "../s-osprey"}),
        json!({"by": {"Agent": "fence"}, "unfenced": "all"}),
    ] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (skiff, _session, began) = carried_on(dir.path(), "OSPREY");
        asked_and_stopped(&skiff, began, &asked);
        skiff.settle_carries();
        let told = said_to(&skiff, "OSPREY");
        let [told] = told.as_slice() else {
            panic!("its orderer is told once of {asked}: {told:?}");
        };
        assert!(told.text.ends_with(UNREAD), "of {asked}: {}", told.text);
        assert!(
            !dir.path().join("given").exists(),
            "no holder is given anything to start of {asked}"
        );
        assert_eq!(word_left(&skiff, "s-harbour"), None, "nor a word left");
    }
}

// The node's own carry comes back as its line says, as an agent in
// the fence the line keeps, whatever judgement stands beside its
// failure: no word there stands over the line's own.
#[tokio::test]
async fn the_nodes_own_carry_comes_back_by_its_line_whatever_judgement_is_kept_beside_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, _session, began) = carried_on(dir.path(), "node@skiff");
    runs_commands(&mut skiff, dir.path());
    declares_agent_fence(&skiff.declared, |_| {});
    asked_and_stopped(&skiff, began, &json!({"by": "Person"}));
    skiff.settle_carries();
    let (given, _let_go) = given_and_held(dir.path(), Box::pin(told_of(&skiff, began))).await;
    assert!(
        given.iter().any(|word| word == "--within")
            && given_after(&given, "--within").contains("\"PI_SANDBOX=fence\""),
        "as the node's own carry vouches, within the agent fence: {given:?}"
    );
}

/// Leaves skiff's record of carries where an account other than its
/// node's could write it, as `how` says: the `file` itself open to
/// its group, its `folder` open to all, or the file a `link` to one
/// kept elsewhere.
fn record_opened(skiff: &Shared<Memory>, how: &str) {
    use std::os::unix::fs::PermissionsExt as _;
    let folder = skiff.carries.parent().expect("its folder");
    let open = |path: &Path, mode: u32| {
        fs::set_permissions(path, fs::Permissions::from_mode(mode)).expect("it is opened");
    };
    match how {
        "file" => open(&skiff.carries, 0o620),
        "folder" => open(folder, 0o702),
        _ => {
            let elsewhere = folder.join("elsewhere");
            fs::create_dir(&elsewhere).expect("a folder elsewhere");
            let kept = elsewhere.join("carries.jsonl");
            fs::rename(&skiff.carries, &kept).expect("it is kept elsewhere");
            std::os::unix::fs::symlink(&kept, &skiff.carries).expect("a link to it");
        }
    }
}

/// What a node started again adds for whoever it tells of a carry of
/// HARBOR's session whose asker its record keeps as one that starts
/// looser than the strict fence, where another account could write
/// that record.
const UNBELIEVED: &str = " Nothing was started on tern, and HARBOR doesn't run again here, on \
                          skiff: skiff's node was stopped before it brought it back, \
                          and its record of carries, which keeps who asked this one, is one \
                          another account could write, so it isn't believed for a start \
                          looser than the strict fence.";

// A security reader's finding of 9 December 2026: the judgement
// kept beside a failure stands in the same file as the carry's own
// fence, so whoever writes that file says both, and with the person
// or an unfenced agent kept there a session starts in no fence; an
// agent kept as fenced where it was strictly so starts looser too. A
// node believes a judgement looser than the strict fence only off a
// record no account but its own could write: the file, its folder,
// and no link between.
#[tokio::test]
async fn a_start_looser_than_strict_isnt_believed_off_a_record_another_account_could_write() {
    for asked in [
        json!({"by": "Person"}),
        json!({"by": {"Agent": "strict"}, "unfenced": [["s-osprey", "QEST-20261120-KESTRL"]]}),
        json!({"by": {"Agent": "none"}}),
        json!({"by": {"Agent": "fence"}, "charged": "s-osprey"}),
    ] {
        for how in ["file", "folder", "link"] {
            let dir = tempfile::tempdir().expect("a temporary folder");
            let (skiff, _session, began) = carried_on(dir.path(), "OSPREY");
            asked_and_stopped(&skiff, began, &asked);
            record_opened(&skiff, how);
            skiff.settle_carries();
            let told = said_to(&skiff, "OSPREY");
            let [told] = told.as_slice() else {
                panic!("its orderer is told at the look of {asked}, its {how} open: {told:?}");
            };
            assert!(
                told.text.ends_with(UNBELIEVED),
                "of {asked}, its {how} open: {}",
                told.text
            );
            assert!(
                !dir.path().join("given").exists(),
                "no holder is given anything to start of {asked}, its {how} open"
            );
            assert_eq!(word_left(&skiff, "s-harbour"), None, "nor a word left");
        }
    }
}

// And where it believes one, it says so in its log, once, with the
// session and as whom, as the look takes it and whatever comes of
// the start: a line written into the record by another hand leaves
// that trace.
#[tokio::test]
async fn a_look_says_in_its_log_as_whom_its_record_has_it_bring_a_session_back() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _session, began) = carried_on(dir.path(), "HARBOR");
    asked_and_stopped(&skiff, began, &json!({"by": "Person"}));
    skiff.settle_carries();
    let said = crate::lines::said();
    let read: Vec<&String> = (said.iter())
        .filter(|line| line.contains("as its record of carries keeps who asked"))
        .collect();
    let [line] = read.as_slice() else {
        panic!("said once at the look: {said:?}");
    };
    assert!(
        line.contains("\"s-harbour\"") && line.contains("back as the person"),
        "the session and as whom: {line}"
    );
    let (_given, _let_go) = given_and_held(dir.path(), Box::pin(told_of(&skiff, began))).await;
}

// The guard is no wider than what it gives: an agent in the strict
// fence, shown unfenced by nothing, starts in that fence or not at
// all, and no line can say a stricter, so its judgement is believed
// whoever could write the record.
#[tokio::test]
async fn a_strict_agents_judgement_is_believed_whoever_could_write_the_record() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, _session, began) = carried_on(dir.path(), "OSPREY");
    runs_commands(&mut skiff, dir.path());
    declares_agent_fence(&skiff.declared, |_| {});
    let asked = json!({"by": {"Agent": "strict"}, "charged": "s-osprey"});
    asked_and_stopped(&skiff, began, &asked);
    record_opened(&skiff, "file");
    skiff.settle_carries();
    let (given, _let_go) = given_and_held(dir.path(), Box::pin(told_of(&skiff, began))).await;
    assert!(
        given.iter().any(|word| word == "--within")
            && given_after(&given, "--within").contains("\"PI_SANDBOX=strict\""),
        "as the agent that ordered it was judged, within the strict fence: {given:?}"
    );
}

// An agent the kept judgement says was shown unfenced comes back as
// that agent, in no fence of its asker's, where its session ran in
// none: what it was shown by is carried through the look.
#[tokio::test]
async fn an_agent_kept_as_shown_unfenced_comes_back_in_no_fence_at_the_look() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, _session, began) = carried_on(dir.path(), "OSPREY");
    runs_commands(&mut skiff, dir.path());
    declares_agent_fence(&skiff.declared, |_| {});
    let asked = json!({"by": {"Agent": "fence"}, "charged": "s-osprey",
                       "unfenced": [["s-osprey", "QEST-20261120-KESTRL"]]});
    asked_and_stopped(&skiff, began, &asked);
    skiff.settle_carries();
    let (given, _let_go) = given_and_held(dir.path(), Box::pin(told_of(&skiff, began))).await;
    assert_eq!(
        given[given.len() - 3..],
        ["pi", "--session", "s-harbour"],
        "its holder is given pi's bare resume of it: {given:?}"
    );
    assert!(
        !given.iter().any(|word| word == "--within"),
        "within no fence, as one shown unfenced starts: {given:?}"
    );
}

// The names a line gives are looked at before any judgement kept
// beside its failure: a cell's carry whose line names no quest's id
// brings none back whatever is kept of who asked it.
#[tokio::test]
async fn a_cells_line_that_names_no_quest_brings_none_back_whatever_judgement_is_kept() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _session, began) = carried_on(dir.path(), "OSPREY");
    let kept = fs::read_to_string(&skiff.carries).expect("its record reads");
    let mut line: Value = serde_json::from_str(kept.trim()).expect("its one line");
    line["quest"] = json!("../harbour");
    fs::write(&skiff.carries, line.to_string() + "\n").expect("its record is written");
    asked_and_stopped(&skiff, began, &json!({"by": "Person"}));
    skiff.settle_carries();
    let told = said_to(&skiff, "OSPREY");
    let [told] = told.as_slice() else {
        panic!("its orderer is told once: {told:?}");
    };
    let words = " Nothing was started on tern, and HARBOR doesn't run again here, on skiff: \
                 the line skiff's node keeps of its carry names no quest or no session it \
                 can look for.";
    assert!(told.text.ends_with(words), "{words}: {}", told.text);
    assert!(
        !dir.path().join("given").exists(),
        "no holder is given anything to start"
    );
}

// An agent's is said as an agent's, with the fence it was judged in
// and whether it was shown unfenced: what a reader of the log needs
// to tell a start in no fence from one in a fence.
#[tokio::test]
async fn a_look_says_an_agents_fence_and_whether_it_was_shown_unfenced_in_its_log() {
    for (asked, as_whom) in [
        (
            json!({"by": {"Agent": "fence"}, "charged": "s-osprey"}),
            "back as an agent fenced, as its record",
        ),
        (
            json!({"by": {"Agent": "strict"},
                   "unfenced": [["s-osprey", "QEST-20261120-KESTRL"]]}),
            "back as an agent strictly fenced, shown unfenced, as its record",
        ),
    ] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (mut skiff, _session, began) = carried_on(dir.path(), "OSPREY");
        runs_commands(&mut skiff, dir.path());
        declares_agent_fence(&skiff.declared, |_| {});
        asked_and_stopped(&skiff, began, &asked);
        skiff.settle_carries();
        let said = crate::lines::said();
        assert!(
            (said.iter()).any(|line| line.contains("\"s-harbour\"") && line.contains(as_whom)),
            "{as_whom}: {said:?}"
        );
        let (_given, _let_go) = given_and_held(dir.path(), Box::pin(told_of(&skiff, began))).await;
    }
}

/// Has skiff read its machine's processes, the system's list of
/// locks among them, in a folder of `dir` that stands in for the
/// system's own, and answers that folder: empty, so no lock is
/// listed until [`locks_listed`] says one.
fn processes_in(skiff: &mut Shared<Memory>, dir: &Path) -> PathBuf {
    let procs = dir.join("proc");
    fs::create_dir_all(&procs).expect("a folder of processes");
    skiff.processes = Arc::new(Processes::Folder(procs.clone()));
    procs
}

/// Lists `locks` in `procs` as the system's list of locks says them,
/// and names the program each process of `programs` runs.
fn locks_listed(procs: &Path, locks: &str, programs: &[(u32, &str)]) {
    fs::write(procs.join("locks"), locks).expect("the list of locks");
    for (process, program) in programs {
        let process = procs.join(process.to_string());
        fs::create_dir_all(&process).expect("a process");
        fs::write(process.join("comm"), format!("{program}\n")).expect("its program's name");
    }
}

/// Where the system's list of locks says the file stands that the
/// done file of HARBOR's session on skiff is held by: its device's
/// two numbers and its inode.
fn hold_stands(skiff: &Shared<Memory>) -> (u32, u32, u64) {
    let scratch = skiff.scratch.as_ref().expect("it shares a scratch");
    let handover = through::handover(scratch, QUEST, &skiff.hostname);
    // Read as the system types a device, which isn't one width on
    // every system these build on.
    let hold = rustix::fs::stat(handover.join(".s-harbour.carry-held")).expect("the hold's file");
    (
        rustix::fs::major(hold.st_dev),
        rustix::fs::minor(hold.st_dev),
        hold.st_ino,
    )
}

/// The line the system's list of locks holds of the lock a done file
/// is held by, where `process` has it on the file that `stands` at
/// the device and inode named.
fn lock_listed(process: u32, (major, minor, inode): (u32, u32, u64)) -> String {
    format!("1: FLOCK  ADVISORY  WRITE {process} {major:02x}:{minor:02x}:{inode} 0 EOF\n")
}

/// What skiff's node told its orderer, and said in its log, once
/// HARBOR's carry failed at its push with its done file held by
/// another, the system's list of locks saying `listed` of where the
/// hold's file stands and naming `programs`: nothing was given to
/// start and no word left.
async fn left_held(
    listed: impl Fn((u32, u32, u64)) -> String,
    programs: &[(u32, &str)],
) -> (String, Vec<String>) {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, session, began) = carried_on(dir.path(), "WCJQSG");
    let procs = processes_in(&mut skiff, dir.path());
    let _other = holds_done(&skiff, "s-harbour").expect("another holds it");
    locks_listed(&procs, &listed(hold_stands(&skiff)), programs);
    let before = crate::lines::said().len();
    tokio::time::timeout(
        PATIENCE,
        carry_fails(&skiff, (&session, began), "WCJQSG", ("push", "it failed")),
    )
    .await
    .expect("it ends, nothing to wait for");
    assert!(
        !dir.path().join("given").exists(),
        "no holder is given anything to start"
    );
    assert_eq!(word_left(&skiff, "s-harbour"), None, "and no word is left");
    let said = crate::lines::said();
    (told_orderer(&skiff), said[before..].to_vec())
}

/// What a session left to the holder of its done file has its
/// orderer told.
const LEFT_TO_A_CARRY: &str = "HARBOR doesn't run again here, on skiff: another carry holds its \
                               done file, so it may start it where it goes, and nothing is \
                               started here.";

// A security reader's row of 9 December 2026 on the hold: whoever
// can read the file a done file is held by can keep it locked, and
// for that long the node brought its session back from no failed
// carry, saying a carry held it and naming nobody. The system's list
// of locks names the process, and every carry is a program of
// mycelium's name.
#[tokio::test]
async fn a_session_whose_done_file_another_program_holds_is_brought_back_without_the_hold() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, session, began) = carried_on(dir.path(), "WCJQSG");
    let procs = processes_in(&mut skiff, dir.path());
    let _other = holds_done(&skiff, "s-harbour").expect("another holds it");
    let listed = lock_listed(4242, hold_stands(&skiff));
    // This node's own program runs under a name of its own here,
    // which the holder's is not either.
    let programs = [(4242, "sleep"), (std::process::id(), "heron")];
    locks_listed(&procs, &listed, &programs);
    let failing = carry_fails(&skiff, (&session, began), "WCJQSG", ("push", "it failed"));
    let (given, _let_go) = given_and_held(dir.path(), Box::pin(failing)).await;
    assert_eq!(
        given[given.len() - 3..],
        ["pi", "--session", "s-harbour"],
        "it is started here again: {given:?}"
    );
    assert!(
        word_left(&skiff, "s-harbour").is_some(),
        "on the word left for it"
    );
    let said = crate::lines::said();
    let words = "is held by process 4242 (sleep), which is no program of mycelium's name, so \
                 no carry holds it: its session is brought back without the hold, and ending \
                 that process lets the hold go";
    let named: Vec<&String> = (said.iter())
        .filter(|line| line.starts_with("s-harbour's done file in ") && line.ends_with(words))
        .collect();
    assert!(!named.is_empty(), "the log names who holds it: {said:?}");
}

// The same, where the process takes hold in the minute the node
// waits for the session's window, having left its word with no hold
// to ask for: it asks again as its wait ends, and goes on past that
// process as it would have then.
#[tokio::test]
async fn a_done_file_another_program_takes_hold_of_as_the_node_waits_is_started_from_all_the_same()
{
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, session, began) = carried_on(dir.path(), "WCJQSG");
    let procs = processes_in(&mut skiff, dir.path());
    let join = joined(dir.path(), "5e551011");
    let scratch = skiff.scratch.clone().expect("it shares a scratch");
    let handover = through::handover(&scratch, QUEST, &skiff.hostname);
    fs::create_dir(handover.join(".s-harbour.carry-held")).expect("a folder at the hold's name");
    let failing = carry_fails(&skiff, (&session, began), "WCJQSG", ("share", "it failed"));
    let mut failing = Box::pin(failing);
    word_seen(&skiff, &mut failing).await;
    fs::remove_dir(handover.join(".s-harbour.carry-held")).expect("the folder goes");
    let _other = holds_done(&skiff, "s-harbour").expect("a process takes hold of it");
    let listed = lock_listed(4242, hold_stands(&skiff));
    locks_listed(&procs, &listed, &[(4242, "sleep")]);
    fs::remove_file(dir.path().join("held").join("5e551011.json")).expect("its hold goes");
    drop(join);
    let (given, _let_go) = given_and_held(dir.path(), failing).await;
    assert_eq!(
        given[given.len() - 3..],
        ["pi", "--session", "s-harbour"],
        "it is started here again: {given:?}"
    );
    assert!(
        word_left(&skiff, "s-harbour").is_some(),
        "and its word stands"
    );
}

// One a carry may hold is left to it as before, and the log names
// the process, so whoever reads it knows what to end where it is
// none: this node itself, whatever name the list gives it, a program
// of mycelium's name, as a carry the person typed is, and one whose
// program's name can't be read.
#[tokio::test]
async fn a_done_file_a_carry_may_hold_is_left_to_it_and_the_log_names_the_process() {
    let own = std::process::id();
    let itself = format!("process {own} (sleep), which is this node");
    let cases: [(u32, Option<&str>, &str); 3] = [
        (
            4243,
            Some("mycelium"),
            "process 4243 (mycelium), a program of mycelium's name",
        ),
        (own, Some("sleep"), &itself),
        (
            4244,
            None,
            "process 4244, whose program's name can't be read",
        ),
    ];
    for (process, program, named) in cases {
        let programs: Vec<(u32, &str)> = program.map(|name| (process, name)).into_iter().collect();
        let listed = |stands| lock_listed(process, stands);
        let (told, said) = Box::pin(left_held(listed, &programs)).await;
        assert!(told.contains(LEFT_TO_A_CARRY), "{named}: {told}");
        let words = format!(
            "is held by {named}, so it is left as a carry's; where it is none, ending that \
             process lets the hold go"
        );
        assert!(
            said.iter().any(|line| line.ends_with(&words)),
            "{words}: {said:?}"
        );
    }
}

// And one the list names no holder of is left as a carry's too, the
// log saying that it names none: a list that holds no line, a lock on
// another file or on another device's file of that number, one that
// only waits for the hold, a lock of another kind, and lines that
// say no process or no place.
#[tokio::test]
async fn a_done_file_the_list_of_locks_names_no_holder_of_is_left_as_a_carrys() {
    type Listed = fn((u32, u32, u64)) -> String;
    let cases: [(&str, Listed); 7] = [
        ("no line", |_| String::new()),
        ("another file", |(major, minor, inode)| {
            lock_listed(4242, (major, minor, inode + 1))
        }),
        ("another device", |(major, minor, inode)| {
            lock_listed(4242, (major + 1, minor, inode))
        }),
        ("one that waits", |stands| {
            lock_listed(4242, stands).replacen("1: ", "1: -> ", 1)
        }),
        ("another kind", |stands| {
            lock_listed(4242, stands).replacen("FLOCK ", "POSIX ", 1)
        }),
        ("no process", |stands| {
            lock_listed(4242, stands).replacen(" 4242 ", " -1 ", 1)
        }),
        ("no place", |stands| {
            let line = lock_listed(4242, stands);
            line[..line.find(" 4242 ").expect("its process") + 5].to_owned() + "\n"
        }),
    ];
    for (how, listed) in cases {
        let (told, said) = Box::pin(left_held(listed, &[(4242, "sleep")])).await;
        assert!(told.contains(LEFT_TO_A_CARRY), "{how}: {told}");
        let words = "is held, and the system's list of locks names no process that holds it, \
                     so it is left as a carry's";
        assert!(
            said.iter().any(|line| line.ends_with(words)),
            "{how}: {said:?}"
        );
    }
}

// Three keepers' row of 9 December 2026: the name the system gives a
// process is its program file's, cut at fifteen bytes, so a mycelium
// installed under another file's name, as a wrapper leaves it, read
// as no carry's, and its session would have been started here while
// that carry held its done file. One whose name holds mycelium's, or
// is the name this node's own process runs under, is left as a
// carry's.
#[tokio::test]
async fn a_done_file_held_under_a_wrapped_name_or_the_nodes_own_is_left_as_a_carrys() {
    let own = std::process::id();
    let cases: [(&[(u32, &str)], &str); 2] = [
        (
            &[(4245, ".mycelium-wrapp")],
            "process 4245 (.mycelium-wrapp), a program of mycelium's name",
        ),
        (
            &[(4246, "heron"), (own, "heron")],
            "process 4246 (heron), a program of this node's own name",
        ),
    ];
    for (programs, named) in cases {
        let holder = programs[0].0;
        let listed = move |stands| lock_listed(holder, stands);
        let (told, said) = Box::pin(left_held(listed, programs)).await;
        assert!(told.contains(LEFT_TO_A_CARRY), "{named}: {told}");
        let words = format!(
            "is held by {named}, so it is left as a carry's; where it is none, ending that \
             process lets the hold go"
        );
        assert!(
            said.iter().any(|line| line.ends_with(&words)),
            "{words}: {said:?}"
        );
    }
}

/// Stands tern in skiff's realm as a machine no link reaches and none
/// spoke of since skiff's node began: one a carry found in reach
/// that went out of it since.
fn tern_out_of_reach(skiff: &Shared<Memory>) {
    let tern = facts::Machine {
        state: Readiness::Unreachable,
        ..facts::measure("tern", &facts::Sources::nowhere())
    };
    skiff
        .store
        .put_machine(&tern)
        .expect("what it said is kept");
}

/// What ends as a carry skiff's node carries on by itself has ended:
/// handed to `carry_on` as what it lets go once the carry is over
/// and its orderer told, with the end that hears it go.
fn carried_to_its_end() -> (Option<Box<dyn Send>>, tokio::sync::oneshot::Receiver<()>) {
    let (going, ended) = tokio::sync::oneshot::channel::<()>();
    (Some(Box::new(going)), ended)
}

/// Waits for a carry skiff's node carries on by itself to end, as
/// `ended` hears what it was handed let go ([`carried_to_its_end`]),
/// and answers what the holder in `dir` was given where a session
/// was started again, that start held for real until what comes
/// with it is dropped. No future of the test's runs that carry, so
/// between its looks for what the holder was given it waits on the
/// carry's end alone. One not over in time is stopped, as a node
/// stopping ends its carries, and fails the test once it has ended:
/// left running it is carried on for up to an hour, and a failed
/// assertion would wait on it.
async fn carried_on_ends(
    skiff: &Shared<Memory>,
    dir: &Path,
    mut ended: tokio::sync::oneshot::Receiver<()>,
) -> (Option<Vec<String>>, LetGo) {
    let mut given: Option<Vec<String>> = None;
    let mut let_go = LetGo::default();
    let (began, mut stopped, mut over) = (std::time::Instant::now(), None, false);
    loop {
        // Written whole beside it and renamed, so read whole; looked
        // for once more as the carry ends.
        if let (None, Ok(said)) = (&given, fs::read_to_string(dir.join("given"))) {
            let said: Vec<String> = said.lines().map(str::to_owned).collect();
            let (holder, program) = holds_for_real(&dir.join("held"), given_after(&said, "--id"));
            let_go.0.extend([holder, program]);
            given = Some(said);
        }
        if over {
            break;
        }
        tokio::select! {
            _ = &mut ended => over = true,
            () = tokio::time::sleep(Duration::from_millis(10)) => {}
        }
        match stopped {
            None if began.elapsed() > PATIENCE => {
                skiff
                    .stopped
                    .store(true, std::sync::atomic::Ordering::Relaxed);
                stopped = Some(std::time::Instant::now());
            }
            Some(at) if at.elapsed() > PATIENCE => panic!("the carry never ended, though stopped"),
            _ => {}
        }
    }
    assert!(stopped.is_none(), "the carry ends in time, unstopped");
    (given, let_go)
}

/// Has skiff's node carry `session` on to tern as `by` ordered it,
/// saying `why`, the order vouched for as the person's and the carry
/// never whole, and waits for that carry to end
/// ([`carried_on_ends`]), answering what that answers.
async fn carried_on_by_its_node(
    skiff: &Shared<Memory>,
    dir: &Path,
    (session, began): (Session, jiff::Timestamp),
    (by, why): (&str, &str),
) -> (Option<Vec<String>>, LetGo) {
    let places = Places {
        quests: dir.join("quests"),
        scratch: skiff.scratch.clone().expect("it shares a scratch"),
        home: dir.join("home"),
        state: dir.join("state"),
    };
    let ordered = crate::carry::Ordered {
        by: by.to_owned(),
        why: why.to_owned(),
    };
    let vouched = Vouched {
        by: By::Person,
        charged: None,
        unfenced: None,
        sprouted_from: None,
    };
    let (going, ended) = carried_to_its_end();
    skiff.carry_on(
        (vec![session], false, began),
        (QUEST.to_owned(), "tern".to_owned(), Arc::new(places)),
        (ordered, None),
        vouched,
        going,
    );
    carried_on_ends(skiff, dir, ended).await
}

// Every carry a node carries on, a session's own, an orchestrator's
// or one it made to ease its machine, ends in `carry_on`, which lets
// go what the carry held of the handover before the node does what a
// failed carry asks of it: kept, the node would wait on a hold its
// own process has and leave the done file as a carry's, its session
// closed. Until 9 December 2026 no test ran `carry_on`, each calling
// what it calls once the carry has ended (a lead's bar and a security
// reader's door of that day). Never whole: a whole carry runs the
// harness's own program for what no session held, which no test
// starts. What is counted is counted once the carry's own task has
// ended, so nothing it tells comes after (two keepers' row).
#[tokio::test]
async fn a_carry_the_node_carries_on_lets_its_holds_go_before_its_session_is_brought_back() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, session, began) = carried_on(dir.path(), "WCJQSG");
    tern_out_of_reach(&skiff);
    // Skiff's own asks would be a fenced agent's, which starts
    // nothing here: what the carry asks, and what brings its session
    // back, is asked as who asked the carry was judged.
    skiff.vouched = Some(Arc::new(Vouched {
        by: By::Agent(crate::declared::Kind::Fence),
        charged: None,
        unfenced: None,
        sprouted_from: None,
    }));
    let ordered = ("WCJQSG", "skiff is short of memory");
    let (given, _let_go) =
        carried_on_by_its_node(&skiff, dir.path(), (session, began), ordered).await;

    let told = told_orderer(&skiff);
    for words in [
        "failed at its share step",
        "tern went out of reach once the carry found it",
        "Nothing was started on tern, so HARBOR runs again here, on skiff, and was asked \
         to go on.",
    ] {
        assert!(told.contains(words), "{words}: {told}");
    }
    let given = given.expect("its holder is given a start");
    assert_eq!(
        given[given.len() - 3..],
        ["pi", "--session", "s-harbour"],
        "the session is started again from its log: {given:?}"
    );
    let word = word_left(&skiff, "s-harbour").expect("the word is left for its log to open by");
    assert_eq!(
        (&word["to"], &word["step"]),
        (&json!("tern"), &json!("share")),
        "naming where the carry went and the step the carry itself said: {word}"
    );
    assert_eq!(
        stands_as(&skiff),
        (json!("failed"), json!("share")),
        "its carry stands failed, at the step"
    );
    let asked = said_to(&skiff, "HARBOR");
    assert_eq!(
        asked.iter().map(|one| one.intent).collect::<Vec<_>>(),
        [Some(Intent::Question)],
        "and the session itself is asked to go on, once: {asked:?}"
    );
    assert!(
        holds_done(&skiff, "s-harbour").is_some(),
        "neither the carry nor the node holds its done file any more"
    );
}

// The carry itself, run for real, asks for the hold on what it
// gathered: where another has its told session's done file, it goes
// no further and says so as its push fails, and the node, which then
// finds the done file still another's, starts that session nowhere
// and tells its orderer both.
#[tokio::test]
async fn a_carry_the_node_carries_on_goes_no_further_with_a_done_file_another_holds() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, session, began) = carried_on(dir.path(), "WCJQSG");
    let _other = holds_done(&skiff, "s-harbour").expect("another carry holds it");
    let ordered = ("WCJQSG", "skiff is short of memory");
    let (given, _let_go) =
        carried_on_by_its_node(&skiff, dir.path(), (session, began), ordered).await;

    let told = told_orderer(&skiff);
    for words in [
        "failed at its push step",
        "HARBOR's done file is held by another carry, which starts it where it goes or \
         fails saying so, or by this machine's node as it brings that session back here, \
         so this carry goes no further",
        "HARBOR doesn't run again here, on skiff: another carry holds its done file, so it \
         may start it where it goes, and nothing is started here.",
    ] {
        assert!(told.contains(words), "{words}: {told}");
    }
    assert_eq!(given, None, "no holder is given anything to start");
    assert_eq!(
        word_left(&skiff, "s-harbour"),
        None,
        "and no word says nothing of it started, which would keep that carry from starting it"
    );
    assert_eq!(
        stands_as(&skiff),
        (json!("failed"), json!("push")),
        "its carry stands failed, at the step"
    );
}

// The person's carry of a room's seat to the room beside it is
// carried on by the room's node (a lead's ruling of 9 December
// 2026), kept as every person's carry is, by the word `person`,
// which is no cell's address. Where nothing starts there its
// session runs here again, as any the node carries on does, and no
// finding goes to a cell spelled as that word.
#[tokio::test]
async fn a_persons_carry_the_node_carries_on_brings_its_session_back_and_tells_no_address() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, session, began) = carried_on(dir.path(), "person");
    tern_out_of_reach(&skiff);
    skiff.vouched = Some(Arc::new(Vouched {
        by: By::Agent(crate::declared::Kind::Fence),
        charged: None,
        unfenced: None,
        sprouted_from: None,
    }));
    let ordered = ("person", "");
    let (given, _let_go) =
        carried_on_by_its_node(&skiff, dir.path(), (session, began), ordered).await;

    let given = given.expect("its holder is given a start");
    assert_eq!(
        given[given.len() - 3..],
        ["pi", "--session", "s-harbour"],
        "the session is started again from its log: {given:?}"
    );
    assert_eq!(
        stands_as(&skiff),
        (json!("failed"), json!("share")),
        "its carry stands failed, at the step"
    );
    let asked = said_to(&skiff, "HARBOR");
    assert_eq!(
        asked.iter().map(|one| one.intent).collect::<Vec<_>>(),
        [Some(Intent::Question)],
        "and the session itself is asked to go on, once: {asked:?}"
    );
    let addressed = said_to(&skiff, "person");
    assert!(
        addressed.is_empty(),
        "nobody ordered it, so no cell is told how it ended: {addressed:?}"
    );
}

// A node told to stop answers nothing more that a carry it carries
// on asks of it, and the step that asked fails in the words that say
// so. Whoever ordered the carry may stand on another machine, so
// those words name the machine whose node stopped, and the record
// keeps them as the step's why, for a node started since to tell.
#[tokio::test]
async fn whoever_ordered_a_carry_hears_which_machines_node_stopped_as_it_carried_on() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, session, began) = carried_on(dir.path(), "WCJQSG");
    skiff
        .stopped
        .store(true, std::sync::atomic::Ordering::Relaxed);
    let ordered = ("WCJQSG", "skiff is short of memory");
    let (_given, _let_go) =
        carried_on_by_its_node(&skiff, dir.path(), (session, began), ordered).await;
    let told = told_orderer(&skiff);
    let opens = "The carry of HARBOR (QEST-20261115-HARBOR) to tern that you ordered failed at \
                 its share step, and skiff's node carries it no further: skiff's node stopped. ";
    assert!(
        told.starts_with(opens),
        "its orderer was told: {told}; where it was to open: {opens}"
    );
    let kept = fs::read_to_string(&skiff.carries).expect("skiff's record of its carries");
    let why = r#""why":"skiff's node stopped""#;
    assert!(
        kept.contains(why),
        "its record keeps: {kept}; where the failed step's why was wanted as {why}"
    );
}

/// Stands tern in skiff's realm as a machine ready to take a start,
/// as one a carry's share reached stands.
pub(super) fn tern_stands_ready(skiff: &Shared<Memory>) {
    let tern = facts::Machine {
        state: Readiness::Ready,
        ..facts::measure("tern", &facts::Sources::nowhere())
    };
    skiff
        .store
        .put_machine(&tern)
        .expect("what it said is kept");
}

/// What skiff's node answers the start that arrives HARBOR's session
/// at tern, where tern's end of their link, played here on the
/// `Carry` connection such an end opens, answers it `refusal`, or
/// ends having answered nothing where there is none: the start went
/// to that link, and this is all that came back.
async fn arrival_asked_of_tern(skiff: &Shared<Memory>, refusal: Option<&str>) -> String {
    tern_stands_ready(skiff);
    let carry = json!({"Carry": {"machine": "tern", "reopens": true}});
    let (mut lines, mut writing) = carried::carried(skiff, &carry).await;
    let mut arriving = std::pin::pin!(arrival_answered(skiff));
    let asked = carried::handed(&mut lines, &mut arriving).await;
    assert!(
        asked["asked"].get("Start").is_some(),
        "the start went to tern's link: {asked}"
    );
    if let Some(refusal) = refusal {
        let answer = json!({"ask": asked["ask"], "reply": {"Err": refusal}});
        carried::said(&mut writing, &answer).await;
    } else {
        drop(writing);
        drop(lines);
    }
    tokio::time::timeout(PATIENCE, arriving)
        .await
        .expect("what became of it comes back")
        .expect_err("nothing started on tern")
}

/// What the end of a link opens its refusal of an arrival with, and
/// what follows, as a room beside says it of a carry its maker told
/// it nothing of.
fn nothing_started_on_tern() -> String {
    format!(
        "{}tern starts no arrival for skiff: nothing read here says the end that made \
         tern told of a carry of {QUEST} from skiff to it",
        crate::wire::NOTHING_STARTED
    )
}

/// What the holder in `dir` is given as skiff brings HARBOR's
/// session back once its carry failed at its start step saying
/// `why`, the carry then standing failed by the step that says
/// nothing began where it went.
async fn comes_back(
    skiff: &Shared<Memory>,
    dir: &Path,
    (session, began): (&Session, jiff::Timestamp),
    why: &str,
) {
    let why = format!("HARBOR didn't start on tern: {why}");
    let failing = carry_fails(skiff, (session, began), "WCJQSG", ("start", &why));
    let (given, _let_go) = given_and_held(dir, Box::pin(failing)).await;
    assert_eq!(
        given[given.len() - 3..],
        ["pi", "--session", "s-harbour"],
        "its holder is given pi's bare resume of it: {given:?}"
    );
    assert_eq!(
        stands_as(skiff),
        (json!("failed"), json!("start-unsent")),
        "its carry stands failed, by the step a harness believes of a start that began \
         nothing"
    );
    assert!(
        told_orderer(skiff).contains(
            "Nothing was started on tern, so HARBOR runs again here, on skiff, and was asked \
             to go on."
        ),
        "and its orderer hears it runs here again"
    );
}

// The steward's bar of 9 December 2026: a room beside that refuses
// must leave the seat running where it was, never down in a
// handover. A start that went to the link was taken as one that may
// have begun there, whatever came back, so the room beside's own
// refusal of the arrival left the carry failed at its start step and
// the session closed here: the very case the bar names (found by its
// writer laying out a run, before any ran). The end of a link opens
// such a refusal with the wire's words for an ask that started
// nothing and never will, and where every start the carry asked came
// back so, the session runs here again.
#[tokio::test]
async fn a_carry_the_machine_beside_refused_to_start_as_nothing_started_brings_its_session_back() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, session, began) = carried_on(dir.path(), "WCJQSG");
    harness_knows_unsent(&skiff);
    let why = arrival_asked_of_tern(&skiff, Some(&nothing_started_on_tern())).await;
    assert!(
        crate::wire::nothing_started(&why),
        "in the wire's own words: {why}"
    );
    comes_back(&skiff, dir.path(), (&session, began), &why).await;
}

// What tern's own node refuses before it begins anything, its end
// sending the words back as they came, proves as much: the node
// reads those refusals so already, to place a start elsewhere with
// nothing begun twice.
#[tokio::test]
async fn a_carry_whose_start_the_machine_it_went_to_declined_brings_its_session_back() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, session, began) = carried_on(dir.path(), "WCJQSG");
    harness_knows_unsent(&skiff);
    let declined = format!("tern{DECLINED_NOW}it is being stopped");
    let why = arrival_asked_of_tern(&skiff, Some(&declined)).await;
    comes_back(&skiff, dir.path(), (&session, began), &why).await;
}

// A start no link took was said to no machine: the link to tern
// went as the carry's start was asked, and nothing began there.
#[tokio::test]
async fn a_carry_whose_start_no_link_took_brings_its_session_back() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, session, began) = carried_on(dir.path(), "WCJQSG");
    harness_knows_unsent(&skiff);
    tern_stands_ready(&skiff);
    let why = tokio::time::timeout(PATIENCE, arrival_answered(&skiff))
        .await
        .expect("it is answered with no link to wait on")
        .expect_err("no link reaches tern");
    assert!(
        !why.starts_with("nowhere"),
        "placement chose tern, which no link reaches: {why}"
    );
    comes_back(&skiff, dir.path(), (&session, began), &why).await;
}

/// Skiff's carry of HARBOR's session, failed at its start step
/// saying `why`, brings none back: no holder is given anything, the
/// carry stands failed at that step, and its orderer hears a start
/// may have been asked.
async fn brings_none_back(
    skiff: &Shared<Memory>,
    dir: &Path,
    (session, began): (&Session, jiff::Timestamp),
    why: &str,
) {
    let why = format!("HARBOR didn't start on tern: {why}");
    let failing = carry_fails(skiff, (session, began), "WCJQSG", ("start", &why));
    tokio::time::timeout(PATIENCE, Box::pin(failing))
        .await
        .expect("what the node does of its failing ends in time");
    assert!(
        !dir.join("given").exists(),
        "no holder is given anything to start"
    );
    assert!(
        told_orderer(skiff).contains("A start may have been asked on tern by that step"),
        "and its orderer hears a start may have been asked"
    );
    assert_eq!(
        stands_as(skiff),
        (json!("failed"), json!("start")),
        "its carry stands failed at its start step"
    );
}

// The wire's words speak for the one ask they answer, so they bring
// a session back only where every ask of the start came back in
// them (a lead's term of 9 December 2026). An ask the link took and
// never answered may have been handed on: a guess there could start
// a session twice.
#[tokio::test]
async fn a_carry_whose_start_went_to_a_link_that_ended_unanswered_brings_none_back() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, session, began) = carried_on(dir.path(), "WCJQSG");
    harness_knows_unsent(&skiff);
    let why = arrival_asked_of_tern(&skiff, None).await;
    brings_none_back(&skiff, dir.path(), (&session, began), &why).await;
}

// One ask answered that nothing started says nothing of another
// answered otherwise.
#[tokio::test]
async fn a_carry_with_one_ask_refused_as_nothing_started_and_one_otherwise_brings_none_back() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, session, began) = carried_on(dir.path(), "WCJQSG");
    harness_knows_unsent(&skiff);
    let unbegun = arrival_asked_of_tern(&skiff, Some(&nothing_started_on_tern())).await;
    assert!(
        crate::wire::nothing_started(&unbegun),
        "one in the wire's own words: {unbegun}"
    );
    let why = arrival_asked_of_tern(&skiff, Some("tern has no room for it")).await;
    brings_none_back(&skiff, dir.path(), (&session, began), &why).await;
}

// And where each of two asks of the start came back in the wire's
// words, the count holds for both: no start of the carry began
// anywhere, and its session runs here again.
#[tokio::test]
async fn a_carry_with_two_asks_both_refused_as_nothing_started_brings_its_session_back() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, session, began) = carried_on(dir.path(), "WCJQSG");
    harness_knows_unsent(&skiff);
    let first = arrival_asked_of_tern(&skiff, Some(&nothing_started_on_tern())).await;
    let why = arrival_asked_of_tern(&skiff, Some(&nothing_started_on_tern())).await;
    assert!(
        crate::wire::nothing_started(&first) && crate::wire::nothing_started(&why),
        "each in the wire's own words: {first}; {why}"
    );
    comes_back(&skiff, dir.path(), (&session, began), &why).await;
}

/// What skiff's record keeps, on its node's last line that HARBOR's
/// carry failed, of where that failure arose; null where it keeps
/// none.
pub(super) fn arose_kept(skiff: &Shared<Memory>) -> Value {
    let kept = fs::read_to_string(&skiff.carries).expect("its record reads");
    (kept.lines())
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .rfind(|line| line.get("failed").is_some() && line.get("session").is_none())
        .map(|line| line["where"].clone())
        .expect("the failure is kept")
}

// Our council on the hold of a machine a carry failed at (000295,
// 11 December 2026), a term of the mover's turn-on: the node keeps
// a start that began nowhere by one step, whoever refused it, so a
// look to ease this machine held a room for a start this node
// refused itself and said the carry failed there. The node now
// keeps, beside that step, where the failure arose, as it counted
// each start: a start the room's own end refused arose there.
#[tokio::test]
async fn a_start_the_worker_machine_beside_refused_is_kept_as_a_failure_arisen_there() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, session, began) = carried_on(dir.path(), "WCJQSG");
    harness_knows_unsent(&skiff);
    let why = arrival_asked_of_tern(&skiff, Some(&nothing_started_on_tern())).await;
    comes_back(&skiff, dir.path(), (&session, began), &why).await;
    assert_eq!(
        arose_kept(&skiff),
        json!("there"),
        "tern's end refused it, and the record says where"
    );
}

// The same of a start the machine's own node declined before it
// began anything, and of one no link took: neither is this node's
// refusal, and each says the room takes none now.
#[tokio::test]
async fn a_start_declined_where_it_went_or_that_no_link_took_is_kept_as_arisen_there() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let declined = dir.path().join("declined");
    let (skiff, session, began) = carried_on(&declined, "WCJQSG");
    harness_knows_unsent(&skiff);
    let said = format!("tern{DECLINED_NOW}it is being stopped");
    let why = arrival_asked_of_tern(&skiff, Some(&said)).await;
    comes_back(&skiff, &declined, (&session, began), &why).await;
    assert_eq!(
        arose_kept(&skiff),
        json!("there"),
        "tern's node declined it"
    );
    let untaken = dir.path().join("untaken");
    let (skiff, session, began) = carried_on(&untaken, "WCJQSG");
    harness_knows_unsent(&skiff);
    tern_stands_ready(&skiff);
    let why = tokio::time::timeout(PATIENCE, arrival_answered(&skiff))
        .await
        .expect("it is answered with no link to wait on")
        .expect_err("no link reaches tern");
    comes_back(&skiff, &untaken, (&session, began), &why).await;
    assert_eq!(arose_kept(&skiff), json!("there"), "no link reached tern");
}

/// The word skiff's record keeps of where its carry failed, the
/// carry's one start answered nowhere by skiff's own placement,
/// which knows no tern, and its session brought back in `dir`.
pub(super) async fn kept_of_a_start_placed_nowhere(dir: &Path) -> Value {
    let (skiff, session, began) = carried_on(dir, "WCJQSG");
    harness_knows_unsent(&skiff);
    let why = arrival_answered(&skiff)
        .await
        .expect_err("skiff knows no tern to start it on");
    assert!(why.starts_with(NOWHERE), "by its own placement: {why}");
    comes_back(&skiff, dir, (&session, began), &why).await;
    arose_kept(&skiff)
}

// And a start this node's own placement answered nowhere was said
// to no machine, and was kept as arisen here, as a start the
// person's stop or the limits pacing agents refused is. But
// placement answers for the one machine the carry named, so a look
// to ease this machine then held every carry half an hour for one
// room that filled or went stale while a session left, and nothing
// went to a room beside it with room (our council, 000297, 11
// December 2026, and a term of the mover's turn-on). It is kept by
// a word of its own, as placed on no machine. Where a later ask of
// the same carry came back refused by the room, the carry says
// there: one such answer is the room's own word that it takes none.
#[tokio::test]
async fn a_start_placed_nowhere_here_is_kept_as_unplaced_unless_the_machine_refused_one_too() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    assert_eq!(
        Box::pin(kept_of_a_start_placed_nowhere(&dir.path().join("alone"))).await,
        json!("unplaced"),
        "tern was asked nothing, and it was skiff's placement that had no tern"
    );
    let both = dir.path().join("both");
    let (skiff, session, began) = carried_on(&both, "WCJQSG");
    harness_knows_unsent(&skiff);
    let nowhere = arrival_answered(&skiff)
        .await
        .expect_err("skiff knows no tern to start it on");
    assert!(
        nowhere.starts_with(NOWHERE),
        "the first by placement: {nowhere}"
    );
    let why = arrival_asked_of_tern(&skiff, Some(&nothing_started_on_tern())).await;
    comes_back(&skiff, &both, (&session, began), &why).await;
    assert_eq!(
        arose_kept(&skiff),
        json!("there"),
        "tern's end refused the second, and the record says there"
    );
}

// What that word must leave be, each passing before it was written:
// a carry that failed at a step the node reads nothing more of
// keeps no word of where. Its push failed on this machine; and a
// start a link answered otherwise than that nothing began may run
// where it went, which the step says already.
#[tokio::test]
async fn a_carry_failed_at_its_push_or_at_a_start_that_may_run_keeps_no_word_of_where() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let pushed = dir.path().join("push");
    let (skiff, session, began) = carried_on(&pushed, "WCJQSG");
    let failing = carry_fails(&skiff, (&session, began), "WCJQSG", ("push", "it failed"));
    let _held = given_and_held(&pushed, Box::pin(failing)).await;
    assert_eq!(
        arose_kept(&skiff),
        Value::Null,
        "a push says nothing of where"
    );
    let asked = dir.path().join("start");
    let (skiff, session, began) = carried_on(&asked, "WCJQSG");
    harness_knows_unsent(&skiff);
    let why = arrival_asked_of_tern(&skiff, Some("tern has no room for it")).await;
    brings_none_back(&skiff, &asked, (&session, began), &why).await;
    assert_eq!(
        arose_kept(&skiff),
        Value::Null,
        "nor does a start that may run"
    );
}

// An ask under a name an earlier carry's ask went out by, and was
// never answered, goes where the first went. Whatever it is
// answered, the first may have been handed on, and a later carry
// counts only its own starts: so the answer of an ask again proves
// nothing of the start.
#[tokio::test]
async fn a_start_asked_again_under_a_name_an_earlier_carry_left_unanswered_brings_none_back() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, session, began) = carried_on(dir.path(), "WCJQSG");
    harness_knows_unsent(&skiff);
    let lost = arrival_asked_of_tern(&skiff, None).await;
    assert!(
        !crate::wire::nothing_started(&lost),
        "the first went unanswered: {lost}"
    );
    // As a later carry of the same done file counts its starts: each
    // carry the node carries on is given a count of its own as it
    // begins, which this lays by hand, since a second carry of this
    // session would have the first's steps run to their end.
    skiff.carry_starts = Some(Arc::default());
    let why = arrival_asked_of_tern(&skiff, Some(&nothing_started_on_tern())).await;
    assert!(
        crate::wire::nothing_started(&why),
        "the ask again in the wire's own words: {why}"
    );
    brings_none_back(&skiff, dir.path(), (&session, began), &why).await;
}

// 10 December 2026: a cell's own carry to a room beside failed
// there, its node brought it back by itself six minutes on, and it
// stood dark another six. The start named no folder, so its pi
// opened in the account's home, and pi offers to fork a session
// opened from another folder than the one it was made in: it stood
// at that question where nobody saw it. So a carry's line keeps the
// folder its session's presence says it runs in, as it is told.
#[tokio::test]
async fn a_carry_s_line_keeps_the_folder_its_session_ran_in() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    let mut also = parked_off();
    also["cwd"] = json!("/basin/trees/harbour-lane");
    let machines = (
        paid_room("skiff", &["remote", "big"]),
        paid_room("tern", &["remote"]),
    );
    let (shared, _handover) = easing_a_room_beside(&socket, &also, machines).await;
    let _stops = Stops(shared.stopped.clone());
    let acted = shared.act_to_ease(true, harbour_chosen_to_tern()).await;
    assert_eq!(acted["refused"], Value::Null, "the carry is made: {acted}");
    let line = carry_kept(&socket);
    assert_eq!(
        line["folder"],
        json!("/basin/trees/harbour-lane"),
        "its line keeps where it ran: {line}"
    );
}

// The same day: the start that brings a session back names the
// folder its carry's line keeps, a full path as it is and one under
// home as one within it, so its pi opens where its session was
// made and asks nothing. A line that keeps none, as one kept before
// this was, names none, and nor does one that climbs out of where
// it says it is.
#[test]
fn the_start_that_brings_a_session_back_names_the_folder_its_carry_s_line_keeps() {
    let back_in = |also: Value| {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (skiff, _session, _began) = carried_on_saying(dir.path(), "HARBOR", &also);
        skiff.back_start("s-harbour").folder
    };
    assert_eq!(
        back_in(json!({})),
        None,
        "a line that keeps none names none"
    );
    assert_eq!(
        back_in(json!({"folder": "/basin/trees/harbour-lane"})),
        Some(PathBuf::from("/basin/trees/harbour-lane")),
        "a full path as it is"
    );
    assert_eq!(
        back_in(json!({"folder": "src/harbour"})),
        Some(PathBuf::from("src/harbour")),
        "one under home as one within it"
    );
    for climbing in [
        json!("/basin/trees/../../etc"),
        json!("../harbour"),
        json!(""),
        json!(7),
    ] {
        assert_eq!(
            back_in(json!({"folder": climbing})),
            None,
            "{climbing} names no folder"
        );
    }
    // The newest carry of it from here is the one read: an older
    // one's folder is where it ran a stay ago, another session's is
    // not its own, and one from another machine is that machine's.
    let dir = tempfile::tempdir().expect("a temporary folder");
    let also = json!({"folder": "/basin/trees/older-lane"});
    let (skiff, _session, began) = carried_on_saying(dir.path(), "HARBOR", &also);
    let later = |seconds: i64, session: &str, from: &str, folder: &str| {
        let at = began + jiff::SignedDuration::from_secs(seconds);
        json!({"at": at.to_string(), "by": "HARBOR", "session": session,
               "address": "HARBOR", "quest": QUEST, "from": from, "to": "tern",
               "why": "skiff is short of memory", "fence": "none", "folder": folder})
    };
    for carry in [
        later(1, "s-harbour", "skiff", "/basin/trees/harbour-lane"),
        later(2, "s-quay", "skiff", "/basin/trees/quay-lane"),
        later(3, "s-harbour", "wren", "/basin/trees/wren-lane"),
    ] {
        ordered::keep(&skiff.carries, &carry).expect("the carry is kept");
    }
    assert_eq!(
        skiff.back_start("s-harbour").folder,
        Some(PathBuf::from("/basin/trees/harbour-lane")),
        "its newest carry from here says where"
    );
}

// And where its node brings it back, its holder is told that
// folder: the session's log is opened where the session was made.
#[tokio::test]
async fn a_session_is_brought_back_in_the_folder_its_carry_s_line_keeps() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let lane = dir.path().join("lane");
    fs::create_dir_all(&lane).expect("the folder it ran in");
    let also = json!({"folder": lane});
    let (skiff, session, began) = carried_on_saying(dir.path(), "HARBOR", &also);
    let why = "pi-carry failed: the snapshot was refused";
    let failing = carry_fails(&skiff, (&session, began), "HARBOR", ("push", why));
    tokio::pin!(failing);
    let given = holder_given(dir.path(), &mut failing).await;
    let held = given_after(&given, "--id").to_owned();
    let mut let_go = LetGo::default();
    let (holder, program) = holds_for_real(&dir.path().join("held"), &held);
    let_go.0.extend([holder, program]);
    tokio::time::timeout(PATIENCE, failing)
        .await
        .expect("it ends once its start is held");
    assert_eq!(
        given_after(&given, "--folder"),
        lane.to_str().expect("a path in words"),
        "its holder begins it where it ran: {given:?}"
    );
    assert_eq!(
        given[given.len() - 3..],
        ["pi", "--session", "s-harbour"],
        "by pi's bare resume of it, as before: {given:?}"
    );
}

// A machine may declare its agent by a path in the store, as the
// person's laptop does, or by a name that isn't `pi`. The session a
// failed carry left closed is brought back by that very program.
#[tokio::test]
async fn a_session_is_brought_back_by_the_agent_its_machine_declares() {
    for agent in ["/nix/store/vngi61n4-pi-windowed-1.6.1/bin/pi", "pi-claude"] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (mut skiff, session, began) = carried_on(dir.path(), "HARBOR");
        runs_commands(&mut skiff, dir.path());
        begun_later::declares(&skiff, |said| {
            said.agents.insert(skiff.realm.clone(), agent.to_owned());
        });
        let before = crate::lines::said().len();
        let failing = carry_fails(&skiff, (&session, began), "HARBOR", ("push", "it failed"));
        let mut failing = Box::pin(failing);
        let given = tokio::time::timeout(PATIENCE, async {
            loop {
                tokio::select! {
                    () = &mut failing => break None,
                    () = tokio::time::sleep(Duration::from_millis(10)) => {}
                }
                if let Ok(said) = fs::read_to_string(dir.path().join("given")) {
                    break Some(said.lines().map(str::to_owned).collect::<Vec<_>>());
                }
            }
        })
        .await
        .expect("its carry's failure is settled");
        let logged = crate::lines::said()[before..].join("\n");
        let given = given.unwrap_or_else(|| panic!("it is started here again: {logged}"));
        let held = given_after(&given, "--id");
        let (holder, program) = holds_for_real(&dir.path().join("held"), held);
        let _let_go = LetGo(vec![holder, program]);
        tokio::time::timeout(PATIENCE, failing)
            .await
            .expect("it ends once its start is held");
        assert_eq!(
            given[given.len() - 3..],
            [agent, "--session", "s-harbour"],
            "by the declared program's bare resume: {given:?}"
        );
    }
}

// The folder may be gone by the return, a lane's removed since. Its
// session is brought back all the same, at home as it was before a
// line kept any folder, and the log says so once, naming the folder
// and the session: where its pi then asks whether to fork it, the
// seat standing dark is found by one grep.
#[tokio::test]
async fn a_session_whose_kept_folder_is_gone_is_brought_back_at_home_and_the_log_says_so() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let gone = dir.path().join("gone");
    let also = json!({"folder": gone});
    let (skiff, session, began) = carried_on_saying(dir.path(), "HARBOR", &also);
    let before = crate::lines::said().len();
    let why = "pi-carry failed: the snapshot was refused";
    let failing = carry_fails(&skiff, (&session, began), "HARBOR", ("push", why));
    tokio::pin!(failing);
    let given = holder_given(dir.path(), &mut failing).await;
    let held = given_after(&given, "--id").to_owned();
    let mut let_go = LetGo::default();
    let (holder, program) = holds_for_real(&dir.path().join("held"), &held);
    let_go.0.extend([holder, program]);
    tokio::time::timeout(PATIENCE, failing)
        .await
        .expect("it ends once its start is held");
    let home = std::env::home_dir().expect("a home");
    assert_eq!(
        Path::new(given_after(&given, "--folder")),
        home,
        "it begins at home, as before: {given:?}"
    );
    let logged = crate::lines::said();
    let told: Vec<_> = logged[before..]
        .iter()
        .filter(|line| line.contains("has no folder"))
        .collect();
    let [told] = told.as_slice() else {
        panic!("the log says so once: {:?}", &logged[before..]);
    };
    for words in [
        format!("skiff has no folder {gone:?}"),
        "which the carry's line of the session \"s-harbour\" keeps".to_owned(),
        "so it is brought back at home".to_owned(),
    ] {
        assert!(told.contains(&words), "{words}: {told}");
    }
    assert_eq!(
        said_to(&skiff, "HARBOR").len(),
        1,
        "and it is asked once, as any brought back"
    );
}

// A session brought back names this machine alone, as a boot's
// return does, so no machine a provider offers would take it. Its
// start, where this machine didn't take it, ran every provider's
// program for its offers all the same. The node asks no provider of
// a session it brings back, and says why it runs nowhere.
#[tokio::test]
async fn a_session_brought_back_that_no_machine_takes_asks_no_provider_for_an_offer() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, session, began) = carried_on(dir.path(), "HARBOR");
    let run = begun_later::asks_a_provider(&mut skiff, dir.path());
    runs_commands(&mut skiff, dir.path());
    begun_later::declares(&skiff, |said| said.sessions_at_most = Some(0));
    let before = crate::lines::said().len();
    let failing = carry_fails(&skiff, (&session, began), "HARBOR", ("push", "it failed"));
    tokio::time::timeout(PATIENCE, failing)
        .await
        .expect("it ends with nothing started");
    assert!(
        !dir.path().join("given").exists(),
        "no holder is given anything to start"
    );
    let logged = crate::lines::said()[before..].join("\n");
    assert!(
        logged.contains("nowhere"),
        "no machine takes it, by placement's word: {logged}"
    );
    assert!(!run.exists(), "and no provider's program was run for it");
}

// A machine that declares a mark to keep new work off itself, as a
// room about to be swapped does, refused the start that brings back
// a session whose carry from it failed before anything started: it
// names this machine alone and tolerated nothing, so the session,
// closed here for its carry, then ran nowhere. A return is no new
// seat, as a boot's is none, so that start tolerates each such mark.
#[tokio::test]
async fn a_session_brought_back_begins_on_a_machine_marked_against_new_work() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, session, began) = carried_on(dir.path(), "HARBOR");
    runs_commands(&mut skiff, dir.path());
    begun_later::declares(&skiff, |said| {
        said.taints = vec![crate::declared::Taint {
            key: "stepping".to_owned(),
            effect: crate::declared::Effect::Never,
            why: "takes no new seat until swapped".to_owned(),
        }];
    });
    let marks = skiff.measure().declared.map(|declared| declared.taints);
    assert!(
        matches!(marks.as_deref(), Some([mark]) if mark.effect == crate::declared::Effect::Never),
        "skiff says the mark of itself, and it refuses: {marks:?}"
    );
    let before = crate::lines::said().len();
    let failing = carry_fails(&skiff, (&session, began), "HARBOR", ("push", "it failed"));
    let mut failing = Box::pin(failing);
    let given = tokio::time::timeout(PATIENCE, async {
        loop {
            tokio::select! {
                () = &mut failing => break None,
                () = tokio::time::sleep(Duration::from_millis(10)) => {}
            }
            if let Ok(said) = fs::read_to_string(dir.path().join("given")) {
                break Some(said.lines().map(str::to_owned).collect::<Vec<_>>());
            }
        }
    })
    .await
    .expect("its carry's failure is settled");
    let logged = crate::lines::said()[before..].join("\n");
    let given = given.unwrap_or_else(|| panic!("it is started here again: {logged}"));
    let (holder, program) = holds_for_real(&dir.path().join("held"), given_after(&given, "--id"));
    let _let_go = LetGo(vec![holder, program]);
    tokio::time::timeout(PATIENCE, failing)
        .await
        .expect("it ends once its start is held");
    assert_eq!(
        given[given.len() - 3..],
        ["pi", "--session", "s-harbour"],
        "by pi's bare resume: {given:?}"
    );
}
