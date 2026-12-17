//! Where a node's look to ease its own machine may carry a session,
//! as the node hands the look its machines: a node held to a file of
//! the only machines it carries onto (`--eases-onto-file`) hands the
//! look no machine but its own while the file names none, so the look
//! chooses no carry, however much room another machine says it has;
//! and a machine where a carry of this node's failed at its start or
//! its answer within the half hour is carried to by no look, by the
//! record of carries as each look reads it, so a node started again
//! holds the same; a share holds its machine only where the line
//! kept of it says the failure arose there, a start this node
//! refused itself, kept as arisen here, holds no machine by name
//! and every carry of the look for a half hour of its own, and a
//! start its placement answered nowhere, kept as unplaced, holds
//! the machine its carry named alone.

use std::collections::BTreeSet;

use super::*;

// When those looks begin: once the node has read its sessions.
mod after_the_read;
// Which system the node's own carry takes a strict session to.
mod systems;
// Who may ask a strict session's carry to another system: nobody.
mod asked;

/// What a session off the person's screen for half an hour, with
/// nothing the person wrote in it and each background run it keeps
/// marked, says of itself besides.
fn idle() -> Value {
    let left = jiff::Timestamp::now() - jiff::SignedDuration::from_mins(30);
    json!({
        "screen": {"focused": false, "since": left.to_string()},
        "driven": false, "leases": {"background": true},
    })
}

// The mover's first carry from a person's machine is to be shown with
// the node held to a file that names no machine until a hand writes
// one room into it (11 December 2026). No case handed a look the set
// such a file gives: this pins that it carries nowhere by it, beside
// a node made alike carrying once its set names the room.
#[tokio::test]
async fn a_look_held_to_a_file_that_names_no_machine_chooses_no_carry() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut looked = Vec::new();
    for (case, only) in [
        ("none", BTreeSet::new()),
        ("tern", BTreeSet::from(["tern".to_owned()])),
    ] {
        let socket = dir.path().join(case).join("work.sock");
        let shared = easing_skiff_with(&socket, &["remote"], &idle(), &harbour_quests()).await;
        // As the node hands them: each machine the file names is one
        // it eases onto, and the only ones.
        let lines = looks_over_onto(&shared, &socket, (&only, Some(&only))).await;
        let to = lines
            .iter()
            .find(|line| line["choice"] == "carry")
            .and_then(|line| line["to"].as_str())
            .map(str::to_owned);
        let why = lines.last().and_then(|line| line["why"].as_str());
        looked.push((to, why.map(str::to_owned), lines));
    }
    let (to, why, lines) = &looked[0];
    assert_eq!(
        *to, None,
        "a file that names no machine: tern has room, and nothing is carried: {lines:?}"
    );
    assert!(
        why.as_deref().is_some_and(|why| why.starts_with(
            "no machine with room is a peer or a worker named on skiff taking carries it \
             may carry to"
        )),
        "and its last line says no machine may take one: {lines:?}"
    );
    assert!(
        lines.iter().all(|line| line["choice"] == "nothing"),
        "nor is any session put to sleep for it, over on its processor alone: {lines:?}"
    );
    let (to, _, lines) = &looked[1];
    assert_eq!(
        to.as_deref(),
        Some("tern"),
        "a node made alike, its set naming tern, carries there: {lines:?}"
    );
}

// The pin above lays two nodes made alike, each handed one set as
// the workers it was told by name and as its file's. This lays one
// node held to a file that names none until its fourteenth look:
// over for as long as it must be, it carries nowhere at each look
// before, and to tern at the first look whose file names it. It is
// handed tern among the workers told by name throughout, a set the
// look reads for a lent worker alone, which tern is not: so this
// pins the file's set narrowing one node's looks, and nothing of
// one set winning over another.
#[tokio::test]
async fn a_look_carries_to_a_machine_only_once_its_file_names_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    let shared = easing_skiff_with(&socket, &["remote"], &idle(), &harbour_quests()).await;
    over_its_processor(&socket);
    let (none, tern) = (BTreeSet::new(), BTreeSet::from(["tern".to_owned()]));
    let named_from = ease::HOT_FOR.as_mins() + 3;
    let began = jiff::Timestamp::now() - jiff::SignedDuration::from_mins(named_from + 1);
    let mut easing = Easing::default();
    let mut carried = Vec::new();
    for minute in 0..=named_from {
        let at = began + jiff::SignedDuration::from_mins(minute);
        shared
            .store
            .put_machine(&tern_with_room(at))
            .expect("what it said is kept");
        let only = if minute < named_from { &none } else { &tern };
        let (line, _) = shared
            .look_to_ease(
                &mut easing,
                (&tern, Some(only)),
                easing::Sampler::default(),
                at,
            )
            .await;
        let line = line.filter(|line| line["choice"] == "carry");
        carried.extend(line.map(|line| (minute, line["to"].clone())));
    }
    assert_eq!(
        carried,
        [(named_from, json!("tern"))],
        "it carries to tern at no look before its file names tern, and at the first that does"
    );
}

