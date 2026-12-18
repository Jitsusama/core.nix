//! The tests of the cell a node starts for a desk that holds changes
//! and has none: only where the person's table says `starts` of the
//! desk, no cell of its quest runs in reach and every running cell's
//! quest is read; one start for all the desk holds, asked by the node
//! as an agent in the agent fence; its session told the feeding first
//! and not that the person sprouted it; what it was fed kept on its
//! start's line of the book; all it was told counted as fed once a
//! session of it is present; and a desk whose start was refused
//! asked for again only once its ten minutes are over.
//!
//! The node's holder is a stand-in that says what it was given, and
//! the hold and the session of each start are the case's own.

use super::words::held_beside;
use super::*;

mod strangers;

/// A table saying GitHub and naming the desk for `by`'s changes, the
/// desk saying `more` of the cells it starts, as the table writes it
/// after a comma.
fn starting_desk(by: &str, more: &str) -> String {
    format!(
        r#"{{"say": ["github"], "desks": [{{"quest": "{DESK}", "reason": "review-asked",
            "by": ["{by}"]{more}}}]}}"#
    )
}

/// What the table says of a desk that starts its cells, naming no
/// machine.
const STARTS: &str = r#", "starts": true"#;

/// What the table says of a desk that starts its cells on skiff.
const STARTS_HERE: &str = r#", "starts": true, "on": "skiff""#;

/// Skiff's node as [`machine`] stands one up, the desk's quest read
/// with no cell, and able to start a session: its holder a stand-in
/// that says what it was given in `given` beside the receptors'
/// folder, an agent fence declared whose launcher runs a command,
/// its sessions' home a folder of the case's, and its own process
/// told of as the kernel tells one, so what it asks itself is judged
/// on the disk as it sees it.
fn starting() -> Machine {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let receptors = dir.path().join("receptors");
    fs::create_dir_all(&receptors).expect("its folder");
    fs::set_permissions(&receptors, fs::Permissions::from_mode(0o700)).expect("kept");
    let mut shared = forking_skiff(dir.path(), &[], By::Person);
    runs_commands(&mut shared, dir.path());
    declares_agent_fence(&shared.declared, |_| {});
    shared.fences_held = true;
    shared.launches_as = Some(rustix::process::geteuid().as_raw());
    let theirs = dir.path().join("worker");
    fs::create_dir_all(&theirs).expect("its sessions' home");
    shared.launches_home = Some(theirs);
    shared.processes = Processes::Folder(dir.path().join("proc")).into();
    let stood = Machine {
        dir,
        receptors,
        shared,
    };
    stood.sees_itself();
    stood.writes(DESK, "work", &[], &["s-fledged"]);
    feeding::reading(&stood.receptors, receptor::Source::Github, "work");
    stood
}

impl Machine {
    /// Tells of the node's own process as the kernel tells one: begun
    /// 7 ticks after boot, seeing the whole disk, standing in the
    /// case's folder.
    fn sees_itself(&self) {
        let pid = std::process::id();
        let process = self.dir.path().join("proc").join(pid.to_string());
        fs::create_dir_all(&process).expect("its folder is made");
        let stat = format!("{pid} (mycelium) S 1 {}7 0 0\n", "0 ".repeat(17));
        fs::write(process.join("stat"), stat).expect("its stat is written");
        std::os::unix::fs::symlink("/", process.join("root")).expect("its root is linked");
        std::os::unix::fs::symlink(self.dir.path(), process.join("cwd"))
            .expect("its cwd is linked");
    }

    /// Where the node's holder says what it was given.
    fn given(&self) -> PathBuf {
        self.dir.path().join("given")
    }

    /// One pass at `now` that is to start no session: it ends within
    /// a case's patience with the holder given nothing.
    async fn feeds_starting_none(&self, table: &Table, now: jiff::Timestamp, why: &str) {
        tokio::time::timeout(PATIENCE, self.feeds(table, now))
            .await
            .unwrap_or_else(|_| panic!("a pass that starts nothing waits on nothing: {why}"));
        assert!(!self.given().exists(), "{why}");
    }

