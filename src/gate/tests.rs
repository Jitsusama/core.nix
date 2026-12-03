use std::os::unix::fs::{MetadataExt, PermissionsExt, symlink};
use std::path::Path;
use std::sync::Arc;

use serde_json::json;

use super::*;

const QUEST: &str = "QEST-20261124-SKIFF1";
const COMMIT: &str = "0123456789abcdef0123456789abcdef01234567";

fn start(command: &[&str]) -> Start {
    serde_json::from_value(json!({ "work": {}, "command": command })).expect("a start")
}

fn gate() -> Start {
    start(&["nix-offload", "answer", QUEST, COMMIT])
}

/// Gates answering with a stand-in program the workers `named` are named
/// in a file of `dir`.
fn gates(dir: &Path, named: &str) -> Arc<Gates> {
    let listed = dir.join("answers-for");
    fs::write(&listed, named).expect("the list");
    Arc::new(Gates::new(PathBuf::from("/bin/true"), listed).expect("gates"))
}

fn refused(gates: &Arc<Gates>, worker: &str, start: &Start) -> Refused {
    gates
        .admit(worker, start)
        .expect_err("the start must be refused")
}

#[test]
fn a_listed_worker_is_admitted_a_gate_run_by_its_store_path_with_its_two_arguments() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let gates = gates(dir.path(), "tern\nskiff\n");
    let answer = gates.admit("skiff", &gate()).expect("admitted");
    let command = answer.command();
    let run = command.as_std();
    assert_eq!(
        run.get_program(),
        "/bin/true",
        "only the program named runs"
    );
    let arguments: Vec<_> = run.get_args().collect();
    assert_eq!(
        arguments,
        ["answer", QUEST, COMMIT],
        "the act, the quest and the commit, and nothing else"
    );
    assert_eq!(
        run.get_envs().count(),
        0,
        "nothing of the worker's enters its environment"
    );
    assert_eq!(
        run.get_current_dir(),
        None,
        "it runs in no folder of the worker's"
    );
    assert_eq!(
        (answer.worker(), answer.quest(), answer.id()),
        ("skiff", QUEST, COMMIT)
    );
}

/// The id of the lend these tests' workers ask for.
const LENT: &str = "89abcdef0123456789abcdef0123456789abcdef";

fn lend() -> Start {
    start(&["nix-offload", "lend", QUEST, LENT])
}

/// Gates answering the workers `gated` names and lending to those `lent`
/// names, each in a file of `dir`.
fn lending(dir: &Path, gated: &str, lent: &str) -> Arc<Gates> {
    let (answers, lends) = (dir.join("answers-for"), dir.join("lends-for"));
    fs::write(&answers, gated).expect("the gates' list");
    fs::write(&lends, lent).expect("the lends' list");
    Arc::new(
        Gates::new(PathBuf::from("/bin/true"), answers)
            .expect("gates")
            .lending(lends),
    )
}

#[test]
fn a_lent_worker_is_admitted_a_lend_told_its_name_as_its_link_is_pinned_to_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let gates = lending(dir.path(), "", "tern\nskiff\n");
    let answer = gates.admit("skiff", &lend()).expect("admitted");
    assert_eq!(answer.act(), Act::Lend);
    let command = answer.command();
    let arguments: Vec<_> = command.as_std().get_args().collect();
    assert_eq!(
        arguments,
        ["lend", QUEST, LENT, "skiff"],
        "the act, the quest, the id and the worker's own name, and nothing else"
    );
}

#[test]
fn a_lend_naming_its_worker_itself_is_refused() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let gates = lending(dir.path(), "", "skiff\n");
    let named = start(&["nix-offload", "lend", QUEST, LENT, "tern"]);
    assert_eq!(refused(&gates, "skiff", &named), Refused::Arguments);
    let short = start(&["nix-offload", "lend", QUEST, &LENT[..12]]);
    assert_eq!(refused(&gates, "skiff", &short), Refused::Commit);
}

