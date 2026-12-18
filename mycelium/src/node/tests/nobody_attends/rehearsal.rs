//! The tests of a start that says its session is a rehearsal: the
//! word goes every road the word that nobody attends a session
//! goes, on the one carriage, and neither takes the other's place.
//!
//! A rehearsal runs the true road by which a session asks the
//! person and must never reach them, so its node alone says which
//! session is one: by the book's line of the start, whoever said
//! the word, and of every hold a session started so ends up in.
//! Each case speaks the word as a line does, so the key stands in
//! one place.

use super::*;

/// The key a start, a sprout, a line and a row say the word under.
const WORD: &str = "rehearsal";

/// The key a link writes the word under, in the presence of a
/// session on another machine.
const WRITTEN_AS: &str = "rehearsalAs";

// What a node says of a rehearsal once it runs.
mod row;

/// `said`, a start, a sprout or a line, saying the word as well.
fn rehearsing(mut said: Value) -> Value {
    said[WORD] = json!(true);
    said
}

/// `start` as an asker or a relaying node sends it, saying its
/// session is a rehearsal: written and read as a line is.
fn a_rehearsal(start: &Start) -> Start {
    let said = rehearsing(serde_json::to_value(start).expect("a start is JSON"));
    serde_json::from_value(said).expect("a start reads, whatever it says of a rehearsal")
}

/// A start the person asked just now, as the book keeps one, saying
/// the word where `said`.
fn booked_just_now(said: bool) -> Value {
    let line = asked_just_now(false);
    if said { rehearsing(line) } else { line }
}

/// What each of `lines` says under the word.
fn words_of(lines: &[Value]) -> Vec<Option<&Value>> {
    lines.iter().map(|line| line.get(WORD)).collect()
}

/// A start of pi for tern, asked as an agent's session asks one.
async fn asks_tern(skiff: &Shared<Memory>, command: &[&str]) -> Reply {
    let asked = Start {
        work: work(vec![Need::Machine("tern".to_owned())]),
        command: command.iter().map(|word| (*word).to_owned()).collect(),
        ..start_of_skiff()
    };
    let agent = By::Agent(crate::declared::Kind::None);
    let by = (agent, Some("s-asker".to_owned()));
    skiff.counted(by, asked, 0, Whither::Placed, None).await
}

// The word only makes a start stricter, so a machine keeps it of
// any relay, proved or not, and a start that says nothing of it is
// booked with no such word.
#[tokio::test]
async fn a_start_saying_it_is_a_rehearsal_is_booked_so_whichever_relay_says_it() {
    for (marked, says) in [
        ((MAKER, true, true), true),
        ((BESIDE, true, false), true),
        ((MAKER, false, true), true),
        ((MAKER, true, true), false),
    ] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (link, fenced) = a_machine(dir.path(), Keeps::AsAWorker, false);
        let plain = declaring_none(&fenced);
        let said = if says { a_rehearsal(&plain) } else { plain };
        let began = relayed_as(&link, dir.path(), marked, said).await;
        assert!(began.is_ok(), "{marked:?}'s relay begins: {began:?}");
        let booked = booked_last(dir.path());
        assert_eq!(
            booked.get(WORD),
            says.then_some(json!(true)).as_ref(),
            "{marked:?}'s relay, saying the word where {says}, as it is booked: {booked}"
        );
    }
}

// A rehearsal's own lanes are rehearsals: the node says the word
// itself of a sprout asked from a hold its book keeps so, whatever
// the sprout said, and of no other.
#[tokio::test]
async fn a_sprout_asked_from_a_rehearsals_hold_is_booked_as_one_though_it_says_nothing() {
    for said in [true, false] {
        let booked = sprouted_from_a_hold_booked_as(&booked_just_now(said), sprout_on_skiff).await;
        assert_eq!(
            booked.get(WORD),
            said.then_some(json!(true)).as_ref(),
            "the lane sprouted from a hold booked as a rehearsal where {said}: {booked}"
        );
    }
}

