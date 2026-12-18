//! A parked cell whose park the gathering holds only after a record of
//! its moved, a case of `super`: what its cell never read wakes it,
//! and what it read before it parked doesn't.

use super::*;

// A worker cell parked 14 s before the change it sensed closed, and
// the gathering first held its park after the close reached the
// tray: held from the tray's count then, the close never woke it.
// Woken for what it read before it parked, it would pay a turn to be
// told nothing new, so the question names only what it never read.
#[tokio::test(start_paused = true)]
async fn a_move_its_cell_never_read_wakes_it_once_its_park_is_held() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its real path");
    let dir = dir.as_path();
    let shared = sensing_node(dir);
    let (open, why) = Open::read(shared.sensing.file.as_deref(), &shared.runs.declarers);
    assert_eq!(why, None, "the node's table is taken");
    let told = format!("{TERN}/12");
    let fresh = format!("{TERN}/13");
    let both = [told.as_str(), fresh.as_str()];
    let host = (70, 700);
    hosts_above_a_bubblewrap(dir, host, "work-background", "cccccc", 71);
    let running = running_under_the_host(host, &both);
    shared.store.start_here("cccccc", running, true);
    shared.gather_senses_once(&open).await;
    let tray = &shared.sensing.tray;
    let moved = |unit: &str| json!({"unit": unit, "fields": {"draft": "no"}});
    let found = tray.found("changes", &[moved(&told)], 2_000);
    assert_eq!(found.map(|found| found.moved), Ok(1));
    let shown = tray.of("cccccc", "CCCCCC", 0, Proof::Alone);
    assert!(!shown.is_empty(), "what moved is shown it");
    let after = tray.of("cccccc", "CCCCCC", tray.seq(), Proof::Alone);
    assert_eq!(after, [json!(null); 0], "and it asks on past it");
    let found = tray.found("changes", &[moved(&fresh)], 3_000);
    assert_eq!(found.map(|found| found.moved), Ok(1));

    let (parked, wake) = parked_by_host(dir, "CCCCCC", "work-background", &both);
    shared.store.start_here("cccccc", parked, false);
    shared.gather_senses_once(&open).await;
    let _gathering = Gathering(tokio::spawn(shared.clone().gather_senses()));
    tokio::time::sleep(PAST_A_DRAW).await;
    let asked = questions_to(&shared, "@CCCCCC");
    assert_eq!(asked.len(), 1, "what it never read asks it once: {asked:?}");
    let question = asked[0].1["text"].as_str().unwrap_or_default();
    assert!(
        question.contains(&fresh),
        "naming what it never read: {question}"
    );
    assert!(
        !question.contains(&told),
        "and not what it read: {question}"
    );
    let said: Value =
        serde_json::from_slice(&fs::read(&wake).expect("it is woken")).expect("a wake");
    assert_eq!(said["messageId"], json!(asked[0].0), "for that question");
}
