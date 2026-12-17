//! What a telling of a presence costs the node, by what it moved. A
//! session writes its presence as its step, its footer and what it
//! has used move, and each write was judged as any other: every hold
//! listed, twice, the book of starts read and each row weighed. A
//! telling that moves only words a session says for a viewer is
//! passed on to whoever watches and judges nothing, and a judgement
//! lists what is held once, and not at all while the folder of
//! holds stands as the last listing found it. Of those words only a
//! session's own cell reads any, so one moved makes that cell's
//! record again and no model of every cell and network.

use super::moved_alone::{held_as, judged_again};
use super::said_held::holds;
use super::told_lost::started;
use super::*;

/// When each presence here says it was written.
const AT: &str = "2026-12-16T04:00:00Z";

/// When a presence written again here says it was.
const LATER: &str = "2026-12-16T04:00:05Z";

/// The words a session says for a viewer alone, each with something
/// said in it.
fn for_a_viewer() -> [(&'static str, Value); 6] {
    [
        ("step", json!("reading")),
        ("stepDetail", json!({"kind": "tool", "name": "read"})),
        ("footer", json!({"parts": ["a branch", "a cost"]})),
        ("usage", json!({"turns": {"today": 3}})),
        ("strip", json!({"now": {"text": "rows the skiff"}})),
        ("at", json!("2026-12-16T04:00:05Z")),
    ]
}

/// What skiff's session `id` says: addressed `address`, the process
/// `pid`.
fn says(id: &str, address: &str, pid: u32) -> Value {
    json!({"session": id, "addresses": [address], "groups": [], "busy": false,
           "state": "listening", "title": "Rowing", "at": AT, "owner": {"pid": pid}})
}

/// What skiff's second session says, with `word` said as `said`.
fn second(word: &str, said: &Value) -> Value {
    let mut body = says("s-2", "OAR002", 7002);
    body[word] = said.clone();
    body
}

/// Skiff's node over `dir`, three sessions of its own in `store`
/// judged once: `s-1` to `s-3`, the second held as `h-2`.
fn judged(dir: &Path, store: &Memory) -> Shared<Memory> {
    holds(dir, "h-2", 7002, &["pi"]);
    sessions_judged(dir, store)
}

/// As [`judged`], over a folder of holds long unmoved: the record
/// of `h-2` says its count of joins, as a holder of today writes
/// one, and the folder and all in it say they were last written an
/// hour ago.
fn judged_long_held(dir: &Path, store: &Memory) -> Shared<Memory> {
    holds(dir, "h-2", 7002, &["pi"]);
    let record = dir.join("held").join("h-2.json");
    let said = fs::read(&record).expect("its record reads");
    let mut says: Value = serde_json::from_slice(&said).expect("a record");
    says["joined"] = json!(0);
    fs::write(&record, says.to_string()).expect("its record is written");
    crate::stand_in::stood_an_hour(&dir.join("held"));
    sessions_judged(dir, store)
}

/// Skiff's node over `dir`, three sessions of its own in `store`
/// judged once, with what `dir` holds.
fn sessions_judged(dir: &Path, store: &Memory) -> Shared<Memory> {
    store.start_here("s-1", says("s-1", "OAR001", 7001), true);
    store.start_here("s-2", says("s-2", "OAR002", 7002), true);
    store.start_here("s-3", says("s-3", "OAR003", 7003), true);
    started(dir, store)
}

/// How many times `skiff`'s holds have been listed.
fn listed(skiff: &Shared<Memory>) -> usize {
    hold::counted::listings(&skiff.held)
}

/// Waits until no pass over `skiff`'s sessions runs.
async fn settled(skiff: &Shared<Memory>) {
    let ended = async {
        while skiff.judging.asked().running {
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
    };
    let waited = tokio::time::timeout(PATIENCE, ended).await;
    waited.expect("the pass over the sessions ends");
}

/// Tells `skiff` a presence moved, as its store does, and waits out
/// what that begins: how many times its holds were listed for it.
async fn told(skiff: &Shared<Memory>) -> usize {
    let before = listed(skiff);
    skiff.changed(Change::Presence);
    settled(skiff).await;
    listed(skiff) - before
}

// A judgement reads what is held for its sessions and to say whether
// the machine is at work, and one listing of the holds serves both.
#[tokio::test]
async fn a_judgement_lists_what_is_held_once() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let skiff = judged(dir.path(), &store);
    let before = listed(&skiff);

    let judging = skiff.judge_sessions_apart();
    let judging = judging.expect("none was being judged");
    judging.await.expect("the judging runs to its end");

    assert_eq!(listed(&skiff) - before, 1, "one listing serves the pass");
}

// At rest nothing is taken or let go between one judgement and the
// next, and a node judges more than once a second: each judgement
// listed what is held, every record opened, to find what the one
// before it found. A folder of holds that stands as it was listed
// is listed by no judgement again, and each session's hold is found
// as it was.
#[tokio::test]
async fn a_judgement_lists_no_hold_again_while_the_folder_of_holds_stands() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let skiff = judged_long_held(dir.path(), &store);
    let begun = || {
        skiff
            .judgements
            .begun
            .load(std::sync::atomic::Ordering::SeqCst)
    };
    let numbered = begun();

    store.start_here("s-2", second("title", &json!("Bailing")), true);
    assert_eq!(told(&skiff).await, 0, "a title moved lists no hold again");

    assert_eq!(begun(), numbered + 1, "though it judges whole");
    let judged = held_as(&skiff, "s-2");
    let title = &judged.presence["title"];
    assert_eq!(*title, json!("Bailing"), "its title is held as said");
    assert_eq!(judged.held.as_deref(), Some("h-2"), "and its hold is found");
}

