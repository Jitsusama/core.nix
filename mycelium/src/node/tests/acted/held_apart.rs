//! An act whose machine declares how far apart its runs are held
//! (`apart_s`): asked sooner, it is refused in words that say what it
//! counts from, when that was and the second to ask it again at.
//! Each case asks as a client does, in the words of the wire.
//!
//! A node reads its machine's declaration at each ask and keeps each
//! act's end whatever it declared, so a case that wants an ask refused
//! for a run just ended lets the act run with no seconds declared and
//! then declares an hour: no case rests on how fast its machine asks.

use super::*;

/// The seconds into its day of the time of day `said` holds straight
/// after `lead`, written `HH:MM:SSZ`.
fn second_of_day_after(said: &str, lead: &str) -> u32 {
    let (_, rest) = said
        .split_once(lead)
        .unwrap_or_else(|| panic!("the refusal says «{lead}»: {said}"));
    let time = rest
        .get(..9)
        .unwrap_or_else(|| panic!("a time of day follows «{lead}»: {said}"));
    let parts: Vec<u32> = time
        .strip_suffix('Z')
        .unwrap_or_else(|| panic!("the time of day ends with its Z: {said}"))
        .split(':')
        .map(|part| part.parse().expect("digits"))
        .collect();
    let [hour, minute, second] = parts[..] else {
        panic!("a time of day is an hour, a minute and a second: {said}");
    };
    hour * 3600 + minute * 60 + second
}

/// Asks the act `name` of skiff's node at `socket` every few
/// milliseconds until it runs, and says how it ended: nothing says
/// when a node lets an act run that it holds apart, but its refusal's
/// own words, which the cases here read apart. Any other refusal is
/// the case's fault to say at once, not to wait out.
async fn asked_until_it_runs(socket: &Path, name: &str) -> Option<Ran> {
    let held = format!("skiff runs {name} no");
    tokio::time::timeout(PATIENCE, async {
        loop {
            match asked_through(socket.to_path_buf(), act_of(name, "skiff")).await {
                Ok(came) => break came.ended,
                Err(why) if why.starts_with(&held) => {
                    tokio::time::sleep(Duration::from_millis(20)).await;
                }
                Err(why) => panic!("{name} is refused for more than being held: {why}"),
            }
        }
    })
    .await
    .expect("the act runs once its node holds it no longer")
}

/// What an ask for the act `name` of skiff's node at `socket` is
/// refused with once none of its name runs: a run is held as running
/// for an instant after its asker read its end or let it go, so an
/// ask refused for that is asked again. Empty where it isn't refused.
async fn refused_once_none_runs(socket: &Path, name: &str) -> String {
    let running = format!("skiff runs {name} now");
    tokio::time::timeout(PATIENCE, async {
        loop {
            let asked = asked_through(socket.to_path_buf(), act_of(name, "skiff")).await;
            match asked.map(|came| came.ended) {
                Err(why) if why.starts_with(&running) => {
                    tokio::time::sleep(Duration::from_millis(5)).await;
                }
                other => break other.err().unwrap_or_default(),
            }
        }
    })
    .await
    .expect("the ask is answered once none of its name runs")
}

// An act may end what every cell of its machine leans on, as one that
// ends a watcher of files does: twenty cells that meet it deaf must not
// end it twenty times one after another. A node that has run none of
// an act counts from its own start, since it keeps nothing of the node
// before it.
#[tokio::test]
async fn an_act_held_apart_is_refused_by_a_node_just_started_saying_when_to_ask_it_again() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    declares_acts(
        &socket,
        &json!({"says-so": {"runs": [stored("printf"), "ran"], "apart_s": 3600}}),
    );
    let (_stop, _node) = alone(&Memory::default(), "skiff", &socket);
    asks_as_person(&socket);
    let refused = asked_through(socket.clone(), act_of("says-so", "skiff"))
        .await
        .err()
        .unwrap_or_default();
    let opens = "skiff runs says-so no sooner than 3600 s after its last run there ended, \
                 and its node, which has run none since it started at ";
    assert!(
        refused.starts_with(opens),
        "an act asked inside an hour of its node's start, on a machine that holds its \
         runs an hour apart, is refused saying its name, the seconds and what it counts \
         from: {refused:?}"
    );
    assert!(
        refused.contains(", counts from that start: nothing is queued, so ask it again at "),
        "it says the start is what it counts from, and that nothing is queued: {refused:?}"
    );
    assert!(
        refused.ends_with(", as `mycelium act says-so --on skiff`"),
        "and it ends by the ask that works, lettered with its name and machine: {refused:?}"
    );
    let started = second_of_day_after(&refused, "since it started at ");
    let again = second_of_day_after(&refused, ": nothing is queued, so ask it again at ");
    assert_eq!(
        again,
        (started + 3600) % 86400,
        "the second it says to ask again at is the hour on from the start it says: \
         {refused:?}"
    );
}