/// The sprout [`sprout_on_skiff`] makes of `dir`, saying its
/// session is a rehearsal.
fn a_sprout_of_a_rehearsal(dir: &Path) -> Sprout {
    let said = serde_json::to_value(sprout_on_skiff(dir)).expect("a sprout is JSON");
    serde_json::from_value(rehearsing(said)).expect("a sprout reads that says it is a rehearsal")
}

// The hand that rehearses says so as it sprouts, from a hold that
// is no rehearsal: the sprout's word is its start's.
#[tokio::test]
async fn a_sprout_that_says_it_is_a_rehearsal_is_booked_so_from_a_hold_that_is_none() {
    let booked =
        sprouted_from_a_hold_booked_as(&booked_just_now(false), a_sprout_of_a_rehearsal).await;
    assert_eq!(
        booked.get(WORD),
        Some(&json!(true)),
        "the lane is booked as a rehearsal: {booked}"
    );
}

// A start asked at the node's own socket from a rehearsal's hold is
// relayed saying so, a gate asked from it says nothing, since it
// begins no session, and once a newer start of that hold says
// nothing a start asked from it says nothing.
#[tokio::test]
async fn a_start_asked_from_a_rehearsals_hold_is_relayed_saying_so_and_a_gate_is_not() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, relayed) = asked_from_a_hold(dir.path()).await;
    booked_here(&skiff, &booked_just_now(true));
    let began = asks_tern(&skiff, &["pi"]).await;
    assert!(began.is_ok(), "tern's node answers the start: {began:?}");
    drop(asks_tern(&skiff, &["nix-offload", "answer", QUEST, COMMIT]).await);
    booked_here(&skiff, &booked_just_now(false));
    let began = asks_tern(&skiff, &["pi"]).await;
    assert!(began.is_ok(), "and the one after: {began:?}");
    let relayed = relayed.lock().expect("no test panicked holding it").clone();
    assert_eq!(
        words_of(&relayed),
        [Some(&json!(true)), None, None],
        "a start from a rehearsal's hold, a gate from it, and a start once the hold is \
         none: {relayed:?}"
    );
}

// A fork of a rehearsal is a rehearsal, whoever asks it: what it
// would put to the person is what its source would have.
#[tokio::test]
async fn a_fork_of_a_session_in_a_rehearsals_hold_is_booked_as_one() {
    for said in [true, false] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        logged(dir.path(), "s-here");
        let skiff = forking_skiff(dir.path(), &[("s-here", "HERE01", "skiff")], By::Person);
        booked_here(&skiff, &booked_just_now(said));
        let held = Some(HELD.to_owned());
        let source = Session {
            held,
            ..listed(&skiff, "s-here")
        };
        skiff.lock().state.set_sessions(vec![source]);
        let brief = Duration::from_millis(20);
        let (_, forked, _let_go) = forked_held(&skiff, dir.path(), fork_of("s-here"), brief).await;
        let booked = booked_as(dir.path(), &forked);
        assert_eq!(
            booked.get(WORD),
            said.then_some(json!(true)).as_ref(),
            "the fork of a session in a hold booked as a rehearsal where {said}: {booked}"
        );
    }
}

// A carry's line keeps the word as this node's book says it of the
// hold its session leaves, and as no caller's word: one handed in
// makes no session a rehearsal and takes the word from none.
#[tokio::test]
async fn a_carrys_line_keeps_that_its_session_is_a_rehearsal_as_the_book_says_it() {
    let ask = json!({"act": ordered::ACT, "to": "tern", "why": "to spread load"});
    for (said, handed) in [(true, json!(false)), (false, json!(true))] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let store = Memory::default();
        let machine = skiff_worker_machine(dir.path(), &store);
        booked_here(&machine, &booked_just_now(said));
        store.start_here("01b2", presence("01b2", "7WRKR1"), true);
        machine.read_sessions();
        let held = Some(HELD.to_owned());
        let target = Session {
            held,
            ..listed(&machine, "01b2")
        };
        let by = ("7WRKR1", ForWhom::AHold(None, crate::declared::Kind::Fence));
        let mut words = json!({"itself": true});
        words[WORD] = handed.clone();
        let judged = machine.carry_judged_from_here(&target, "7WRKR1", &ask, by, words);
        let line = judged.await.expect("the carry is judged").2;
        assert_eq!(
            line.get(WORD),
            said.then_some(json!(true)).as_ref(),
            "of a hold booked as a rehearsal where {said}, handed {handed}: {line}"
        );
    }
}