    /// One pass at `now` that starts a session for the desk: what the
    /// holder was given, whole, the hold it started as and what lets
    /// that hold go, the pass having ended once a session of the
    /// start was present as the cell `DESK02` on the desk's quest.
    async fn feeds_starting(&self, table: &Table, now: jiff::Timestamp) -> (String, String, LetGo) {
        let dir = self.dir.path();
        let feeding = self.feeds(table, now);
        tokio::pin!(feeding);
        let given = holder_given(dir, &mut feeding).await;
        let held = given_after(&given, "--id").to_owned();
        let mut let_go = LetGo::default();
        let (holder, program) = holds_for_real(&dir.join("held"), &held);
        let_go.0.extend([holder, program]);
        let presence = json!({"session": "s-fledged", "addresses": ["DESK02"], "groups": [],
                              "busy": false, "state": "listening", "quest": DESK,
                              "owner": {"pid": program},
                              "at": jiff::Timestamp::now().to_string()});
        self.shared.store.start_here("s-fledged", presence, true);
        self.shared.read_sessions();
        tokio::time::timeout(PATIENCE, feeding)
            .await
            .expect("the pass ends once a session of its start is present");
        let said = fs::read_to_string(self.given()).expect("what the holder was given");
        fs::remove_file(self.given()).expect("what it was given is let go");
        (said, held, let_go)
    }

    /// The newest line the node's book of starts keeps of the hold
    /// `held`.
    fn booked(&self, held: &str) -> Value {
        let book = fs::read_to_string(self.dir.path().join("starts.jsonl")).expect("a book");
        let lines = book.lines().map(serde_json::from_str::<Value>);
        let newest = lines
            .filter_map(Result::ok)
            .rfind(|line| line["held"] == json!(held));
        newest.unwrap_or_else(|| panic!("the book keeps a start held as {held}: {book}"))
    }
}

// The lead's ruling on a desk start: the node asks itself a sprout
// as an agent in the agent fence, charged to no cell;
// every change the desk holds is named in its first words; its book
// keeps what it was fed; and all of it counts as fed once a session
// of the start is present. Until this a desk with no cell held what
// it was fed for as long as nobody started one by hand.
#[tokio::test]
async fn a_desk_that_starts_its_cells_and_has_none_is_started_one_told_all_it_holds() {
    let stood = starting();
    let table = stood.table(&starting_desk("osprey-dev", STARTS));
    let now = jiff::Timestamp::now();
    let asked = [
        ("jsama/tern", 12, Some("osprey-dev")),
        ("jsama/tern", 13, Some("osprey-dev")),
    ];
    stood.asked(&asked, now);

    let (given, held, _let_go) = stood.feeds_starting(&table, now).await;

    let feeding = held_beside(&unclaimed("jsama/tern#12"), &["jsama/tern#13"]);
    let told = format!(
        "QUEST_WORKFLOW_FIRST_TEXT={feeding} {}",
        sprout::works_in("this feeding", DESK, None)
    );
    assert!(
        given.contains(&told),
        "its session is told the feeding first, naming each change held, then to work it in \
         the desk's quest: {given}"
    );
    assert!(
        !given.contains("The person sprouted"),
        "it is told that the person sprouted it, who asked nothing: {given}"
    );
    assert!(
        given.contains("FENCED=fence"),
        "it isn't begun in the agent fence's launcher: {given}"
    );
    let booked = stood.booked(&held);
    assert_eq!(
        booked["fed"],
        json!({"source": "github", "change": "jsama/tern#12", "reason": "review-asked",
               "since": now.to_string(), "ground": arranged_at(DESK)}),
        "the book keeps what the node was fed that it asked the start for: {booked}"
    );
    assert_eq!(
        (&booked["by"], &booked["unattended"], &booked["started_by"]),
        (&json!({"Agent": "fence"}), &json!(true), &Value::Null),
        "it is booked as an agent's in the agent fence that nobody attends, counted toward \
         no cell: {booked}"
    );
    assert_eq!(
        stood.lines(),
        SILENT,
        "a line was said to a cell beside the start, whose first words say it all"
    );

    // Ten minutes on, with the cell it started running at the desk and
    // both changes standing, the cell is said neither again.
    let later = now + jiff::SignedDuration::from_secs(crate::stimuli::QUIET_FOR + 1);
    stood
        .feeds_starting_none(
            &table,
            later,
            "a second cell was started for what the first was told",
        )
        .await;
    assert_eq!(
        stood.lines(),
        SILENT,
        "the cell the node started was said again what its first words told it"
    );
}