/// Skiff's node, over its processor, its one session parked in the
/// background, with the file its record of carries is kept in, which
/// holds a carry `by` made of another session to `to`, ordered
/// `ordered` minutes ago; with that carry's id, and now.
async fn after_a_carry(
    socket: &Path,
    (by, to): (&str, &str),
    ordered: i64,
) -> (Shared<Memory>, PathBuf, String, jiff::Timestamp) {
    let shared = easing_skiff_shared(socket, &parked_off()).await;
    over_its_processor(socket);
    let carry = carry_line(
        "QEST-20261115-QUAY",
        "s-quay",
        to,
        (by, "to ease skiff"),
        jiff::SignedDuration::from_mins(ordered),
    );
    let id = format!("s-quay:{}", carry["at"].as_str().expect("its time"));
    let carries = socket.with_file_name("carries.jsonl");
    fs::write(&carries, format!("{carry}\n")).expect("the carries are kept");
    (shared, carries, id, jiff::Timestamp::now())
}

/// Adds to `carries` the node's own line that the carry `id` failed
/// at `step`, said at `said`, as the node keeps one.
fn fails(carries: &Path, id: &str, step: &str, said: jiff::Timestamp) {
    let failure = kept::failure(id, (step, "nothing answered there"), None, said);
    let kept = fs::read_to_string(carries).expect("the carries read");
    fs::write(carries, format!("{kept}{failure}\n")).expect("the failure is kept");
}

/// A node's easing begun from what `carries` holds at `now`, as a
/// node's is at its start, told four carries a day: so its first
/// look is the first look of a node started again.
fn begun_from(carries: &Path, now: jiff::Timestamp) -> Easing {
    let kept = kept::read(carries, now - ease::DAY).expect("the carries read");
    Easing::after(&kept, Vec::new(), 4)
}

/// The lines skiff's node keeps of a look a minute over the thirteen
/// minutes up to now, tern saying it has room at each, with when its
/// record last says a carry failed. Its record of carries holds a
/// carry `by` made to `to`, ordered `ordered` minutes ago
/// ([`after_a_carry`]), and the node's own line for each of
/// `failed`, that the carry failed at that step, said so many
/// minutes ago; its looks begin from that record ([`begun_from`]).
async fn looks_after_a_failure(
    socket: &Path,
    (by, to): (&str, &str),
    ordered: i64,
    failed: &[(&str, i64)],
) -> (Vec<Value>, jiff::Timestamp) {
    let (shared, carries, id, now) = after_a_carry(socket, (by, to), ordered).await;
    let mut said = now;
    for (step, ago) in failed {
        said = now - jiff::SignedDuration::from_mins(*ago);
        fails(&carries, &id, step, said);
    }
    let mut easing = begun_from(&carries, now);
    let began = now - jiff::SignedDuration::from_mins(12);
    let lines = looks_from(&shared, &mut easing, began, (0, 13), true).await;
    (lines, said)
}

/// What a look says of tern while a carry of skiff's node that
/// failed there at `step`, kept at `said`, holds it.
fn held(step: &str, said: jiff::Timestamp) -> String {
    format!(
        "a carry from skiff to tern failed at its {step} at {said}, so none is carried to \
         tern within 30 minutes of that"
    )
}