#[test]
fn gating_and_borrowing_are_each_a_right_of_their_own() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let split = lending(dir.path(), "skiff\n", "tern\n");
    assert_eq!(
        refused(&split, "skiff", &lend()),
        Refused::Unlisted,
        "a worker named to gate borrows nothing"
    );
    assert_eq!(
        refused(&split, "tern", &gate()),
        Refused::Unlisted,
        "a worker named to borrow gates nothing"
    );
    let only_gates = gates(dir.path(), "skiff\ntern\n");
    assert_eq!(
        refused(&only_gates, "tern", &lend()),
        Refused::Unlisted,
        "gates given no lends' list lend nothing"
    );
    fs::remove_file(dir.path().join("lends-for")).expect("removed");
    assert_eq!(
        refused(&split, "tern", &lend()),
        Refused::Unlisted,
        "taking the lends' list away stops every lend"
    );
}

#[test]
fn a_workers_gate_and_lend_each_hold_a_place_of_their_own() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let gates = lending(dir.path(), "skiff\n", "skiff\ntern\nkestrel\n");
    let gating = gates.admit("skiff", &gate()).expect("its gate");
    let first = gates
        .admit("skiff", &lend())
        .expect("its lend beside its gate");
    assert_eq!(refused(&gates, "skiff", &lend()), Refused::Busy);
    let second = gates.admit("tern", &lend()).expect("another worker's lend");
    assert_eq!(
        refused(&gates, "kestrel", &lend()),
        Refused::Full,
        "two lends run at once, whatever gates run"
    );
    drop((gating, first, second));
    assert_eq!(gates.running(), 0, "each ended gives its own place back");
}

#[test]
fn a_gate_with_a_third_argument_is_refused() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let gates = gates(dir.path(), "skiff\n");
    let more = start(&["nix-offload", "answer", QUEST, COMMIT, "--flake"]);
    assert_eq!(refused(&gates, "skiff", &more), Refused::Arguments);
    let fewer = start(&["nix-offload", "answer", QUEST]);
    assert_eq!(refused(&gates, "skiff", &fewer), Refused::Arguments);
}

#[test]
fn a_commit_short_or_not_lowercase_hex_is_refused() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let gates = gates(dir.path(), "skiff\n");
    for commit in [
        &COMMIT[..12],
        &format!("{COMMIT}0"),
        &COMMIT.to_uppercase(),
        "g123456789abcdef0123456789abcdef01234567",
        "HEAD",
    ] {
        let asked = start(&["nix-offload", "answer", QUEST, commit]);
        assert_eq!(
            refused(&gates, "skiff", &asked),
            Refused::Commit,
            "{commit}"
        );
    }
}

#[test]
fn a_quest_with_a_slash_or_dots_or_a_setting_is_refused() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let gates = gates(dir.path(), "skiff\n");
    for quest in [
        "QEST-20261124-SKIFF1/..",
        "../QEST-20261124-SKIFF1",
        "..",
        "QEST-20261124-SKIFF1/x",
        "HOME=/tmp",
        "",
    ] {
        let asked = start(&["nix-offload", "answer", quest, COMMIT]);
        assert_eq!(refused(&gates, "skiff", &asked), Refused::Quest, "{quest}");
    }
}

#[test]
fn an_environment_set_before_the_program_or_another_program_is_refused() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let gates = gates(dir.path(), "skiff\n");
    for command in [
        &["NIX_CONFIG=x", "nix-offload", "answer", QUEST, COMMIT][..],
        &[
            "env",
            "NIX_CONFIG=x",
            "nix-offload",
            "answer",
            QUEST,
            COMMIT,
        ],
        &["/tmp/nix-offload", "answer", QUEST, COMMIT],
        &["sh", "-c", "nix-offload answer"],
        &["nix-offload", "there", QUEST, COMMIT],
        &["nix-offload"],
        &[],
    ] {
        assert_eq!(
            refused(&gates, "skiff", &start(command)),
            Refused::Program,
            "{command:?}"
        );
    }
}

