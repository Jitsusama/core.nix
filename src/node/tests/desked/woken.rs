//! The tests of a desk whose cells all parked: the one the node can
//! wake, parked on this machine and marked since it started with a
//! wake file a running holder reads, or one of the shape a host of
//! the harness's own keeps for that session, is fed its desk's
//! feeding and woken for the question that starts its turn, and no
//! other parked cell is fed a word.

use super::*;

/// A session `id` at `address` that ended parked on `skiff`, on
/// `quest`, its presence written last at `at`.
fn parked_at(id: &str, address: &str, at: &str, quest: &str) -> Session {
    serde_json::from_value(json!({
        "id": id,
        "address": address,
        "machine": "skiff",
        "groups": [],
        "state": "ended",
        "at": at,
        "quest": quest,
        "presence": {"state": "parked"},
    }))
    .expect("a session")
}

/// A session parked as [`parked_at`] parks one, at eight that morning.
fn parked(id: &str, address: &str, quest: &str) -> Session {
    parked_at(id, address, "2026-11-18T08:00:00Z", quest)
}

impl Machine {
    /// The folder of `name` beside the receptors', this account's
    /// alone, made if it isn't there.
    fn folder(&self, name: &str) -> PathBuf {
        let folder = self.dir.path().join(name);
        fs::create_dir_all(&folder).expect("its folder");
        fs::set_permissions(&folder, fs::Permissions::from_mode(0o700)).expect("kept");
        folder
    }

    /// Marks `session` parked here as its holder does, answering to
    /// `addresses` and woken by a file of its own in the folder
    /// `wakes`: the file, which nothing has written yet.
    fn marks_in(&self, session: &str, addresses: &[&str], wakes: &str) -> PathBuf {
        let wake = self.folder(wakes).join(format!("{session}.wake"));
        let said = json!({"session": session, "addresses": addresses, "wake": wake});
        let marker = self.folder("parked").join(format!("{session}.json"));
        fs::write(marker, said.to_string()).expect("its marker");
        wake
    }

    /// Has a holder hold `session` in the holders' folder `held`
    /// beside the node's own, as one whose program parked: its
    /// record, naming the process `holder` as the one that holds
    /// it, and its socket.
    fn holds_in(&self, session: &str, held: &str, holder: u32) {
        let folder = self.folder(held);
        let record = json!({
            "id": session, "command": ["pi"], "folder": "/",
            "holder": holder, "pid": 0, "parked": true,
            "since": "2026-11-18T08:00:00Z",
        });
        fs::write(folder.join(format!("{session}.json")), record.to_string()).expect("its record");
        fs::write(hold::socket(&folder, session), "").expect("its socket");
    }

    /// Marks `session` parked here, answering to `address`, as
    /// [`Machine::marks_in`] does, its wake file the one a holder
    /// that runs, this process, reads for it in `work.held`.
    fn marks(&self, session: &str, address: &str) -> PathBuf {
        self.holds_in(session, "work.held", std::process::id());
        self.marks_in(session, &[address], "work.held")
    }

    /// Marks `session` parked here as the harness marks one a host of
    /// its own holds, answering to `address`: woken by `file` in a
    /// folder named `named` under that host's, this account's alone.
    /// The file, which nothing has written yet.
    fn hosts(&self, session: &str, address: &str, named: &str, file: &str) -> PathBuf {
        let wake = self.folder(&format!("host/background/{named}")).join(file);
        let said = json!({"session": session, "addresses": [address], "wake": wake});
        let marker = self.folder("parked").join(format!("{session}.json"));
        fs::write(marker, said.to_string()).expect("its marker");
        wake
    }

    /// The id of the one question the node asked `cell`.
    fn asked_of(&self, cell: &str) -> String {
        let store = &self.shared.store;
        let mut asked = store.message_ids(0).into_iter().filter(|id| {
            let said = store.message(id).expect("it is in the store");
            said["intent"] == "question" && said["to"][0] == cell
        });
        let id = asked.next().expect("a question to it");
        assert_eq!(asked.next(), None, "one question to {cell}");
        id
    }
}

/// The lines the node's log was told of a desk's parked cell.
fn logged() -> Vec<String> {
    let of_a_cell = |line: &String| line.contains("desk cell");
    crate::lines::said().into_iter().filter(of_a_cell).collect()
}

