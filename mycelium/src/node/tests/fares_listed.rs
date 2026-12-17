//! The tests of who may say how lines fare, and carry a node's asks,
//! where a listing tells a machine's processes, as on a Mac: the
//! end an ssh login runs, judged the person's, and what a refusal
//! there says of the step that refused.
//!
//! Each stands a `ps` in for the machine's own, so what the listing
//! tells is the test's to say.
//!
//! And what a word refused says where the kernel's own folder tells
//! them, by a stand-in for that folder: its cause, one for each of
//! a fence's bar, an agent's unit, a session's claim and a claim
//! let go; of a process the folder shows still whose start can't
//! be read, no word that it left; and of one the folder shows no
//! longer, that beside the cause read of it, whether or not a
//! person works at the machine.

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
        stuck: None,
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

/// Whether `answer` refuses a word of how lines fare, saying `cause`.
pub(super) fn refused_for(answer: &Value, cause: &str) -> bool {
    (answer["Err"].as_str()).is_some_and(|why| why.contains(cause))
}

/// The status the kernel's folder holds of a process started by
/// `parent`.
fn under(parent: u32) -> String {
    format!("Name:\tmycelium\nState:\tS (sleeping)\nPPid:\t{parent}\n")
}

/// What a node refuses a word of how lines fare with tern for, said
/// as `why`, where the kernel's own folder tells its processes.
fn unproved(why: &str) -> String {
    format!(
        "the process that said how lines fare with tern isn't proved the end of its link \
         with it: {why}, so its word is not taken"
    )
}

// A node said one line of every word it refused where the kernel's
// own folder tells its processes: that the asker was a session's or
// a fence's, or held no claim, so whoever read the log had every
// cause to look for and none said.
#[tokio::test]
async fn where_the_kernel_tells_processes_a_word_refused_says_its_cause() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut end = carried::ends_link(&carried::node(dir.path()), "tern");
    let own = std::process::id();
    (end.client, end.client_started) = (i32::try_from(own).ok(), Some(4242));
    let Processes::Folder(procs) = end.processes.kernel() else {
        panic!("the end's processes are told by a folder");
    };
    let process = procs.join(own.to_string());
    let put = |file: &str, said: &str| {
        fs::write(process.join(file), said).expect("the stand-in is written");
    };
    let read = |file: &str| fs::read_to_string(process.join(file)).expect("the stand-in");
    assert_eq!(
        end.fared(word()).await,
        Ok(Response::Noted),
        "the end of tern's link, holding its claim, is taken"
    );

    let status = read("status");
    put("status", &format!("{status}NoNewPrivs:\t1\n"));
    assert_eq!(
        end.fared(word()).await,
        Err(unproved(
            "it is barred from gaining privileges, as a fence bars it"
        )),
        "a fenced process"
    );
    put("status", &status);

    let group = read("cgroup");
    put(
        "cgroup",
        "0::/user.slice/user-1000.slice/user@1000.service/agents.slice/\
         pi-host-work-background.service\n",
    );
    assert_eq!(
        end.fared(word()).await,
        Err(unproved(
            "an agent's unit, or pi or a pi host above it, runs it"
        )),
        "one of pi's hosts"
    );
    put("cgroup", &group);

    let above = own + 1;
    let forebear = process.with_file_name(above.to_string());
    fs::create_dir_all(&forebear).expect("the forebear's folder is made");
    fs::write(forebear.join("status"), under(1)).expect("its status is written");
    fs::write(forebear.join("cgroup"), &group).expect("its group is written");
    put("status", &under(above));
    let unclaiming = json!({"session": "s-claims", "addresses": ["CLAIM1"], "groups": []});
    let mut claiming = unclaiming.clone();
    claiming["owner"] = json!({"pid": above, "startTicks": 4242});
    end.store.start_here("s-claims", claiming, true);
    assert_eq!(
        end.fared(word()).await,
        Err(unproved("the claim of session \"s-claims\" marks it")),
        "a process below one a session's presence claims"
    );
    end.store.start_here("s-claims", unclaiming, true);
    put("status", &status);

    let locked = read("fdinfo/tern");
    put("fdinfo/tern", "pos:\t0\nflags:\t0100001\n");
    assert_eq!(
        end.fared(word()).await,
        Err(unproved(
            "it holds no claim on that machine under this node's state folder, as the end \
             of its link does while it runs"
        )),
        "the end with its claim let go"
    );
    put("fdinfo/tern", &locked);

    // The folder shows the process still, so a start the node can't
    // read of it is no word that it left.
    let stat = read("stat");
    put("stat", "no start is read of this");
    assert_eq!(
        end.fared(word()).await,
        Err(unproved(
            "its process id was taken again since it connected, or when it started can't \
             be read now"
        )),
        "a process the folder shows still, whose start can't be read"
    );
    put("stat", &stat);
    // Nor is a start this node couldn't read as the process
    // connected, which is how a node short of files meets one.
    end.client_started = None;
    assert_eq!(
        end.fared(word()).await,
        Err(unproved("when it started couldn't be read as it connected")),
        "a process the folder shows still, its start unread as it connected"
    );
    end.client_started = Some(4242);
    // Nor a forebear the folder shows nothing of: the cause is the
    // one a process that left is refused for, and only what the
    // folder shows of the process itself says which it is.
    put("status", &under(above + 1));
    assert_eq!(
        end.fared(word()).await,
        Err(unproved(asker::UNTOLD)),
        "a process the folder shows still, below one it shows nothing of"
    );
    put("status", &status);
    assert_eq!(
        end.fared(word()).await,
        Ok(Response::Noted),
        "and the end is taken again with every mark put back"
    );
}

