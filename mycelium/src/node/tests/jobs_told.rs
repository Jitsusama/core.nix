//! Where a node reads the notes the harness keeps of the jobs each
//! session has out: under the folder it is told its sessions'
//! harness keeps its state in, and beside its steer inboxes where it
//! is told none.

use super::*;

/// Skiff's node, its steer inboxes under `dir`, told `told` as where
/// its sessions' harness keeps its state.
fn skiff_told(dir: &Path, told: Option<&Path>) -> Shared<Memory> {
    let processes = Processes::Folder("/nowhere/proc".into());
    let mut skiff = holding_skiff(dir, Memory::default(), None, processes);
    skiff.steers = dir.join("steer");
    Arc::make_mut(&mut skiff.runs).trees.told = told.map(Path::to_owned);
    skiff
}

/// Notes among the job notes under `harness` that `session` has a
/// job out, its owner this very process, which runs.
fn notes_a_job(harness: &Path, session: &str) {
    let running = harness.join("job-workflow/running");
    fs::create_dir_all(&running).expect("the notes' folder");
    let note = json!({"owner": std::process::id(), "jobs": [{"id": "j1"}]});
    let file = running.join(format!("{session}.json"));
    fs::write(file, note.to_string()).expect("a note");
}

/// The one session a case notes a job for.
fn harbour() -> HashSet<String> {
    HashSet::from(["s-harbour".to_owned()])
}

#[tokio::test]
async fn a_node_told_its_harnesss_folder_reads_the_job_notes_kept_under_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let told = dir.path().join("harness");
    notes_a_job(&told, "s-harbour");
    let skiff = skiff_told(dir.path(), Some(&told));

    let waiting = skiff.waiting_here(jiff::Timestamp::now());

    assert_eq!(
        waiting,
        Some(harbour()),
        "a job noted under the folder told is one its session waits on"
    );
}

#[tokio::test]
async fn a_node_told_its_harnesss_folder_reads_no_job_note_beside_its_steers() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let told = dir.path().join("harness");
    fs::create_dir_all(&told).expect("the folder told");
    notes_a_job(dir.path(), "s-harbour");
    let skiff = skiff_told(dir.path(), Some(&told));

    let waiting = skiff.waiting_here(jiff::Timestamp::now());

    assert_eq!(
        waiting,
        Some(HashSet::new()),
        "a note beside the steer inboxes is not the harness's it was told of"
    );
}

#[tokio::test]
async fn a_node_told_no_folder_reads_the_job_notes_beside_its_steers() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    notes_a_job(dir.path(), "s-harbour");
    let skiff = skiff_told(dir.path(), None);

    let waiting = skiff.waiting_here(jiff::Timestamp::now());

    assert_eq!(
        waiting,
        Some(harbour()),
        "told nothing, its sessions' notes lie beside their steer inboxes"
    );
}

// A name told that isn't whole from the root is no folder told, so
// the notes are read where a node told nothing reads them.
#[tokio::test]
async fn a_node_told_a_name_not_whole_from_the_root_reads_the_job_notes_beside_its_steers() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    notes_a_job(dir.path(), "s-harbour");
    let named = Path::new("state/harness");
    let found = place::harness::trees_as(Some(named), dir.path(), "skiff");
    let skiff = skiff_told(dir.path(), found.told.as_deref());

    let waiting = skiff.waiting_here(jiff::Timestamp::now());

    assert_eq!(
        waiting,
        Some(harbour()),
        "a name not whole from the root tells the node no folder"
    );
}
