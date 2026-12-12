//! The tests of what a session told to carry is told the machine it
//! goes to takes: the line that machine's own record declares, as the
//! program laying a carried session's work down there printed it, so
//! its harness refuses a room that would refuse its tree before
//! anything leaves. It is only ever that machine's word: "unsaid"
//! where it declares none, and never what whoever asks the carry said.

use super::*;

/// The line a room's laying program prints of what it takes.
const ROOMS_LINE: &str = r#"{"takes":1,"roomTrees":true}"#;

/// `machine` as it says, in the word that crosses the wire, that the
/// program laying carried work down there takes `line`.
fn taking(mut machine: facts::Machine, line: &str) -> facts::Machine {
    let said = machine.declared.take().unwrap_or_default();
    let mut said = serde_json::to_value(said).expect("what it declares is written");
    said["carry_takes"] = json!(line);
    machine.declared = Some(serde_json::from_value(said).expect("and read again"));
    machine
}

#[tokio::test]
async fn a_session_told_to_carry_is_told_what_its_machine_takes() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    let shared = easing_skiff(&socket, &["remote"]).await;
    shared
        .store
        .put_machine(&taking(fenced("tern", &["remote"]), ROOMS_LINE))
        .expect("what tern said is kept");

    assert_eq!(
        shared
            .carry_to_ease(&chose("s-harbour", "tern"), None)
            .await,
        Ok(()),
        "the carry is made"
    );

    let told = held_in(&inboxes(&socket).join("HARBOR"));
    assert_eq!(
        told.iter().map(|steer| &steer["takes"]).collect::<Vec<_>>(),
        [&json!(ROOMS_LINE)],
        "the one steer says tern's own line, as tern's record declares it"
    );
}

#[tokio::test]
async fn a_machine_declaring_no_line_reads_unsaid_whatever_the_asker_says() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    let (_stop, _node, _client) = orchestrated(&socket, &orchestrations(), &[]).await;
    steward_claims(&socket).await;
    asks_below(&socket, P7001);
    // The orchestrator's own command says a line for tern, which
    // says none itself.
    let ordered = Request::Steer {
        address: "harbor".to_owned(),
        steer: json!({"act": "ordered-carry", "to": "tern", "why": "it needs the camera",
                      "takes": ROOMS_LINE}),
        proven: false,
    };

    assert!(
        matches!(
            ask(socket.clone(), ordered).await,
            Ok(Response::Steered { .. })
        ),
        "the carry is ordered"
    );

    let told = held_in(&inboxes(&socket).join("HARBOR"));
    assert_eq!(
        told.iter().map(|steer| &steer["takes"]).collect::<Vec<_>>(),
        [&json!("unsaid")],
        "a line is only ever the machine's own, so tern's reads unsaid"
    );
}

#[tokio::test]
async fn an_askers_word_of_another_shape_is_passed_over_and_its_carry_made() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    let (_stop, _node, _client) = orchestrated(&socket, &orchestrations(), &[]).await;
    steward_claims(&socket).await;
    asks_below(&socket, P7001);
    // The word is the node's to lay, so whatever shape the
    // orchestrator's command gave it, it refuses no carry.
    let ordered = Request::Steer {
        address: "harbor".to_owned(),
        steer: json!({"act": "ordered-carry", "to": "tern", "why": "it needs the camera",
                      "takes": 7}),
        proven: false,
    };

    assert!(
        matches!(
            ask(socket.clone(), ordered).await,
            Ok(Response::Steered { .. })
        ),
        "the carry is ordered all the same"
    );

    let told = held_in(&inboxes(&socket).join("HARBOR"));
    assert_eq!(
        told.iter().map(|steer| &steer["takes"]).collect::<Vec<_>>(),
        [&json!("unsaid")],
        "and tern, declaring no line, reads unsaid"
    );
}
