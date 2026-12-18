//! Who a link's end says asked for a quest, in the node's own log:
//! the machine at its other end and who asked there, written beside
//! the end only where the asker is a link's end, each cut to a line,
//! counted by the machine, and weighing nothing.

use super::*;

/// The quest skiff's store holds, and the document its hypha names.
const QUEST: &str = "QEST-20261116-SKIFFS";
const README: &str = "README.md";

/// What tern's end says: that "5e551011" asked tern's node.
const TERNS: Option<(&str, &str)> = Some(("tern", "5e551011"));

/// The words the log says of a name a link's end said.
const WORD: &str = "by its link's end's word,";

/// Where skiff shares its quests under `dir`, holding [`QUEST`].
fn sharing(dir: &Path) -> Places {
    let quests = dir.join("quests");
    fs::create_dir_all(quests.join(QUEST)).expect("its folder");
    fs::write(
        quests.join(QUEST).join(README),
        "---\nstatus: active\n---\n# Row\n",
    )
    .expect("its README");
    Places {
        quests,
        scratch: dir.join("scratch"),
        home: dir.to_owned(),
        state: dir.join("state"),
    }
}

/// This process, which is the node's own as the tests run: what the
/// end of a link the node dialled asks as.
fn own() -> Option<i32> {
    i32::try_from(std::process::id()).ok()
}

/// The kernel's folder of processes under `dir`, as a test stands in
/// for it: process 31 is the end of a link another machine dialled,
/// which SSH started and nothing marks; process 50 is a session's,
/// forked from the pi that fenced it and barred from gaining
/// privileges still.
fn processes(dir: &Path) -> PathBuf {
    let procs = dir.join("proc");
    for (pid, status) in [
        (30, "Name:\tsshd\nPPid:\t1\n"),
        (31, "Name:\tmycelium\nPPid:\t30\n"),
        (50, "Name:\tmycelium\nPPid:\t1\nNoNewPrivs:\t1\n"),
    ] {
        let process = procs.join(pid.to_string());
        fs::create_dir_all(&process).expect("its folder is made");
        fs::write(process.join("status"), status).expect("its status is written");
        let group = "0::/user.slice/user-1000.slice/session-4.scope\n";
        fs::write(process.join("cgroup"), group).expect("its group is written");
        let stat = format!("{pid} (x) S 1 1 1 0 -1 0 0 0 0 0 0 0 0 0 20 0 1 0 {pid}0 0\n");
        fs::write(process.join("stat"), stat).expect("its stat is written");
    }
    procs
}

/// Skiff's node under `dir` where a person works, sharing a store
/// that holds [`QUEST`], as it answers its own process asking as this
/// account: the end of a link it dialled.
fn skiff(dir: &Path) -> Shared<Memory> {
    let kernel = Processes::Folder(processes(dir));
    let mut shared = holding_skiff(dir, Memory::default(), Some(sharing(dir)), kernel);
    shared.client = own();
    shared.client_user = Some(rustix::process::geteuid().as_raw());
    shared
}

/// Skiff as an agents' machine under `dir`, where no person works and
/// sessions run as an account of their own, sharing the same store, as it
/// answers process 31 of this account ([`processes`]): the end of a
/// link another machine dialled.
fn a_machine(dir: &Path) -> Shared<Memory> {
    let kernel = Processes::Folder(processes(dir)).unattended();
    let mut machine = holding_skiff(dir, Memory::default(), Some(sharing(dir)), kernel);
    machine.starts_apart = true;
    machine.client = Some(31);
    machine.client_started = Some(310);
    machine.client_user = Some(rustix::process::geteuid().as_raw());
    machine
}

/// What `shared` answers the line `said`, as its socket reads one.
async fn heard(shared: &Shared<Memory>, said: Value) -> Answer {
    let request = serde_json::from_str::<Request>(&said.to_string());
    answered(shared, request.map_err(|error| error.to_string())).await
}