// Until 11 December 2026 nothing kept a look from a machine the last
// carry had just failed at: five minutes on it chose the next session
// for the same machine, so a room that started none, or answered for
// none, was handed one after another, twelve an hour. The record of
// carries holds each failure, so the hold is read from it at each
// look, the first of a node started again among them. Our council
// on the first cut of this (000294, the same day) found it read past
// the step the node keeps for a start that provably began nothing,
// `start-unsent`: the room that refuses an arrival in so many words,
// and the second line a node keeps of a carry failed at its answer
// once the room answers that it began no session. Both are laid
// here, and each is said as the carry's start, as a cell is told it.
#[tokio::test]
async fn a_machine_a_carry_just_failed_at_is_carried_to_by_no_look() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let own = ease::by("skiff");
    for (case, failed) in [
        ("start", &[("start", 8)][..]),
        ("answer", &[("answer", 8)][..]),
        ("refused", &[("start-unsent", 8)][..]),
        ("began none", &[("answer", 8), ("start-unsent", 7)][..]),
    ] {
        let socket = dir.path().join(case).join("work.sock");
        let (lines, said) = looks_after_a_failure(&socket, (&own, "tern"), 20, failed).await;
        assert!(
            lines.iter().all(|line| line["choice"] != "carry"),
            "{case}: a carry to tern failed minutes ago, and none goes there: {lines:?}"
        );
        let step = failed
            .last()
            .map_or("", |(step, _)| crate::carry::step_said(step));
        let why = lines.last().and_then(|line| line["why"].as_str());
        assert!(
            why.is_some_and(|why| why.contains(&held(step, said))),
            "{case}: and its last line says what holds tern, by its latest line: {lines:?}"
        );
    }
}

// The herd as it ran, which the case above never replays (our
// council, 000294): one node that carries, its carry failing between
// two of its looks. While the carry is on its way the look carries
// none; the look after the node keeps the failure must carry none
// to that machine either, and say why, so the failures are read at
// each look and not only as a node starts.
#[tokio::test]
async fn a_carry_that_fails_between_two_looks_holds_its_machine_from_the_next() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    let own = ease::by("skiff");
    let (shared, carries, id, now) = after_a_carry(&socket, (&own, "tern"), 20).await;
    let mut easing = begun_from(&carries, now);
    let began = now - jiff::SignedDuration::from_mins(12);
    let before = looks_from(&shared, &mut easing, began, (0, 11), true).await;
    assert!(
        before.iter().all(|line| line["choice"] != "carry"),
        "while its carry to tern is on its way it carries none: {before:?}"
    );
    let said = now - jiff::SignedDuration::from_secs(90);
    fails(&carries, &id, "start", said);
    let after = looks_from(&shared, &mut easing, began, (11, 13), true).await;
    assert!(
        after.iter().all(|line| line["choice"] != "carry"),
        "its carry to tern failed since its last look, and none goes there: {after:?}"
    );
    let why = after.last().and_then(|line| line["why"].as_str());
    assert!(
        why.is_some_and(|why| why.contains(&held("start", said))),
        "and the first look after says what holds tern: {after:?}"
    );
}

// What the hold above must leave be: a carry that failed at its push
// or its share, before any start was asked where it went, or at its
// close; one that failed where it went longer ago than the half
// hour; one that failed at another machine; and one another asker
// made say nothing of tern now, so the look carries there as it did.
#[tokio::test]
async fn a_failure_that_says_nothing_of_a_machine_now_holds_no_carry_to_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let own = ease::by("skiff");
    for (case, (by, to), ordered, failed) in [
        ("at its push", (own.as_str(), "tern"), 20, ("push", 8)),
        ("at its share", (own.as_str(), "tern"), 20, ("share", 8)),
        ("at its close", (own.as_str(), "tern"), 20, ("close", 8)),
        ("long ago", (own.as_str(), "tern"), 50, ("start", 45)),
        ("elsewhere", (own.as_str(), "osprey"), 20, ("start", 8)),
        ("another's", ("QUAY", "tern"), 20, ("start", 8)),
    ] {
        let socket = dir.path().join(case).join("work.sock");
        let (lines, _) = looks_after_a_failure(&socket, (by, to), ordered, &[failed]).await;
        let last = lines.last().expect("a line");
        assert_eq!(
            (&last["choice"], &last["to"]),
            (&json!("carry"), &json!("tern")),
            "{case}: tern takes the next: {lines:?}"
        );
    }
}