// The seconds count from the end of the act's last run, and are read
// at each ask: the act runs before any are declared, so the case rests
// on no run being fast, and it runs again once the seconds declared
// have passed, which nothing but an ask can show.
#[tokio::test]
async fn an_act_asked_again_inside_its_seconds_apart_is_refused_and_runs_once_they_passed() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    let printf = stored("printf");
    declares_acts(&socket, &json!({"says-so": {"runs": [printf, "ran"]}}));
    let (_stop, _node) = alone(&Memory::default(), "skiff", &socket);
    asks_as_person(&socket);
    let first = asked_through(socket.clone(), act_of("says-so", "skiff")).await;
    assert_eq!(
        first.map(|came| came.ended),
        Ok(Some(Ran::Exited(0))),
        "its first run, of an act that names no seconds yet, ends well"
    );
    declares_acts(
        &socket,
        &json!({"says-so": {"runs": [printf, "ran"], "apart_s": 3600}}),
    );
    let refused = refused_once_none_runs(&socket, "says-so").await;
    let opens = "skiff runs says-so no sooner than 3600 s after its last run there ended, \
                 which was at ";
    assert!(
        refused.starts_with(opens),
        "a second run asked inside the seconds its machine declares is refused, saying \
         its name, the seconds and that it counts from its last run's end: {refused:?}"
    );
    assert!(
        refused.ends_with(", as `mycelium act says-so --on skiff`"),
        "and it ends by the ask that works: {refused:?}"
    );
    assert!(
        refused.contains(
            ": nothing is queued, and that run may have mended what this ask was for, so \
             look again first and, where it still stands, ask it again at "
        ),
        "it says the run it counts from may have mended what the ask met, so to look \
         again before asking: {refused:?}"
    );
    let ended = second_of_day_after(&refused, "which was at ");
    let again = second_of_day_after(&refused, "where it still stands, ask it again at ");
    assert_eq!(
        again,
        (ended + 3600) % 86400,
        "the second it says to ask again at is the hour on from the end it says: \
         {refused:?}"
    );
    declares_acts(
        &socket,
        &json!({"says-so": {"runs": [printf, "ran"], "apart_s": 1}}),
    );
    let later = asked_until_it_runs(&socket, "says-so").await;
    assert_eq!(
        later,
        Some(Ran::Exited(0)),
        "and once the seconds its machine declares have passed it runs again"
    );
}

// A run whose program didn't start is a run ended, since that is what
// paces an act that can't start, asked by every cell that wants it.
#[tokio::test]
async fn an_act_whose_program_did_not_start_is_held_apart_from_that_as_from_any_end() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    let nowhere = dir.path().join("no-such-program");
    let nowhere = nowhere.to_str().expect("a path in words");
    declares_acts(&socket, &json!({"cannot": {"runs": [nowhere]}}));
    let (_stop, _node) = alone(&Memory::default(), "skiff", &socket);
    asks_as_person(&socket);
    let first = asked_through(socket.clone(), act_of("cannot", "skiff")).await;
    assert!(
        matches!(
            first.as_ref().map(|came| &came.ended),
            Ok(Some(Ran::Failed(why))) if why.starts_with("it didn't start")
        ),
        "an act whose program isn't there is begun and ends saying it didn't start: \
         {:?}",
        first.map(|came| came.ended)
    );
    declares_acts(
        &socket,
        &json!({"cannot": {"runs": [nowhere], "apart_s": 3600}}),
    );
    let refused = refused_once_none_runs(&socket, "cannot").await;
    assert!(
        refused.starts_with(
            "skiff runs cannot no sooner than 3600 s after its last run there ended, \
             which was at "
        ),
        "an act asked again inside its seconds of a run that didn't start is refused as \
         after any run's end: {refused:?}"
    );
}