/// What `shared` answers an ask for [`QUEST`]'s record, or for its
/// `document`, that says who asked, `by` of a machine, where it says
/// so.
async fn asked(
    shared: &Shared<Memory>,
    document: Option<&str>,
    said: Option<(&str, &str)>,
) -> Answer {
    let mut named = json!({"quest": QUEST});
    if let Some(document) = document {
        named["document"] = json!(document);
    }
    if let Some((machine, by)) = said {
        named["asked_by"] = json!({"machine": machine, "by": by});
    }
    heard(shared, json!({"Hypha": named})).await
}

/// The line the log says of `shared`'s asker, as the kernel names it,
/// asking for [`QUEST`]'s record, `named` beside it.
fn line(shared: &Shared<Memory>, named: &str) -> String {
    let procs = match shared.processes.kernel() {
        Processes::Folder(procs) => Some(procs.as_path()),
        _ => None,
    };
    let client = (shared.client, shared.client_user);
    let asker = crate::take::told::Asker::of(client, procs, None);
    format!("mycelium: {asker}{named} asked for {QUEST}'s record, which was sent")
}

/// The line the log says of `shared`'s asker naming who asked where
/// it is no link's end, and `why` it isn't.
fn left(shared: &Shared<Memory>, why: &str) -> String {
    let asks = line(shared, "");
    let asker = asks.split(" asked for ").next().unwrap_or_default();
    format!("{asker} names who asked, which this log leaves out: {why}")
}

/// A runtime with one thread to block on, kept however long a test
/// takes, which is where a node reads its store and says what it was
/// asked, so a test can read what was said there.
fn reading_on_one() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .max_blocking_threads(1)
        .thread_keep_alive(Duration::from_secs(600))
        .build()
        .expect("a runtime")
}

/// The lines the log said of quests asked, in order, on the thread
/// that read the store.
async fn told() -> Vec<String> {
    let said = tokio::task::spawn_blocking(crate::lines::said).await;
    (said.expect("its lines").into_iter())
        .filter(|line| line.contains(" asked for "))
        .collect()
}

/// The lines the log said of names it left out, in order, on this
/// thread, where a node judges who asks.
fn left_out() -> Vec<String> {
    (crate::lines::said().into_iter())
        .filter(|line| line.contains(" names who asked"))
        .collect()
}

// The proof of 6 December on three rooms: the journal of the room
// that answered named who asked only as a process, the end of its
// own link, the same for every machine and session that asked. The
// end says who asked, and the node writes it as that end's word.
#[test]
fn a_nodes_log_names_the_machine_and_session_a_links_end_says_asked() {
    reading_on_one().block_on(async {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let shared = skiff(dir.path());
        let alone = asked(&shared, None, None).await;
        assert!(
            matches!(alone, Answer::Ok(Response::Hypha(_))),
            "the quest's record is answered: {alone:?}"
        );
        // Asked twice within the minute, it is said once.
        for _again in 0..2 {
            assert_eq!(
                asked(&shared, None, TERNS).await,
                alone,
                "who is said to have asked changes nothing of what is answered"
            );
        }
        // Said in a shape this build doesn't read, it is nobody: the
        // ask is answered all the same, and said as it always was.
        for misshapen in [json!("tern"), json!({"machine": "tern"}), json!(null)] {
            let said = json!({"Hypha": {"quest": QUEST, "asked_by": misshapen}});
            assert_eq!(heard(&shared, said.clone()).await, alone, "{said}");
        }
        // Nor does it change what is answered of a document.
        assert_eq!(
            asked(&shared, Some(README), TERNS).await,
            asked(&shared, Some(README), None).await,
        );
        let told = told().await;
        assert_eq!(
            told.get(..2),
            Some(
                [
                    line(&shared, ""),
                    line(&shared, &format!(", for \"5e551011\" of \"tern\" {WORD}")),
                ]
                .as_slice()
            ),
            "an ask that says nobody asked is said as it always was, and one a link's end \
             hands over names the machine and session that end says asked: {told:?}"
        );
        assert!(
            told.len() == 4 && told[2].contains(WORD) && !told[3].contains(WORD),
            "and the document's two asks are a line each, the first naming who: {told:?}"
        );
    });
}

