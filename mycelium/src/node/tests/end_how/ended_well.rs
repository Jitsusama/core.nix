//! A lane held on another machine that ended well: as asked, or by
//! its program's own exit with code 0, as a pi that quits of its own
//! accord leaves. The node of its machine says how the hold ended,
//! with the code of one whose program exited, and the node that
//! relayed the lane's start tells nobody of one that ended so, as it
//! tells nobody of such a lane held on its own machine.

use super::super::carried::{heard, said};
use super::super::every_end::{began, looks};
use super::super::lost_asked::{
    gone_from_tern, looks_until, skiff_linked, terns_end, told_once_each,
};
use super::super::told_lost::{booked, ended_here, looks_in, runs_here, started, told_lost};
use super::super::*;

/// When tern's node says it first saw each session below ended.
const SINCE: &str = "2026-12-10T07:00:00Z";

/// The answer to `asked`, what a link was handed, that says each
/// session stands as `stands` says.
fn answer(asked: &Value, stands: &Value) -> Value {
    json!({"ask": asked["ask"], "reply": {"Ok": {"Stands": stands}}})
}

/// What the log says of the sessions below that were told to nobody.
fn hushed() -> Vec<String> {
    crate::lines::said()
        .into_iter()
        .filter(|line| {
            line.contains("the session 0w") && line.ends_with("is told as ended to nobody")
        })
        .collect()
}

// A cell that finishes its work, seals its hypha and quits is no
// lane lost, and told to its starter as one that ended with no end
// asked it counts as a pain each time. A lane held on the node's own
// machine that ended as asked or exited 0 is never lost; one held
// elsewhere is judged the same once its machine's node says how its
// hold ended.
#[tokio::test]
async fn a_lane_its_machines_node_says_ended_as_asked_or_exited_0_is_told_to_nobody() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    for held in ["w1", "w2", "w3"] {
        booked(dir.path(), "tern", held, &json!({}));
    }
    let store = Memory::default();
    runs_here(&store, "OAR001");
    gone_from_tern(&store, ("0w01", "LANE01"), "w1");
    gone_from_tern(&store, ("0w02", "LANE02"), "w2");
    gone_from_tern(&store, ("0w03", "LANE03"), "w3");

    let (skiff, (mut lines, mut writing)) = skiff_linked(dir.path(), &store, &terns_end()).await;
    let asked = heard(&mut lines).await;
    let stands = json!({
        "0w01": {"is": "ended", "since": SINCE, "how": "asked", "asked_by": "itself"},
        "0w02": {"is": "ended", "since": SINCE, "how": "asked"},
        "0w03": {"is": "ended", "since": SINCE, "how": "exited", "code": 0},
    });
    said(&mut writing, &answer(&asked, &stands)).await;
    looks_until(&skiff, 1, || hushed().len() == 3).await;
    let said = hushed();
    for words in [
        "tern's node says the session 0w01 was ended there as asked, by itself, so its lane, \
         held w1, is told",
        "tern's node says the session 0w02 was ended there as asked, so its lane, held w2, is told",
        "tern's node says the session 0w03 ended there as its program exited 0, so its lane, \
         held w3, is told",
    ] {
        assert!(
            said.iter().any(|line| line.starts_with(words)),
            "the log says what hushed each, once: {words}: {said:?}"
        );
    }
    looks_in(&skiff, 30);
    assert_eq!(
        told_lost(&store),
        Vec::<String>::new(),
        "and no cell is told of a lane that ended well"
    );
}

