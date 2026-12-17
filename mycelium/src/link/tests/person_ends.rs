//! The person's end of a hold held here, asked over a link a key
//! proved: what skiff's end does with the name it is asked under.

use std::path::Path;

use super::*;

/// What skiff answers tern's ask, for the person, to end what is
/// held in `held` as `named`, over a link a key pinned to tern's name
/// let in.
async fn asked_to_end(dir: &Path, held: &Path, named: &str) -> Reply {
    asked_over(dir, held, named, true).await
}

/// As [`asked_to_end`], over a link a key pinned to tern's name let
/// in where `by_a_key`, and over one nothing proved where not.
async fn asked_over(dir: &Path, held: &Path, named: &str, by_a_key: bool) -> Reply {
    asked_for(dir, held, named, by_a_key, hold::end::Asker::Person).await
}

/// As [`asked_over`], asked for `by`.
async fn asked_for(
    dir: &Path,
    held: &Path,
    named: &str,
    by_a_key: bool,
    by: hold::end::Asker,
) -> Reply {
    let starting = Starting {
        node: dir.join("node.sock"),
        held: held.to_owned(),
        asking: None,
        steers: dir.join("steer"),
        parked: dir.join("parked"),
        health: None,
        sources: None,
        measure: None,
        lender: None,
        gates: None,
        relays: false,
        shown: None,
        guarded: Guarded::of(&[]).into(),
    };
    let (near, far) = tokio::io::duplex(1 << 16);
    let (reading, writing) = tokio::io::split(near);
    let skiff = Memory::default();
    let _skiff_end = tokio::spawn(async move {
        let (tern, starting) = (connection(reading, writing), Some(starting));
        if by_a_key {
            run(skiff, &keyed(realm("skiff"), "tern"), tern, None, starting).await
        } else {
            run(skiff, &realm("skiff"), tern, None, starting).await
        }
    });
    let (far_reading, mut far_writing) = tokio::io::split(far);
    says(
        &mut far_writing,
        &[
            Frame::Hello(realm("tern").hello()),
            Frame::Have {
                messages: Vec::new(),
                living: Some(Vec::new()),
            },
            Frame::End {
                ask: 1,
                held: named.to_owned(),
                by,
            },
        ],
    )
    .await;
    let mut lines = BufReader::new(far_reading).lines();
    let answered = |frame: &Frame| matches!(frame, Frame::Started { ask: 1, .. });
    let heard = heard_until(&mut lines, answered).await;
    let Some(Frame::Started { reply, .. }) = heard.into_iter().next_back() else {
        unreachable!("the wait ends on the answer");
    };
    reply
}

// Our council 000024 (F16, F22), 11 December 2026: from that day the
// person's end kept, beside the held sessions, that it was asked, and
// took that back where the end failed, by whatever name it was asked
// under. A machine on a link its key proved could ask it under a path,
// and the folder of that name beside the held sessions went with all
// in it, as the node's account. Until then such an end was refused and
// touched nothing.
#[tokio::test]
async fn the_persons_end_asked_under_a_path_takes_away_nothing_beside_the_held_sessions() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let held = dir.path().join("held");
    std::fs::create_dir(&held).expect("the folder of held sessions");
    let asked = held.with_extension("families");
    std::fs::create_dir(&asked).expect("the folder of ends asked");
    std::fs::write(asked.join("0dd0dd00"), "0dd0dd00").expect("an end asked before");
    let beside = dir.path().join("kept");
    std::fs::write(dir.path().join("kept.json"), b"{}").expect("a file beside them");
    std::fs::create_dir(&beside).expect("a folder beside them");
    std::fs::write(beside.join("note"), "kept\n").expect("a file in it");

    let reply = asked_to_end(dir.path(), &held, "../kept").await;
    let said = reply.expect_err("no hold has that id");
    assert!(
        said.contains("nothing is held as ../kept"),
        "the control: the end wasn't tried here as an end of what isn't held: {said}"
    );
    assert!(
        beside.join("note").exists(),
        "an end asked over a link under a path took away a folder beside the held sessions"
    );
    assert!(
        asked.join("0dd0dd00").is_file(),
        "what was kept of another hold's end is gone, which no end under a path takes"
    );
}

/// The hold the person asks skiff to end.
const HELD: &str = "5e551011";

