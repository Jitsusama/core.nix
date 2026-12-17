//! What has the node's look read a session anew though it keeps
//! what it found before ([`super::looked_once`]), each a case of
//! `super`: a session at work, one that says no state, one whose
//! presence moved, and one whose process is gone.

use super::looked_once::{PI, fences_a_command, looking, says, seen_in};
use super::*;

// A session at work runs commands, and its fence's bubblewrap shows
// only while one runs: it is looked below at every look.
#[tokio::test]
async fn a_session_at_work_is_looked_below_at_every_look() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, open) = looking(dir.path());
    let tern = format!("{TERN}/12");
    says(&shared, Some("busy"), &[&tern]);
    shared.gather_senses_once(&open).await;
    assert_eq!(seen_in(&shared), Kind::None, "it shows no fence");

    fences_a_command(dir.path());
    shared.gather_senses_once(&open).await;
    assert_eq!(
        seen_in(&shared),
        Kind::Fence,
        "the command it runs is seen, though its presence said nothing new"
    );
}

// A pi paused in the middle of a run says it is paused and busy
// both, and the command it was running may run on below it: it is
// looked below at every look, as any session at work is.
#[tokio::test]
async fn a_session_paused_in_the_middle_of_a_run_is_looked_below_at_every_look() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, open) = looking(dir.path());
    let tern = format!("{TERN}/12");
    let mut body = presence("AAAAAA", Some(PI), &[&tern]);
    body["state"] = json!("paused");
    body["busy"] = json!(true);
    shared.store.start_here("aaaaaa", body, true);
    shared.gather_senses_once(&open).await;
    assert_eq!(seen_in(&shared), Kind::None, "it shows no fence");

    fences_a_command(dir.path());
    shared.gather_senses_once(&open).await;
    assert_eq!(
        seen_in(&shared),
        Kind::Fence,
        "the command its run left below it is seen"
    );
}

// Only a session that says it rests is taken to: one that says no
// state, as no pi of today writes, is looked below at every look.
#[tokio::test]
async fn a_session_that_says_no_state_is_looked_below_at_every_look() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, open) = looking(dir.path());
    let tern = format!("{TERN}/12");
    says(&shared, None, &[&tern]);
    shared.gather_senses_once(&open).await;
    assert_eq!(seen_in(&shared), Kind::None, "it shows no fence");

    fences_a_command(dir.path());
    shared.gather_senses_once(&open).await;
    assert_eq!(seen_in(&shared), Kind::Fence, "what runs below it is seen");
}

// A presence says a session at rest listens, waits or is paused.
// `idle` is the node's own word for such a session, which no pi
// writes: one that says it is in a state the look doesn't know is
// looked below at every look, as one that says none is.
#[tokio::test]
async fn a_session_that_says_a_state_no_pi_writes_is_looked_below_at_every_look() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, open) = looking(dir.path());
    let tern = format!("{TERN}/12");
    says(&shared, Some("idle"), &[&tern]);
    shared.gather_senses_once(&open).await;
    assert_eq!(seen_in(&shared), Kind::None, "it shows no fence");

    fences_a_command(dir.path());
    shared.gather_senses_once(&open).await;
    assert_eq!(seen_in(&shared), Kind::Fence, "what runs below it is seen");
}

// A session that comes to work says so, and that word is a move of
// its presence: the look after looks below it.
#[tokio::test]
async fn a_session_that_comes_to_work_is_looked_below_at_the_next_look() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, open) = looking(dir.path());
    let tern = format!("{TERN}/12");
    says(&shared, Some("listening"), &[&tern]);
    shared.gather_senses_once(&open).await;
    assert_eq!(seen_in(&shared), Kind::None, "it shows no fence");

    says(&shared, Some("busy"), &[&tern]);
    fences_a_command(dir.path());
    shared.gather_senses_once(&open).await;
    assert_eq!(seen_in(&shared), Kind::Fence, "the command it runs is seen");
}

// What is kept of a session is kept of its process: every look
// asks the kernel whether that process stands as it started, so a
// session at rest whose process is gone is told nothing of, and its
// cell is refused what the unfenced may sense.
#[tokio::test]
async fn a_session_at_rest_whose_process_is_gone_is_told_nothing_of() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, open) = looking(dir.path());
    let skiff = format!("{SKIFF}/3");
    says(&shared, Some("listening"), &[&skiff]);
    shared.gather_senses_once(&open).await;
    let held = [format!("wanted:{skiff}")];
    assert_eq!(
        covered(&shared.sensing),
        held,
        "shown unfenced, it senses it"
    );

    let process = dir.path().join("proc").join("58");
    fs::remove_dir_all(process).expect("its process is gone");
    shared.gather_senses_once(&open).await;
    assert_eq!(
        covered(&shared.sensing),
        Vec::<String>::new(),
        "no process is proved to own it, so it is refused what the unfenced may sense"
    );
}