/// What the wake file `wake` says: its session and the message it is
/// woken for, or none where nothing wrote it.
fn woken_for(wake: &Path) -> Option<(String, String)> {
    let said: Value = serde_json::from_slice(&fs::read(wake).ok()?).expect("a wake");
    let word = |key: &str| said[key].as_str().expect("a word").to_owned();
    Some((word("session"), word("messageId")))
}

#[tokio::test]
async fn a_desks_cell_parked_and_marked_here_is_fed_and_woken_for_its_turn() {
    let stood = machine(
        &[
            (DESK, "work", &[], &["s-desk"]),
            (OSPREY, "work", &[], &["s-other"]),
        ],
        vec![
            parked("s-desk", "DESK01", DESK),
            // One parked and marked on a quest that is no desk's,
            // which nothing is fed and nothing wakes.
            parked("s-other", "OSPREY1", OSPREY),
        ],
    );
    let wake = stood.marks("s-desk", "DESK01");
    let other = stood.marks("s-other", "OSPREY1");
    let table = stood.table(&desk_for("osprey-dev"));
    let now = jiff::Timestamp::now();
    stood.asked(&[("jsama/tern", 12, Some("osprey-dev"))], now);

    for _ in 0..2 {
        stood.feeds(&table, now).await;
    }

    assert_eq!(
        stood.lines(),
        [line(
            "mycelium@skiff",
            "@DESK01",
            "question",
            unclaimed("jsama/tern#12")
        )],
        "the desk's parked cell is asked once, and no other parked cell a word"
    );
    assert_eq!(
        woken_for(&wake),
        Some(("s-desk".to_owned(), stood.asked_of("@DESK01"))),
        "and is woken for that question, as a sender here wakes one"
    );
    assert_eq!(woken_for(&other), None, "no other parked cell is woken");
    assert_eq!(
        logged(),
        ["mycelium: woke desk cell DESK01, parked, for jsama/tern#12"],
        "and the log is told once that it was woken, and for what"
    );
}

#[tokio::test]
async fn a_parked_cell_the_node_cant_wake_by_its_own_mark_is_fed_nothing() {
    let unmarked = machine(
        &[(DESK, "work", &[], &["s-desk"])],
        vec![parked("s-desk", "DESK01", DESK)],
    );
    // A mark that answers to another address than the cell's.
    let anothers = machine(
        &[(DESK, "work", &[], &["s-desk"])],
        vec![parked("s-desk", "DESK01", DESK)],
    );
    let astray = anothers.marks("s-desk", "DESK09");
    // One that ended and didn't park, whatever marker was left.
    let ended = machine(
        &[(DESK, "work", &[], &["s-desk"])],
        vec![on_quest("s-desk", "DESK01", "skiff", "ended", DESK)],
    );
    let stale = ended.marks("s-desk", "DESK01");
    // One parked that its quest's README doesn't list.
    let unlisted = machine(
        &[(DESK, "work", &[], &["s-another"])],
        vec![parked("s-desk", "DESK01", DESK)],
    );
    let unseated = unlisted.marks("s-desk", "DESK01");
    let now = jiff::Timestamp::now();

    for (stood, wake) in [
        (&unmarked, None),
        (&anothers, Some(astray)),
        (&ended, Some(stale)),
        (&unlisted, Some(unseated)),
    ] {
        let table = stood.table(&desk_for("osprey-dev"));
        stood.asked(&[("jsama/tern", 12, Some("osprey-dev"))], now);
        stood.feeds(&table, now).await;
        assert_eq!(stood.lines(), SILENT, "nothing is said to a cell not woken");
        let woken = wake.as_deref().and_then(woken_for);
        assert_eq!(woken, None, "and nothing is woken");
    }

    // The one with no mark is fed once it is marked.
    let wake = unmarked.marks("s-desk", "DESK01");
    let table = unmarked.table(&desk_for("osprey-dev"));
    unmarked.feeds(&table, now).await;
    assert_eq!(
        woken_for(&wake),
        Some(("s-desk".to_owned(), unmarked.asked_of("@DESK01"))),
        "what it missed for want of a mark reaches it once it has one"
    );
}