/// Adds to `carries` the node's own line that the carry `id` failed
/// at `step`, said at `said`, with the word its writer keeps beside
/// the step of where the failure arose.
fn fails_where(carries: &Path, id: &str, (step, arose): (&str, &str), said: jiff::Timestamp) {
    let mut failure = kept::failure(id, (step, "nothing answered there"), None, said);
    failure["where"] = json!(arose);
    let kept = fs::read_to_string(carries).expect("the carries read");
    fs::write(carries, format!("{kept}{failure}\n")).expect("the failure is kept");
}

/// The lines of skiff's looks ([`looks_after_a_failure`]) where its
/// record holds its own carry to tern and one line that the carry
/// failed at `step`, said eight minutes ago, its failure arisen
/// where `arose` says; with when that line was said.
async fn looks_after_one_where(
    socket: &Path,
    (step, arose): (&str, &str),
) -> (Vec<Value>, jiff::Timestamp) {
    looks_after_one_to(socket, ("tern", 8), (step, arose)).await
}

/// The same ([`looks_after_one_where`]), the carry gone to `to` and
/// its one failed line said `ago` minutes ago.
async fn looks_after_one_to(
    socket: &Path,
    (to, ago): (&str, i64),
    (step, arose): (&str, &str),
) -> (Vec<Value>, jiff::Timestamp) {
    let own = ease::by("skiff");
    let (shared, carries, id, now) = after_a_carry(socket, (&own, to), ago + 12).await;
    let said = now - jiff::SignedDuration::from_mins(ago);
    fails_where(&carries, &id, (step, arose), said);
    let mut easing = begun_from(&carries, now);
    let began = now - jiff::SignedDuration::from_mins(12);
    let lines = looks_from(&shared, &mut easing, began, (0, 13), true).await;
    (lines, said)
}

// Our council on the hold above (000295, 11 December 2026), a term
// of the mover's turn-on: a carry whose share failed because the
// room never came to hold the handover held nothing, so that room
// was still handed the next session each five minutes, each closed
// here and started here again. The carry's writer now says beside
// the step that the failure arose there, and such a share holds the
// room as a failed start does; the look says the share, not a start.
#[tokio::test]
async fn a_share_the_worker_machine_never_held_holds_that_machine() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    let (lines, said) = looks_after_one_where(&socket, ("share", "there")).await;
    assert!(
        lines.iter().all(|line| line["choice"] != "carry"),
        "tern never held the handover minutes ago, and none goes there: {lines:?}"
    );
    let why = lines.last().and_then(|line| line["why"].as_str());
    assert!(
        why.is_some_and(|why| why.contains(&held("share", said))),
        "and its last line says what holds tern, as the carry's share: {lines:?}"
    );
}

// The same council, the other term: the node keeps a start that
// began nowhere by one step, `start-unsent`, whether the room
// refused the arrival or this node refused the start itself as it
// admitted it: the person's stop or the limits pacing agents. The
// second held the room its half
// hour, and the look said a carry «failed at its start» at a room
// that was asked nothing: a stop of the person's own, laid to the
// room. Where the writer says the failure arose here, no machine
// is held by name. Until this case such a failure held nothing at
// all (our council, 000296, 11 December 2026, and a term of the
// mover's turn-on): what refused the start is this node's own, so
// the next session's start would be refused the same, and the look
// chose one each five minutes, each closed here and begun here
// again for nothing. So it holds every carry of the look, wherever
// the failed one was going, and says so of this machine. Until our
// council on that hold (000297, 11 December 2026) a start this
// node's placement answered nowhere was kept by the same word; it
// is kept as unplaced now and holds one machine, as the case of
// two rooms below has it.
#[tokio::test]
async fn a_start_this_node_refused_itself_holds_every_carry_and_blames_no_machine() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    for to in ["tern", "osprey"] {
        let socket = dir.path().join(to).join("work.sock");
        let (lines, said) = looks_after_one_to(&socket, (to, 8), ("start-unsent", "here")).await;
        assert!(
            lines.iter().all(|line| line["choice"] != "carry"),
            "to {to}: a start was refused here minutes ago, and none is carried: {lines:?}"
        );
        let why = lines.last().and_then(|line| line["why"].as_str());
        assert!(
            why.is_some_and(|why| why.contains(&held_here(said))),
            "to {to}: and its last line says what holds every carry: {lines:?}"
        );
        assert!(
            why.is_some_and(|why| !why.contains(&format!("to {to} failed"))),
            "to {to}: which says nothing against the machine it was going to: {lines:?}"
        );
    }
}

