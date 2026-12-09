//! The tests of who may say how lines fare, and carry a node's asks,
//! where a listing tells a machine's processes, as on a Mac: the
//! end an ssh login runs, judged the person's, and what a refusal
//! there says of the step that refused.
//!
//! Each stands a `ps` in for the machine's own, so what the listing
//! tells is the test's to say.

use super::*;
use crate::node::nowhere::{Ender, Starts};

/// A start as a listing says one, in UTC and the C locale.
const STARTED: &str = "Wed Dec 9 10:00:00 2026";

/// The link's end, the two processes of the ssh login that runs it,
/// and a process nothing lists.
fn ends() -> [i32; 4] {
    [1, 2, 3, 4].map(crate::stand_in::pid)
}

/// A node of skiff's whose machine tells of its processes by a `ps`
/// under `dir` that lists each of `lines`, a process's id, its
/// parent's and its name, and says each of `starts` began at
/// [`STARTED`].
fn listing(dir: &Path, lines: &[(i32, i32, &str)], starts: &[i32]) -> Shared<Memory> {
    let root = dir.join("tools");
    fs::create_dir_all(root.join("bin")).expect("its folder is made");
    let echoed = |lines: Vec<String>| lines.concat();
    let named = echoed(
        (lines.iter())
            .map(|(pid, parent, name)| format!("echo '{pid} {parent} {name}'\n"))
            .collect(),
    );
    let bare = echoed(
        (lines.iter())
            .map(|(pid, parent, _)| format!("echo '{pid} {parent}'\n"))
            .collect(),
    );
    let began = echoed(
        (starts.iter())
            .map(|pid| format!("echo '{pid} {STARTED}'\n"))
            .collect(),
    );
    crate::stand_in::program(
        &root.join("bin/ps"),
        &format!(
            "#!/bin/sh\ncase \"$*\" in\n'-axo pid=,ppid=,comm=')\n{named};;\n\
             '-axo pid=,ppid=')\n{bare};;\n'-axo pid=,lstart=')\n{began};;\nesac\n"
        ),
    );
    let mut shared = carried::node(dir);
    shared.processes = Arc::new(Processes::Listed(root));
    shared
}

/// The lines a listing writes of an end an ssh login runs: the end,
/// and the login's two processes above it, as a Mac's `ps` named
/// them.
fn login() -> [(i32, i32, &'static str); 3] {
    let [end, session, sshd, _] = ends();
    [
        (end, session, "/nix/store/mycelium/bin/mycelium"),
        (session, sshd, "sshd-session: gull@notty"),
        (sshd, 1, "sshd-session: gull [priv]"),
    ]
}

/// A word that names no line, which says only that tern's link
/// stands.
fn word() -> crate::wire::Fared {
    crate::wire::Fared {
        machine: "tern".to_owned(),
        lines: Vec::new(),
        made: None,
    }
}

// KP0L6A's row 3eaa31f8, 9 December 2026: a Mac's node refused the
// word of its own link's end each ten seconds, since the word was
// proved by a claim only the kernel's own folder tells of and a Mac
// has none. The end there is the one an ssh login runs, which the
// listing tells the person's: its forebears read sshd, sshd and the
// first process (CGFUHT's read of the Mac, 3a7045d8).
#[tokio::test]
async fn where_a_listing_tells_processes_the_persons_end_says_how_lines_fare() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let [end, ..] = ends();
    let mut shared = listing(dir.path(), &login(), &[end]);
    shared.client = Some(end);
    let answer = shared.fared(word()).await;
    assert_eq!(
        answer,
        Ok(Response::Noted),
        "the word of an end an ssh login runs is taken"
    );
}

// What refuses a word there says which step judged its asker no
// person's, so a slow listing is told from a pi above it.
#[tokio::test]
async fn where_a_listing_tells_processes_a_word_refused_says_the_step_that_refused() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let [end, session, _, unlisted] = ends();
    // One a pi runs is an agent's.
    let below_pi = [(end, session, "mycelium"), (session, 1, "pi")];
    let mut shared = listing(dir.path(), &below_pi, &[end]);
    shared.client = Some(end);
    let refused = shared.fared(word()).await.expect_err("an agent's word");
    assert!(
        refused.contains("how lines fare with tern isn't judged the person's")
            && refused.contains("pi or a pi host above it, runs it")
            && refused.ends_with("so its word is not taken"),
        "one below a pi: {refused}"
    );
    // One the listing tells nothing of can't be told.
    shared.client = Some(unlisted);
    let refused = shared.fared(word()).await.expect_err("an unlisted one's");
    assert!(
        refused.contains(asker::UNTOLD),
        "one the listing doesn't hold: {refused}"
    );
    // One judged the person's whose start the listing doesn't say is
    // told from no other to take its id, so its word waits.
    let other = tempfile::tempdir().expect("a temporary folder");
    let mut shared = listing(other.path(), &login(), &[]);
    shared.client = Some(end);
    let refused = shared.fared(word()).await.expect_err("one with no start");
    assert!(
        refused.contains("its start isn't listed: ask again"),
        "one whose start isn't listed: {refused}"
    );
}