#[tokio::test]
async fn a_desk_with_a_cell_running_wakes_none_and_one_all_parked_wakes_its_latest() {
    let cells = |running: &str| {
        vec![
            on_quest("s-live", "DESK01", "skiff", running, DESK),
            parked_at("s-old", "DESK02", "2026-11-18T08:00:00Z", DESK),
            parked_at("s-new", "DESK03", "2026-11-18T09:00:00Z", DESK),
            parked_at("s-mid", "DESK04", "2026-11-18T08:30:00Z", DESK),
        ]
    };
    let listed = ["s-live", "s-old", "s-new", "s-mid"];
    let stood = machine(&[(DESK, "work", &[], &listed)], cells("idle"));
    let wakes = [
        stood.marks("s-old", "DESK02"),
        stood.marks("s-new", "DESK03"),
        stood.marks("s-mid", "DESK04"),
    ];
    let table = stood.table(&desk_for("osprey-dev"));
    let now = jiff::Timestamp::now();
    stood.asked(&[("jsama/tern", 12, Some("osprey-dev"))], now);
    stood.feeds(&table, now).await;

    let to = |cell: &str, change: &str| line("mycelium@skiff", cell, "question", unclaimed(change));
    assert_eq!(
        stood.lines(),
        [to("@DESK01", "jsama/tern#12")],
        "the desk's running cell alone is asked"
    );
    let woken: Vec<_> = wakes.iter().map(|wake| woken_for(wake)).collect();
    assert_eq!(woken, [None, None, None], "and none parked is woken");

    // The running cell ends, so the desk's cells are all parked.
    stood.shared.lock().state.set_sessions(cells("ended"));
    let by = Some("osprey-dev");
    stood.asked(&[("jsama/tern", 12, by), ("jsama/tern", 13, by)], now);
    stood.feeds(&table, now).await;

    let mut said = vec![
        to("@DESK01", "jsama/tern#12"),
        line("github@skiff", "@DESK03", "fyi", unclaimed("jsama/tern#12")),
        to("@DESK03", "jsama/tern#13"),
    ];
    said.sort();
    assert_eq!(
        stood.lines(),
        said,
        "the one parked last is fed all that stands, and no other parked cell a word"
    );
    let woken: Vec<_> = wakes.iter().map(|wake| woken_for(wake)).collect();
    let asked = stood.asked_of("@DESK03");
    assert_eq!(
        woken,
        [None, Some(("s-new".to_owned(), asked)), None],
        "and it alone is woken, for the question that starts its turn"
    );
}

#[tokio::test]
async fn a_parked_desk_cell_is_woken_once_in_ten_minutes_for_all_that_was_held() {
    let stood = machine(
        &[(DESK, "work", &[], &["s-desk"])],
        vec![parked("s-desk", "DESK01", DESK)],
    );
    let wake = stood.marks("s-desk", "DESK01");
    let table = stood.table(&desk_for("osprey-dev"));
    let now = jiff::Timestamp::now();
    let later = |seconds: i64| now + jiff::SignedDuration::from_secs(seconds);
    let by = Some("osprey-dev");
    stood.asked(&[("jsama/tern", 12, by)], now);
    stood.feeds(&table, now).await;
    let first = woken_for(&wake).expect("woken for the first");
    fs::remove_file(&wake).expect("its holder took the wake");

    let standing = [("jsama/tern", 12, by), ("jsama/tern", 13, by)];
    stood.asked(&standing, now);
    stood
        .feeds(&table, later(crate::stimuli::QUIET_FOR - 1))
        .await;
    assert_eq!(
        (stood.lines().len(), woken_for(&wake)),
        (1, None),
        "one read within the ten minutes is held, and the cell isn't woken for it"
    );

    stood.feeds(&table, later(crate::stimuli::QUIET_FOR)).await;
    let second = woken_for(&wake).expect("woken again");
    assert_eq!(
        (stood.lines().len(), second.0.as_str(), second.1 == first.1),
        (2, "s-desk", false),
        "ten minutes on it is woken for the question that was held"
    );
}

#[tokio::test]
async fn a_question_said_to_a_parked_cell_that_couldnt_be_woken_isnt_said_again() {
    let stood = machine(
        &[(DESK, "work", &[], &["s-desk"])],
        vec![parked("s-desk", "DESK01", DESK)],
    );
    // A folder stands where its wake file would be written, so the
    // write fails once the question is said.
    let wake = stood.marks("s-desk", "DESK01");
    fs::create_dir(&wake).expect("a folder in its place");
    let table = stood.table(&desk_for("osprey-dev"));
    let now = jiff::Timestamp::now();
    stood.asked(&[("jsama/tern", 12, Some("osprey-dev"))], now);

    for _ in 0..2 {
        stood.feeds(&table, now).await;
    }

    assert_eq!(
        stood.lines(),
        [line(
            "mycelium@skiff",
            "@DESK01",
            "question",
            unclaimed("jsama/tern#12")
        )],
        "the question is kept for the cell's next start, once"
    );
    assert!(wake.is_dir(), "and no wake is written there");
    let logged = logged();
    let told = "mycelium: desk cell DESK01, parked, was fed jsama/tern#12 and couldn't be woken: ";
    assert!(
        logged.len() == 1 && logged[0].starts_with(told),
        "the log is told once that it was fed and not woken, and why: {logged:?}"
    );
}