// Any other end is a loss its machine confirms, as it was: a program
// that exited with another code, one a signal ended, and one whose
// node says it exited and no code, as a node from before the code
// does, which may have fallen over.
#[tokio::test]
async fn a_lane_that_ended_any_other_way_or_says_no_code_is_told_as_a_loss_confirmed() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    for held in ["w5", "w6", "w7"] {
        booked(dir.path(), "tern", held, &json!({}));
    }
    let store = Memory::default();
    runs_here(&store, "OAR001");
    gone_from_tern(&store, ("0w05", "LANE05"), "w5");
    gone_from_tern(&store, ("0w06", "LANE06"), "w6");
    gone_from_tern(&store, ("0w07", "LANE07"), "w7");

    let (skiff, (mut lines, mut writing)) = skiff_linked(dir.path(), &store, &terns_end()).await;
    let asked = heard(&mut lines).await;
    let stands = json!({
        "0w05": {"is": "ended", "since": SINCE, "how": "exited", "code": 3},
        "0w06": {"is": "ended", "since": SINCE, "how": "killed"},
        "0w07": {"is": "ended", "since": SINCE, "how": "exited"},
    });
    said(&mut writing, &answer(&asked, &stands)).await;
    told_once_each(&skiff, &store, &["held w5,", "held w6,", "held w7,"]).await;
    let told = told_lost(&store).join("\n");
    for held in ["w5", "w6", "w7"] {
        let named = format!("held {held}, ");
        let confirmed = |line: &str| line.contains(": it ended, as tern's node confirms");
        assert!(
            told.lines()
                .any(|line| line.contains(&named) && confirmed(line)),
            "{held} is told as a loss its machine confirms: {told}"
        );
    }
    assert_eq!(hushed(), Vec::<String>::new(), "and none is hushed");
}

// The node that asks can hush a clean exit only where the node asked
// says the code: how a session stands says it of one whose program
// exited, and of no other end.
#[tokio::test]
async fn how_a_session_stands_says_the_code_its_program_exited_with() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    began(dir.path(), 2);
    let store = Memory::default();
    let held = dir.path().join("held");
    let mut let_go = LetGo::default();
    let ran = [
        ("0w11", "5e5f0111", json!({"code": 0})),
        ("0w12", "5e5f0112", json!({"code": 3})),
        ("0w13", "5e5f0113", json!({"code": 0, "asked": true})),
        ("0w14", "5e5f0114", json!({"signal": 9})),
    ];
    for (id, hold, _) in &ran {
        let (holder, program) = holds_for_real(&held, hold);
        let_go.0.extend([holder, program]);
        let says = json!({"session": id, "addresses": [id.to_ascii_uppercase()],
                          "groups": [], "busy": false, "state": "listening",
                          "at": jiff::Timestamp::now().to_string(),
                          "owner": {"pid": std::process::id()},
                          "wake": held.join(format!("{hold}.wake"))});
        store.start_here(id, says, true);
    }
    let skiff = started(dir.path(), &store);
    for (id, hold, outcome) in &ran {
        fs::remove_file(held.join(format!("{hold}.json"))).expect("its record goes");
        ended_here(dir.path(), hold, 0, outcome);
        store.remove_own_presence(id).expect("its presence goes");
    }
    looks(&skiff);

    let ids: Vec<&str> = ran.iter().map(|(id, _, _)| *id).collect();
    let asked = serde_json::from_value(json!({"Stands": ids})).expect("an ask the node knows");
    let stands = serde_json::to_value(skiff.answer(asked)).expect("an answer");
    let stands = &stands["Ok"]["Stands"];
    let of = |id: &str| ["is", "how", "code"].map(|word| stands[id][word].clone());
    let ended = json!("ended");
    assert_eq!(
        of("0w11"),
        [ended.clone(), json!("exited"), json!(0)],
        "one whose program exited 0 says so: {stands}"
    );
    assert_eq!(
        of("0w12"),
        [ended.clone(), json!("exited"), json!(3)],
        "and one that exited with another code says which: {stands}"
    );
    assert_eq!(
        of("0w13"),
        [ended.clone(), json!("asked"), Value::Null],
        "one ended as asked says no code, since its park makes whichever it leaves: {stands}"
    );
    assert_eq!(
        of("0w14"),
        [ended, json!("killed"), Value::Null],
        "nor does one a signal ended: {stands}"
    );
}
