//! A hypha its node's index doesn't hold, asked for at the node's own
//! socket, which a session asks where its machine's node serves no
//! worker socket. Who is answered from the node's own store alone,
//! whatever machine a link of the node reaches: an agent in the
//! strict fence, a process no session claims or no hold holds, the
//! end of a link, and any asker of a node that hangs from a machine.

use std::fs;

use serde_json::{Value, json};
use tokio::task::JoinHandle;

use super::super::super::super::Shared;
use super::super::beside::{a_machine, carry};
use super::super::far::{LATER, SKIFF, dialled, heard};
use super::super::presence;
use super::any_machine::declares;
use super::held_none::Link;
use crate::declared::Declared;
use crate::node::tests::P4242;
use crate::store::memory::Memory;
use crate::wire::AskedBy;

/// What the node's own store says of a hypha it holds none of.
const HOLDS_NONE: &str = "this node holds no such hypha";

/// What sets an asker apart from a session in a hold that is asked
/// a round for.
#[derive(Debug, Clone, Copy)]
enum Unlike {
    /// The session claiming it says the strict fence.
    Strict,
    /// No session claims it, as none claims the person's own shell.
    Unclaimed,
    /// It runs in no hold the node keeps.
    Unheld,
    /// It names who asked, as only the end of a link does.
    SaysWhoAsked,
    /// Its node hangs from a machine.
    HangsFromOne,
}

/// Skiff as a lasting machine that hangs from none, with the link
/// tern dialled: this process asks at its own socket, below the
/// program of the hold `5e551011`, claimed by a session that says
/// the fence `fence` where one is given.
async fn a_machine_asked_at_its_own(
    dir: &std::path::Path,
    fence: Option<&str>,
) -> (Shared<Memory>, Link) {
    let mut skiff = a_machine(dir);
    skiff.lends_from = None;
    declares(&skiff, Some(&Declared::default()));
    if let Some(fence) = fence {
        let mut says = presence("0c0c", "HELD01");
        says["owner"] = json!({"pid": P4242});
        says["fence"] = json!(fence);
        skiff.store.start_here("0c0c", says, true);
        skiff.read_sessions();
    }
    let pid = i32::try_from(std::process::id()).expect("a process's number");
    skiff.client = Some(pid);
    skiff.client_started = crate::node::started_at(Some(pid), &skiff.processes);
    let tern = dialled(&skiff, &carry("tern")).await;
    (skiff, tern)
}

/// What `skiff`'s own socket answers this process for `quest`, as a
/// line's JSON, once it is asked for; with `asked_by` where the ask
/// names who asked.
fn asking_its_own(
    skiff: &Shared<Memory>,
    quest: &str,
    asked_by: Option<AskedBy>,
) -> JoinHandle<Value> {
    let (skiff, quest) = (skiff.clone(), quest.to_owned());
    tokio::spawn(async move {
        let answer = skiff.hypha(quest, None, asked_by).await;
        serde_json::to_value(answer).expect("an answer")
    })
}

/// What `skiff` answers `asking` where `tern` is asked nothing for
/// it.
async fn unasked(tern: &mut Link, asking: JoinHandle<Value>) -> Value {
    let told = tokio::select! {
        biased;
        handed = heard(&mut tern.0) => panic!("tern was asked: {handed}"),
        told = asking => told,
    };
    told.expect("the asker's run")
}

// What stays as it is when a round is asked at this socket: one is
// asked for a session in a hold and for no other asker, and never by
// a node that hangs from a machine, which a worker socket's reader
// has asked first.
#[tokio::test]
async fn an_asker_that_is_no_session_in_a_hold_is_answered_by_its_nodes_own_store_alone() {
    for unlike in [
        Unlike::Strict,
        Unlike::Unclaimed,
        Unlike::Unheld,
        Unlike::SaysWhoAsked,
        Unlike::HangsFromOne,
    ] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let fence = match unlike {
            Unlike::Strict => Some("strict"),
            Unlike::Unclaimed => None,
            Unlike::Unheld | Unlike::SaysWhoAsked | Unlike::HangsFromOne => Some("fence"),
        };
        let (mut skiff, mut tern) = a_machine_asked_at_its_own(dir.path(), fence).await;
        let mut asked_by = None;
        match unlike {
            Unlike::Strict | Unlike::Unclaimed => {}
            Unlike::Unheld => {
                fs::remove_file(skiff.held.join("5e551011.json")).expect("the hold's record goes");
            }
            Unlike::SaysWhoAsked => {
                asked_by = Some(AskedBy {
                    machine: "wren".to_owned(),
                    by: "the session in 5e551011".to_owned(),
                });
            }
            Unlike::HangsFromOne => skiff.lends_from = Some("osprey".into()),
        }
        assert_eq!(
            unasked(&mut tern, asking_its_own(&skiff, LATER, asked_by)).await,
            json!({"Err": HOLDS_NONE}),
            "{unlike:?}: no machine is asked, and the node says what its own store holds"
        );
    }
}

#[tokio::test]
async fn a_hypha_the_nodes_own_index_holds_is_answered_at_its_own_socket_naming_no_machine() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, mut tern) = a_machine_asked_at_its_own(dir.path(), Some("fence")).await;
    let answer = unasked(&mut tern, asking_its_own(&skiff, SKIFF, None)).await;
    let read = &answer["Ok"]["Hypha"];
    assert_eq!(
        (&read["record"]["id"], read.get("from")),
        (&json!(SKIFF), None),
        "its own record is answered, read from no other machine: {answer}"
    );
}
