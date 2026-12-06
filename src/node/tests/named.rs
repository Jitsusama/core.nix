//! Who a link's end says asked for a quest, in the node's own log:
//! the machine at its other end and who asked there, written beside
//! the end only where the kernel shows the asker is a process of the
//! node's own account, each cut to a line, and weighing nothing.

use super::*;

/// The quest skiff's store holds.
const QUEST: &str = "QEST-20261116-SKIFFS";

/// The process that asks, which nothing here gives a control group.
const END: i32 = 31;

/// Skiff's node under `dir`, sharing a store that holds [`QUEST`], as
/// it answers a client the kernel shows to be [`END`] of the account
/// `uid`.
fn skiff_asked_by(dir: &Path, uid: Option<u32>) -> Shared<Memory> {
    let socket = dir.join("skiff").join("work.sock");
    let quests = dir.join("quests");
    fs::create_dir_all(quests.join(QUEST)).expect("its folder");
    fs::write(
        quests.join(QUEST).join("README.md"),
        "---\nstatus: active\n---\n# Row\n",
    )
    .expect("its README");
    let places = Places {
        quests,
        scratch: dir.join("scratch"),
        home: dir.to_owned(),
        state: dir.join("state"),
    };
    let (to_dial, _) = mpsc::unbounded_channel();
    let membership = Realm {
        name: "work".to_owned(),
        machine: "skiff".to_owned(),
    };
    let given = given_beside(&socket, None, Some(places));
    let (mut shared, _) = Shared::of(
        Memory::default(),
        (membership.hello(), socket),
        given,
        to_dial,
    );
    shared.client = Some(END);
    shared.client_user = uid;
    shared
}

/// What skiff answers an ask for [`QUEST`]'s record that says who
/// asked, `by` of a machine where it says so, read as its socket
/// reads a line.
async fn asked(shared: &Shared<Memory>, said: Option<(&str, &str)>) -> Answer {
    let mut named = json!({"quest": QUEST});
    if let Some((machine, by)) = said {
        named["asked_by"] = json!({"machine": machine, "by": by});
    }
    let request = serde_json::from_value::<Request>(json!({"Hypha": named}));
    answered(shared, request.map_err(|error| error.to_string())).await
}

/// What tern's end says: that "5e551011" asked tern's node.
const TERNS: Option<(&str, &str)> = Some(("tern", "5e551011"));

/// The line skiff's log says of [`END`], of the account the kernel
/// names as `account`, asking for [`QUEST`]'s record, `named` beside
/// it.
fn line(account: &str, named: &str) -> String {
    format!(
        "mycelium: pid {END}, {account}, in no control group that can be read{named} asked \
         for {QUEST}'s record, which was sent"
    )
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

/// The lines skiff's log said of quests asked, in order, on the thread
/// that read its store.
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
        let own = rustix::process::geteuid().as_raw();
        let shared = skiff_asked_by(dir.path(), Some(own));
        let alone = asked(&shared, None).await;
        assert!(
            matches!(alone, Answer::Ok(Response::Hypha(_))),
            "the quest's record is answered: {alone:?}"
        );
        assert_eq!(
            asked(&shared, TERNS).await,
            alone,
            "who is said to have asked changes nothing of what is answered"
        );
        let account = format!("uid {own}");
        assert_eq!(
            told().await,
            [
                line(&account, ""),
                line(
                    &account,
                    ", for \"5e551011\" of \"tern\" by its link's end's word,"
                ),
            ],
            "an ask that says nobody asked is said as it always was, and one a link's end hands \
             over names the machine and session that end says asked"
        );
    });
}

// KP0L6A's term (3a8e57f3): a session's say on any other road is
// never written as a link's end's word. A link's end runs as the
// node's own account, and the kernel says which account asks.
#[test]
fn only_a_process_of_the_nodes_own_account_is_written_of_as_a_links_end() {
    reading_on_one().block_on(async {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let own = rustix::process::geteuid().as_raw();
        let mut shared = skiff_asked_by(dir.path(), Some(own));
        let answer = asked(&shared, TERNS).await;
        let other = format!("uid {}", own + 1);
        for uid in [Some(own + 1), None] {
            shared.client_user = uid;
            assert_eq!(
                asked(&shared, TERNS).await,
                answer,
                "an asker of another account is answered alike: {uid:?}"
            );
        }
        assert_eq!(
            told().await,
            [
                line(
                    &format!("uid {own}"),
                    ", for \"5e551011\" of \"tern\" by its link's end's word,"
                ),
                line(&other, ""),
                line("of an account it doesn't name", ""),
            ],
            "what a process of another account, or of none the kernel names, says of who asked \
             is dropped, and its line reads as it would have without"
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
        let own = rustix::process::geteuid().as_raw();
        let shared = skiff_asked_by(dir.path(), Some(own));
        let by = format!("5e55\"\n1011\u{1b}[2J{}", "x".repeat(200));
        let machine = format!("tern\r\nmycelium: forged{}", "y".repeat(200));
        let answer = asked(&shared, Some((&machine, &by))).await;
        assert!(
            matches!(answer, Answer::Ok(Response::Hypha(_))),
            "the quest's record is answered: {answer:?}"
        );
        let by = format!("5e55\\\" 1011 [2J{}", "x".repeat(50));
        let machine = format!("tern  mycelium: forged{}", "y".repeat(42));
        assert_eq!(
            told().await,
            [line(
                &format!("uid {own}"),
                &format!(", for \"{by}\" of \"{machine}\" by its link's end's word,")
            )],
            "a name that breaks a line, moves the cursor or closes its quotes is written as \
             one line's plain letters, and no more than 64 of them"
        );
    });
}

// The names are another machine's words, so what it can have written
// here is bounded by count: thirty askers a minute are named, and an
// ask said to be by one more is written as one past them.
#[test]
fn a_links_end_names_no_more_than_thirty_askers_a_minute_in_the_nodes_log() {
    reading_on_one().block_on(async {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let own = rustix::process::geteuid().as_raw();
        let shared = skiff_asked_by(dir.path(), Some(own));
        for lane in 0..31 {
            let by = format!("lane {lane}");
            let answer = asked(&shared, Some(("tern", &by))).await;
            assert!(
                matches!(answer, Answer::Ok(Response::Hypha(_))),
                "each is answered, named in the log or not: {answer:?}"
            );
        }
        // One named within the minute is named still, and one more
        // past them is said as the last was, so not again.
        asked(&shared, Some(("tern", "lane 0"))).await;
        asked(&shared, Some(("tern", "lane 31"))).await;
        let told = told().await;
        let account = format!("uid {own}");
        assert_eq!(
            told.len(),
            31,
            "thirty named and one line for those past them: {told:?}"
        );
        assert_eq!(
            (told.first(), told.get(29), told.last()),
            (
                Some(&line(
                    &account,
                    ", for \"lane 0\" of \"tern\" by its link's end's word,"
                )),
                Some(&line(
                    &account,
                    ", for \"lane 29\" of \"tern\" by its link's end's word,"
                )),
                Some(&line(
                    &account,
                    ", for one its link's end named past 30 a minute,"
                )),
            ),
            "the thirty-first asker a minute is written of without its name"
        );
    });
}
