//! The marks a node keeps through its own start: a node begun again
//! over the same state answers of each mark laid before as the node
//! that laid it would have. A line's mark is answered whole, a
//! steer's once across both, a start's to the session it was first
//! answered to and to no second; a spending that can't be written
//! answers nothing and spends nothing; and a start refused by the
//! node begun again takes back no mark the one before it kept.
//!
//! A node begins again several times a day, each time a newer build
//! is laid, and a line the person types is their word for an act: a
//! mark kept in memory alone stood about an hour.

use super::super::carried::ends_link;
use super::super::carries_itself::skiff_worker_machine;
use super::at_a_worker::{SESSION as WORKERS, asked_alone, asked_present, present_then, typed_now};
use super::started::was_started;
use super::started::{SESSION, WHARFS, begun, its_pi, sprout_saying, sprouted, wharfs_pi};
use super::steered::{PI, delivered, skiff_listening, told, was_steered};
use super::*;

/// The file a node of skiff's realm keeps its marks in, where its
/// state is kept under `dir`.
fn file_under(dir: &Path) -> PathBuf {
    dir.join("marks-work.json")
}

/// `node` as it stands once its process has ended and one has begun
/// again over the same state: nothing of the marks it held in
/// memory, and what a node reads of them as it starts, beside the
/// carries `node` keeps.
fn begun_again(node: &Shared<Memory>) -> Shared<Memory> {
    let given = Given {
        carries: node.carries.clone(),
        ..bare("/nowhere/steer".into(), None)
    };
    let (to_dial, _) = mpsc::unbounded_channel();
    let membership = Realm {
        name: "work".to_owned(),
        machine: "skiff".to_owned(),
    };
    let socket = node.carries.with_file_name("begun-again.sock");
    let (anew, _) = Shared::of(
        Memory::default(),
        (membership.hello(), socket),
        given,
        to_dial,
    );
    let mut again = node.clone();
    again.marks = anew.marks;
    again
}

/// A worker machine's `node` begun again: as [`begun_again`], and
/// with none of the presences the node before it kept, since a
/// session's pi presents itself anew to a node that began.
fn machine_begun_again(node: &Shared<Memory>) -> Shared<Memory> {
    let mut again = begun_again(node);
    again.store = Memory::default();
    again
}

/// `node`, keeping its state under `dir` as a node run from its
/// flags does, where its kit keeps it nowhere.
fn kept_under(mut node: Shared<Memory>, dir: &Path) -> Shared<Memory> {
    node.carries = dir.join("carries.jsonl");
    begun_again(&node)
}

/// Skiff as a worker machine under `dir`, and the same node as the
/// end of its link with kestrel, which made it, asks it.
fn skiff_and_its_makers_end(dir: &Path) -> (Shared<Memory>, Shared<Memory>) {
    let machine = skiff_worker_machine(dir, &Memory::default());
    let own = i32::try_from(std::process::id()).expect("a pid");
    let mut makers = ends_link(&machine, "kestrel");
    (makers.client, makers.client_started) = (Some(own), Some(4242));
    (machine, makers)
}

/// The word that the steer `name`, of the sum `sha`, crossed from
/// kestrel for the worker's session, its line saying it was typed.
fn crossed(name: &str, sha: &str) -> Value {
    json!({"SteerCrossed": {"from": "kestrel", "address": WORKERS.1, "name": name,
                            "sha": sha, "typed": true}})
}

/// The ask of the steer `name`, of the sum `sha`, sent to the
/// worker's session.
fn of_the_steer(name: &str, sha: &str) -> Value {
    json!({"WasSteered": {"address": WORKERS.1, "name": name, "sha": sha}})
}

/// Has no write of the marks' file under `dir` end well, until what
/// is answered is let go: a folder stands where each write makes
/// the file anew.
fn unwritable(dir: &Path) -> PathBuf {
    let laying = dir.join("marks-work.laying");
    fs::create_dir(&laying).expect("a folder stands in the way of the next write");
    laying
}