// Most tellings of a busy node move only what a session says for a
// viewer. Each such word alone lists nothing held, reaches whoever
// watches, and leaves the session as a whole judgement would make
// it.
#[tokio::test]
async fn a_telling_of_words_for_a_viewer_alone_lists_nothing_held_and_passes_them_on() {
    for (word, said) in for_a_viewer() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let store = Memory::default();
        let skiff = judged(dir.path(), &store);
        let (_, mut watched) = skiff.watch(None, 0);
        while watched.try_recv().is_ok() {}

        store.start_here("s-2", second(word, &said), true);
        assert_eq!(told(&skiff).await, 0, "`{word}` alone lists no hold");

        let passed = held_as(&skiff, "s-2");
        assert_eq!(passed.presence[word], said, "`{word}` is held as said");
        let sent = watched.try_recv();
        let Ok(Event::SessionChanged { session }) = sent else {
            panic!("`{word}` reaches whoever watches: {sent:?}");
        };
        assert_eq!(*session, passed, "`{word}` is sent as it is held");
        skiff.read_sessions();
        let whole = held_as(&skiff, "s-2");
        assert_eq!(passed, whole, "`{word}` as a whole judgement makes it");
    }
}

// What a judgement found of the hold a session stands in is kept
// through the words passed on: the hold is not looked for again, and
// the session is not told as held by none.
#[tokio::test]
async fn words_passed_on_keep_the_hold_the_last_judgement_found() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let skiff = judged(dir.path(), &store);
    let held = held_as(&skiff, "s-2").held;
    assert_eq!(held.as_deref(), Some("h-2"), "the judgement found its hold");

    store.start_here("s-2", second("step", &json!("bailing")), true);
    assert_eq!(told(&skiff).await, 0, "a step alone lists no hold");

    let passed = held_as(&skiff, "s-2");
    assert_eq!(
        passed.step.as_deref(),
        Some("bailing"),
        "its step is passed on"
    );
    assert_eq!(passed.held.as_deref(), Some("h-2"), "and its hold is kept");
}

// The words passed on are kept as the presence says them, so the
// judgement after them makes no session again of a presence that
// moved nothing since.
#[tokio::test]
async fn a_judgement_after_words_passed_on_makes_no_session_again() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let skiff = judged(dir.path(), &store);

    store.start_here("s-2", second("step", &json!("reading")), true);
    assert_eq!(told(&skiff).await, 0, "a step alone lists no hold");

    let (made, _) = judged_again(&skiff);
    assert_eq!(made, 0, "what was passed on is kept as it was said");
}