// Our council 000101: no test asked a node's own socket for a view,
// which is how a link's end and the machine a room hangs from are
// answered, so who works on a quest could go unnamed there unseen.
#[test]
fn a_view_asked_on_the_nodes_own_socket_names_who_works_on_the_quest() {
    reading_on_one().block_on(async {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let shared = skiff(dir.path());
        let presence = json!({
            "session": "01a1",
            "addresses": ["7WRKR1"],
            "quest": QUEST,
            "at": "2026-12-07T01:00:00Z",
        });
        (shared.store)
            .put_presence("01a1", "tern", &presence)
            .expect("a session the node hears of");
        shared.read_sessions();
        let asked = json!({"Hypha": {"quest": QUEST, "document": "open"}});
        let view = heard(&shared, asked).await;
        let view = serde_json::to_value(&view).expect("an answer the wire says");
        let holders = &view["Ok"]["Hypha"]["document"]["Open"]["holders"];
        assert_eq!(
            (
                &holders[0]["address"],
                &holders[0]["machine"],
                holders[1].is_null()
            ),
            (&json!("7WRKR1"), &json!("tern"), true),
            "the one session that works on it, by address and machine: {view}"
        );
    });
}

// KP0L6A's de799426, 7 December 2026: the machine a room hangs from
// is asked how cells stand on its node's own socket, by its link's
// end, and holds the own word of sessions no room links the machine
// of.
#[test]
fn a_cells_view_asked_on_the_nodes_own_socket_says_each_cell_of_a_machine_it_hears() {
    reading_on_one().block_on(async {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let shared = skiff(dir.path());
        let presence = json!({
            "session": "01a1",
            "addresses": ["7WRKR1"],
            "quest": QUEST,
            "at": "2026-12-07T01:00:00Z",
            "usage": {"turns": {"last": {"at": "2026-12-07T00:21:00+00:00"}}},
        });
        (shared.store)
            .put_presence("01a1", "tern", &presence)
            .expect("a session the node hears of");
        shared.read_sessions();
        let asked = json!({"Hypha": {"quest": "tern", "document": "cells"}});
        let view = heard(&shared, asked).await;
        let view = serde_json::to_value(&view).expect("an answer the wire says");
        assert_eq!(
            view["Ok"]["Hypha"],
            json!({"record": null, "document": {"Cells": {
                "machine": "skiff",
                "more": false,
                "cells": [{
                    "id": "01a1", "addresses": ["7WRKR1"], "machine": "tern",
                    "state": "idle", "since": null,
                    "last_turn": "2026-12-07T00:21:00Z", "title": null,
                    "process": null, "memory": null,
                }],
            }}}),
            "tern's one cell, as skiff's node holds it, beside no record: {view}"
        );
        // Nothing of the store is read for it, so its line is said
        // on this thread.
        let told: Vec<String> = (crate::lines::said().into_iter())
            .filter(|line| line.contains(" asked for "))
            .collect();
        let said = "asked for the view of a machine's cells, which was said";
        assert!(
            (told.iter()).any(|line| line.ends_with(said) && !line.contains("tern")),
            "the log says which view was asked for, and never of what: {told:?}"
        );
    });
}

// WCJQSG, for the person, 7 December 2026: a view of a quest kept
// home says its id alone. Who works on it is said of no such quest:
// a session's row says its quest's title already, so naming the
// session beside the id would name the quest.
#[test]
fn a_view_of_a_quest_kept_home_names_nobody_who_works_on_it() {
    reading_on_one().block_on(async {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let shared = skiff(dir.path());
        fs::write(
            dir.path().join("quests").join(QUEST).join(README),
            "---\ndocuments: home\nstatus: active\n---\n# Row\n",
        )
        .expect("its README, kept home");
        let presence = json!({
            "session": "01a1",
            "addresses": ["7WRKR1"],
            "quest": QUEST,
            "at": "2026-12-07T01:00:00Z",
        });
        (shared.store)
            .put_presence("01a1", "tern", &presence)
            .expect("a session the node hears of");
        shared.read_sessions();
        let asked = json!({"Hypha": {"quest": QUEST, "document": "open"}});
        let view = heard(&shared, asked).await;
        let view = serde_json::to_value(&view).expect("an answer the wire says");
        let hypha = &view["Ok"]["Hypha"];
        let record = json!({
            "id": QUEST, "key": format!("hypha:{QUEST}"), "kind": "hypha", "documents": [],
        });
        assert_eq!(
            (&hypha["document"]["Open"]["home"], &hypha["record"]),
            (&json!(true), &record),
            "kept home, it says its id alone: {view}"
        );
        assert_eq!(
            hypha["document"]["Open"]["holders"],
            json!([]),
            "and nobody who works on it: {view}"
        );
    });
}