// A line the person types to a session is their word for an act,
// and the only record of it that a session's own shell can't write
// is the node's mark. A node begun again answers of it as the node
// that marked it did: the same time, session and machine, and what
// only the node knew of the fence and of a terminal joined. Its
// file is the node's account's alone.
#[tokio::test]
async fn a_line_marked_typed_is_answered_by_a_node_begun_again_as_by_the_node_that_marked_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = easing_skiff(&dir.path().join("work.sock"), &["remote"]).await;
    let pi = asked_by(&skiff, P7003, Some(started_at(P7003)));
    let line = json!({"Typed": {"session": "s-harbour", "sha": sum_of(b"make tea"),
                                "at": now_ms()}});
    assert_eq!(said(&pi, &line).await, json!({"Ok": "Typed"}), "taken");
    let marked = said(&skiff, &was_typed("make tea")).await;
    assert!(
        marked.pointer("/Ok/WasTyped/at").is_some_and(Value::is_i64),
        "wanted the line marked by the node that took it: {marked}"
    );
    let again = begun_again(&skiff);
    assert_eq!(
        said(&again, &was_typed("make tea")).await,
        marked,
        "wanted a node begun again to answer the mark whole, as the one before it did"
    );
    let named = json!({"WasTyped": {"sha": sum_of(b"make tea"), "session": "s-harbour"}});
    assert_eq!(
        said(&again, &named).await,
        marked,
        "wanted it answered by its session too"
    );
    assert_eq!(
        said(&again, &was_typed("make coffee")).await,
        none_of("WasTyped"),
        "wanted none of words nobody typed"
    );
    let mode = fs::metadata(file_under(dir.path())).map(|file| file.permissions().mode() & 0o777);
    assert_eq!(
        mode.ok(),
        Some(0o600),
        "wanted the marks kept in a file of the node's account's alone"
    );
}

// A worker machine's node begins again as often, and its sessions'
// lines are said at its worker socket: those marks are kept too,
// and answered to any asker of the node begun again.
#[tokio::test]
async fn a_line_marked_at_a_worker_socket_is_answered_by_a_node_begun_again() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = skiff_worker_machine(dir.path(), &Memory::default());
    let asks = vec![typed_now(WORKERS.0, "make tea"), was_typed("make tea")];
    let answers = asked_present(&machine, asks).await;
    let [taken, marked] = answers.as_slice() else {
        panic!("wanted two answers: {answers:?}");
    };
    assert_eq!(taken, &json!({"Ok": "Typed"}), "wanted its line taken");
    assert!(
        marked.pointer("/Ok/WasTyped/at").is_some_and(Value::is_i64),
        "wanted the line marked by the node that took it: {marked}"
    );
    let again = begun_again(&machine);
    assert_eq!(
        &asked_alone(&again, was_typed("make tea")).await,
        marked,
        "wanted a node begun again to answer the mark whole"
    );
}