/// Lays [`HELD`] in `held` as a hold whose end fails and leaves
/// nothing: its holder is this process and its socket a plain file,
/// so nothing answers there, and its record and its socket are taken
/// away as stale.
fn holds(dir: &Path, held: &Path) {
    let laid = hold::Held {
        id: HELD.to_owned(),
        command: vec!["pi".to_owned()],
        folder: dir.to_owned(),
        holder: std::process::id(),
        pid: 4242,
        parked: false,
        since: "2026-11-29T06:00:00Z".to_owned(),
        joined: None,
        unjoined_since: None,
        windows: Vec::new(),
    };
    let record = serde_json::to_vec(&laid).expect("a record");
    std::fs::write(held.join(format!("{HELD}.json")), record).expect("the hold is kept");
    std::fs::write(held.join(format!("{HELD}.sock")), "").expect("its socket stands");
}

// The person's end of a hold means what it sprouted too, over a
// proven link as at the node's own socket: the node keeps that it
// was asked, beside the held sessions, and its sweep ends the hold's
// sprouts by that. Until 11 December 2026 a hold gone for any cause
// ended them, so nothing was kept; since then an end over a link
// that kept nothing would leave them living.
#[tokio::test]
async fn the_persons_end_over_a_proven_link_keeps_that_it_was_asked() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let held = dir.path().join("held");
    std::fs::create_dir(&held).expect("the folder of held sessions");
    holds(dir.path(), &held);

    let reply = asked_to_end(dir.path(), &held, HELD).await;

    let said = reply.expect_err("an end that fails");
    assert!(
        said.contains(&format!("{HELD} didn't end on skiff"))
            && !held.join(format!("{HELD}.json")).exists(),
        "the control: the end wasn't tried here, or left the record: {said}"
    );
    assert!(
        held.with_extension("families").join(HELD).is_file(),
        "nothing keeps that the end of {HELD} was asked, so its sprouts would live"
    );
}

// An end says that it was asked and nothing of who asked, so the
// node that passes one on keeps who that was beside the hold, for
// whatever then tells how the session there ended. Only the person's
// end is taken over a link, and it is kept as theirs, with when the
// hold it was asked of began.
#[tokio::test]
async fn the_persons_end_over_a_proven_link_keeps_the_person_as_who_asked() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let held = dir.path().join("held");
    std::fs::create_dir(&held).expect("the folder of held sessions");
    holds(dir.path(), &held);

    let reply = asked_to_end(dir.path(), &held, HELD).await;

    let said = reply.expect_err("an end that fails");
    assert!(
        said.contains(&format!("{HELD} didn't end on skiff")),
        "the control: the end wasn't tried here: {said}"
    );
    let beside = std::fs::read_to_string(held.join(format!("{HELD}.asker"))).unwrap_or_default();
    let beside: Value = serde_json::from_str(&beside).unwrap_or_default();
    assert_eq!(
        beside,
        serde_json::json!({"since": "2026-11-29T06:00:00Z", "by": "person"}),
        "who asked the end of {HELD}, kept beside the held sessions"
    );
}

// A link no key proved ends nothing for the person, and keeps
// nothing of the ask: no word there ends a hold's sprouts.
#[tokio::test]
async fn an_end_refused_over_a_link_no_key_proved_keeps_nothing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let held = dir.path().join("held");
    std::fs::create_dir(&held).expect("the folder of held sessions");
    holds(dir.path(), &held);

    let reply = asked_over(dir.path(), &held, HELD, false).await;

    let said = reply.expect_err("a refusal");
    assert!(
        said.contains("only when asked over a link its key proved")
            && held.join(format!("{HELD}.json")).exists(),
        "the control: not refused as unproved, or the hold's record went: {said}"
    );
    assert!(
        !held.with_extension("families").exists(),
        "an end refused kept that it was asked"
    );
}

// A session's end asked over a link is refused whatever proved the
// link, and ends and keeps nothing. Its refusal ended on where an
// orchestration is proved, which is nothing its asker can do. It
// says for whom a hold is ended over a link and what its asker does.
#[tokio::test]
async fn a_sessions_end_refused_over_a_proven_link_says_who_ends_a_hold_and_what_to_do() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let held = dir.path().join("held");
    std::fs::create_dir(&held).expect("the folder of held sessions");
    holds(dir.path(), &held);
    let session = hold::end::Asker::Session("20KSI7".to_owned());

    let reply = asked_for(dir.path(), &held, HELD, true, session).await;

    let said = reply.expect_err("a refusal");
    assert!(
        held.join(format!("{HELD}.json")).exists() && !held.with_extension("families").exists(),
        "the control: a session's end over a link took the hold's record or kept its ask: {said}"
    );
    assert_eq!(
        said,
        "skiff ends a held session over a link for the person or the cell that started it, \
         and 20KSI7 is neither: tell that session to end its own",
        "a session refused an end over a link isn't told for whom one is ended or what to do"
    );
}