// The start a carry asks where its session lands is made anew. The
// node that asks it reads the word off the carry's line it kept;
// one whose line says nothing says nothing; and an arrival that
// says the word itself is relayed saying it.
#[tokio::test]
async fn an_arrival_sent_afar_says_it_is_a_rehearsal_where_its_carrys_line_does() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut skiff = skiff_asking_tern(dir.path(), &Memory::default(), &[]).await;
    let relayed = tern_keeping_what_it_is_asked(dir.path());
    skiff.carries = dir.path().join("carries.jsonl");
    let (now, why) = (jiff::SignedDuration::ZERO, "to spread load");
    let ferrys = rehearsing(carry_line(QUEST, "s-ferry", "tern", ("WCJQSG", why), now));
    let kelps = carry_line(QUEST, "s-kelp", "tern", ("person", ""), now);
    fs::write(&skiff.carries, format!("{ferrys}\n{kelps}\n")).expect("its carries are kept");
    let done = crate::carry::Done {
        session: "s-kelp".to_owned(),
        started_before: None,
    };
    let mut kelp = crate::carry::arriving(QUEST, "skiff", "tern", &done, None);
    kelp.once = None;
    let agents = By::Agent(crate::declared::Kind::None);
    let ferry = ordered_start(QUEST, "s-ferry", ("skiff", "tern"), why);
    for (by, start) in [
        ((agents, Some("s-asker".to_owned())), ferry),
        ((By::Person, None), kelp.clone()),
        ((By::Person, None), a_rehearsal(&kelp)),
    ] {
        let began = skiff.counted(by, start, 0, Whither::Placed, None).await;
        assert!(began.is_ok(), "tern's node answers it: {began:?}");
    }
    let relayed = relayed.lock().expect("no test panicked holding it").clone();
    assert_eq!(
        words_of(&relayed),
        [Some(&json!(true)), None, Some(&json!(true))],
        "the arrival of a carry whose line says so, of one whose line says nothing, and \
         one that says it itself: {relayed:?}"
    );
}

// A carry that fails before any start leaves its session closed,
// and the node brings it back by a start of its own making, which
// says the word where the carry's line does, and only for `true`.
#[tokio::test]
async fn a_rehearsal_brought_back_after_its_carry_failed_is_started_as_one() {
    for (kept, started) in [
        (Some(json!(true)), Some(json!(true))),
        (Some(json!(false)), None),
        (None, None),
    ] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (skiff, _session, _began) = carried_on(dir.path(), "WCJQSG");
        let mut newest = json!({"session": "s-harbour", "address": "HARBOR", "by": "WCJQSG",
                                "from": "skiff", "to": "tern", "quest": QUEST, "fence": "none",
                                "why": "skiff is short of memory"});
        newest["at"] = json!(jiff::Timestamp::now().to_string());
        if let Some(kept) = &kept {
            newest[WORD] = kept.clone();
        }
        ordered::keep(&skiff.carries, &newest).expect("the carry is kept");
        let back = serde_json::to_value(skiff.back_start("s-harbour")).expect("a start is JSON");
        assert_eq!(
            back.get(WORD),
            started.as_ref(),
            "the start that brings back a session whose carry's line says {kept:?}: {back}"
        );
    }
}