/// What a look says while a start skiff's node refused itself, kept
/// at `said`, holds every carry.
fn held_here(said: jiff::Timestamp) -> String {
    format!(
        "a carry from skiff failed at its start at {said}, before any machine was asked, \
         so none is carried within 30 minutes of that"
    )
}

// That hold's own half hour, to its look: a start refused here
// twenty-nine minutes before the last look holds at every look, and
// one refused thirty minutes before it is held at the look a minute
// short and lets the last look carry.
#[tokio::test]
async fn a_start_refused_here_holds_every_carry_for_thirty_minutes_and_no_longer() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let refused = ("start-unsent", "here");
    let held_still = dir.path().join("held").join("work.sock");
    let (lines, said) = looks_after_one_to(&held_still, ("tern", 29), refused).await;
    assert!(
        lines.iter().all(|line| line["choice"] != "carry")
            && (lines.last().and_then(|line| line["why"].as_str()))
                .is_some_and(|why| why.contains(&held_here(said))),
        "twenty-nine minutes on, every carry is held still: {lines:?}"
    );
    let lifted = dir.path().join("lifted").join("work.sock");
    let (lines, said) = looks_after_one_to(&lifted, ("tern", 30), refused).await;
    let [.., before, last] = &lines[..] else {
        panic!("two looks or more: {lines:?}");
    };
    assert!(
        (before["why"].as_str()).is_some_and(|why| why.contains(&held_here(said))),
        "a minute short of the half hour, every carry is held: {lines:?}"
    );
    assert_eq!(
        (&last["choice"], &last["to"]),
        (&json!("carry"), &json!("tern")),
        "and the look at the half hour carries: {lines:?}"
    );
}

// What the word of where must leave as it was, each passing on
// main's code, which reads no such word: a start that began nothing
// where it went holds as it did, and is said as the carry's start; a
// start or an answer holds whatever the word says; a share that
// failed here, or whose word is none this program writes, holds
// nothing, and a start that began nowhere whose word is no such
// word holds as one with no word does. So a node gone back to a
// main without the word reads a line that holds it as it read one
// before.
#[tokio::test]
async fn a_word_of_where_changes_no_other_failure() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    for (case, failed, holds) in [
        ("refused there", ("start-unsent", "there"), Some("start")),
        ("a start", ("start", "here"), Some("start")),
        ("an answer", ("answer", "here"), Some("answer")),
        ("no such word", ("start-unsent", "elsewhere"), Some("start")),
        ("a share here", ("share", "here"), None),
        ("a share, no such word", ("share", "elsewhere"), None),
    ] {
        let socket = dir.path().join(case).join("work.sock");
        let (lines, said) = looks_after_one_where(&socket, failed).await;
        let last = lines.last().expect("a line");
        match holds {
            Some(step) => assert!(
                lines.iter().all(|line| line["choice"] != "carry")
                    && (last["why"].as_str()).is_some_and(|why| why.contains(&held(step, said))),
                "{case}: tern is held, and said so: {lines:?}"
            ),
            None => assert_eq!(
                (&last["choice"], &last["to"]),
                (&json!("carry"), &json!("tern")),
                "{case}: tern takes the next: {lines:?}"
            ),
        }
    }
}

// A start refused where it went holds that machine and no other:
// one refused at osprey leaves tern to take the next, where a start
// this node refused itself holds every carry.
#[tokio::test]
async fn a_start_refused_where_it_went_holds_that_machine_alone() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    let (lines, _) = looks_after_one_to(&socket, ("osprey", 8), ("start-unsent", "there")).await;
    let last = lines.last().expect("a line");
    assert_eq!(
        (&last["choice"], &last["to"]),
        (&json!("carry"), &json!("tern")),
        "osprey refused the start, so tern takes the next: {lines:?}"
    );
}

/// `name`, ready with room for more as it said `at`, as tern is.
fn with_room(name: &str, at: jiff::Timestamp) -> facts::Machine {
    let mut machine = tern_with_room(at);
    name.clone_into(&mut machine.name);
    machine
}