#[test]
fn a_gate_naming_a_folder_or_marked_a_carry_is_refused() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let gates = gates(dir.path(), "skiff\n");
    let mut foldered = gate();
    foldered.folder = Some(PathBuf::from("/tmp"));
    assert_eq!(refused(&gates, "skiff", &foldered), Refused::Folder);
    let mut carrying = gate();
    carrying.carries = true;
    assert_eq!(refused(&gates, "skiff", &carrying), Refused::Carry);
}

#[test]
fn an_unlisted_worker_is_refused_whatever_it_asks() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let gates = gates(dir.path(), "skiff\n# tern\n");
    assert_eq!(refused(&gates, "tern", &gate()), Refused::Unlisted);
    assert_eq!(refused(&gates, "skif", &gate()), Refused::Unlisted);
    assert_eq!(
        refused(&gates, "tern", &start(&["sh"])),
        Refused::Unlisted,
        "an unlisted worker learns nothing of the grammar"
    );
}

#[test]
fn emptying_or_removing_the_list_stops_new_gates_at_once() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let gates = gates(dir.path(), "skiff\n");
    drop(
        gates
            .admit("skiff", &gate())
            .expect("admitted while listed"),
    );
    fs::write(dir.path().join("answers-for"), "").expect("emptied");
    assert_eq!(refused(&gates, "skiff", &gate()), Refused::Unlisted);
    fs::remove_file(dir.path().join("answers-for")).expect("removed");
    assert_eq!(refused(&gates, "skiff", &gate()), Refused::Unlisted);
}

#[test]
fn one_gate_a_worker_and_two_on_the_machine_run_at_once_past_which_each_is_refused() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let gates = gates(dir.path(), "skiff\ntern\nkestrel\n");
    let first = gates.admit("skiff", &gate()).expect("the first");
    assert_eq!(refused(&gates, "skiff", &gate()), Refused::Busy);
    let second = gates.admit("tern", &gate()).expect("another worker's");
    assert_eq!(refused(&gates, "kestrel", &gate()), Refused::Full);
    assert_eq!(gates.running(), AT_ONCE);
    drop(first);
    assert_eq!(gates.running(), 1, "an answer ended gives its place back");
    drop(
        gates
            .admit("kestrel", &gate())
            .expect("a place is free again"),
    );
    drop(second);
    assert_eq!(gates.running(), 0);
}

#[test]
fn a_gate_program_named_without_its_full_path_is_refused_as_the_node_starts() {
    let refused = Gates::new(PathBuf::from("nix-offload"), PathBuf::from("/nowhere"));
    assert!(
        refused.is_err(),
        "a name alone would be found on a search path"
    );
}

fn key(name: &str) -> String {
    format!("scratch/handover/gates/{COMMIT}/{name}")
}

#[test]
fn only_a_gates_request_and_bundle_under_its_commit_are_files_a_worker_sends() {
    assert_eq!(
        sent(&key(REQUEST)).map(|file| file.largest),
        Ok(LARGEST_REQUEST)
    );
    assert_eq!(
        sent(&key(BUNDLE)).map(|file| file.largest),
        Ok(LARGEST_BUNDLE)
    );
    for wrong in [
        key(RESULT),
        key("log"),
        key("request.json/x"),
        format!("scratch/handover/gates/{}/gate.bundle", &COMMIT[..39]),
        format!(
            "scratch/handover/gates/{}/gate.bundle",
            COMMIT.to_uppercase()
        ),
        "scratch/handover/gates/../gate.bundle".to_owned(),
        "scratch/handover/other/gate.bundle".to_owned(),
        "record/README.md".to_owned(),
    ] {
        assert_eq!(sent(&wrong), Err(Refused::Name), "{wrong}");
    }
}

fn lend_key(name: &str) -> String {
    format!("scratch/handover/lends/{LENT}/{name}")
}