// The same ruling: the desk's start is an agent's, so what stops an
// agent's start stops it. One asked while the person's stop of agents'
// starts stands is refused, and the desk is asked for again only once
// its ten minutes are over, by the same pacing that holds a running
// cell's turns.
#[tokio::test]
async fn a_desk_whose_start_was_refused_is_asked_for_again_once_ten_minutes_are_over() {
    let stood = starting();
    let starts = &stood.shared.starts;
    starts.stop().expect("the person stops agents' starts");
    let table = stood.table(&starting_desk("osprey-dev", STARTS_HERE));
    let now = jiff::Timestamp::now();
    stood.asked(&[("jsama/tern", 12, Some("osprey-dev"))], now);
    stood
        .feeds_starting_none(&table, now, "a start the person's stop holds was begun")
        .await;
    starts.resume().expect("the person lets agents start again");
    let early = now + jiff::SignedDuration::from_secs(crate::stimuli::QUIET_FOR - 1);
    stood
        .feeds_starting_none(
            &table,
            early,
            "the desk was asked for twice within ten minutes",
        )
        .await;

    let due = now + jiff::SignedDuration::from_secs(crate::stimuli::QUIET_FOR);
    let (given, ..) = stood.feeds_starting(&table, due).await;

    assert!(
        given.contains(&format!(
            "QUEST_WORKFLOW_FIRST_TEXT={}",
            unclaimed("jsama/tern#12")
        )),
        "once its ten minutes are over the desk is started a cell told what it still \
         holds: {given}"
    );
}

#[tokio::test]
async fn pin_that_a_desk_saying_nothing_of_starts_has_no_cell_started() {
    let stood = starting();
    let table = stood.table(&starting_desk("osprey-dev", ""));
    let now = jiff::Timestamp::now();
    stood.asked(&[("jsama/tern", 12, Some("osprey-dev"))], now);

    stood
        .feeds_starting_none(
            &table,
            now,
            "a cell was started for a desk that says no `starts`",
        )
        .await;

    assert_eq!(
        stood.lines(),
        SILENT,
        "and what it holds was said to no cell, there being none"
    );
}

#[tokio::test]
async fn pin_that_a_desk_with_a_cell_running_is_fed_as_ever_and_started_none() {
    let stood = starting();
    stood.writes(DESK, "work", &[], &["s-desk"]);
    let sessions = vec![on_quest("s-desk", "DESK01", "skiff", "idle", DESK)];
    stood.shared.lock().state.set_sessions(sessions);
    let table = stood.table(&starting_desk("osprey-dev", STARTS_HERE));
    let now = jiff::Timestamp::now();
    stood.asked(&[("jsama/tern", 12, Some("osprey-dev"))], now);

    stood
        .feeds_starting_none(&table, now, "a cell was started for a desk whose cell runs")
        .await;

    assert_eq!(
        stood.lines(),
        [line(
            "mycelium@skiff",
            "@DESK01",
            "question",
            unclaimed("jsama/tern#12")
        )],
        "its running cell is asked, as a desk's is"
    );

    // What its desk reads inside the ten minutes after its turn is
    // held for its next, said to no cell, and starts none beside it.
    let by = Some("osprey-dev");
    stood.asked(&[("jsama/tern", 12, by), ("jsama/tern", 13, by)], now);
    let early = now + jiff::SignedDuration::from_secs(crate::stimuli::QUIET_FOR - 1);
    stood
        .feeds_starting_none(
            &table,
            early,
            "a cell was started beside a running one for what its desk held for it",
        )
        .await;
    assert_eq!(
        stood.lines().len(),
        1,
        "a change read within its ten minutes is held for its running cell"
    );
}