// A session another machine runs says its words through a link, and
// they are passed on as this machine's own are.
#[tokio::test]
async fn the_words_of_a_session_on_another_machine_are_passed_on_too() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let far = |step: &str| {
        let mut body = says("f-1", "TERN01", 9001);
        body["step"] = json!(step);
        body
    };
    store.start_elsewhere("f-1", "tern", far("reading"));
    let skiff = judged(dir.path(), &store);

    store.start_elsewhere("f-1", "tern", far("writing"));
    assert_eq!(told(&skiff).await, 0, "a far step alone lists no hold");

    let passed = held_as(&skiff, "f-1");
    assert_eq!(
        passed.step.as_deref(),
        Some("writing"),
        "its step is passed on"
    );
    assert_eq!(passed.machine, "tern", "as the far machine's session");
}

// A word a judgement reads may move what it makes of the session,
// so a telling that moves one judges whole, as before.
#[tokio::test]
async fn a_telling_that_moves_another_word_judges_whole() {
    let others = [
        ("title", json!("Bailing")),
        ("busy", json!(true)),
        ("state", json!("parked")),
        ("quest", json!("QEST-20261216-SKIFF1")),
        ("since", json!("2026-12-16T04:00:05Z")),
    ];
    for (word, said) in others {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let store = Memory::default();
        let skiff = judged(dir.path(), &store);

        store.start_here("s-2", second(word, &said), true);
        assert_eq!(told(&skiff).await, 1, "`{word}` moved judges whole");

        let judged = held_as(&skiff, "s-2");
        assert_eq!(judged.presence[word], said, "`{word}` is held as said");
    }
}

/// How many judgements of `skiff`'s sessions have begun.
fn numbered(skiff: &Shared<Memory>) -> u64 {
    let begun = &skiff.judgements.begun;
    begun.load(std::sync::atomic::Ordering::SeqCst)
}

/// Words a session says that no judgement reads, each with
/// something said in it: what its machine carries, when it last
/// changed a file, the jobs it waits on and the trees it works in,
/// as a harness of today says them, and a word none says yet.
fn read_by_no_judgement() -> [(&'static str, Value); 5] {
    [
        ("load", json!({"one": 0.4, "cores": 8})),
        ("changed", json!(LATER)),
        ("waits", json!([{"on": "a job"}])),
        ("trees", json!([{"path": "/home/jsama/oars"}])),
        ("said_by_no_harness_yet", json!(true)),
    ]
}

// A judgement makes a session of the words it reads and of no
// other, so a word it doesn't read moves nothing it makes. A laptop
// at rest was told 87 presences in a minute that moved such a word,
// its machine's load most of all, and judged whole for each. One
// that moves only such a word begins no judgement: it is passed on
// as a word for a viewer is, and a word a harness comes to say
// costs nothing until a judgement reads it.
#[tokio::test]
async fn a_telling_of_a_word_no_judgement_reads_begins_none_and_passes_it_on() {
    for (word, said) in read_by_no_judgement() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let store = Memory::default();
        let skiff = judged(dir.path(), &store);
        let (_, mut watched) = skiff.watch(None, 0);
        while watched.try_recv().is_ok() {}
        let before = numbered(&skiff);

        store.start_here("s-2", second(word, &said), true);
        assert_eq!(told(&skiff).await, 0, "`{word}` alone lists no hold");
        assert_eq!(numbered(&skiff), before, "`{word}` begins no judgement");

        let passed = held_as(&skiff, "s-2");
        assert_eq!(passed.presence[word], said, "`{word}` is held as said");
        let sent = watched.try_recv();
        let Ok(Event::SessionChanged { session }) = sent else {
            panic!("`{word}` reaches whoever watches: {sent:?}");
        };
        assert_eq!(*session, passed, "`{word}` is sent as it is held");
        skiff.read_sessions();
        let whole = held_as(&skiff, "s-2");
        assert_eq!(passed, whole, "`{word}` as a whole judgement makes it");
    }
}