// What a second ask is told while the first runs: «once that one
// ends» alone would send it straight into the refusal above, and
// no second can be said of an end that hasn't come. The run going
// may mend what the second ask met, so it is told to look again once
// that one ends. An ask made once that one has ended, inside the
// seconds, is told the second.
#[tokio::test]
async fn a_second_ask_of_an_act_held_apart_is_told_it_waits_past_the_end_of_the_one_running() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    let sleep = stored("sleep");
    declares_acts(&socket, &json!({"waits": {"runs": [sleep, "600"]}}));
    let (_stop, _node) = alone(&Memory::default(), "skiff", &socket);
    asks_as_person(&socket);
    let (first, began) = asked_open(socket.clone(), act_of("waits", "skiff")).await;
    assert!(
        matches!(began, Ok(Response::Running { .. })),
        "the first of its name, which names no seconds yet, runs: {began:?}"
    );
    declares_acts(
        &socket,
        &json!({"waits": {"runs": [sleep, "600"], "apart_s": 3600}}),
    );
    let second = asked_through(socket.clone(), act_of("waits", "skiff")).await;
    assert_eq!(
        second.map(|came| came.ended),
        Err(
            "skiff runs waits now, asked by the person: nothing is queued, and that run \
             may mend what this ask is for, so look again once it ends; where it still \
             stands it runs no sooner than 3600 s after that end, and an ask before then \
             is told the second, as `mycelium act waits --on skiff`"
                .to_owned()
        ),
        "a second of its name is told who asked the first, that that run may mend what \
         it met, that it waits past that one's end by the seconds declared, and that \
         an ask sooner is told the second"
    );
    drop(first);
    let refused = refused_once_none_runs(&socket, "waits").await;
    assert!(
        refused.starts_with(
            "skiff runs waits no sooner than 3600 s after its last run there ended, \
             which was at "
        ),
        "and an ask made once that one was let go, inside the seconds, is told when it \
         ended and so the second: {refused:?}"
    );
}

// The seconds are whole and above none. Any other shape makes that
// act's row unread, as a wrong `runs` does, never read as no hold at
// all: an act its machine meant to hold apart must not run unpaced.
// Its asker is told that, with what the key holds and whose it is to
// mend, and not that the machine declares no act of the name.
#[tokio::test]
async fn an_act_whose_seconds_apart_are_in_no_shape_is_refused_saying_so_and_the_others_stand() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    let printf = stored("printf");
    declares_acts(&socket, &json!({"other": {"runs": [printf, "ran"]}}));
    let (_stop, _node) = alone(&Memory::default(), "skiff", &socket);
    asks_as_person(&socket);
    for shape in [
        json!(0),
        json!(-5),
        json!(1.5),
        json!("5"),
        json!(null),
        json!(true),
        json!([5]),
        json!(4_294_967_296_u64),
    ] {
        declares_acts(
            &socket,
            &json!({
                "says-so": {"runs": [printf, "ran"], "apart_s": shape},
                "other": {"runs": [printf, "ran"]},
            }),
        );
        let asked = asked_through(socket.clone(), act_of("says-so", "skiff")).await;
        assert_eq!(
            asked.map(|came| came.ended),
            Err(format!(
                "skiff declares an act named says-so that its node doesn't read, so it \
                 isn't run: its \"apart_s\" holds {shape}, and the seconds its runs are \
                 held apart are a whole number from 1 to 4294967295, or the key is left \
                 out. What mends it is skiff's configuration declaring it so, which is \
                 for whoever keeps skiff to bring about. No ask runs says-so there until \
                 then: {}",
                crate::acts::TELLS
            )),
            "an act whose `apart_s` is {shape} is no act its node reads, is never run as \
             one held by nothing, and its asker is told what the key holds"
        );
        let other = asked_through(socket.clone(), act_of("other", "skiff")).await;
        assert_eq!(
            other.map(|came| came.ended),
            Ok(Some(Ran::Exited(0))),
            "and the act declared beside it, which names no seconds, runs"
        );
    }
}