/// What a refusal says beside its cause of a process the kernel's
/// own folder shows no longer.
const LEFT: &str = "and the kernel's folder shows no such process now, as where one says its \
                    word and leaves";

/// How the log's line of a word refused ends: it is said of one
/// refusal an hour, and those after it may have other causes.
const OF_ONE: &str = "; said of one an hour, whatever the causes of the rest";

// An end that says its word and leaves is gone by the time a node
// that answers late judges it, one just begun among them: said as a
// session's or a fence's, it sent whoever read the log looking for
// one. What can be read of it is said still, and that it is gone
// beside it, never in its place. A session's own process that
// says a word and leaves is gone as soon. Where its start was
// read as it connected, the claim that names it is the cause
// said for as long as its presence stands here, living or
// parked; where it wasn't, the unread start is, which comes
// ahead of any claim. Once the presence neither lives nor says
// it is parked no claim is found for it. Nor is one for a
// process below a claimed one that left, the way up being read
// from its own folder. Each of the two reads as a link's end
// that left.
// A node told that no person works at its machine reads the
// kernel's folder as any other does, so each step is asked of
// one too.
#[tokio::test]
async fn a_word_refused_to_a_process_that_left_says_so_beside_its_cause() {
    for (before, unattended) in [false, true].into_iter().enumerate() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let mut node = carried::node(dir.path());
        if unattended {
            node.processes = Arc::new(Processes::clone(&node.processes).unattended());
        }
        let mut end = carried::ends_link(&node, "tern");
        let own = std::process::id();
        (end.client, end.client_started) = (i32::try_from(own).ok(), Some(4242));
        let Processes::Folder(procs) = end.processes.kernel() else {
            panic!("the end's processes are told by a folder");
        };
        let process = procs.join(own.to_string());
        let group = fs::read_to_string(process.join("cgroup")).expect("the stand-in");

        let above = own + 1;
        let forebear = process.with_file_name(above.to_string());
        fs::create_dir_all(&forebear).expect("the forebear's folder is made");
        fs::write(forebear.join("status"), under(1)).expect("its status is written");
        fs::write(forebear.join("cgroup"), &group).expect("its group is written");
        fs::write(process.join("status"), under(above)).expect("its status is written");
        let unclaiming = json!({"session": "s-claims", "addresses": ["CLAIM1"], "groups": []});
        let mut claiming = unclaiming.clone();
        claiming["owner"] = json!({"pid": above, "startTicks": 4242});
        // The session's own process said the word and left: its
        // claim names it, and the folder holds nothing of it. The
        // store counts its presence living still.
        let left = above + 1;
        let mut its_own = unclaiming.clone();
        its_own["owner"] = json!({"pid": left, "startTicks": 4242});
        end.store.start_here("s-claims", its_own.clone(), true);
        end.client = i32::try_from(left).ok();
        let claimed = "the claim of session \"s-claims\" marks it";
        assert_eq!(
            end.fared(word()).await,
            Err(unproved(&format!("{claimed}, {LEFT}"))),
            "a process a session's presence claims, gone, with nobody at the machine: \
             {unattended}"
        );
        // The log is where the cause is read: the link's end keeps
        // none of what its node answers.
        let logged = |said: &[String]| {
            let whole = |line: &String| line.contains(claimed) && line.contains(LEFT);
            said.len() == before + 1 && said.iter().all(whole)
        };
        let said = crate::lines::said_holding(OF_ONE);
        assert!(
            logged(&said) && said.iter().all(|line| line.ends_with(OF_ONE)),
            "the log says the cause and that the process left in one line, which ends by \
             saying it is one of an hour's, once for each node: {said:?}"
        );
        // The store counts it living no more, as it does once it
        // is told of the process's end. Parked, its presence stands
        // still and the claim is the cause; saying no park, it
        // stands no more.
        let mut parked = its_own.clone();
        parked["state"] = json!("parked");
        end.store.start_here("s-claims", parked, false);
        assert_eq!(
            end.fared(word()).await,
            Err(unproved(&format!("{claimed}, {LEFT}"))),
            "a session's own process, gone, whose presence lives no more and says it is parked"
        );
        end.store.start_here("s-claims", its_own.clone(), false);
        assert_eq!(
            end.fared(word()).await,
            Err(unproved(&format!("{}, {LEFT}", asker::UNTOLD))),
            "a session's own process, gone, whose presence lives no more and says no park"
        );
        end.client = i32::try_from(own).ok();

        // A process below the one the presence claims, gone: the
        // claim stands and is found for it no more.
        end.store.start_here("s-claims", claiming, true);
        assert_eq!(
            end.fared(word()).await,
            Err(unproved(claimed)),
            "a process below one a session's presence claims, which the folder shows"
        );
        fs::remove_dir_all(&process).expect("the process is taken away");
        assert_eq!(
            end.fared(word()).await,
            Err(unproved(&format!("{}, {LEFT}", asker::UNTOLD))),
            "a process below one a session's presence claims, gone, with nobody at the \
             machine: {unattended}"
        );
        end.store.start_here("s-claims", unclaiming, true);
        assert_eq!(
            end.fared(word()).await,
            Err(unproved(&format!("{}, {LEFT}", asker::UNTOLD))),
            "a process that left once it had connected, with nobody at the machine: \
             {unattended}"
        );
        // A start unread as it connected comes ahead of a claim:
        // the session's own process again, its presence living.
        end.store.start_here("s-claims", its_own, true);
        (end.client, end.client_started) = (i32::try_from(left).ok(), None);
        assert_eq!(
            end.fared(word()).await,
            Err(unproved(&format!(
                "when it started couldn't be read as it connected, {LEFT}"
            ))),
            "a session's own process that left before its start was read, its claim \
             standing, with nobody at the machine: {unattended}"
        );
        let said = crate::lines::said_holding(OF_ONE);
        assert!(
            logged(&said),
            "the log said a second refusal of one node inside its hour, or another cause \
             than the first: {said:?}"
        );
    }
}