// KP0L6A's term (3a8e57f3): a seat's own say is never written as a
// link's end's word. Where a person works the sessions run as the
// node's own account and can open its socket, so the account alone
// tells nothing, and nor does what the kernel tells of a process,
// which a session may shed: the asker must be the node's own process.
#[test]
fn only_a_links_end_is_written_of_as_one_where_a_person_works() {
    reading_on_one().block_on(async {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let mut shared = skiff(dir.path());
        let named = line(&shared, &format!(", for \"5e551011\" of \"tern\" {WORD}"));
        let answer = asked(&shared, None, TERNS).await;
        let own = shared.client_user.expect("this account");
        let (mut unnamed, mut why_not) = (Vec::new(), Vec::new());
        let other = "it is no process of this node's account";
        let person = "a person works here, where only this node's own process is believed";
        // A process of another account, one of none the kernel names,
        // and one of this account that isn't the node's own: the end
        // SSH started, which the kernel tells whole and nothing marks,
        // as a session that shed its marks would be told. Each asks
        // twice, and the log says why once.
        shared.client_started = Some(310);
        for (client, uid, why) in [
            (shared.client, Some(own + 1), other),
            (shared.client, None, other),
            (Some(31), Some(own), person),
        ] {
            (shared.client, shared.client_user) = (client, uid);
            for _again in 0..2 {
                assert_eq!(
                    asked(&shared, None, TERNS).await,
                    answer,
                    "an asker that is no link's end is answered alike: {client:?} {uid:?}"
                );
            }
            unnamed.push(line(&shared, ""));
            why_not.push(left(&shared, why));
        }
        assert_eq!(
            told().await,
            [vec![named], unnamed].concat(),
            "what any other asker says of who asked is dropped, and its line reads as it \
             would have without"
        );
        assert_eq!(left_out(), why_not, "and the log says why of each");
    });
}

// And on an agents' machine, where no person works and every asker is
// judged an agent's: the end of a link another machine dialled is a process
// SSH started that nothing marks, and a session's is marked by its fence.
#[test]
fn a_machines_log_names_who_asked_for_the_end_ssh_started_and_for_no_session() {
    reading_on_one().block_on(async {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let mut machine = a_machine(dir.path());
        let named = line(&machine, &format!(", for \"5e551011\" of \"tern\" {WORD}"));
        let answer = asked(&machine, None, TERNS).await;
        assert!(
            matches!(answer, Answer::Ok(Response::Hypha(_))),
            "the quest's record is answered: {answer:?}"
        );
        // A session's process, which its fence bars from gaining
        // privileges, says the same and is no link's end.
        (machine.client, machine.client_started) = (Some(50), Some(500));
        assert_eq!(asked(&machine, None, TERNS).await, answer);
        let sessions = line(&machine, "");
        let barred = left(&machine, "it is barred from gaining privileges");
        // An ask that names nobody is judged by nothing, whoever
        // asks, so the log says no cause of it: here another
        // account's process, which is no link's end.
        let account = machine.client_user;
        (machine.client, machine.client_user) = (Some(30), account.map(|user| user + 1));
        asked(&machine, None, None).await;
        let plain = line(&machine, "");
        machine.client_user = account;
        // The node's own process, the end of a link the machine dialled, is
        // believed there as anywhere, though the kernel's folder tells
        // nothing of it: what it asks for is the quest's document, so its
        // line is new.
        (machine.client, machine.client_started) = (own(), None);
        asked(&machine, Some(README), TERNS).await;
        // Nor is the end SSH started believed where sessions run as
        // the node's own account, since any of them could then say
        // its word.
        (machine.client, machine.client_started) = (Some(31), Some(310));
        machine.starts_apart = false;
        asked(&machine, Some(README), TERNS).await;
        let shared = left(
            &machine,
            "sessions here run as this node's account, so any could say it",
        );
        let told = told().await;
        assert_eq!(
            told.get(..3),
            Some([named, sessions, plain].as_slice()),
            "the end is named for, and the session is not: {told:?}"
        );
        assert!(
            told.len() == 5 && told[3].contains(WORD) && !told[4].contains(WORD),
            "the room's own process is named for, and nobody is where sessions run as \
             the node's account: {told:?}"
        );
        let left_out = left_out();
        assert!(
            left_out.len() == 2 && left_out[0].starts_with(&barred) && left_out[1] == shared,
            "and the log says what marks each, and nothing of an ask that names nobody: \
             {left_out:?}"
        );
    });
}

