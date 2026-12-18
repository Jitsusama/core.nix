//! The tests of a recall a link's end asks a node for another
//! machine: answered the machine that made this one alone, by this
//! machine's own reader, a few at once, and refused every other
//! asker in one fixed line before a reader hears of it.

use super::makers::{BESIDE, Keeps, MAKER, a_machine};
use super::recalled::{line, seeks};
use super::*;

/// The line a node refuses a recall by that no maker of its machine
/// asked over its link.
const ONLY_ITS_MAKER: &str =
    "only the machine that made this one is answered what its sessions wrote";

/// The line a node refuses a recall over a link by while it reads as
/// many as it reads at once.
const BUSY: &str = "four recalls asked over links are being read here already";

/// Gives `link` a reader that keeps the ask it is handed as `asked`
/// in `dir`, does `first`, a shell's words, and says `answer`.
fn reads(link: &mut Shared<Memory>, dir: &Path, first: &str, answer: &Value) {
    let said = dir.join("answer");
    fs::write(&said, format!("{answer}\n")).expect("its answer is left");
    let (asked, said) = (dir.join("asked"), said.display().to_string());
    let script = format!("cat > '{}'; {first}; cat '{said}'", asked.display());
    link.recalls = Arc::from(vec!["/bin/sh".to_owned(), "-c".to_owned(), script]);
}

/// The answer a reader gives of the session `s-a`: one line found.
fn found() -> Value {
    json!({"recalled": [{"id": "s-a", "older": 0, "lines": [line(1, "tide at six")]}]})
}

/// What `link` answers a recall of `sessions` that its link's end
/// says `from` asked, proven and made as given, asked as its socket
/// is, in the words an end writes: the answer, or why none.
async fn recalled_for(
    link: &Shared<Memory>,
    (from, proven, made): (&str, bool, bool),
    sessions: Value,
) -> Result<Value, String> {
    let asked = json!({"sessions": sessions, "most": 20, "within": 30_000});
    let mut ask = json!({"from": from, "asked": asked});
    if proven {
        ask["proven"] = json!(true);
    }
    if made {
        ask["made"] = json!(true);
    }
    let request = serde_json::from_value::<Request>(json!({"Recall": ask}));
    match answered(link, request.map_err(|error| error.to_string())).await {
        Answer::Ok(response) => {
            let said = serde_json::to_value(&response).expect("an answer is JSON");
            Ok(said["Recalled"].clone())
        }
        Answer::Err(why) => Err(why),
        Answer::Refused(refused) => Err(refused.why),
    }
}

// A lead's order of 9 December 2026: a search of what sessions
// wrote reaches a session on a room by the room's link.
// The room's node answers its link's end only what a start that end
// relayed would be taken as its maker's for, whether a person works
// there or none does, and its own reader reads it.
#[tokio::test]
async fn a_worker_machine_answers_the_machine_that_made_it_what_its_sessions_wrote() {
    for attended in [false, true] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (mut link, _) = a_machine(dir.path(), Keeps::AsAWorker, attended);
        reads(&mut link, dir.path(), "true", &found());
        let sessions = json!([seeks("s-a"), seeks("s-b")]);
        let answered = recalled_for(&link, (MAKER, true, true), sessions).await;
        let answered = answered.unwrap_or_else(|why| {
            panic!("attended {attended}: its maker's recall is answered, not refused: {why}")
        });
        assert_eq!(
            answered,
            json!({
                "recalled": [{"id": "s-a", "older": 0, "lines": [line(1, "tide at six")]}],
                "unread": ["s-b"],
                "unread_why": {"s-b": "left out by its reader"},
            }),
            "attended {attended}: as the person's own recall here would be, in the same shape"
        );
        let handed = fs::read_to_string(dir.path().join("asked")).expect("what it was handed");
        assert_eq!(
            serde_json::from_str::<Value>(&handed).expect("an ask is JSON"),
            json!({"ask": "recall", "most": 20, "within": 30_000, "sessions": [
                {"id": "s-a", "all": ["tide"], "any": []},
                {"id": "s-b", "all": ["tide"], "any": []},
            ]}),
            "attended {attended}: its reader is handed the ask as the node read it"
        );
        let told = "recall: \"tern\", the machine that made this one, is answered what";
        assert!(
            crate::lines::said().iter().any(|line| line.contains(told)),
            "attended {attended}: and the log says a machine was answered, naming it"
        );
    }
}