// A boot ends every hold. The line the node kept of a rehearsal's
// hold keeps the word, the start that begins the session again is
// booked saying it, and the line of the hold it runs in again keeps
// it in turn.
#[tokio::test]
async fn a_rehearsal_begun_again_after_a_boot_is_started_as_one_and_its_line_says_so() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = booted(dir.path());
    let kept = rehearsing(json!({"ran": "none"}));
    left_by_a_boot(&skiff, dir.path(), "o1", ("s-one", "LANE01"), &kept);
    skiff.settle_carries();
    let (given, _let_go) = begun(dir.path(), 1).await;
    asked(dir.path(), "o1").await;
    let again = given_after(&given[0], "--id");
    let booked = booked_last(dir.path());
    assert_eq!(
        booked.get(WORD),
        Some(&json!(true)),
        "the start that begins it again is booked as a rehearsal: {booked}"
    );
    comes_back::stands_in(
        &skiff.store,
        dir.path(),
        ("s-one", "LANE01"),
        again,
        &json!({}),
    );
    judged(&skiff).await;
    skiff.tell_idle();
    let line = line(dir.path(), again).expect("the hold it runs in again has a line");
    assert_eq!(
        line.get(WORD),
        Some(&json!(true)),
        "and that hold's line keeps the word: {line}"
    );
}

// The line of a hold keeps the word as the node's book says it of
// that hold's start, and never as its session's presence does.
#[tokio::test]
async fn a_hold_the_book_keeps_as_a_rehearsals_has_a_line_that_says_so() {
    for said in [true, false] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let skiff = booted(dir.path());
        comes_back::holds(dir.path(), HELD, &json!({}));
        booked_here(&skiff, &booked_just_now(said));
        let mut says = json!({});
        says[WORD] = json!(!said);
        comes_back::stands_in(&skiff.store, dir.path(), ("s-p1", "LANE01"), HELD, &says);
        skiff.read_sessions();
        skiff.tell_idle();
        let line = line(dir.path(), HELD).expect("its line is kept");
        assert_eq!(
            line.get(WORD),
            said.then_some(json!(true)).as_ref(),
            "of a hold booked as a rehearsal where {said}, whose session says {says}: {line}"
        );
    }
}

// A line laid as a hold here resumes a session keeps the word the
// old line said, so a second boot before that session stands there
// begins it as a rehearsal.
#[tokio::test]
async fn a_line_laid_as_a_hold_resumes_keeps_that_its_session_is_a_rehearsal() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = booted(dir.path());
    let kept = rehearsing(json!({"ran": "none"}));
    left_by_a_boot(&skiff, dir.path(), "o1", ("s-one", "LANE01"), &kept);
    comes_back::holds(
        dir.path(),
        "n1",
        &json!({"command": ["pi", "--session", "s-one"]}),
    );
    let none = looks_and_begins_none(&skiff, dir.path()).await;
    assert!(none, "no start is asked beside the hold that resumes it");
    let line = line(dir.path(), "n1").expect("the hold that resumes it has a line");
    assert_eq!(
        line.get(WORD),
        Some(&json!(true)),
        "with the old line's word: {line}"
    );
}

// Neither word stands in for the other: a start that says both is
// booked with both, and one that says either alone with that one.
#[tokio::test]
async fn a_start_that_says_both_words_is_booked_with_both_and_either_alone_with_itself() {
    for (unattended, rehearsal) in [(true, true), (true, false), (false, true)] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (link, fenced) = a_machine(dir.path(), Keeps::AsAWorker, false);
        let mut said = serde_json::to_value(declaring_none(&fenced)).expect("a start is JSON");
        for (word, says) in [("unattended", unattended), (WORD, rehearsal)] {
            if says {
                said[word] = json!(true);
            }
        }
        let said: Start = serde_json::from_value(said).expect("a start reads with either word");
        let began = relayed_as(&link, dir.path(), (MAKER, true, true), said).await;
        assert!(began.is_ok(), "its maker's relay begins: {began:?}");
        let booked = booked_last(dir.path());
        assert_eq!(
            (booked.get("unattended"), booked.get(WORD)),
            (
                unattended.then_some(json!(true)).as_ref(),
                rehearsal.then_some(json!(true)).as_ref()
            ),
            "a start saying nobody attends it where {unattended} and that it is a rehearsal \
             where {rehearsal}: {booked}"
        );
    }
}