#[test]
fn only_a_lends_request_under_its_id_is_a_file_a_worker_sends_and_its_result_all_it_is_served() {
    let file = sent(&lend_key(REQUEST)).expect("a lend's request");
    assert_eq!(
        (file.act, file.largest, file.within()),
        (
            Some(Act::Lend),
            LARGEST_REQUEST,
            Path::new("handover/lends").join(LENT).join(REQUEST)
        )
    );
    for wrong in [
        lend_key(BUNDLE),
        lend_key(RESULT),
        lend_key("key"),
        format!("scratch/handover/lends/{}/{REQUEST}", &LENT[..39]),
        "scratch/handover/lends/../request.json".to_owned(),
    ] {
        assert_eq!(sent(&wrong), Err(Refused::Name), "{wrong}");
    }
    assert!(!withheld(&lend_key(RESULT)));
    assert!(!withheld(&lend_key(REQUEST)));
    assert!(withheld(&lend_key("log")));
    assert!(withheld(&lend_key(BUNDLE)));
    assert!(withheld("scratch/handover/lends/stray"));
}

#[test]
fn a_lends_request_is_taken_into_its_own_folder() {
    let dir = scratch();
    let placed = take(dir.path(), QUEST, &lend_key(REQUEST), b"{}").expect("taken");
    assert_eq!(
        placed,
        dir.path()
            .join(QUEST)
            .join("handover/lends")
            .join(LENT)
            .join(REQUEST)
    );
    assert_eq!(fs::read(&placed).expect("read"), b"{}");
}

#[test]
fn a_gates_log_and_whatever_else_it_leaves_but_its_result_is_withheld_from_a_worker() {
    assert!(withheld(&key("log")));
    assert!(withheld(&key("other")));
    assert!(withheld("scratch/handover/gates/stray"));
    assert!(!withheld(&key(RESULT)));
    assert!(!withheld(&key(REQUEST)));
    assert!(!withheld(&key(BUNDLE)));
    assert!(
        !withheld("scratch/handover/carry.json"),
        "only the gates' files are"
    );
}

/// The quests' scratch folders, with `QUEST`'s there.
fn scratch() -> tempfile::TempDir {
    let dir = tempfile::tempdir().expect("a temporary folder");
    fs::create_dir(dir.path().join(QUEST)).expect("the quest's scratch");
    dir
}

/// Whether anything but `left` is in the gate's folder.
fn left_in_gate(scratch: &Path) -> Vec<String> {
    let folder = scratch.join(QUEST).join("handover/gates").join(COMMIT);
    let mut names: Vec<String> = fs::read_dir(folder)
        .map(|read| {
            read.map(|entry| {
                entry
                    .expect("an entry")
                    .file_name()
                    .to_string_lossy()
                    .into_owned()
            })
            .collect()
        })
        .unwrap_or_default();
    names.sort();
    names
}

#[test]
fn a_request_sent_is_taken_whole_as_a_new_file_of_its_own() {
    let dir = scratch();
    let placed = take(dir.path(), QUEST, &key(REQUEST), b"{}").expect("taken");
    assert_eq!(
        placed,
        dir.path()
            .join(QUEST)
            .join("handover/gates")
            .join(COMMIT)
            .join(REQUEST)
    );
    assert_eq!(fs::read(&placed).expect("read"), b"{}");
    let stat = fs::symlink_metadata(&placed).expect("its stat");
    assert!(stat.file_type().is_file());
    assert_eq!(stat.nlink(), 1, "no other name holds it");
    assert_eq!(stat.permissions().mode() & 0o777, 0o600);
    assert_eq!(
        left_in_gate(dir.path()),
        [REQUEST],
        "nothing half written is left"
    );
}

#[test]
fn a_file_already_there_is_never_written_over() {
    let dir = scratch();
    take(dir.path(), QUEST, &key(BUNDLE), b"first").expect("the first");
    assert_eq!(
        take(dir.path(), QUEST, &key(BUNDLE), b"second"),
        Err(Refused::Exists)
    );
    let placed = dir
        .path()
        .join(QUEST)
        .join("handover/gates")
        .join(COMMIT)
        .join(BUNDLE);
    assert_eq!(fs::read(placed).expect("read"), b"first");
    assert_eq!(left_in_gate(dir.path()), [BUNDLE]);
}

