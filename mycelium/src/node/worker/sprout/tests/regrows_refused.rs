//! What a regrow asked through the worker socket is refused in and
//! what a refusal leaves, past the cases beside these
//! ([`super::regrows`]), whose machine and session they share: the
//! refusal of a hold still counted, one line whatever name fills
//! it; a hold whose session the node before this one left, ended
//! for no regrow while that session may still be on its way; and
//! the line of a session whose begin was refused after a regrow
//! ended its hold, kept for the ask after.

use super::super::super::{Holdings, Present};
use super::beside::a_machine;
use super::ended::asks_socket;
use super::regrows::{
    asks_from_the_hold_beside, connects, hangs_up, its_presence, keeps_its_line, looks_after,
    refused, regrown_once_present,
};
use super::*;

/// Has what skiff's node keeps in `dir` under `name`, a line or one
/// laid aside, say what `change` makes of it, written in its place.
fn line_says(dir: &Path, name: &str, change: impl FnOnce(&mut Value)) {
    let kept = dir.join("comes-back").join(name);
    let was = fs::read(&kept).expect("what is kept reads");
    let mut line: Value = serde_json::from_slice(&was).expect("a line");
    change(&mut line);
    fs::write(&kept, line.to_string()).expect("what is kept, changed");
}

/// Whether skiff's node keeps in `dir` a file of the kind `kind` of
/// its hold `5e551011`: `json` its line, `past` that line laid
/// aside.
fn keeps(dir: &Path, kind: &str) -> bool {
    let kept = dir.join("comes-back").join(format!("5e551011.{kind}"));
    kept.exists()
}

// A refusal is one line under 240 characters, and the one of a hold
// still counted would pass that at a name of nine letters as said
// whole. A session's id is 36 and an ask may name 128, so
// a name past sixteen is said by its two ends, and the instant to
// the second.
#[tokio::test]
async fn the_refusal_of_a_hold_still_counted_is_under_240_characters_at_the_longest_name() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut machine, given, _) = a_machine(dir.path(), "skiff");
    keeps_its_line(&mut machine, dir.path());
    let long = "0a1b".repeat(32);
    line_says(dir.path(), "5e551011.json", |line| {
        line["session"] = json!(long);
        line["address"] = json!("L0NG01");
    });
    let mut said = presence(&long, "L0NG01");
    said["busy"] = json!(false);
    said["state"] = json!("listening");
    let present = connects(&machine);
    let answer = present.be(said);
    assert!(answer.is_ok(), "it is present: {answer:?}");
    present.leave();

    let answered = asks_socket(&machine, &json!({"Regrow": {"session": "L0NG01"}})).await;

    let why = answered["Err"].as_str().unwrap_or_default();
    let opens = format!(
        "{}..{} isn't regrown yet: the program in its hold 5e551011 hasn't presented and \
         the node hasn't judged it: it does at 45 s where the program stands still, later \
         where it works. It looks next at ",
        &long[..7],
        &long[121..]
    );
    assert!(
        why.starts_with(&opens) && why.ends_with("Z; ask again after that"),
        "a name of 128 letters is said by its two ends: {answered}"
    );
    assert!(
        why.chars().count() < 240,
        "and the line is {} characters: {why}",
        why.chars().count()
    );
    assert!(!given.exists(), "and nothing began");
}