// And the two names are an asker's words: each is cut to one line of
// 64 letters and written in quotes, so neither ends the log's line,
// moves within it or writes a second.
#[test]
fn what_a_links_end_says_asked_is_cut_to_a_line_of_the_log() {
    reading_on_one().block_on(async {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let shared = skiff(dir.path());
        let by = format!("5e55\"\n1011\u{1b}[2J{}", "x".repeat(200));
        let machine = format!("tern\r\nmycelium: forged{}", "y".repeat(200));
        let answer = asked(&shared, None, Some((&machine, &by))).await;
        assert!(
            matches!(answer, Answer::Ok(Response::Hypha(_))),
            "the quest's record is answered: {answer:?}"
        );
        let by = format!("5e55\\\" 1011 [2J{}", "x".repeat(50));
        let machine = format!("tern  mycelium: forged{}", "y".repeat(42));
        assert_eq!(
            told().await,
            [line(
                &shared,
                &format!(", for \"{by}\" of \"{machine}\" {WORD}")
            )],
            "a name that breaks a line, moves the cursor or closes its quotes is written \
             as one line's plain letters, and no more than 64 of them"
        );
    });
}

// The names are another machine's words, so what it can have written
// here is bounded by count: thirty lines a minute name who a machine's
// end says asked, however many names it says and whatever each asks
// for, and past them its asks are said by the machine alone. Each
// machine has its own thirty, and a line said takes no second place.
#[test]
fn a_machine_has_thirty_lines_a_minute_that_name_who_its_end_says_asked() {
    reading_on_one().block_on(async {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let shared = skiff(dir.path());
        let past = ", for one of \"tern\" past 30 lines a minute by its link's end's word,";
        // A line said takes one place however often it is asked for.
        for _again in 0..2 {
            asked(&shared, None, Some(("tern", "lane 0"))).await;
        }
        // Thirty sessions each ask for the record, the README and a
        // document the quest doesn't name, twice over.
        for _round in 0..2 {
            for lane in 0..30 {
                let by = format!("lane {lane}");
                for document in [None, Some(README), Some("plans/none.md")] {
                    asked(&shared, document, Some(("tern", &by))).await;
                }
            }
        }
        let told = told().await;
        let named = told.iter().filter(|line| line.contains("\" of \"tern\""));
        assert_eq!(named.count(), 30, "thirty lines name who asked: {told:?}");
        assert_eq!(
            told.len(),
            33,
            "and the rest are one line for each thing asked for, said once: {told:?}"
        );
        assert!(
            told[30..].iter().all(|line| line.contains(past)),
            "which say the machine and that it is past its lines: {told:?}"
        );
        // Another machine's end is named for still.
        asked(&shared, None, Some(("osprey", "lane 0"))).await;
        let ospreys = line(&shared, &format!(", for \"lane 0\" of \"osprey\" {WORD}"));
        assert_eq!(self::told().await.last(), Some(&ospreys));
        // Tern's isn't while its minute lasts, and is once it is over.
        tokio::time::pause();
        tokio::time::advance(Duration::from_secs(40)).await;
        tokio::time::resume();
        asked(&shared, None, Some(("tern", "lane 30"))).await;
        assert_eq!(self::told().await.len(), 34, "forty seconds on");
        tokio::time::pause();
        tokio::time::advance(Duration::from_secs(21)).await;
        tokio::time::resume();
        asked(&shared, None, Some(("tern", "lane 30"))).await;
        let terns = line(&shared, &format!(", for \"lane 30\" of \"tern\" {WORD}"));
        assert_eq!(self::told().await.last(), Some(&terns));
    });
}
