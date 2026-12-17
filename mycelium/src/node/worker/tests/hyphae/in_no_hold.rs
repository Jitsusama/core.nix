//! A hypha its node's index doesn't hold, and a need's words, asked
//! at the node's own socket by a session that runs in no hold: a
//! conversation a pi host runs, or a pi started outside a hold. The
//! realm bounds its read as it does a held session's. So where the
//! node proves the one session that asks, by its own pi or by the
//! spawner its host said for it, the machines a link reaches are
//! asked for that session, said by its id alone, whatever session
//! the process names. Where it proves none, or a session there says
//! the strict fence, no machine is asked.

use std::fs;
use std::path::Path;

use serde_json::json;

use super::super::super::super::Shared;
use super::super::far::{LATER, dialled, handed, read_of, said};
use super::super::presence;
use super::chemosense::{asking_own, beside};
use super::held_none::{Link, record};
use super::own_socket::{HOLDS_NONE, a_machine_asked_at_its_own, asking_its_own, unasked};
use crate::node::tests::{
    P7101, P7102, asks_below, asks_below_spawner, holds_log, hosts_sessions, started_at,
};
use crate::store::memory::Memory;

/// Who the node's log says asked, of `s-one` proved in no hold.
const BY: &str = "the session s-one, in no hold here";

/// How a process in no hold stands to the pi that runs its session.
#[derive(Debug, Clone, Copy)]
enum Below {
    /// Below a pi that holds its session and no other.
    ItsOwnPi,
    /// Below the pi-spawner its pi host said for `s-one`.
    ASaidSpawner,
    /// Below a pi-spawner its pi host said nothing of.
    AnUnsaidSpawner,
}

/// Skiff as [`a_machine_asked_at_its_own`] has it, this process
/// asking from no hold, below pi 7101 as `below` says: that pi
/// holds a session for each of `fences`, `s-one` first, whose
/// presence says that fence. This process names `s-two` as its
/// own, which nothing proves of it.
async fn asked_from_no_hold(dir: &Path, below: Below, fences: &[&str]) -> (Shared<Memory>, Link) {
    let (mut skiff, tern) = a_machine_asked_at_its_own(dir, None).await;
    let socket = dir.join("work.sock");
    skiff.hosts = socket.with_file_name("hosts");
    skiff.logs = socket.with_file_name("sessions");
    asks_below(&socket, P7101);
    let hosted = !matches!(below, Below::ItsOwnPi);
    let mut owner = json!({"pid": P7101, "startTicks": started_at(P7101)});
    if hosted {
        owner["host"] = json!("work");
    }
    let fds = dir.join("proc").join(P7101.to_string()).join("fd");
    let sessions = ["s-one", "s-two"];
    for (nth, (session, fence)) in sessions.into_iter().zip(fences).enumerate() {
        let mut says = presence(session, &format!("HOST0{nth}"));
        says["owner"] = owner.clone();
        says["fence"] = json!(fence);
        skiff.store.start_here(session, says, true);
        // Each log is held open under a number of its own.
        if nth > 0 {
            fs::rename(fds.join("3"), fds.join("4")).expect("the first log is held as 4");
        }
        holds_log(&socket, P7101, session);
    }
    skiff.read_sessions();
    if hosted {
        hosts_sessions(&socket, P7101, &sessions[..fences.len()]);
        asks_below_spawner(&socket, P7102, P7101);
    }
    if matches!(below, Below::ASaidSpawner) {
        let mut host = skiff.clone();
        (host.client, host.client_started) = (Some(P7101), Some(started_at(P7101)));
        let spawner = (P7102, started_at(P7101) + 1);
        let taken = host.spawned(spawner, "s-one".to_owned()).await;
        assert!(
            taken.is_ok(),
            "the host's word for its spawner is taken: {taken:?}"
        );
    }
    let asker = dir.join("proc").join(std::process::id().to_string());
    fs::write(asker.join("environ"), "PI_SESSION_ID=s-two\0").expect("it names a session");
    skiff.client_started = crate::node::started_at(skiff.client, &skiff.processes);
    (skiff, tern)
}

// Joel's word, that anything on one realm should have access to the
// same information. A pi host's conversations run in no hold, and
// on a laptop most sessions are such: the node proves each by the
// spawner its host said for it, and a pi outside a hold by its own
// process, so each reads what a held session reads.
#[tokio::test]
async fn a_session_proved_in_no_hold_reads_at_its_nodes_own_socket_a_hypha_a_machine_holds() {
    for (below, fences) in [
        (Below::ASaidSpawner, &["fence", "fence"][..]),
        (Below::ItsOwnPi, &["fence"][..]),
    ] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (skiff, mut tern) = asked_from_no_hold(dir.path(), below, fences).await;
        let mut read = asking_its_own(&skiff, LATER, None);
        let asked = handed(&mut tern.0, &mut read).await;
        assert_eq!(
            asked,
            json!({"ask": 0, "asked": {"Hypha": {"quest": LATER, "by": BY, "session": "s-one"}}}),
            "{below:?}: tern is asked for the session the node proved, said with no hold, \
             whatever session the process names"
        );
        said(&mut tern.1, &json!({"ask": 0, "reply": record(LATER)})).await;
        assert_eq!(
            read.await.expect("the asker's run"),
            read_of("tern", &record(LATER)),
            "{below:?}: and the session reads the record as tern answered it"
        );
    }
}

// KP0L6A's bounds on the read: a host's sessions share its process,
// so the nearest claim proves nothing of which one asks, and neither
// does the session a process names; and a strict session reads its
// own machine alone, so where one claims the asker's line the
// strictest fence there judges it, whichever session its spawner
// serves.
#[tokio::test]
async fn an_asker_in_no_hold_that_no_one_session_is_proved_of_or_a_strict_one_claims_asks_none() {
    for (below, fences) in [
        (Below::AnUnsaidSpawner, ["fence", "fence"]),
        (Below::ASaidSpawner, ["strict", "fence"]),
    ] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (skiff, mut tern) = asked_from_no_hold(dir.path(), below, &fences).await;
        assert_eq!(
            unasked(&mut tern, asking_its_own(&skiff, LATER, None)).await,
            json!({"Err": HOLDS_NONE}),
            "{below:?} {fences:?}: no machine is asked, for the session the process names, \
             the nearest that claims it or any other, and the node says what its own store \
             holds"
        );
    }
}

#[tokio::test]
async fn a_session_proved_in_no_hold_has_each_machine_reached_asked_its_chemosense_too() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let fences = ["fence", "fence"];
    let (skiff, _tern) = asked_from_no_hold(dir.path(), Below::ASaidSpawner, &fences).await;
    let (mut wren, mut to_wren) = dialled(&skiff, &beside("wren")).await;
    let plain = json!({"words": ["night", "repack"], "most": 5});

    let mut read = asking_own(&skiff, plain.clone());
    let asked = handed(&mut wren, &mut read).await;
    let asleep = json!({"ask": asked["ask"], "reply": {"Err": "wren is asleep"}});
    said(&mut to_wren, &asleep).await;

    assert_eq!(
        asked["asked"],
        json!({"Chemosense": {"asked": plain, "by": BY, "session": "s-one"}}),
        "the words as they were asked, for the session the node proved, said with no hold"
    );
    let reply = read.await.expect("the asker's run");
    let silent = json!({"machine": "wren", "silent": "wren is asleep"});
    let machines = reply["Ok"]["Chemosense"]["machines"].as_array();
    assert!(
        machines.is_some_and(|all| all.contains(&silent)),
        "and what wren said of it stands in the answer: {reply}"
    );
}