/// The words a judgement reads of a session here beside its title,
/// whether it is at work, its state, its quest and since when,
/// each said otherwise than [`says`] says it.
fn read_by_a_judgement() -> [(&'static str, Value); 16] {
    [
        ("addresses", json!(["OAR002", "OAR009"])),
        ("groups", json!(["rowers"])),
        ("worksOn", json!("the oars")),
        ("ended", json!(LATER)),
        ("orchestratedBy", json!("OAR001")),
        ("owns", json!(["QEST-20261216-SKIFF1"])),
        (
            "wants",
            json!({"kind": "question", "since": LATER, "said": "which?"}),
        ),
        ("landings", json!([{"at": LATER, "title": "An oar mended"}])),
        ("doing", json!({"next": "bail"})),
        ("events", json!([{"at": LATER, "kind": "merge"}])),
        ("terminal", json!({"driverId": "kitty", "value": "7"})),
        ("hosted", json!({"host": "work", "conversation": "c-2"})),
        ("mission", json!({"standing": "lead"})),
        ("owner", json!({"pid": 7009})),
        ("wake", json!("/run/held/h-9.wake")),
        ("fence", json!("strict")),
    ]
}

// Each word a judgement reads of a session moves what it makes of
// it, or which hold it finds of it: one moved alone judges whole.
#[tokio::test]
async fn a_telling_that_moves_a_word_a_judgement_reads_judges_whole() {
    for (word, said) in read_by_a_judgement() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let store = Memory::default();
        let skiff = judged(dir.path(), &store);
        let before = numbered(&skiff);

        store.start_here("s-2", second(word, &said), true);
        told(&skiff).await;

        assert_eq!(numbered(&skiff), before + 1, "`{word}` judges whole");
    }
}

// What a link writes into the presence of a session on another
// machine, of its hold, its starter, the terminals joined to it,
// the holds it stood in before and its return, is read as that
// machine's word of it: one moved alone judges whole.
#[tokio::test]
async fn a_telling_that_moves_a_word_a_link_wrote_judges_whole() {
    let written = [
        ("heldAs", json!("h-7")),
        ("startedByAs", json!("OAR001")),
        ("joinedAs", json!({"joined": 1})),
        ("heldBeforeAs", json!(["h-5"])),
        ("returningAs", json!({"state": "returning"})),
    ];
    for (word, said) in written {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let store = Memory::default();
        let mut far = says("f-1", "TERN01", 9001);
        far["heldAs"] = json!("h-6");
        store.start_elsewhere("f-1", "tern", far.clone());
        let skiff = judged(dir.path(), &store);
        let before = numbered(&skiff);

        far[word] = said;
        store.start_elsewhere("f-1", "tern", far);
        told(&skiff).await;

        assert_eq!(numbered(&skiff), before + 1, "`{word}` judges whole");
    }
}

// A session that comes, and one whose process ended though its
// presence moved only a word for a viewer, are judged whole. The
// one that comes is another machine's: one come here has its line
// kept too, which lists the holds for itself.
#[tokio::test]
async fn a_session_come_or_ended_judges_whole() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let skiff = judged(dir.path(), &store);

    store.start_elsewhere("f-4", "tern", says("f-4", "TERN04", 9004));
    assert_eq!(told(&skiff).await, 1, "one more session judges whole");
    assert_eq!(held_as(&skiff, "f-4").address, "TERN04", "and is held");

    store.start_here("s-2", second("step", &json!("ending")), false);
    assert_eq!(told(&skiff).await, 1, "one that ended judges whole");
    let ended = held_as(&skiff, "s-2").state;
    assert_eq!(ended, SessionState::Ended, "and is held as ended");
}

// A session whose presence is gone is passed on by no words: the
// telling of its going judges whole, and it is held no more.
#[tokio::test]
async fn a_session_gone_judges_whole() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let skiff = judged(dir.path(), &store);
    store.start_elsewhere("f-4", "tern", says("f-4", "TERN04", 9004));
    assert_eq!(told(&skiff).await, 1, "one more session judges whole");

    let gone = Store::remove_presence(&store, "f-4", "tern");
    gone.expect("its presence goes");
    assert_eq!(told(&skiff).await, 1, "one session fewer judges whole");
    let sessions = skiff.lock().state.sessions();
    let mut left: Vec<&str> = sessions.iter().map(|one| one.id.as_str()).collect();
    left.sort_unstable();
    assert_eq!(left, ["s-1", "s-2", "s-3"], "the one gone is held no more");
}