#[tokio::test]
async fn a_mark_no_running_holder_reads_is_passed_over_for_the_next_parked_cell() {
    let cells = vec![
        parked_at("s-old", "DESK02", "2026-11-18T08:00:00Z", DESK),
        parked_at("s-new", "DESK03", "2026-11-18T09:00:00Z", DESK),
        parked_at("s-out", "DESK05", "2026-11-18T08:45:00Z", DESK),
        parked_at("s-mid", "DESK04", "2026-11-18T08:30:00Z", DESK),
    ];
    let listed = ["s-old", "s-new", "s-out", "s-mid"];
    let stood = machine(&[(DESK, "work", &[], &listed)], cells);
    // The one parked last names a holder's wake file whose holder
    // left no record: it is gone.
    let gone = stood.marks_in("s-new", &["DESK03"], "work.held");
    // The next names a file that is no holder's.
    let astray = stood.marks_in("s-out", &["DESK05"], "wakes");
    // The next names one whose holder's record stands and whose
    // holder, a process no machine runs, doesn't.
    stood.holds_in(
        "s-mid",
        "work.held",
        u32::try_from(i32::MAX).expect("a process id"),
    );
    let ended = stood.marks_in("s-mid", &["DESK04"], "work.held");
    // The one parked first is read by a holder that runs.
    let wake = stood.marks("s-old", "DESK02");
    let table = stood.table(&desk_for("osprey-dev"));
    let now = jiff::Timestamp::now();
    stood.asked(&[("jsama/tern", 12, Some("osprey-dev"))], now);

    for _ in 0..2 {
        stood.feeds(&table, now).await;
    }

    assert_eq!(
        stood.lines(),
        [line(
            "mycelium@skiff",
            "@DESK02",
            "question",
            unclaimed("jsama/tern#12")
        )],
        "the one a running holder reads is asked, and none that nothing would start"
    );
    assert_eq!(
        woken_for(&wake),
        Some(("s-old".to_owned(), stood.asked_of("@DESK02"))),
        "and it is woken"
    );
    let unread: Vec<_> = [gone, astray, ended]
        .iter()
        .map(|wake| woken_for(wake))
        .collect();
    assert_eq!(
        unread,
        [None, None, None],
        "no file nothing reads is written"
    );
    assert_eq!(
        logged(),
        ["mycelium: woke desk cell DESK02, parked, for jsama/tern#12"],
        "and the log says woken of the one cell a holder starts"
    );
}

#[tokio::test]
async fn a_parked_cell_whose_wake_another_account_may_write_is_fed_nothing() {
    let stood = machine(
        &[(DESK, "work", &[], &["s-desk"])],
        vec![parked("s-desk", "DESK01", DESK)],
    );
    // A wake file in a folder another account may write is never
    // written, since what it names could be any file of this one's:
    // known before a word is said, so none is.
    stood.holds_in("s-desk", "shared.held", std::process::id());
    let wake = stood.marks_in("s-desk", &["DESK01"], "shared.held");
    let shared = wake.parent().expect("its folder");
    fs::set_permissions(shared, fs::Permissions::from_mode(0o777)).expect("opened");
    let table = stood.table(&desk_for("osprey-dev"));
    let now = jiff::Timestamp::now();
    stood.asked(&[("jsama/tern", 12, Some("osprey-dev"))], now);

    stood.feeds(&table, now).await;

    assert_eq!(stood.lines(), SILENT, "nothing is said to a cell not woken");
    assert_eq!(woken_for(&wake), None, "and no wake is written there");
    assert_eq!(logged(), [""; 0], "nor is the log told it was");
}