#[test]
fn a_link_where_the_file_goes_is_refused_and_left_as_it_was() {
    let dir = scratch();
    let elsewhere = dir.path().join("elsewhere");
    let folder = dir.path().join(QUEST).join("handover/gates").join(COMMIT);
    fs::create_dir_all(&folder).expect("the gate's folder");
    symlink(&elsewhere, folder.join(REQUEST)).expect("a planted link");
    assert_eq!(
        take(dir.path(), QUEST, &key(REQUEST), b"{}"),
        Err(Refused::Exists)
    );
    assert!(!elsewhere.exists(), "nothing is written through it");
}

#[test]
fn a_link_on_the_way_to_the_gates_folder_is_refused() {
    let dir = scratch();
    let elsewhere = dir.path().join("elsewhere");
    fs::create_dir(&elsewhere).expect("elsewhere");
    fs::create_dir(dir.path().join(QUEST).join("handover")).expect("the handover");
    symlink(&elsewhere, dir.path().join(QUEST).join("handover/gates")).expect("a planted link");
    assert_eq!(
        take(dir.path(), QUEST, &key(REQUEST), b"{}"),
        Err(Refused::Link)
    );
    assert_eq!(
        fs::read_dir(&elsewhere).expect("read").count(),
        0,
        "nothing is made through it"
    );
}

#[test]
fn a_file_larger_than_a_gate_takes_is_refused_before_anything_is_written() {
    let dir = scratch();
    let large = vec![b' '; usize::try_from(LARGEST_REQUEST).expect("small") + 1];
    assert_eq!(
        take(dir.path(), QUEST, &key(REQUEST), &large),
        Err(Refused::Large)
    );
    assert!(
        !dir.path().join(QUEST).join("handover").exists(),
        "not even a folder is made"
    );
}

#[test]
fn a_wrong_name_or_folder_is_refused() {
    let dir = scratch();
    assert_eq!(
        take(dir.path(), QUEST, &key("log"), b"x"),
        Err(Refused::Name)
    );
    let short = format!("scratch/handover/gates/{}/{REQUEST}", &COMMIT[..12]);
    assert_eq!(take(dir.path(), QUEST, &short, b"x"), Err(Refused::Name));
    assert!(!dir.path().join(QUEST).join("handover").exists());
}

/// An answer admitted from gates whose program is a stand-in of `dir`
/// running `body`, and the file a process it left behind writes a
/// second on, should it still live then.
fn answering(dir: &Path, body: &str) -> (Answer, PathBuf) {
    let (program, alive) = (dir.join("nix-offload"), dir.join("alive"));
    crate::stand_in::program(
        &program,
        &format!(
            "#!/bin/sh\n(sleep 1; echo alive > {})&\n{body}\n",
            alive.display()
        ),
    );
    let listed = dir.join("answers-for");
    fs::write(&listed, "skiff\n").expect("the list");
    let gates = Arc::new(Gates::new(program, listed).expect("gates"));
    let answer = gates.admit("skiff", &gate()).expect("admitted");
    (answer, alive)
}

#[tokio::test]
async fn an_answer_past_its_limit_ends_with_all_it_started_though_it_waves_off_term() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (answer, alive) = answering(dir.path(), "trap '' TERM\nsleep 30");
    let begun = std::time::Instant::now();
    let running = answer.command().spawn().expect("the answer starts");
    let said = ended(
        running,
        Duration::from_millis(200),
        Duration::from_millis(200),
    )
    .await;
    assert!(said.starts_with("past its limit"), "{said}");
    assert!(
        begun.elapsed() < Duration::from_secs(5),
        "it was killed, not waited out"
    );
    tokio::time::sleep(Duration::from_millis(1500)).await;
    assert!(!alive.exists(), "what it started was killed with it");
}

#[tokio::test]
async fn an_answer_ending_of_itself_says_how_and_leaves_nothing_running() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (answer, alive) = answering(dir.path(), "exit 3");
    let running = answer.command().spawn().expect("the answer starts");
    let said = ended(running, Duration::from_secs(30), Duration::from_secs(1)).await;
    assert!(!said.starts_with("past"), "{said}");
    assert!(said.contains('3'), "its exit is said: {said}");
    tokio::time::sleep(Duration::from_millis(1500)).await;
    assert!(!alive.exists(), "what it left behind went with it");
}

