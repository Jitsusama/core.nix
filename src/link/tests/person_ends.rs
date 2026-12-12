//! The person's end of a hold held here, asked over a link a key
//! proved: what skiff's end does with the name it is asked under.

use std::path::Path;

use super::*;

/// What skiff answers tern's ask, for the person, to end what is
/// held in `held` as `named`, over a link a key pinned to tern's name
/// let in.
async fn asked_to_end(dir: &Path, held: &Path, named: &str) -> Reply {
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
        guarded: Guarded::of(&[]),
    };
    let (near, far) = tokio::io::duplex(1 << 16);
    let (reading, writing) = tokio::io::split(near);
    let skiff = Memory::default();
    let _skiff_end = tokio::spawn(async move {
        let (tern, starting) = (connection(reading, writing), Some(starting));
        run(skiff, &keyed(realm("skiff"), "tern"), tern, None, starting).await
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
                by: hold::end::Asker::Person,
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
        "and what was kept of another hold's end went with it"
    );
}