#[tokio::test]
async fn pin_that_a_desk_whose_parked_cell_the_node_can_wake_is_woken_and_started_none() {
    let mut stood = starting();
    // Its parks are marked, and its holders' folder stands, beside
    // the receptors' folder, as a desk's node keeps them.
    stood.shared.parked = stood.dir.path().join("parked");
    stood.shared.held = stood.dir.path().join("own.held");
    stood.writes(DESK, "work", &[], &["s-desk"]);
    let sessions = vec![woken::parked("s-desk", "DESK01", DESK)];
    stood.shared.lock().state.set_sessions(sessions);
    let wake = stood.marks("s-desk", "DESK01");
    let table = stood.table(&starting_desk("osprey-dev", STARTS_HERE));
    let now = jiff::Timestamp::now();
    stood.asked(&[("jsama/tern", 12, Some("osprey-dev"))], now);

    stood
        .feeds_starting_none(
            &table,
            now,
            "a cell was started for a desk whose parked cell the node can wake",
        )
        .await;

    assert_eq!(
        woken::woken_for(&wake).map(|(session, _)| session),
        Some("s-desk".to_owned()),
        "its parked cell is woken for the change, as a desk's is"
    );
    fs::remove_file(&wake).expect("its holder took the wake");

    // What its desk reads inside the ten minutes after it was woken
    // is held for it, said to no cell, and starts none beside it.
    let by = Some("osprey-dev");
    stood.asked(&[("jsama/tern", 12, by), ("jsama/tern", 13, by)], now);
    let early = now + jiff::SignedDuration::from_secs(crate::stimuli::QUIET_FOR - 1);
    stood
        .feeds_starting_none(
            &table,
            early,
            "a cell was started beside a parked one for what its desk held for it",
        )
        .await;
    assert_eq!(
        (stood.lines().len(), woken::woken_for(&wake)),
        (1, None),
        "a change read within its ten minutes is held, and its cell isn't woken for it"
    );
}

#[tokio::test]
async fn pin_that_no_desk_is_started_a_cell_while_a_running_cells_quest_is_unread() {
    let stood = starting();
    let sessions = vec![on_quest("s-worker", "WORK01", "tern", "idle", OSPREY)];
    stood.shared.lock().state.set_sessions(sessions);
    // Its README is written and the node hasn't read it: what it
    // claims isn't known, and it may claim the change.
    stood.keeps(OSPREY, "work", &["jsama/tern#12"], &["s-worker"]);
    let table = stood.table(&starting_desk("osprey-dev", STARTS_HERE));
    let now = jiff::Timestamp::now();
    stood.asked(&[("jsama/tern", 12, Some("osprey-dev"))], now);

    stood
        .feeds_starting_none(
            &table,
            now,
            "a cell was started while a quest was still unread",
        )
        .await;

    assert_eq!(stood.lines(), SILENT, "and no desk was fed meanwhile");
}

// A desk's cell parked on another machine is woken by no node but
// that machine's, so the desk is started a cell here though the
// parked one's hold stands there: what staffs a desk is its
// feeder's to judge, and the start it asks is its own.
#[tokio::test]
async fn pin_that_a_desk_whose_cell_is_parked_on_another_machine_is_started_one() {
    let stood = starting();
    let parked = json!({"session": "s-far", "addresses": ["DESK04"], "groups": [],
                        "state": "parked", "quest": DESK, mesh::HELD_AS: "5e551011",
                        "at": jiff::Timestamp::now().to_string()});
    stood
        .shared
        .store
        .start_elsewhere("s-far", "osprey", parked);
    stood.shared.read_sessions();
    let table = stood.table(&starting_desk("osprey-dev", STARTS));
    let now = jiff::Timestamp::now();
    stood.asked(&[("jsama/tern", 12, Some("osprey-dev"))], now);

    let (given, _held, _let_go) = stood.feeds_starting(&table, now).await;

    assert!(
        given.contains(&format!(
            "QUEST_WORKFLOW_FIRST_TEXT={}",
            unclaimed("jsama/tern#12")
        )),
        "the desk is started a cell told what it holds: {given}"
    );
}