// Where a session runs is no word it says for a viewer: one that
// stands on another machine now, every word of it unmoved, is judged
// whole.
#[tokio::test]
async fn a_session_that_runs_elsewhere_now_judges_whole() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let skiff = judged(dir.path(), &store);
    store.start_elsewhere("f-4", "tern", says("f-4", "TERN04", 9004));
    assert_eq!(told(&skiff).await, 1, "one more session judges whole");

    store.start_elsewhere("f-4", "heron", says("f-4", "TERN04", 9004));
    assert_eq!(told(&skiff).await, 1, "one moved judges whole");
    let runs_on = held_as(&skiff, "f-4").machine;
    assert_eq!(runs_on, "heron", "and is held where it runs now");
}

// A word for a viewer that no longer reads as one leaves no session
// to pass words on to: the presence is judged whole, and no session
// is made of it.
#[tokio::test]
async fn a_word_for_a_viewer_that_reads_as_no_session_judges_whole() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let skiff = judged(dir.path(), &store);

    store.start_here("s-2", second("step", &json!(7)), true);
    assert_eq!(
        told(&skiff).await,
        1,
        "a step that is no words judges whole"
    );
    let sessions = skiff.lock().state.sessions();
    let held: Vec<&str> = sessions.iter().map(|one| one.id.as_str()).collect();
    assert!(!held.contains(&"s-2"), "no session is made of it: {held:?}");
}

// Until a judgement has set the sessions nothing is kept to pass
// words on from, so a telling judges whole, though the store holds
// no presence at all.
#[tokio::test]
async fn a_telling_before_any_judgement_judges_whole() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let processes = Processes::Folder("/nowhere/proc".into()).unattended();
    let mut skiff = holding_skiff(dir.path(), Memory::default(), None, processes);
    skiff.held = dir.path().join("held");

    assert_eq!(told(&skiff).await, 1, "nothing judged yet judges whole");
}

// An ask that waits for a judgement begun after it weighs who may
// reopen what by it. Words passed on are no judgement: they take no
// number, and the ask is answered by a whole one.
#[tokio::test]
async fn words_passed_on_take_no_number_and_an_ask_waits_for_a_whole_judgement() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let skiff = judged(dir.path(), &store);
    let begun = || {
        skiff
            .judgements
            .begun
            .load(std::sync::atomic::Ordering::SeqCst)
    };
    let ended = || *skiff.judgements.ended.borrow();
    let (numbered, answered) = (begun(), ended());

    store.start_here("s-2", second("step", &json!("reading")), true);
    assert_eq!(told(&skiff).await, 0, "a step alone lists no hold");
    assert_eq!(begun(), numbered, "and takes no judgement's number");
    assert_eq!(ended(), answered, "nor says one ended to an ask");

    store.start_here("s-2", second("step", &json!("writing")), true);
    let before = listed(&skiff);
    assert!(skiff.judged_anew(PATIENCE).await, "the ask is answered");
    settled(&skiff).await;
    assert_eq!(begun(), numbered + 1, "by a judgement with a number");
    assert_eq!(listed(&skiff) - before, 1, "that listed what is held");
}

// A telling that comes while a judgement reads is taken after it, as
// one pass more, and that pass lists no hold where only words for a
// viewer moved.
#[tokio::test]
async fn a_telling_while_a_judgement_runs_lists_no_hold_again() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let skiff = judged(dir.path(), &store);
    let before = listed(&skiff);
    let (begin, begins) = std::sync::mpsc::channel();
    let reads = store.hold_presences(begin);
    let judging = skiff.judge_sessions_apart();
    let judging = judging.expect("none was being judged");
    let _begins = begun(begins).await.expect("the judgement reads");

    store.start_here("s-2", second("step", &json!("reading")), true);
    skiff.changed(Change::Presence);
    drop(reads);
    judging.await.expect("the judging runs to its end");

    assert_eq!(listed(&skiff) - before, 1, "the judgement alone listed");
    let step = held_as(&skiff, "s-2").step;
    assert_eq!(
        step.as_deref(),
        Some("reading"),
        "and the step is passed on"
    );
}