#[tokio::test]
async fn of_two_parked_sessions_at_one_address_the_one_its_quest_lists_is_woken() {
    let stood = machine(
        &[(DESK, "work", &[], &["s-desk"])],
        vec![
            parked_at("s-desk", "DESK01", "2026-11-18T08:00:00Z", DESK),
            // One at the same address, parked later, that the
            // quest's README doesn't list: no cell of the desk.
            parked_at("s-stray", "DESK01", "2026-11-18T09:00:00Z", DESK),
        ],
    );
    let wake = stood.marks("s-desk", "DESK01");
    let stray = stood.marks("s-stray", "DESK01");
    let table = stood.table(&desk_for("osprey-dev"));
    let now = jiff::Timestamp::now();
    stood.asked(&[("jsama/tern", 12, Some("osprey-dev"))], now);

    stood.feeds(&table, now).await;

    assert_eq!(
        woken_for(&wake),
        Some(("s-desk".to_owned(), stood.asked_of("@DESK01"))),
        "the session that sits at the desk is woken for its question"
    );
    assert_eq!(
        woken_for(&stray),
        None,
        "and never one the README doesn't list"
    );
}

#[tokio::test]
async fn a_desks_question_wakes_its_own_session_of_two_desks_parked_at_one_address() {
    let stood = machine(
        &[
            (DESK, "work", &[], &["s-desk"]),
            (OSPREY, "work", &[], &["s-other"]),
        ],
        vec![
            parked_at("s-desk", "DESK01", "2026-11-18T08:00:00Z", DESK),
            // Another desk's cell at the same address, parked later
            // and listed by its own quest's README.
            parked_at("s-other", "DESK01", "2026-11-18T09:00:00Z", OSPREY),
        ],
    );
    let wake = stood.marks("s-desk", "DESK01");
    let other = stood.marks("s-other", "DESK01");
    let table = stood.table(&format!(
        r#"{{"say": ["github"], "desks": [
            {{"quest": "{DESK}", "reason": "review-asked", "by": ["osprey-dev"]}},
            {{"quest": "{OSPREY}", "reason": "review-asked", "by": ["heron-dev"]}}]}}"#
    ));
    let now = jiff::Timestamp::now();
    stood.asked(&[("jsama/tern", 12, Some("osprey-dev"))], now);

    stood.feeds(&table, now).await;

    assert_eq!(
        woken_for(&wake),
        Some(("s-desk".to_owned(), stood.asked_of("@DESK01"))),
        "the session the fed desk's quest lists is woken for its question"
    );
    assert_eq!(
        woken_for(&other),
        None,
        "and never one that sits at another desk"
    );
}

#[tokio::test]
async fn a_desks_cell_a_host_of_the_harness_parked_is_woken_by_the_file_its_mark_names() {
    let stood = machine(
        &[(DESK, "work", &[], &["s-desk"])],
        vec![parked("s-desk", "DESK01", DESK)],
    );
    // No holder of the node's holds it: a host of the harness's own
    // does, and its mark names that host's file for the session.
    let wake = stood.hosts("s-desk", "DESK01", "s-desk", "wake");
    let table = stood.table(&desk_for("osprey-dev"));
    let now = jiff::Timestamp::now();
    stood.asked(&[("jsama/tern", 12, Some("osprey-dev"))], now);

    for _ in 0..2 {
        stood.feeds(&table, now).await;
    }

    assert_eq!(
        stood.lines(),
        [line(
            "mycelium@skiff",
            "@DESK01",
            "question",
            unclaimed("jsama/tern#12")
        )],
        "the desk's cell is asked once"
    );
    assert_eq!(
        woken_for(&wake),
        Some(("s-desk".to_owned(), stood.asked_of("@DESK01"))),
        "and woken for that question by the file its mark names"
    );
    assert_eq!(
        logged(),
        ["mycelium: woke desk cell DESK01, parked, for jsama/tern#12"],
        "and the log is told once that it was woken, and for what"
    );
}

#[tokio::test]
async fn a_file_that_is_no_hosts_for_the_marks_own_session_is_passed_over_for_the_next_cell() {
    let cells = vec![
        parked_at("s-old", "DESK02", "2026-11-18T08:00:00Z", DESK),
        parked_at("s-new", "DESK03", "2026-11-18T09:00:00Z", DESK),
        parked_at("s-mid", "DESK04", "2026-11-18T08:30:00Z", DESK),
    ];
    let listed = ["s-old", "s-new", "s-mid"];
    let stood = machine(&[(DESK, "work", &[], &listed)], cells);
    // The one parked last names a host's file for another session.
    let anothers = stood.hosts("s-new", "DESK03", "s-else", "wake");
    // The next names a file in its own session's folder that isn't
    // named as a host's is.
    let misnamed = stood.hosts("s-mid", "DESK04", "s-mid", "woken");
    // The one parked first names a host's file for itself.
    let wake = stood.hosts("s-old", "DESK02", "s-old", "wake");
    let table = stood.table(&desk_for("osprey-dev"));
    let now = jiff::Timestamp::now();
    stood.asked(&[("jsama/tern", 12, Some("osprey-dev"))], now);

    for _ in 0..2 {
        stood.feeds(&table, now).await;
    }

    assert_eq!(
        stood.lines(),
        [line(
            "mycelium@skiff",
            "@DESK02",
            "question",
            unclaimed("jsama/tern#12")
        )],
        "the one whose mark names a host's file for its own session is asked"
    );
    assert_eq!(
        woken_for(&wake),
        Some(("s-old".to_owned(), stood.asked_of("@DESK02"))),
        "and it is woken"
    );
    assert_eq!(
        [woken_for(&anothers), woken_for(&misnamed)],
        [None, None],
        "no file of another shape is written"
    );
}