// The pin of that order's fourth term: an agents' machine never reads the
// sessions of the machine that made it, nor a machine beside it's, and no
// process of a session's reads another's by saying a link's words. The test
// above is the control: the same reader answers the maker's ask on the same
// machine.
#[tokio::test]
async fn a_recall_over_a_link_is_refused_every_asker_but_the_maker() {
    /// How a case asks: what the machine keeps of its maker, whether a
    /// person works on it, whether a session's process asks in the
    /// link's end's place, and what the ask says of who asked.
    type Case = (&'static str, Keeps, bool, bool, (&'static str, bool, bool));
    let cases: [Case; 11] = [
        (
            "a room beside this one, key-proved",
            Keeps::AsAWorker,
            false,
            false,
            (BESIDE, true, false),
        ),
        (
            "the maker's name over a link no key proved",
            Keeps::AsAWorker,
            false,
            false,
            (MAKER, false, true),
        ),
        (
            "the maker's name, not said to have made this one",
            Keeps::AsAWorker,
            false,
            false,
            (MAKER, true, false),
        ),
        (
            "a session's process saying a link's words",
            Keeps::AsAWorker,
            false,
            true,
            (MAKER, true, true),
        ),
        (
            "a room beside this one, where a person works",
            Keeps::AsAWorker,
            true,
            false,
            (BESIDE, true, false),
        ),
        (
            "no key proved, where a person works",
            Keeps::AsAWorker,
            true,
            false,
            (MAKER, false, true),
        ),
        (
            "a session's process, where a person works",
            Keeps::AsAWorker,
            true,
            true,
            (MAKER, true, true),
        ),
        (
            "a machine that keeps no maker, where none works",
            Keeps::None,
            false,
            false,
            (MAKER, true, true),
        ),
        (
            "a machine that keeps no maker, where a person works",
            Keeps::None,
            true,
            false,
            (MAKER, true, true),
        ),
        (
            "the person's own machine, which an end said first it made",
            Keeps::AsNoWorker,
            true,
            false,
            (MAKER, true, true),
        ),
        (
            "the person's own machine, asked by a room it made",
            Keeps::AsNoWorker,
            true,
            false,
            (BESIDE, true, false),
        ),
    ];
    for (what, keeps, attended, a_sessions, said) in cases {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (mut link, _) = a_machine(dir.path(), keeps, attended);
        reads(&mut link, dir.path(), "true", &found());
        if a_sessions {
            link.client = Some(50);
            link.client_started = Some(500);
        }
        let refused = recalled_for(&link, said, json!([seeks("s-a")])).await;
        assert_eq!(
            refused,
            Err(ONLY_ITS_MAKER.to_owned()),
            "{what}: refused in the one fixed line"
        );
        assert!(
            !dir.path().join("asked").exists(),
            "{what}: and no reader heard of it"
        );
    }
}