// A node that starts takes up, 45 seconds on, the presence the node
// before left for a hold that still runs, and judges it as any
// close. A session that lives tries a new node again each 30
// seconds, so one whose first try failed is judged not presenting
// with its next still to come, and a regrow asked then would end its
// hold and the turn in flight. So for 30 seconds past that judgement
// the hold is ended for no regrow, which says until when, and from
// then it is as any other.
#[tokio::test]
async fn a_hold_the_node_before_left_is_ended_for_no_regrow_while_its_session_may_return() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut machine, given, _) = a_machine(dir.path(), "skiff");
    keeps_its_line(&mut machine, dir.path());
    let hold = machine.held.join("5e551011.json");
    // The node before this one held the session connected as it
    // ended, and this one starts and looks.
    let before = Holdings::default();
    let pid = i32::try_from(std::process::id()).expect("a process's number");
    let present = Present {
        shared: &machine,
        holdings: &before,
        id: before.open((pid, Some(500))),
        pid,
        started: Some(500),
    };
    let answer = present.be(its_presence());
    assert!(answer.is_ok(), "it is present: {answer:?}");
    machine.store.start_node_again();
    machine.lanes.let_go_ended(&machine);
    asks_from_the_hold_beside(dir.path());

    let unseen = refused(&machine).await;
    assert!(
        unseen.starts_with("01a1 isn't regrown: its hold 5e551011 lives and this node saw no"),
        "before the presence left is taken up: {unseen}"
    );

    // Taken up and judged, 46 seconds from the node's first look.
    looks_after(&machine, 46).await;
    let returning = refused(&machine).await;
    assert!(
        returning.starts_with(
            "01a1 isn't regrown yet: this node began after its hold 5e551011 did and has \
             seen no session in it, and one that lives tries a new node again within 30 s. \
             No regrow ends its hold before "
        ) && returning.ends_with("Z; ask again after that"),
        "inside 30 s of its judgement: {returning}"
    );
    assert!(
        returning.chars().count() < 240 && hold.exists() && !given.exists(),
        "one line, and the hold stands: {returning}"
    );

    // 75 seconds from that look the 30 are over.
    looks_after(&machine, 29).await;
    let answered = regrown_once_present(&machine, &given).await;
    assert_eq!(
        answered["Ok"]["Regrew"]["ended"],
        json!("5e551011"),
        "from then its hold is ended and it is regrown: {answered}"
    );
    assert!(!hold.exists(), "the hold the node before left is ended");
}

// A hold a regrow ends is ended as asked, and a look that took the
// line of such a hold for good would leave nothing here to say
// where the session began once the begin after that end is refused.
// The look reads a regrow's own end as one nobody asked: the line
// stands, is laid aside two minutes on, and the ask after what
// refused the begin is mended takes it back and begins the session.
#[tokio::test]
async fn a_begin_refused_after_a_regrow_ended_the_hold_keeps_the_line_for_the_ask_after() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut machine, given, _) = a_machine(dir.path(), "skiff");
    keeps_its_line(&mut machine, dir.path());
    let hold = machine.held.join("5e551011.json");
    // Its line keeps a model no start takes, which is read only as
    // the session is begun.
    line_says(dir.path(), "5e551011.json", |line| {
        line["flags"] = json!(["--model", "-x"]);
    });
    hangs_up(&machine);
    asks_from_the_hold_beside(dir.path());
    looks_after(&machine, 46).await;

    let unbegun = refused(&machine).await;
    assert_eq!(
        unbegun,
        "01a1 isn't regrown, though its hold 5e551011 was ended for it: its line keeps the \
         model -x, which is no one model's plain name, so no start of it would be pi's bare \
         resume",
        "its hold is ended and its begin refused"
    );
    assert!(!hold.exists() && !given.exists(), "and nothing began");

    // Its holder keeps that end as one asked of it.
    let now = jiff::Timestamp::now();
    let ended = json!({"id": "5e551011", "command": ["pi"], "since": now.to_string(),
                       "at": now.to_string(), "signal": 15, "asked": true});
    fs::write(machine.held.join("5e551011.ended"), ended.to_string()).expect("its end");
    let sessions = machine.lock().state.sessions();
    machine.keep_holds(&sessions, now);
    assert_eq!(
        (keeps(dir.path(), "json"), keeps(dir.path(), "past")),
        (true, false),
        "the look after keeps its line, as of an end nobody asked"
    );
    machine.keep_holds(&sessions, now + jiff::SignedDuration::from_mins(3));
    assert_eq!(
        (keeps(dir.path(), "json"), keeps(dir.path(), "past")),
        (false, true),
        "and the look two minutes on lays it aside"
    );

    // A hand mends what refused the begin, and the regrow is asked
    // again.
    line_says(dir.path(), "5e551011.past", |line| {
        line["flags"] = json!([]);
    });
    let answered = regrown_once_present(&machine, &given).await;
    let regrew = &answered["Ok"]["Regrew"];
    assert_eq!(
        (&regrew["session"], regrew.get("ended")),
        (&json!("01a1"), None),
        "asked again it is regrown by the line laid aside, no hold ended: {answered}"
    );
    assert!(
        !keeps(dir.path(), "past"),
        "and nothing of the old hold stays laid aside"
    );
}