#[tokio::test]
async fn a_hosts_file_is_held_to_its_names_whole_and_to_a_folder_this_accounts_alone() {
    let ats = ["12:00", "11:00", "10:00", "09:00", "08:00"];
    let ids = ["s-shared", "s-gone", "s-cased", "s-near", "s-good"];
    let cells = (ids.iter().zip(ats).enumerate())
        .map(|(nth, (id, at))| {
            let (address, at) = (format!("DESK0{nth}"), format!("2026-11-18T{at}:00Z"));
            parked_at(id, &address, &at, DESK)
        })
        .collect();
    let stood = machine(&[(DESK, "work", &[], &ids)], cells);
    // The one parked last names a host's file in a folder its group
    // may write too.
    let shared = stood.hosts("s-shared", "DESK00", "s-shared", "wake");
    let folder = shared.parent().expect("its folder");
    fs::set_permissions(folder, fs::Permissions::from_mode(0o770)).expect("shared");
    // The next names one whose folder is gone.
    let gone = stood.hosts("s-gone", "DESK01", "s-gone", "wake");
    fs::remove_dir(gone.parent().expect("its folder")).expect("gone");
    // The next two miss a name by a letter's case and by a letter.
    let cased = stood.hosts("s-cased", "DESK02", "s-cased", "Wake");
    let near = stood.hosts("s-near", "DESK03", "s-nea", "wake");
    // The one parked first names a host's file as a host keeps it.
    let wake = stood.hosts("s-good", "DESK04", "s-good", "wake");
    let table = stood.table(&desk_for("osprey-dev"));
    let now = jiff::Timestamp::now();
    stood.asked(&[("jsama/tern", 12, Some("osprey-dev"))], now);

    for _ in 0..2 {
        stood.feeds(&table, now).await;
    }

    assert_eq!(
        stood.lines(),
        [line(
            "mycelium@skiff",
            "@DESK04",
            "question",
            unclaimed("jsama/tern#12")
        )],
        "the one cell whose mark fits whole is asked, and none parked after it"
    );
    assert_eq!(
        woken_for(&wake),
        Some(("s-good".to_owned(), stood.asked_of("@DESK04"))),
        "and it is woken"
    );
    let unfit = [&shared, &gone, &cased, &near];
    assert_eq!(
        unfit.map(|file| woken_for(file)),
        [None, None, None, None],
        "no file that misses a name or lies in a folder not this account's alone is written"
    );
}

#[tokio::test]
async fn a_hosts_folder_that_is_a_link_of_this_accounts_is_written_through() {
    let stood = machine(
        &[(DESK, "work", &[], &["s-desk"])],
        vec![parked("s-desk", "DESK01", DESK)],
    );
    // The folder named for the session is a link to another folder
    // of this account's alone: the two names are all that is read of
    // where a host's file lies.
    let led_to = stood.folder("elsewhere");
    let host = stood.folder("host/background");
    std::os::unix::fs::symlink(&led_to, host.join("s-desk")).expect("a link");
    let wake = host.join("s-desk/wake");
    let said = json!({"session": "s-desk", "addresses": ["DESK01"], "wake": wake});
    fs::write(stood.folder("parked").join("s-desk.json"), said.to_string()).expect("its marker");
    let table = stood.table(&desk_for("osprey-dev"));
    let now = jiff::Timestamp::now();
    stood.asked(&[("jsama/tern", 12, Some("osprey-dev"))], now);

    stood.feeds(&table, now).await;

    assert_eq!(
        woken_for(&led_to.join("wake")),
        Some(("s-desk".to_owned(), stood.asked_of("@DESK01"))),
        "the wake is written in the folder the link leads to"
    );
}
