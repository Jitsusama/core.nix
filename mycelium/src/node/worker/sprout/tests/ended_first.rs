//! A lane whose hold ended before a session of it was present, as the
//! cell that sprouted it is answered: refused, saying how its hold
//! ended and what its asker can do, in the words a person's sprout is
//! refused in. One begun below its asker's hold is refused as its
//! holder keeps the end, and one begun on a machine beside as this
//! node's book of starts comes to keep it.
//!
//! Each case runs on a paused clock, so a machine building beside the
//! tests reds none of them.

use super::beside::{a_machine, skiff_beside_machines, sprouts};
use super::*;
use crate::stand_in::HOLDS;
use crate::wire::relayed_ended::HoldEnded;

/// How long a case waits on the node before failing, of the paused
/// clock: each wait ends the moment what it waits for happens, so
/// this only bounds a hang.
const PATIENCE: Duration = Duration::from_secs(30);

/// What a sprout that named no start is told it can do, where its
/// lane's hold ended first.
const ELSEWHERE: &str = "; a sprout asked again naming another machine begins it elsewhere";

/// What a sprout under a name is told of that name there.
const NAME_STAYS: &str = "; its name stays held to that start for the hour it counts, so asking \
                          again under it begins nothing more, and a sprout under another name \
                          begins anew";

/// Puts in place of the stand-in holder in `dir` one whose program
/// left with the code 1 before it says it holds: it keeps what it was
/// given, in the file the stand-in writes, and how its program ended,
/// in the node's folder of holds, as a holder that let its hold go
/// keeps it. It drew no line, so none is told whatever the clock.
fn holds_one_that_left(dir: &Path) {
    let held = dir.join("held");
    // The id is the holder's to say, so a shell's `%s` stands for it.
    let ended = json!({
        "id": "%s", "command": ["pi"], "since": "2026-11-28T06:00:00Z",
        "at": "2026-11-28T06:00:03Z", "code": 1,
    });
    crate::stand_in::program(
        &dir.join("holder"),
        &format!(
            "#!/bin/sh\nprintf '%s\\n' \"$@\" > {given}\nid=\n\
             while [ $# -gt 1 ]; do [ \"$1\" = --id ] && id=$2; shift; done\n\
             printf '{ended}' \"$id\" > {held}/$id.ended\n{HOLDS}",
            given = dir.join("given").display(),
            held = held.display(),
        ),
    );
}

/// The id the stand-in holder was last given for its hold, by the
/// words it kept in `given`.
fn held_as(given: &Path) -> String {
    let words = fs::read_to_string(given).expect("the holder was started");
    let mut words = words.lines().skip_while(|word| *word != "--id");
    let id = words.nth(1).expect("its holder is given its hold's id");
    id.to_owned()
}

/// `asked`, under the name `once` where one is given.
fn named(mut asked: Value, once: Option<&str>) -> Value {
    if let Some(once) = once {
        asked["once"] = json!(once);
    }
    asked
}

// A start is answered the moment its holder holds, so a lane whose
// program leaves a moment later, as one a launcher begins where no
// lane's command begins does, was answered as begun: its machine, its
// hold and no address, which its asker reads as a lane that lives.
// The holder keeps how its program ended as it lets the hold go, so
// the answer says it: the lane is refused, saying how and when, and
// what its asker can do, under a name or under none. Its name stays
// held to that start, as the refusal says, so asked again under it
// the same end is said and no second lane begins.
#[tokio::test(start_paused = true)]
async fn a_lane_below_whose_program_left_first_is_refused_saying_how_it_ended() {
    for (once, can_do) in [(None, ELSEWHERE), (Some("trip-1"), NAME_STAYS)] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (skiff, given, _) = a_machine(dir.path(), "skiff");
        holds_one_that_left(dir.path());
        let asked = || named(json!({"words": ["plan the trip"]}), once);
        let answered = tokio::time::timeout(PATIENCE, sprouts(&skiff, asked()))
            .await
            .expect("it answers");
        let refused = match answered {
            Err(why) => why,
            Ok(started) => panic!("a lane whose program left is no lane begun: {started:?}"),
        };
        let held = held_as(&given);
        let why = format!(
            "it started on skiff as {held}, which exited 1 at 2026-11-28T06:00:03Z before a \
             session of it was present"
        );
        assert_eq!(
            refused,
            format!("{why}{can_do}"),
            "how and when its hold ended, and what its asker can do, named {once:?}"
        );
        let said = crate::lines::said();
        assert!(
            said.contains(&format!("4UHC5Q sprouted a lane, and {why}")),
            "and the log says why, by who asked: {said:?}"
        );
        if once.is_none() {
            continue;
        }
        let again = tokio::time::timeout(PATIENCE, sprouts(&skiff, asked()))
            .await
            .expect("asked again under its name, it answers");
        assert_eq!(
            again.err(),
            Some(format!("{why}{can_do}")),
            "asked again under its name, the same end is said"
        );
        assert_eq!(
            held_as(&given),
            held,
            "and its holder was started no second time"
        );
    }
}

// A lane begun on a machine beside ends where this node can't look,
// and its asker waited the whole five minutes a session of it has,
// to be told one may yet be present and how to end a hold long gone.
// The end of the link with that machine tells this node's book of
// starts how the hold ended, well inside that wait, so the lane is
// refused as the book comes to keep it, saying how and how soon.
#[tokio::test(start_paused = true)]
async fn a_lane_beside_whose_hold_ends_while_it_is_waited_on_is_refused_then() {
    for (once, can_do) in [(None, ELSEWHERE), (Some("look-2"), NAME_STAYS)] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (skiff, _given, _book) = skiff_beside_machines(dir.path());
        // tern begins a lane in a hold no session is ever present in.
        let _tern = skiff.asks.starting_as("tern", "9a9a9a9a");
        let asked = json!({"words": ["Look"], "on": "tern", "zone": "areas/rows"});
        let began = tokio::time::Instant::now();
        let sprouting = sprouts(&skiff, named(asked, once));
        tokio::pin!(sprouting);
        let early = tokio::time::timeout(Duration::from_secs(60), &mut sprouting).await;
        assert!(
            early.is_err(),
            "it waits while no session is present and no end is told: {early:?}"
        );
        let ended = HoldEnded {
            held: "9a9a9a9a".to_owned(),
            after_ms: 40,
            exit: Some(1),
            signal: None,
        };
        let (kept, _) = skiff.starts.ended_from("tern", &[ended]);
        assert_eq!(
            kept, 1,
            "skiff's book keeps the end on the start it counted"
        );
        let answered = tokio::time::timeout(PATIENCE, sprouting)
            .await
            .expect("it answers as the book comes to keep the end");
        let refused = match answered {
            Err(why) => why,
            Ok(started) => panic!("a lane whose hold ended is no lane begun: {started:?}"),
        };
        assert_eq!(
            refused,
            format!(
                "it started on tern as 9a9a9a9a, which exited 1 there 40 ms after it was \
                 held, before a session of it was present{can_do}"
            ),
            "how and how soon its hold ended there, and what its asker can do, named {once:?}"
        );
        let waited = began.elapsed();
        assert!(
            waited < Duration::from_secs(90),
            "then, and not once the five minutes a session has are spent: {waited:?}"
        );
    }
}