/// The lines skiff's node keeps of a look a minute over the
/// thirteen minutes up to now, up to the first that chooses a
/// carry, tern and osprey each saying it has room at each. Its
/// record holds its own carry to `to`, and its line that the carry
/// failed at a start that began nowhere, said eight minutes ago,
/// its failure arisen where `arose` says.
async fn looks_at_two_machines(socket: &Path, to: &str, arose: &str) -> Vec<Value> {
    let own = ease::by("skiff");
    let (shared, carries, id, now) = after_a_carry(socket, (&own, to), 20).await;
    let said = now - jiff::SignedDuration::from_mins(8);
    fails_where(&carries, &id, ("start-unsent", arose), said);
    let mut easing = begun_from(&carries, now);
    let onto = BTreeSet::new();
    let mut lines = Vec::new();
    for minute in 0..13 {
        let at = now - jiff::SignedDuration::from_mins(12 - minute);
        for machine in ["tern", "osprey"] {
            (shared.store)
                .put_machine(&with_room(machine, at))
                .expect("what it said is kept");
        }
        let (line, _) = shared
            .look_to_ease(&mut easing, (&onto, None), easing::Sampler::default(), at)
            .await;
        let chose = line.as_ref().is_some_and(|line| line["choice"] == "carry");
        lines.extend(line);
        if chose {
            break;
        }
    }
    lines
}

// Our council on the hold of every carry (000297, 11 December
// 2026), and a term of the mover's turn-on: a start this node's
// placement answered nowhere was kept as arisen here, so with two
// rooms, one that filled or went stale while a session left held
// every carry half an hour, and nothing went to the other, which
// had room. Placement answers for the one machine the carry named.
// The word the node keeps of such a start, as its record held it
// of a carry it carried on, now holds that machine alone: of two
// rooms with room, whichever the carry named is left out, and the
// next look carries to the other.
#[tokio::test]
async fn a_start_placed_nowhere_for_one_machine_leaves_the_look_to_carry_to_the_other() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let folder = dir.path().join("kept");
    let kept = Box::pin(carry_failed::kept_of_a_start_placed_nowhere(&folder)).await;
    let arose = kept.as_str().expect("its record says where it arose");
    for (to, other) in [("tern", "osprey"), ("osprey", "tern")] {
        let socket = dir.path().join(to).join("work.sock");
        let lines = looks_at_two_machines(&socket, to, arose).await;
        let last = lines.last().expect("a line");
        assert_eq!(
            (&last["choice"], &last["to"]),
            (&json!("carry"), &json!(other)),
            "placement had no {to} minutes ago, kept as {arose}, and {other} has room: \
             {lines:?}"
        );
    }
}

// The half hour itself, which the cases above saw held at eight
// minutes and lifted at forty-three (our council, 000295): a
// failure said twenty-nine minutes before the last look holds at
// every look, and one said thirty minutes before it is held at the
// look a minute short of the half hour and carried to at the last,
// which reaches it to the second. Laid at thirty-one minutes, as
// this stood, it passed with the hold a minute longer (our
// council, 000296): the look before the last reached the half hour
// and the last was a minute past, whichever of the two carried.
#[tokio::test]
async fn a_failure_holds_its_machine_for_thirty_minutes_and_no_longer() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let own = ease::by("skiff");
    let held_still = dir.path().join("held").join("work.sock");
    let (lines, said) =
        looks_after_a_failure(&held_still, (&own, "tern"), 40, &[("start", 29)]).await;
    assert!(
        lines.iter().all(|line| line["choice"] != "carry")
            && (lines.last().and_then(|line| line["why"].as_str()))
                .is_some_and(|why| why.contains(&held("start", said))),
        "twenty-nine minutes on, tern is held still: {lines:?}"
    );
    let lifted = dir.path().join("lifted").join("work.sock");
    let (lines, said) = looks_after_a_failure(&lifted, (&own, "tern"), 40, &[("start", 30)]).await;
    let [.., before, last] = &lines[..] else {
        panic!("two looks or more: {lines:?}");
    };
    assert!(
        (before["why"].as_str()).is_some_and(|why| why.contains(&held("start", said))),
        "a minute short of the half hour, tern is held: {lines:?}"
    );
    assert_eq!(
        (&last["choice"], &last["to"]),
        (&json!("carry"), &json!("tern")),
        "and at the last look, the half hour to the second, it takes the next: {lines:?}"
    );
}