// A steer's mark is answered once, so a file copied back under its
// name is vouched no second time. That holds across the node's own
// start both ways: one unanswered is answered by the node
// begun again, with the time the first node marked it at, and then
// by no node begun after, since it was written as spent before it
// was answered.
#[tokio::test]
async fn a_steers_mark_is_answered_once_across_the_node_that_laid_it_and_those_begun_after() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (machine, makers) = skiff_and_its_makers_end(dir.path());
    let sha = sum_of(b"carry on");
    let before = now_ms();
    for name in ["1-a.json", "2-b.json"] {
        let laid = said(&makers, &crossed(name, &sha)).await;
        assert_eq!(laid, json!({"Ok": "SteerCrossed"}), "wanted {name} marked");
    }
    let after = now_ms();
    // The first is answered by the node that laid it.
    let ask = of_the_steer("1-a.json", &sha);
    let answers = asked_present(&machine, vec![ask.clone()]).await;
    assert_eq!(
        answers[0].pointer("/Ok/WasSteered/typed"),
        Some(&json!(true)),
        "wanted the first steer's mark answered by the node that laid it: {answers:?}"
    );
    let again = machine_begun_again(&machine);
    let asks = vec![
        ask.clone(),
        of_the_steer("2-b.json", &sha),
        of_the_steer("2-b.json", &sha),
    ];
    let answers = asked_present(&again, asks).await;
    let [spent, kept, once] = answers.as_slice() else {
        panic!("wanted three answers: {answers:?}");
    };
    assert_eq!(
        spent,
        &none_of("WasSteered"),
        "wanted a mark answered before the node began again answered by none after"
    );
    let at = kept.pointer("/Ok/WasSteered/at").and_then(Value::as_i64);
    let at = at.unwrap_or_else(|| panic!("wanted the second steer's mark kept: {kept}"));
    assert!(
        (before..=after).contains(&at),
        "wanted it to say when the first node marked it, between {before} and {after}: {at}"
    );
    assert_eq!(
        kept,
        &json!({"Ok": {"WasSteered": {"surface": null, "at": at, "typed": true}}}),
        "wanted the mark whole"
    );
    assert_eq!(once, &none_of("WasSteered"), "wanted it told once");
    let after_that = machine_begun_again(&again);
    let answers = asked_present(&after_that, vec![of_the_steer("2-b.json", &sha)]).await;
    assert_eq!(
        answers,
        [none_of("WasSteered")],
        "wanted a mark answered by one node answered by no node begun after it"
    );
}

// A steer the person's login asks at the node's own socket is
// marked as the node writes it into the inbox, and that mark is
// written to the node's file once the steer's file is named in,
// behind the answer its asker waits for. A node begun once it is
// written answers it, once.
#[tokio::test]
async fn a_steer_the_node_delivered_is_answered_once_by_a_node_begun_again() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let skiff = kept_under(skiff_listening(&dir), &dir);
    let words = json!({"text": "carry on", "from": "joel", "typed": true});
    assert_eq!(
        told(&skiff, words).await,
        json!({"Ok": {"Steered": {"machine": "skiff", "surface": "launcher"}}}),
        "wanted the steer told, its surface proved"
    );
    let (name, sha) = delivered(&dir);
    let file = file_under(&dir);
    eventually("wanted the steer's mark written to the node's file", || {
        fs::read_to_string(&file).is_ok_and(|kept| kept.contains(&name))
    })
    .await;
    let again = begun_again(&skiff);
    let pi = asked_by(&again, PI, Some(started_at(PI)));
    let answer = said(&pi, &was_steered(&name, &sha)).await;
    assert_eq!(
        answer.pointer("/Ok/WasSteered/surface"),
        Some(&json!("launcher")),
        "wanted the node begun again to answer the steer's mark: {answer}"
    );
    let after_that = begun_again(&again);
    for node in [&again, &after_that] {
        let pi = asked_by(node, PI, Some(started_at(PI)));
        assert_eq!(
            said(&pi, &was_steered(&name, &sha)).await,
            none_of("WasSteered"),
            "wanted the mark told once, by that node and by one begun after it"
        );
    }
}

// A spent mark is written as spent before the answer that rests on
// it is given. Where that write fails, the answer is none, the log
// says so once however many asks fail, and the mark stands as it
// stood: it is answered, once, when the file can be written again.
#[tokio::test]
async fn a_steers_mark_whose_spending_cant_be_written_is_answered_as_none_and_stands() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (machine, makers) = skiff_and_its_makers_end(dir.path());
    let sha = sum_of(b"carry on");
    let laid = said(&makers, &crossed("1-a.json", &sha)).await;
    assert_eq!(
        laid,
        json!({"Ok": "SteerCrossed"}),
        "wanted the steer marked"
    );
    let ask = of_the_steer("1-a.json", &sha);
    let in_the_way = unwritable(dir.path());
    // One connection asks all four, as the session's pi does.
    let (unwritten, written) = present_then(&machine, move |held, _| {
        let unwritten = [held.ask(&ask), held.ask(&ask)];
        fs::remove_dir(in_the_way).expect("the folder in the way is taken away");
        (unwritten, [held.ask(&ask), held.ask(&ask)])
    })
    .await;
    assert_eq!(
        unwritten,
        [none_of("WasSteered"), none_of("WasSteered")],
        "wanted no answer to rest on a spending that wasn't written"
    );
    assert_eq!(
        crate::lines::said_holding("the person's marks aren't kept in").len(),
        1,
        "wanted the log told once that the marks can't be written"
    );
    let [stood, once] = &written;
    assert_eq!(
        stood.pointer("/Ok/WasSteered/typed"),
        Some(&json!(true)),
        "wanted the mark to stand, and be answered once it can be written as spent: {stood}"
    );
    assert_eq!(once, &none_of("WasSteered"), "wanted it told once");
}