// The Mac's end was refused a `Carry` once, as its node started
// under load, and the refusal named no step: whether its `ps` was
// slow or a pi stood above it was a guess.
#[tokio::test]
async fn where_a_listing_tells_processes_a_carry_refused_says_the_step_that_refused() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let [end, session, _, unlisted] = ends();
    let below_pi = [(end, session, "mycelium"), (session, 1, "pi")];
    let mut shared = listing(dir.path(), &below_pi, &[end]);
    shared.client = Some(end);
    let refused = (shared.carries_for("gull").await).expect_err("an agent's carries nothing");
    assert!(
        refused.contains("it isn't judged the person's")
            && refused.contains("pi or a pi host above it, runs it"),
        "one below a pi: {refused}"
    );
    shared.client = Some(unlisted);
    let refused = (shared.carries_for("gull").await).expect_err("an unlisted one carries nothing");
    assert!(
        refused.contains(asker::UNTOLD),
        "one the listing doesn't hold: {refused}"
    );
    let other = tempfile::tempdir().expect("a temporary folder");
    let mut shared = listing(other.path(), &login(), &[end]);
    shared.client = Some(end);
    assert_eq!(
        shared.carries_for("gull").await,
        Ok(()),
        "and the end an ssh login runs carries, as before"
    );
}

// A `Listed` end's word of a line held back counted only while a
// listing showed it. One that tells nothing, as a Mac's under load
// may, is no word that the end left (VTE40Q's row 70967021 and
// council 000029): its sender would be told nothing of a line the
// link holds, since a word dropped has the node say nothing of it
// (council 000030: F4, F14, F20).
#[test]
fn a_listing_that_tells_nothing_at_a_look_keeps_what_its_end_said() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let [end, ..] = ends();
    let shared = listing(dir.path(), &login(), &[end]);
    fs::remove_file(dir.path().join("tools/bin/ps")).expect("the listing is taken away");
    assert!(
        shared.ends_yet(
            "tern",
            &Ender::Listed(end, STARTED.to_owned()),
            &Starts::new()
        ),
        "no listing told that the end left"
    );
}

// Council 000030 (F1, F9, F16, F19): made a constant, the words a
// carry's refusal ends with lost a line's continuation and kept its
// indent, a run of some forty spaces mid-sentence, and no test read
// them.
#[test]
fn the_words_of_an_asker_listed_unmarked_now_run_together() {
    assert_eq!(
        link_end::TOLD_NOTHING,
        "its listing told nothing of it as it asked, though nothing marks it an agent's now: \
         ask again",
        "what a carry's refusal ends with, where the listing read again marks nothing"
    );
}

// Where a claim is read, a word naming no mesh name finds no claim
// and is refused. Where a listing tells processes nothing held the
// name, so the person's process could fill the ends a node keeps
// with names no link is with (council 000029).
#[tokio::test]
async fn where_a_listing_tells_processes_a_word_of_no_mesh_name_is_no_links() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let [end, ..] = ends();
    let mut shared = listing(dir.path(), &login(), &[end]);
    shared.client = Some(end);
    for named in ["tern/../gull".to_owned(), "t".repeat(65)] {
        let word = crate::wire::Fared {
            machine: named,
            ..word()
        };
        let refused = shared.fared(word).await.expect_err("no link is with it");
        assert!(
            refused.contains("ends no link, since none is with a machine so named"),
            "a name no mesh gives: {refused}"
        );
    }
}

// Where no person works every asker is an agent's. The step said
// was a pi above the end, which sent its reader looking for one
// (council 000029).
#[tokio::test]
async fn where_no_person_works_a_word_refused_says_so() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let [end, ..] = ends();
    let mut shared = listing(dir.path(), &login(), &[end]);
    shared.processes = Arc::new(Processes::Listed(dir.path().join("tools")).unattended());
    shared.client = Some(end);
    let refused = shared.fared(word()).await.expect_err("an agent's word");
    assert!(
        refused.contains("no person works here, so every asker is an agent's"),
        "the step that refused: {refused}"
    );
}

// An end a listing told is its link's end for as long as it runs,
// started when it had: what it said of a line held back counts no
// longer once its id is another process's, or no process's.
#[test]
fn an_end_a_listing_told_ends_its_link_while_it_runs_started_as_it_had() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let [end, _, _, unlisted] = ends();
    let shared = listing(dir.path(), &login(), &[end]);
    let ends_yet = |process: &Ender| shared.ends_yet("tern", process, &Starts::new());
    let said = Ender::Listed(end, STARTED.to_owned());
    assert!(ends_yet(&said), "the one that said so, running still");
    assert!(
        !ends_yet(&Ender::Listed(end, "Wed Dec 9 10:00:01 2026".to_owned())),
        "another process that took its id since"
    );
    assert!(
        !ends_yet(&Ender::Listed(unlisted, STARTED.to_owned())),
        "one that runs no longer"
    );
    // One listing answers for every end of a look: a second would
    // say the id is another process's by now.
    let starts = Starts::new();
    assert!(shared.ends_yet("tern", &said, &starts));
    crate::stand_in::program(
        &dir.path().join("tools/bin/ps"),
        &format!("#!/bin/sh\necho '{end} Wed Dec 9 10:00:01 2026'\n"),
    );
    assert!(
        shared.ends_yet("tern", &said, &starts),
        "the listing was asked once"
    );
    assert!(!ends_yet(&said), "and the next look lists again");
}