// Our council on the test above, and the term set before any link
// bears a recall: where a person works the node believed its link's
// end whichever machine that end named, and read a declaration it
// couldn't read as a worker's. What a session wrote is the
// person's, so the node reads for itself that the machine named
// made this one, whoever works here: its record names it, was laid
// as this machine was made, and what it declares was read as a
// worker's. The log says what it read, the record's name among it.
#[tokio::test]
async fn a_recall_over_a_link_is_answered_only_the_machine_the_node_reads_as_its_maker() {
    /// What a case leaves in the machine's state and of what it declares.
    type Left = fn(&Path, &Path);
    /// Leaves a folder where `file` was, which can't be read as one.
    fn unreadable(file: &Path) {
        let _ = fs::remove_file(file);
        fs::create_dir(file).expect("a folder where the file was");
    }
    let cases: [(&str, Keeps, &str, Left, &str); 7] = [
        (
            "a room beside it that its end says made it",
            Keeps::AsAWorker,
            BESIDE,
            |_, _| {},
            "names \"tern\"",
        ),
        (
            "a record naming another",
            Keeps::AsAWorker,
            MAKER,
            |state, _| fs::write(state.join("made-by"), "osprey").expect("another's name"),
            "names \"osprey\"",
        ),
        (
            "a record it can't read",
            Keeps::AsAWorker,
            MAKER,
            |state, _| unreadable(&state.join("made-by")),
            "couldn't be read",
        ),
        (
            "a record kept on an end's first word",
            Keeps::AsAWorker,
            MAKER,
            |state, _| fs::write(state.join("said-made-by"), MAKER).expect("the mark"),
            "kept on the first word of an end",
        ),
        (
            "no declaration",
            Keeps::AsAWorker,
            MAKER,
            |_, declared| fs::remove_file(declared).expect("its declaration is gone"),
            "wasn't read as a worker's",
        ),
        (
            "a declaration it can't read",
            Keeps::AsAWorker,
            MAKER,
            |_, declared| unreadable(declared),
            "wasn't read as a worker's",
        ),
        (
            "the person's own machine, its declaration gone",
            Keeps::AsNoWorker,
            MAKER,
            |_, declared| fs::remove_file(declared).expect("its declaration is gone"),
            "wasn't read as a worker's",
        ),
    ];
    for (what, keeps, from, leave, why) in cases {
        for attended in [false, true] {
            let dir = tempfile::tempdir().expect("a temporary folder");
            let (mut link, _) = a_machine(dir.path(), keeps, attended);
            reads(&mut link, dir.path(), "true", &found());
            leave(&dir.path().join("state"), &link.declared);
            let before = crate::lines::said().len();
            let refused = recalled_for(&link, (from, true, true), json!([seeks("s-a")])).await;
            assert_eq!(
                refused,
                Err(ONLY_ITS_MAKER.to_owned()),
                "{what}, attended {attended}: refused in the one fixed line"
            );
            assert!(
                !dir.path().join("asked").exists(),
                "{what}, attended {attended}: and no reader heard of it"
            );
            let said = crate::lines::said();
            assert!(
                said[before..].iter().any(|line| line.contains(why)),
                "{what}, attended {attended}: the log says what the node read: {:?}",
                &said[before..]
            );
        }
    }
}

// Joel, 9 December 2026: «protect against thundering herds». A
// machine's maker asks one recall at a time; whatever else says the
// maker's words asks as many as it likes, and each runs a reader
// over every log it names. Four are read at once and a fifth is
// refused at once, never queued behind them.
#[tokio::test]
async fn a_machine_reads_four_recalls_asked_over_links_at_once_and_refuses_a_fifth() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut link, _) = a_machine(dir.path(), Keeps::AsAWorker, false);
    let (marks, go) = (dir.path().join("marks"), dir.path().join("go"));
    fs::create_dir(&marks).expect("a folder for each reader's mark");
    let waits = format!(
        "touch '{}'/$$; while [ ! -e '{}' ]; do sleep 0.05; done",
        marks.display(),
        go.display()
    );
    reads(&mut link, dir.path(), &waits, &found());
    let asks = || {
        let link = link.clone();
        tokio::spawn(async move {
            recalled_for(&link, (MAKER, true, true), json!([seeks("s-a")])).await
        })
    };
    let reading = [asks(), asks(), asks(), asks()];
    let begun = || fs::read_dir(&marks).map_or(0, Iterator::count);
    let waited = tokio::time::Instant::now();
    while begun() < 4 && !reading.iter().all(tokio::task::JoinHandle::is_finished) {
        assert!(waited.elapsed() < PATIENCE, "four readers begin in time");
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    assert_eq!(begun(), 4, "four recalls are read at once");
    let fifth = recalled_for(&link, (MAKER, true, true), json!([seeks("s-a")])).await;
    assert_eq!(
        fifth,
        Err(BUSY.to_owned()),
        "a fifth is refused in a fixed line"
    );
    assert_eq!(begun(), 4, "and runs no reader");
    fs::write(&go, "").expect("the readers are let answer");
    for one in reading {
        let answered = one.await.expect("its ask ended");
        assert_eq!(
            answered.map(|answered| answered["recalled"][0]["id"].clone()),
            Ok(json!("s-a")),
            "each of the four is answered"
        );
    }
    let next = recalled_for(&link, (MAKER, true, true), json!([seeks("s-a")])).await;
    assert!(
        next.is_ok(),
        "and once they ended the next is read: {next:?}"
    );
}