// A pi begins again many times a day and asks anew whether its
// session's first words are a start the person asked: so a start's
// mark is bound to the session it is first answered to, and
// answered to that session again, by the node that laid it and by
// one begun after; and a second session handed the same first
// words is told nothing by either.
#[tokio::test]
async fn a_starts_mark_is_answered_again_to_its_session_by_a_node_begun_again_and_to_no_second() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let skiff = kept_under(skiff_listening(&dir), &dir);
    let (sha, _held) = begun(&skiff, &dir, json!({"surface": "launcher"})).await;
    let first = said(&its_pi(&skiff), &was_started(SESSION, &sha)).await;
    assert_eq!(
        first.pointer("/Ok/WasStarted/surface"),
        Some(&json!("launcher")),
        "wanted the start's mark answered to the first session that asks: {first}"
    );
    let wharfs = wharfs_pi(&skiff, &dir);
    let again = begun_again(&skiff);
    for (node, of) in [
        (&skiff, "the node that laid it"),
        (&again, "a node begun again"),
    ] {
        assert_eq!(
            said(&its_pi(node), &was_started(SESSION, &sha)).await,
            first,
            "wanted its session answered the same mark again by {of}"
        );
        let wharfs = asked_by(node, WHARFS.1, wharfs.client_started);
        assert_eq!(
            said(&wharfs, &was_started(WHARFS.0, &sha)).await,
            none_of("WasStarted"),
            "wanted a second session handed the same words told nothing by {of}"
        );
    }
}

// A start nobody asked of before the node began again is kept too,
// and a start the node begun again refuses takes back its own mark
// and none the node before it kept: a start's mark is taken back
// by its number, and the numbers go on from those kept.
#[tokio::test]
async fn a_start_refused_after_the_node_began_again_takes_back_no_mark_kept_from_before() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let skiff = kept_under(skiff_listening(&dir), &dir);
    let before = now_ms();
    let (sha, _held) = begun(&skiff, &dir, json!({"surface": "launcher"})).await;
    let after = now_ms();
    let again = begun_again(&skiff);
    // A sprout for tern, which no link reaches, begins nothing here.
    let for_tern = sprout_saying(&dir, &json!({"on": "tern", "surface": "launcher"}));
    let answer = sprouted(&again, for_tern).await;
    assert!(
        answer.get("Ok").is_none(),
        "wanted nothing begun for a machine no link reaches: {answer}"
    );
    let answer = said(&its_pi(&again), &was_started(SESSION, &sha)).await;
    let at = answer.pointer("/Ok/WasStarted/at").and_then(Value::as_i64);
    let at = at.unwrap_or_else(|| panic!("wanted the start's mark kept from before: {answer}"));
    assert!(
        (before..=after).contains(&at),
        "wanted it to say when the first node marked it, between {before} and {after}: {at}"
    );
    assert_eq!(
        answer,
        json!({"Ok": {"WasStarted": {"surface": "launcher", "at": at, "typed": false}}}),
        "wanted the mark whole"
    );
}

