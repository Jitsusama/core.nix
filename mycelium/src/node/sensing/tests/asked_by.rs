//! Who asks decides what it is answered, each a case of `super`: the
//! person's own login reads any cell's tray, moved here whole from
//! `../../sensing.rs`, and what may be sensed here is told to each
//! asker with the units of the table open to it.

use super::*;

#[tokio::test]
async fn the_persons_own_login_reads_any_cells_tray_and_no_agent_does() {
    use crate::wire::Response;
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut shared = sensing_node(dir.path());
    let (open, why) = Open::read(shared.sensing.file.as_deref(), &shared.runs.declarers);
    assert_eq!(why, None, "the node's table is taken");
    let (one, other) = ((58, 500), (62, 900));
    runs_pi(dir.path(), one, "aaaaaa", "HOME=/home/jsama\0");
    runs_pi(dir.path(), other, "bbbbbb", "HOME=/home/jsama\0");
    let (tern, skiff) = (format!("{TERN}/12"), format!("{SKIFF}/3"));
    let store = &shared.store;
    store.start_here("aaaaaa", presence("AAAAAA", Some(one), &[&tern]), true);
    store.start_here("bbbbbb", presence("BBBBBB", Some(other), &[&skiff]), true);
    shared.gather_senses_once(&open).await;
    let said = |read: crate::wire::Reply| -> Vec<Value> {
        let Ok(Response::Sensed(records)) = read else {
            panic!("the person's own login reads a cell's tray: {read:?}");
        };
        records
            .iter()
            .map(|record| record["said"].clone())
            .collect()
    };
    // A terminal of the person's, which is no session of any cell.
    runs_in(dir.path(), 70, TERMINAL);
    (shared.client, shared.client_started) = (Some(70), None);
    assert_eq!(
        said(shared.sensed("AAAAAA".to_owned(), 0).await),
        [json!(tern)],
        "the person looks at what a cell of this machine is told"
    );
    assert_eq!(
        said(shared.sensed("BBBBBB".to_owned(), 0).await),
        [json!(skiff)],
        "each cell's by its address, of a unit open to some fences only too"
    );
    let read = shared.sensing.tray.seq();
    assert_eq!(
        said(shared.sensed("BBBBBB".to_owned(), read).await),
        [json!(null); 0],
        "after a count, as a cell reads its own"
    );
    let unheld = |read: crate::wire::Reply| match read {
        Ok(Response::Unheld(why)) => why,
        other => panic!("told it holds none: {other:?}"),
    };
    assert_eq!(
        unheld(shared.sensed("CCCCCC".to_owned(), 0).await),
        "no cell of this machine senses by that address: `mycelium --realm work cells --all` \
         lists each cell by its address, and the same ask naming one of this machine's reads \
         what it senses",
        "the person naming an address no cell here senses by is told where they're listed"
    );
    // A unit an agent started lands among the agents' own.
    runs_in(dir.path(), 71, "jobs.slice/jobs-work.slice/look.service");
    (shared.client, shared.client_started) = (Some(71), None);
    let agent = unheld(shared.sensed("AAAAAA".to_owned(), 0).await);
    assert!(agent.contains("no session"), "{agent}");
    // On a machine no person works on, every asker is an agent's.
    shared.processes = Arc::new((*shared.processes).clone().unattended());
    (shared.client, shared.client_started) = (Some(70), None);
    let unattended = unheld(shared.sensed("AAAAAA".to_owned(), 0).await);
    assert!(unattended.contains("no session"), "{unattended}");
}
