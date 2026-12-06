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

/// Skiff's node under `dir` where a person works, sharing a store
/// that holds [`QUEST`], as it answers its own process asking as this
/// account: the end of a link it dialled.
fn skiff(dir: &Path) -> Shared<Memory> {
    let kernel = Processes::Folder(dir.join("proc"));
    let mut shared = holding_skiff(dir, Memory::default(), Some(sharing(dir)), kernel);
    shared.client = own();
    shared.client_user = Some(rustix::process::geteuid().as_raw());
    shared
}

/// Skiff as a room under `dir`, where no person works and sessions
/// run as an account of their own, sharing the same store, as it
/// answers process 31 of this account: the end of a link another
/// machine dialled, which SSH started. Process 50 there is a session's,
/// forked from the pi that fenced it and barred from gaining
/// privileges still.
fn a_room(dir: &Path) -> Shared<Memory> {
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
    let kernel = Processes::Folder(procs).unattended();
    let mut room = holding_skiff(dir, Memory::default(), Some(sharing(dir)), kernel);
    room.starts_apart = true;
    room.client = Some(31);
    room.client_started = Some(310);
    room.client_user = Some(rustix::process::geteuid().as_raw());
    room
}

/// What `shared` answers the line `said`, as its socket reads one.
async fn heard(shared: &Shared<Memory>, said: Value) -> Answer {
    let request = serde_json::from_value::<Request>(said);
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

/// A runtime with one thread to block on, which is where a node reads
/// its store and says what it was asked, so a test can read what was
/// said there.
fn reading_on_one() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .max_blocking_threads(1)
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
        assert_eq!(
            asked(&shared, None, TERNS).await,
            alone,
            "who is said to have asked changes nothing of what is answered"
        );
        // Said in a shape this build doesn't read, it is nobody: the
        // ask is answered all the same, and said as it always was.
        for misshapen in [json!("tern"), json!({"machine": "tern"}), json!(null)] {
            let said = json!({"Hypha": {"quest": QUEST, "asked_by": misshapen}});
            assert_eq!(heard(&shared, said.clone()).await, alone, "{said}");
        }
        assert_eq!(
            told().await,
            [
                line(&shared, ""),
                line(&shared, &format!(", for \"5e551011\" of \"tern\" {WORD}")),
            ],
            "an ask that says nobody asked is said as it always was, and one a link's end \
             hands over names the machine and session that end says asked"
        );
    });
}

// KP0L6A's term (3a8e57f3): a seat's own say is never written as a
// link's end's word. Where a person works the sessions run as the
// node's own account and can open its socket, so the account alone
// tells nothing: the asker must be the node's own process, or one
// judged the person's.
#[test]
fn only_a_links_end_is_written_of_as_one_where_a_person_works() {
    reading_on_one().block_on(async {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let mut shared = skiff(dir.path());
        let named = line(&shared, &format!(", for \"5e551011\" of \"tern\" {WORD}"));
        let answer = asked(&shared, None, TERNS).await;
        let own = shared.client_user.expect("this account");
        let mut unnamed = Vec::new();
        // A process of another account, one of none the kernel names,
        // and one of this account that is neither the node's own nor
        // told by the kernel at all, as a session's is no person's.
        for (client, uid) in [
            (shared.client, Some(own + 1)),
            (shared.client, None),
            (Some(31), Some(own)),
        ] {
            (shared.client, shared.client_user) = (client, uid);
            assert_eq!(
                asked(&shared, None, TERNS).await,
                answer,
                "an asker that is no link's end is answered alike: {client:?} {uid:?}"
            );
            unnamed.push(line(&shared, ""));
        }
        assert_eq!(
            told().await,
            [vec![named], unnamed].concat(),
            "what any other asker says of who asked is dropped, and its line reads as it \
             would have without"
        );
    });
}

// And on a room, where no person works and every asker is judged an
// agent's: the end of a link another machine dialled is a process SSH
// started that nothing marks, and a session's is marked by its fence.
#[test]
fn a_rooms_log_names_who_asked_for_the_end_ssh_started_and_for_no_session() {
    reading_on_one().block_on(async {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let mut room = a_room(dir.path());
        let named = line(&room, &format!(", for \"5e551011\" of \"tern\" {WORD}"));
        let answer = asked(&room, None, TERNS).await;
        assert!(
            matches!(answer, Answer::Ok(Response::Hypha(_))),
            "the quest's record is answered: {answer:?}"
        );
        // A session's process, which its fence bars from gaining
        // privileges, says the same and is no link's end.
        (room.client, room.client_started) = (Some(50), Some(500));
        assert_eq!(asked(&room, None, TERNS).await, answer);
        let sessions = line(&room, "");
        // Nor is the end itself where sessions run as the node's own
        // account, since any of them could then say its word: what it
        // asks for there is the quest's document, so its line is new.
        (room.client, room.client_started) = (Some(31), Some(310));
        room.starts_apart = false;
        asked(&room, Some(README), TERNS).await;
        let told = told().await;
        assert_eq!(
            told.get(..2),
            Some([named, sessions].as_slice()),
            "the end is named for, and the session is not: {told:?}"
        );
        assert!(
            told.len() == 3 && !told[2].contains(WORD),
            "nor is anybody where sessions run as the node's account: {told:?}"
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
        // And tern's is again once its minute is over.
        tokio::time::pause();
        tokio::time::advance(Duration::from_secs(61)).await;
        tokio::time::resume();
        asked(&shared, None, Some(("tern", "lane 30"))).await;
        let terns = line(&shared, &format!(", for \"lane 30\" of \"tern\" {WORD}"));
        assert_eq!(self::told().await.last(), Some(&terns));
    });
}