// Where no person works, the arrival of a carry home told on a
// link's word is taken as the person's only where it is word for
// word the start that carry asks. That it says its session is a
// rehearsal only makes the start stricter, so one that says it is
// taken as the person's all the same, and booked with the word.
#[tokio::test]
async fn an_arrival_home_that_says_it_is_a_rehearsal_is_still_taken_as_the_persons() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    let store = Memory::default();
    let _held = a_machine_made_by_tern(&store, &socket).await;
    let told = steered(&socket, "HARBOR", carried_to("tern"), true).await;
    assert!(told.is_ok(), "the carry home is told: {told:?}");
    let home = a_rehearsal(&arrival_of("s-harbour", "tern"));
    let (_, booked) = asked_and_booked(&socket, home, "rehearsal").await;
    assert_eq!(
        (&booked["by"], booked.get(WORD)),
        (&json!("Person"), Some(&json!(true))),
        "the arrival home that says it is a rehearsal is booked as the person's: {booked}"
    );
}

/// Why `said` reads as no `T`, or nothing where it reads as one.
fn refused<T: serde::de::DeserializeOwned>(said: &Value) -> Option<String> {
    serde_json::from_value::<T>(said.clone())
        .err()
        .map(|why| why.to_string())
}

// A word of another shape fails the start or the sprout whole, as
// the word that nobody attends a session does: one read without it
// would begin a session whose asks reach the person. The refusal
// names the word and the two values it takes.
#[test]
fn a_start_or_a_sprout_whose_word_is_neither_true_nor_false_is_told_what_it_takes() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let start = serde_json::to_value(start_of_skiff()).expect("a start is JSON");
    let sprout = serde_json::to_value(sprout_on_skiff(dir.path())).expect("a sprout is JSON");
    let kinds = ["a string", "a number", "null", "a list", "an object"];
    let shapes = [
        json!("yes"),
        json!(1),
        json!(null),
        json!([true]),
        json!({"so": true}),
    ];
    for (said, kind) in shapes.into_iter().zip(kinds) {
        let takes = format!(
            "a start's {WORD} is true or false and this one says {kind}: say true where its \
             session is a rehearsal, or leave the word out"
        );
        let (mut start, mut sprout) = (start.clone(), sprout.clone());
        (start[WORD], sprout[WORD]) = (said.clone(), said);
        assert_eq!(
            (refused::<Start>(&start), refused::<Sprout>(&sprout)),
            (Some(takes.clone()), Some(takes)),
            "a start and a sprout that say {WORD} as {kind}"
        );
    }
}

// A start, a sprout and the book's line are each written as they
// were said: with the word where it was said, and with no such key
// where nothing was, so every line this build writes of a session
// that is no rehearsal is one a node from before the word reads.
#[test]
fn a_start_a_sprout_and_a_line_are_written_again_as_they_were_said_of_a_rehearsal() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let start = serde_json::to_value(start_of_skiff()).expect("a start is JSON");
    let sprout = serde_json::to_value(sprout_on_skiff(dir.path())).expect("a sprout is JSON");
    let line = json!({"at": 1, "by": "Person", "started_by": null});
    for said in [false, true] {
        let says = |plain: &Value| {
            if said {
                rehearsing(plain.clone())
            } else {
                plain.clone()
            }
        };
        let (start, sprout, line) = (says(&start), says(&sprout), says(&line));
        let read = |kind: &str, written: Result<Value, serde_json::Error>| {
            written.unwrap_or_else(|why| panic!("{kind} that says the word where {said}: {why}"))
        };
        let as_start = serde_json::from_value::<Start>(start.clone()).map(|one| json!(one));
        let as_sprout = serde_json::from_value::<Sprout>(sprout.clone()).map(|one| json!(one));
        let as_line = serde_json::from_value::<starts::Kept>(line.clone()).map(|one| json!(one));
        assert_eq!(
            (
                read("a start", as_start).get(WORD),
                read("a sprout", as_sprout).get(WORD),
                read("a line", as_line).get(WORD)
            ),
            (start.get(WORD), sprout.get(WORD), line.get(WORD)),
            "a start, a sprout and a line, each saying the word where {said}"
        );
    }
}