#[tokio::test]
async fn a_recall_over_a_link_is_held_to_what_one_ask_may_hold_and_to_this_machines_reader() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut link, _) = a_machine(dir.path(), Keeps::AsAWorker, false);
    // An agents' machine given no reader answers each session unread, as it
    // answers the person's own recall.
    let unread = recalled_for(&link, (MAKER, true, true), json!([seeks("s-a")])).await;
    assert_eq!(
        unread,
        Ok(json!({
            "recalled": [], "unread": ["s-a"], "unread_why": {"s-a": "no reader here"},
        })),
        "a room given no reader says so of each session"
    );
    reads(&mut link, dir.path(), "true", &found());
    let none = recalled_for(&link, (MAKER, true, true), json!([])).await;
    assert_eq!(
        none,
        Err("a recall names no session".to_owned()),
        "an ask past what one may hold is refused as the person's own is"
    );
    let twice = recalled_for(
        &link,
        (MAKER, true, true),
        json!([seeks("s-a"), seeks("s-a")]),
    );
    assert_eq!(
        twice.await,
        Err("a recall names s-a twice".to_owned()),
        "saying which"
    );
    assert!(
        !dir.path().join("asked").exists(),
        "and no reader heard of either"
    );
}

/// The line an ask is refused by where its process isn't known to
/// be the one that connected.
const TAKEN: &str = "the process that asked can't be told from one that took its number since";

// A reading of 10 December 2026: where a person works, a node
// answered a recall said to be its maker's to whatever process held
// the asker's number as the answer began. The person's own recall is
// held to the process that connected, since a process's number is
// taken again once it ends; this one wasn't, so a process that took
// a link's end's number could be answered what sessions wrote. The
// first ask is the control: the same room answers the same words
// while the asker is still the process that connected.
#[tokio::test]
async fn a_recall_over_a_link_is_held_to_the_process_that_asked_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut link, _) = a_machine(dir.path(), Keeps::AsAWorker, true);
    reads(&mut link, dir.path(), "true", &found());
    let sessions = || json!([seeks("s-a")]);
    let control = recalled_for(&link, (MAKER, true, true), sessions()).await;
    assert!(
        control.is_ok(),
        "the control: the process that connected is answered: {control:?}"
    );
    fs::remove_file(dir.path().join("asked")).expect("the control's ask is cleared");
    // The number its end connected by is another process's by now.
    link.client_started = Some(311);
    assert_eq!(
        recalled_for(&link, (MAKER, true, true), sessions()).await,
        Err(TAKEN.to_owned()),
        "a process that took the asker's number is answered nothing"
    );
    // When its end began wasn't read as its connection was taken up.
    link.client_started = None;
    assert_eq!(
        recalled_for(&link, (MAKER, true, true), sessions()).await,
        Err(START_UNREAD.to_owned()),
        "nor is one the node can't tell from such a process"
    );
    assert!(
        !dir.path().join("asked").exists(),
        "and no reader heard of either"
    );
}