/// The key of the outbox file `name`.
fn outbox_key(name: &str) -> String {
    format!("{}{name}", outbox::KEYED)
}

/// The folder of `QUEST`'s scratch tern's outbox lands in.
fn landed(scratch: &Path) -> PathBuf {
    scratch
        .join(QUEST)
        .join(outbox::landing("tern").expect("a plain name"))
}

#[test]
fn an_outbox_takes_no_new_file_past_its_most_but_a_new_copy_of_one_it_holds() {
    let dir = scratch();
    for file in 0..outbox::MOST {
        let name = format!("{file:03}.md");
        take_from(dir.path(), QUEST, &outbox_key(&name), "tern", b"one").expect("taken");
    }
    assert_eq!(
        take_from(dir.path(), QUEST, &outbox_key("new.md"), "tern", b"one"),
        Err(Refused::Many),
        "a new file past the most is refused"
    );
    assert!(!landed(dir.path()).join("new.md").exists());
    let placed = take_from(dir.path(), QUEST, &outbox_key("000.md"), "tern", b"two")
        .expect("a new copy of one it holds is taken");
    assert_eq!(placed, landed(dir.path()).join("000.md"));
    assert_eq!(fs::read(&placed).expect("read"), b"two");
    assert_eq!(
        fs::symlink_metadata(&placed)
            .expect("its stat")
            .permissions()
            .mode()
            & 0o777,
        0o600
    );
}

#[test]
fn a_half_write_left_an_hour_ago_is_taken_away_and_never_counted() {
    let dir = scratch();
    let folder = landed(dir.path());
    fs::create_dir_all(&folder).expect("the outbox's folder");
    let (old, new) = (
        folder.join(".old.md.taking-1"),
        folder.join(".new.md.taking-2"),
    );
    fs::write(&old, b"half").expect("one left long ago");
    fs::write(&new, b"half").expect("one being written");
    let long_ago = std::time::SystemTime::now() - Duration::from_secs(2 * 60 * 60);
    fs::File::options()
        .write(true)
        .open(&old)
        .and_then(|file| file.set_modified(long_ago))
        .expect("made two hours old");
    take_from(dir.path(), QUEST, &outbox_key("page.md"), "tern", b"a page").expect("taken");
    assert!(!old.exists(), "a half write a killed node left goes");
    assert!(new.exists(), "one that may still be written stays");
    // Round council-20261202T082338884-000005: nothing showed the one
    // still written goes uncounted, so the outbox fills to its most.
    for file in 1..outbox::MOST {
        let name = format!("{file:03}.md");
        take_from(dir.path(), QUEST, &outbox_key(&name), "tern", b"one")
            .expect("a writing's hidden file isn't counted");
    }
    assert!(new.exists(), "and it stays");
}

#[test]
fn an_outbox_file_is_taken_only_from_its_worker() {
    let dir = scratch();
    assert_eq!(
        take(dir.path(), QUEST, &outbox_key("page.md"), b"a page"),
        Err(Refused::Unnamed),
        "with no worker named, it has nowhere to land"
    );
    assert_eq!(
        take_from(dir.path(), QUEST, &outbox_key("page.md"), "a/b", b"a page"),
        Err(Refused::Name),
        "nor where the worker's name is no folder's"
    );
}

#[test]
fn a_quest_with_no_scratch_here_has_one_made_but_no_quests_id_is_refused() {
    let dir = scratch();
    let at = take(dir.path(), "QEST-20261124-TERN22", &key(REQUEST), b"{}")
        .expect("a quest with no scratch here yet takes its gate");
    assert!(
        at.starts_with(dir.path().join("QEST-20261124-TERN22")),
        "{}",
        at.display()
    );
    assert_eq!(
        take(dir.path(), "..", &key(REQUEST), b"{}"),
        Err(Refused::NotGiven)
    );
}
