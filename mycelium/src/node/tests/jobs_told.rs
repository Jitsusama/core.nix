//! Where a node reads the notes the harness keeps of the jobs each
//! session has out: under the folder it is told its sessions'
//! harness keeps its state in, and beside its steer inboxes where it
//! is told none; and which it reads there: one for each session of
//! its book on its own machine, and no other file.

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

/// The sessions skiff's node reads as waiting on work of their own,
/// its book holding each of `book`: a session's id and the machine
/// it runs on.
pub(super) fn waiting(skiff: &Shared<Memory>, book: &[(&str, &str)]) -> HashSet<String> {
    let at = jiff::Timestamp::now();
    let session = |(id, machine): &(&str, &str)| {
        let says = json!({"id": id, "address": id.to_ascii_uppercase(), "machine": machine,
                          "groups": [], "state": "idle", "at": at.to_string()});
        serde_json::from_value::<Session>(says).expect("a session as a presence says it")
    };
    let book: Vec<Session> = book.iter().map(session).collect();
    skiff.waiting_here(at, &book)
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

    let waiting = waiting(&skiff, &[("s-harbour", "skiff")]);

    assert_eq!(
        waiting,
        harbour(),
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

    let waiting = waiting(&skiff, &[("s-harbour", "skiff")]);

    assert_eq!(
        waiting,
        HashSet::new(),
        "a note beside the steer inboxes is not the harness's it was told of"
    );
}

#[tokio::test]
async fn a_node_told_no_folder_reads_the_job_notes_beside_its_steers() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    notes_a_job(dir.path(), "s-harbour");
    let skiff = skiff_told(dir.path(), None);

    let waiting = waiting(&skiff, &[("s-harbour", "skiff")]);

    assert_eq!(
        waiting,
        harbour(),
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

    let waiting = waiting(&skiff, &[("s-harbour", "skiff")]);

    assert_eq!(
        waiting,
        harbour(),
        "a name not whole from the root tells the node no folder"
    );
}

/// Lays a note torn mid-word for `session` among the job notes under
/// `harness`, which no reader reads whole.
fn notes_torn(harness: &Path, session: &str) -> PathBuf {
    let running = harness.join("job-workflow/running");
    fs::create_dir_all(&running).expect("the notes' folder");
    let note = running.join(format!("{session}.json"));
    fs::write(&note, "{\"own").expect("a torn note");
    note
}

/// How many lines of the log open as `opens` does.
fn said_opening(opens: &str) -> usize {
    let said = crate::lines::said();
    said.iter().filter(|line| line.starts_with(opens)).count()
}

// The notes' folder is the sessions' account's to fill: a note is
// sought for each session of the node's book and no other is opened,
// so what a read costs is the node's own count.
#[tokio::test]
async fn a_note_of_no_session_in_the_nodes_book_is_never_read() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    notes_a_job(dir.path(), "s-harbour");
    let stray = notes_torn(dir.path(), "s-stray");
    let skiff = skiff_told(dir.path(), None);

    let waiting = waiting(&skiff, &[("s-harbour", "skiff")]);

    assert_eq!(waiting, harbour(), "the book's one session, and no other");
    let unread = format!("the job note \"{}\"", stray.display());
    assert_eq!(said_opening(&unread), 0, "a note nobody sought is not read");
}

#[tokio::test]
async fn a_session_on_another_machine_is_sought_no_note_here() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    notes_a_job(dir.path(), "s-harbour");
    let skiff = skiff_told(dir.path(), None);

    let waiting = waiting(&skiff, &[("s-harbour", "tern")]);

    assert_eq!(
        waiting,
        HashSet::new(),
        "tern's session reads no note of skiff's harness"
    );
}

// The folder's own line is said no more: each session of the book
// waits by its own note unread, said with the system's words and
// whose the fault is.
#[tokio::test]
async fn a_notes_folder_that_is_none_leaves_each_session_waiting_by_its_own_note() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let running = dir.path().join("job-workflow/running");
    fs::create_dir_all(running.parent().expect("it lies in a folder")).expect("its folder");
    fs::write(&running, "no folder").expect("a file in its place");
    let skiff = skiff_told(dir.path(), None);
    let book = [("s-harbour", "skiff"), ("s-quay", "skiff")];

    let first = waiting(&skiff, &book);
    let again = waiting(&skiff, &book);

    let both = HashSet::from(["s-harbour".to_owned(), "s-quay".to_owned()]);
    assert_eq!((first, again), (both.clone(), both), "each waits, unread");
    for session in ["s-harbour", "s-quay"] {
        let note = running.join(format!("{session}.json"));
        let opens = format!("the job note \"{}\" can't be looked at (", note.display());
        assert_eq!(said_opening(&opens), 1, "{session}'s note is said once");
    }
    let whose = "), the fault being of a folder above it, so its session counts as waiting \
                 on a job";
    let said = crate::lines::said();
    let ends = said.iter().filter(|line| line.ends_with(whose)).count();
    assert_eq!(ends, 2, "each says whose the fault is: {said:?}");
    assert_eq!(
        said_opening("the job notes' folder"),
        0,
        "and no line is the folder's"
    );
}

#[tokio::test]
async fn a_session_whose_id_is_no_plain_name_is_sought_no_note_and_counts_as_waiting() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let above = dir.path().join("job-workflow");
    fs::create_dir_all(above.join("running")).expect("the notes' folder");
    let quiet = json!({"owner": std::process::id(), "jobs": []});
    fs::write(above.join("s-up.json"), quiet.to_string()).expect("a note above the folder");
    let skiff = skiff_told(dir.path(), None);

    let waiting = waiting(&skiff, &[("../s-up", "skiff")]);

    let up = HashSet::from(["../s-up".to_owned()]);
    assert_eq!(waiting, up, "an id that could name a path names no note");
    let unnamed = "the session \"../s-up\" has an id that is no plain name, so no job note is \
                   sought for it and it counts as waiting on a job";
    assert_eq!(said_opening(unnamed), 1, "said once, by its id");
}

#[tokio::test]
async fn a_notes_folder_that_isnt_there_is_no_job_out_for_any_session() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = skiff_told(dir.path(), None);

    let waiting = waiting(&skiff, &[("s-harbour", "skiff"), ("s-quay", "skiff")]);

    assert_eq!(waiting, HashSet::new(), "no folder, no note, no job out");
    assert_eq!(said_opening("the job note"), 0, "and nothing is said of it");
}