// A start's mark is bound for good, so a binding is written before
// the answer that rests on it. Where that write fails, the answer
// is none and the mark stays bound to nobody: the next session
// whose pi asks, once the file can be written, is the one it is
// bound to.
#[tokio::test]
async fn a_starts_mark_whose_binding_cant_be_written_is_answered_as_none_and_stays_unbound() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let skiff = kept_under(skiff_listening(&dir), &dir);
    let (sha, _held) = begun(&skiff, &dir, json!({"surface": "launcher"})).await;
    let in_the_way = unwritable(&dir);
    assert_eq!(
        said(&its_pi(&skiff), &was_started(SESSION, &sha)).await,
        none_of("WasStarted"),
        "wanted no answer to rest on a binding that wasn't written"
    );
    fs::remove_dir(in_the_way).expect("the folder in the way is taken away");
    let wharfs = wharfs_pi(&skiff, &dir);
    let answer = said(&wharfs, &was_started(WHARFS.0, &sha)).await;
    assert_eq!(
        answer.pointer("/Ok/WasStarted/surface"),
        Some(&json!("launcher")),
        "wanted the mark left unbound, and bound to the next session that asks: {answer}"
    );
    assert_eq!(
        said(&its_pi(&skiff), &was_started(SESSION, &sha)).await,
        none_of("WasStarted"),
        "wanted the session whose binding failed told nothing once another is bound"
    );
}

// A file the node didn't write whole is believed in no part: one
// that doesn't parse, one another account could have read or
// written, and any in a folder another account may write in, keep
// no mark, and the node's log says so once a start.
#[tokio::test]
async fn a_marks_file_another_account_could_write_or_that_isnt_whole_keeps_no_mark() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (machine, makers) = skiff_and_its_makers_end(dir.path());
    let sha = sum_of(b"carry on");
    let laid = said(&makers, &crossed("1-a.json", &sha)).await;
    assert_eq!(
        laid,
        json!({"Ok": "SteerCrossed"}),
        "wanted the steer marked"
    );
    let file = file_under(dir.path());
    let whole = fs::read(&file).expect("the marks' file is read");
    let ask = of_the_steer("1-a.json", &sha);
    // Others may write it: nothing it says is the node's word.
    fs::set_permissions(&file, fs::Permissions::from_mode(0o666)).expect("its mode is set");
    let open = machine_begun_again(&machine);
    let answers = asked_present(&open, vec![ask.clone()]).await;
    assert_eq!(
        answers,
        [none_of("WasSteered")],
        "wanted no mark believed of a file others may write"
    );
    // Its folder lets a group write in it: whoever may puts another
    // file under the name.
    fs::set_permissions(&file, fs::Permissions::from_mode(0o600)).expect("its mode is set");
    fs::set_permissions(dir.path(), fs::Permissions::from_mode(0o770)).expect("its mode is set");
    let shared = machine_begun_again(&machine);
    let answers = asked_present(&shared, vec![ask.clone()]).await;
    assert_eq!(
        answers,
        [none_of("WasSteered")],
        "wanted no mark believed of a file in a folder others may write in"
    );
    fs::set_permissions(dir.path(), fs::Permissions::from_mode(0o700)).expect("its mode is set");
    // Half a file, which is none the node wrote.
    fs::write(&file, &whole[..whole.len() / 2]).expect("half of it is laid");
    let halved = machine_begun_again(&machine);
    let answers = asked_present(&halved, vec![ask.clone()]).await;
    assert_eq!(
        answers,
        [none_of("WasSteered")],
        "wanted no mark believed of half a file"
    );
    let told = [
        "the person's marks begin anew",
        "the person's marks are kept in memory alone",
    ];
    assert_eq!(
        told.map(|words| crate::lines::said_holding(words).len()),
        [2, 1],
        "wanted the log told once of each file, and of the folder, it didn't believe"
    );
    // Whole and the node's own again, it is believed.
    fs::write(&file, &whole).expect("the whole of it is laid");
    let believed = machine_begun_again(&machine);
    let answers = asked_present(&believed, vec![ask]).await;
    assert_eq!(
        answers[0].pointer("/Ok/WasSteered/typed"),
        Some(&json!(true)),
        "wanted the mark believed of the file the node wrote whole: {answers:?}"
    );
}
