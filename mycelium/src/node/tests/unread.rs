//! The end of a hold whose record is longer than is read, asked of the
//! node that holds it: in no list of what is held, it was answered as
//! held nowhere. The person's own login ends it, by the holder the
//! kernel names at its socket, and a session is told why it ends none
//! such and who does.

use super::*;

// Joel, 7 December 2026, through WCJQSG: "NO BLOCKS UNLESS THEY PROVIDE
// VALUE! PERIOD!" KP0L6A's list of that night (bfcbc262) named this
// one: `holds ID end` of a hold whose record passed what is read gave
// the person no way to end it.
#[tokio::test]
async fn a_hold_whose_record_is_longer_than_is_read_is_ended_for_the_person_alone() {
    const TEST: &str = "a_hold_whose_record_is_longer_than_is_read_is_ended_for_the_person_alone";
    if crate::stand_in::listening() {
        return;
    }
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    let store = Memory::default();
    let (_stop, _node, _client) = orchestrated_in(&store, &socket, &orchestrations(), &[]).await;
    steward_claims(&socket).await;
    let held = held_of(&socket);
    fs::create_dir_all(&held).expect("the held folder is made");
    // A whole record, then spaces, as JSON lets one be, until it is a
    // byte past the most that is read of one: what it names is told to
    // nobody, so it names processes no machine runs.
    let record = hold::Held {
        id: "10a9".to_owned(),
        command: vec!["pi".to_owned()],
        folder: held.clone(),
        holder: P5252,
        pid: P5353,
        parked: false,
        since: "2026-12-08T04:15:00Z".to_owned(),
        joined: None,
        unjoined_since: None,
        windows: Vec::new(),
    };
    let mut long = serde_json::to_vec(&record).expect("a record");
    long.resize((8 << 20) + 1, b' ');
    let kept = held.join("10a9.json");
    fs::write(&kept, long).expect("its record is written, longer than is read");
    let answers = held.join("10a9.sock");
    let test = format!("{}::{TEST}", module_path!());
    let holding = crate::stand_in::listens(&answers, &test, false);
    let ends = || {
        let end = Request::End(crate::wire::EndAsked {
            held: "10a9".to_owned(),
            tree: None,
        });
        ask(socket.clone(), end)
    };

    asks_below(&socket, P7001);
    let refused = ends().await;
    assert!(
        refused.as_ref().is_err_and(|why| {
            why.contains("longer than is read")
                && why.contains("the person's own login ends it")
                && why.contains("mycelium holds 10a9 end")
        }),
        "a session is told why it ends none such, and who does: {refused:?}"
    );
    assert!(
        runs(holding.pid()) && kept.exists(),
        "and nothing of it is signalled or taken away"
    );

    asks_as_the_person(&socket);
    assert_eq!(
        ends().await,
        Ok(Response::Ended {
            machine: "skiff".to_owned(),
            held: "10a9".to_owned(),
            ending: hold::end::Ending::Gently,
        }),
        "the person ends it, by the holder at its socket"
    );
    assert!(!runs(holding.pid()), "its holder is gone");
    assert!(
        !kept.exists() && !answers.exists(),
        "and its record and socket with it"
    );
}