/// The words only a session's own cell reads: each as a presence
/// says it, where the cell's record says it, and what it says there.
fn for_its_cell() -> [(&'static str, Value, &'static str, Value); 3] {
    let footer = json!({"drawn": false, "right": [],
                        "left": [{"text": "a branch", "rank": 2}]});
    let usage = json!({"turns": {"today": 3}});
    [
        ("step", json!("reading"), "/doing", json!("reading")),
        ("footer", footer, "/footer/left/0/text", json!("a branch")),
        ("usage", usage, "/usage/turns_today", json!(3)),
    ]
}

/// The cells' and the networks' records `skiff` holds, asked for
/// until one making stands for both kinds.
fn made_for_both(
    skiff: &Shared<Memory>,
) -> (
    BTreeMap<String, daemon::Record>,
    BTreeMap<String, daemon::Record>,
) {
    cells_and_networks(skiff, 0);
    let (cells, networks, _) = cells_and_networks(skiff, 0);
    (cells, networks)
}

// A session says its step, its footer and what it has used many
// times a minute, and of all the node makes only that session's own
// cell reads them. Each said alone makes no model again: its cell
// says it, heard when its session said it, and every other record
// is the one it was.
#[tokio::test]
async fn a_word_only_its_own_cell_reads_makes_no_model_again() {
    let mut models = Vec::new();
    for (word, said, at, read) in for_its_cell() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let store = Memory::default();
        let skiff = judged(dir.path(), &store);
        let (cells, networks) = made_for_both(&skiff);
        let before = MODELS_MADE.get();

        let mut again = second(word, &said);
        again["at"] = json!(LATER);
        store.start_here("s-2", again, true);
        assert_eq!(told(&skiff).await, 0, "`{word}` alone lists no hold");

        let (moved, now, made) = cells_and_networks(&skiff, before);
        models.push((word, made));
        let cell = moved["cell:OAR002"].value();
        let says = cell.pointer(at);
        assert_eq!(says, Some(&read), "its cell says `{word}`: {cell}");
        let heard = moved["cell:OAR002"].heard();
        assert_eq!(heard, millis_at(LATER), "heard when it said `{word}`");
        for other in ["cell:OAR001", "cell:OAR003"] {
            assert_eq!(moved[other], cells[other], "`{word}` moves no other cell");
        }
        assert_eq!(now, networks, "`{word}` moves no network");
    }
    let none = [("step", 0), ("footer", 0), ("usage", 0)];
    assert_eq!(models, none, "each alone makes no model again");
}

// Two sessions that each say such a word between one ask and the
// next make no model either, and each cell says its own.
#[tokio::test]
async fn words_two_cells_read_each_its_own_make_no_model_again() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let skiff = judged(dir.path(), &store);
    let (cells, networks) = made_for_both(&skiff);
    let before = MODELS_MADE.get();

    store.start_here("s-2", second("step", &json!("reading")), true);
    assert_eq!(told(&skiff).await, 0, "a step alone lists no hold");
    let mut third = says("s-3", "OAR003", 7003);
    third["usage"] = json!({"turns": {"today": 3}});
    store.start_here("s-3", third, true);
    assert_eq!(told(&skiff).await, 0, "what it used alone lists no hold");

    let (moved, now, made) = cells_and_networks(&skiff, before);
    let (second, third) = (moved["cell:OAR002"].value(), moved["cell:OAR003"].value());
    assert_eq!(
        second["doing"],
        json!("reading"),
        "the one its step: {second}"
    );
    let turns = third.pointer("/usage/turns_today");
    assert_eq!(turns, Some(&json!(3)), "the other what it used: {third}");
    assert_eq!(
        moved["cell:OAR001"], cells["cell:OAR001"],
        "the third as it was"
    );
    assert_eq!(now, networks, "and no network moves");
    assert_eq!(made, 0, "neither makes a model again");
}

// A word a session says no more is taken from its cell as it was
// put there, and that makes no model either.
#[tokio::test]
async fn a_word_its_cell_read_that_is_said_no_more_is_taken_from_the_cell() {
    let mut models = Vec::new();
    for (word, said, at, _) in for_its_cell() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let store = Memory::default();
        let skiff = judged(dir.path(), &store);
        store.start_here("s-2", second(word, &said), true);
        assert_eq!(told(&skiff).await, 0, "`{word}` alone lists no hold");
        let (_, networks) = made_for_both(&skiff);
        let before = MODELS_MADE.get();

        store.start_here("s-2", says("s-2", "OAR002", 7002), true);
        assert_eq!(told(&skiff).await, 0, "`{word}` taken back lists no hold");

        let (moved, now, made) = cells_and_networks(&skiff, before);
        models.push((word, made));
        let cell = moved["cell:OAR002"].value();
        assert_eq!(cell.pointer(at), None, "its cell says no `{word}`: {cell}");
        assert_eq!(now, networks, "`{word}` taken back moves no network");
    }
    let none = [("step", 0), ("footer", 0), ("usage", 0)];
    assert_eq!(models, none, "each taken back makes no model again");
}

// Two sessions that go by one address make one cell's record
// between them, so a word one of them says makes the model again,
// as it always did.
#[tokio::test]
async fn a_word_of_a_session_that_shares_its_address_makes_the_model_again() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    store.start_here("s-4", says("s-4", "OAR002", 7004), true);
    let skiff = judged(dir.path(), &store);
    made_for_both(&skiff);
    let before = MODELS_MADE.get();

    store.start_here("s-2", second("step", &json!("reading")), true);
    assert_eq!(told(&skiff).await, 0, "a step alone lists no hold");

    let (_, _, made) = cells_and_networks(&skiff, before);
    assert_eq!(made, 1, "one making, as two sessions make that cell");
}

// A word the networks read, said with one only its cell reads, makes
// the model again as it always did.
#[tokio::test]
async fn a_word_the_networks_read_said_beside_makes_the_model_again() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let skiff = judged(dir.path(), &store);
    made_for_both(&skiff);
    let before = MODELS_MADE.get();

    let mut said = second("step", &json!("reading"));
    said["title"] = json!("Bailing");
    store.start_here("s-2", said, true);
    assert_eq!(told(&skiff).await, 1, "a title moved judges whole");

    let (moved, _, made) = cells_and_networks(&skiff, before);
    assert_eq!(made, 1, "one making, as a title names its networks");
    let cell = moved["cell:OAR002"].value();
    assert_eq!(
        cell["title"],
        json!("Bailing"),
        "its cell is titled so: {cell}"
    );
    assert_eq!(cell["doing"], json!("reading"), "and says its step: {cell}");
}

// A cell said again of a word of its own holds a record no model
// wrote. A model made after it for another session's word is made
// of that session as the last model read it, where it has taken
// its word back by then, and its cell says what it says now, never
// the word its record was said again with.
#[tokio::test]
async fn a_word_taken_back_as_another_session_moves_is_in_no_cell_the_model_makes() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let skiff = judged(dir.path(), &store);
    made_for_both(&skiff);
    let before = MODELS_MADE.get();

    store.start_here("s-2", second("step", &json!("reading")), true);
    assert_eq!(told(&skiff).await, 0, "a step alone lists no hold");
    let (moved, _, made) = cells_and_networks(&skiff, before);
    let cell = moved["cell:OAR002"].value();
    assert_eq!(
        (made, &cell["doing"]),
        (0, &json!("reading")),
        "its cell is said again with its step, and no model made: {cell}"
    );

    store.start_here("s-2", says("s-2", "OAR002", 7002), true);
    let mut third = says("s-3", "OAR003", 7003);
    third["title"] = json!("Bailing");
    store.start_here("s-3", third, true);
    assert_eq!(told(&skiff).await, 1, "a title moved judges whole");

    let (moved, _, made) = cells_and_networks(&skiff, before);
    assert_eq!(made, 1, "one making, as a title names its networks");
    let cell = moved["cell:OAR002"].value();
    assert_eq!(cell.get("doing"), None, "its cell says no step: {cell}");
    let title = &moved["cell:OAR003"].value()["title"];
    assert_eq!(title, &json!("Bailing"), "and the other is titled anew");
}
