//! A regrow asked through the worker socket. It is asked as a sprout
//! is, from a hold the node started, whose fence is the node's own
//! word of it, so its cases stand with a sprout's and share their
//! machine: heard from a hold the node said it started in the agent
//! fence, and refused from one it said it started strictly fenced or
//! says no fence of, and where it names more than its session. And
//! the hold a regrow ends: one whose program the node's one judge
//! says has run not presenting for its bound, and no other, which
//! only a machine whose sessions speak at its worker socket shows.

use std::os::unix::fs::DirBuilderExt as _;

use super::super::super::Present;
use super::beside::{a_machine, fenced_by};
use super::ended::asks_socket;
use super::*;
use crate::declared::Kind;
use crate::node::tests::P4343;

/// What the session `01a1` says of itself, answering to `4UHC5Q`.
fn its_presence() -> Value {
    let mut said = presence("01a1", "4UHC5Q");
    said["busy"] = json!(false);
    said["state"] = json!("listening");
    said
}

/// Has skiff's node keep, in `dir`, its steers and the line of its
/// hold `5e551011`, laid as the node lays one: the hold holds the
/// session `01a1`, which answers to `4UHC5Q` and began in this boot
/// in `dir`'s harbour, in the agent fence. And has the session
/// `01b2`, answering to `OTHER1`, stand in the hold `b0b0d1ce`,
/// which the node says it started in the agent fence too.
fn keeps_its_line(machine: &mut Shared<Memory>, dir: &Path) {
    machine.carries = dir.join("carries.jsonl");
    machine.steers = dir.join("steer");
    let folder = dir.join("comes-back");
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(&folder)
        .expect("the folder its lines are kept in");
    let harbour = dir.join("harbour");
    fs::create_dir_all(&harbour).expect("the folder it ran in");
    let boot = crate::store::folders::boot_id().unwrap_or_else(|| "this-boot".to_owned());
    let line = json!({"id": "5e551011", "boot": boot, "folder": harbour, "cwd": harbour,
                      "since": jiff::Timestamp::now().to_string(), "session": "01a1",
                      "address": "4UHC5Q", "ran": "fence"});
    fs::write(folder.join("5e551011.json"), line.to_string()).expect("its line");
    // The store holds that session as ended, as it does one whose
    // program is over, so a worker's connection may be it again.
    let ended = json!({"session": "01a1", "addresses": ["4UHC5Q"], "groups": []});
    machine.store.start_here("01a1", ended, false);
    let mut beside = presence("01b2", "OTHER1");
    beside["owner"] = json!({"pid": P4343});
    machine.store.start_here("01b2", beside, true);
    crate::hold::say_fenced(&machine.held, "b0b0d1ce", Kind::Fence).expect("said fenced");
    machine.read_sessions();
}

/// A connection to skiff's node from this process, which runs below
/// the program of hold `5e551011`, holding nothing yet, kept among
/// the node's own connections as each worker's is.
fn connects(machine: &Shared<Memory>) -> Present<'_, Memory> {
    let pid = i32::try_from(std::process::id()).expect("a process's number");
    Present {
        shared: machine,
        holdings: &machine.lanes,
        id: machine.lanes.open((pid, Some(500))),
        pid,
        started: Some(500),
    }
}

/// Has the stand-in for `/proc` in `dir` say this process runs below
/// the program of hold `b0b0d1ce`, so what it asks from then is
/// asked from that hold.
fn asks_from_the_hold_beside(dir: &Path) {
    let own = dir.join("proc").join(std::process::id().to_string());
    fs::write(own.join("status"), format!("Name:\tpi\nPPid:\t{P4343}\n"))
        .expect("its status is written");
}

/// Has the record of hold `5e551011` on `machine` say whether it is
/// parked, put in place whole.
fn parks(machine: &Shared<Memory>, parked: bool) {
    let hold = machine.held.join("5e551011.json");
    let was = fs::read(&hold).expect("the hold's record reads");
    let mut record: Value = serde_json::from_slice(&was).expect("a record");
    record["parked"] = json!(parked);
    let staged = hold.with_extension("staged");
    fs::write(&staged, record.to_string()).expect("the record is staged");
    fs::rename(&staged, &hold).expect("the record is put in place");
}

/// Why skiff's node regrows none of `4UHC5Q`, asked at its worker
/// socket.
async fn refused(machine: &Shared<Memory>) -> String {
    let answered = asks_socket(machine, &json!({"Regrow": {"session": "4UHC5Q"}})).await;
    match answered["Err"].as_str() {
        Some(why) => why.to_owned(),
        None => panic!("it is refused: {answered}"),
    }
}

/// Each steer waiting for `4UHC5Q` in `dir`'s inbox, by its words.
fn steered(dir: &Path) -> Vec<String> {
    let Ok(inbox) = fs::read_dir(dir.join("steer").join("4UHC5Q")) else {
        return Vec::new();
    };
    inbox
        .filter_map(Result::ok)
        .filter_map(|entry| fs::read(entry.path()).ok())
        .filter_map(|said| serde_json::from_slice::<Value>(&said).ok())
        .filter_map(|said| said["text"].as_str().map(str::to_owned))
        .collect()
}

/// What a regrow asked from a hold that runs strictly fenced is
/// refused with, whole.
const STRICT: &str = "a session that runs strictly fenced regrows none: it may read text a \
                      stranger wrote, so nothing it asks ends a hold. Tell the cell that \
                      started you which session is gone, as a finding";

// VTE40Q's bound, 16 December 2026: any hold on a machine may ask its
// node to regrow a session there, but one that runs strictly fenced,
// which reads strangers' text. Which fence a hold runs in is what
// the node said as it started it, never what its session says, and
// a hold the node says nothing of is taken as strict.
#[tokio::test]
async fn a_regrow_is_heard_from_a_fenced_hold_and_refused_from_a_strict_or_unsaid_one() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (machine, given, _) = a_machine(dir.path(), "skiff");
    let asked = json!({"Regrow": {"session": "GONE01"}});

    // The node said it started the hold in its agent fence: the ask
    // is heard, and answered as its own socket answers one that
    // names no session it keeps a line of.
    let heard = asks_socket(&machine, &asked).await;
    assert_eq!(
        heard["Err"],
        json!(
            "skiff keeps no line of a hold that held GONE01, so nothing here says where it \
             began: a line stands while its hold lies and for a day past an end nobody \
             asked. `mycelium sessions` lists what is here"
        ),
        "from a hold started in the agent fence: {heard}"
    );

    crate::hold::say_fenced(&machine.held, "5e551011", Kind::Strict).expect("said strict");
    let strict = asks_socket(&machine, &asked).await;
    assert_eq!(
        strict["Err"],
        json!(STRICT),
        "from a hold started strict: {strict}"
    );
    fs::remove_file(machine.held.join("5e551011.fenced")).expect("its fence is said no more");
    let unsaid = asks_socket(&machine, &asked).await;
    assert_eq!(
        unsaid["Err"],
        json!(STRICT),
        "from a hold whose fence was never said: {unsaid}"
    );
    assert!(!given.exists(), "and nothing began");
}

// The ask names a session and nothing else: where it begins is the
// node's own record's, so a key that would say it is no ask at all.
#[tokio::test]
async fn a_regrow_that_says_more_than_its_session_is_no_ask_of_the_worker_socket() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (machine, given, _) = a_machine(dir.path(), "skiff");
    let bare = asks_socket(&machine, &json!({"Regrow": {"session": "GONE01"}})).await;
    let why = bare["Err"].as_str().unwrap_or_default();
    assert!(
        why.starts_with("skiff keeps no line"),
        "one that names its session alone is heard: {bare}"
    );
    for more in ["folder", "fence", "command"] {
        let mut asked = json!({"Regrow": {"session": "GONE01"}});
        asked["Regrow"][more] = json!("/home/tern");
        let refused = asks_socket(&machine, &asked).await;
        // Where in the line it was read follows, which isn't held to.
        let unread =
            format!("not an ask of the worker socket: unknown field `{more}`, expected `session`");
        assert!(
            refused["Err"]
                .as_str()
                .is_some_and(|why| why.starts_with(&unread)),
            "one that says its `{more}`: {refused}"
        );
    }
    assert!(!given.exists(), "and nothing began");
}

// VTE40Q's first bound, 16 December 2026: a regrow ends a hold only
// on the word of the one judge of a hold not presenting, at that
// judge's bound and never a shorter grace of its own. So a hold the
// judge counts nothing of, one a session presents in, one parked and
// one whose count isn't over each stand, and the refusal says which.
#[tokio::test]
async fn a_hold_the_judge_says_anything_else_of_is_ended_by_no_regrow() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut machine, given, _) = a_machine(dir.path(), "skiff");
    keeps_its_line(&mut machine, dir.path());
    let hold = machine.held.join("5e551011.json");

    // No session of it was seen to leave the hold.
    assert_eq!(
        refused(&machine).await,
        "01a1 isn't regrown: its hold 5e551011 lives, and this node saw no session leave \
         it since the node began, so it can't say for how long its program hasn't \
         presented and ends no hold on a guess. `mycelium attach 5e551011` shows what its \
         program shows, and `mycelium holds 5e551011 end` ends it, after which this \
         regrows it",
        "a hold the judge counts nothing of"
    );
    let present = connects(&machine);
    let answer = present.be(its_presence());
    assert!(answer.is_ok(), "it is present: {answer:?}");
    assert_eq!(
        refused(&machine).await,
        "01a1 isn't regrown: a session presents in its hold 5e551011, so its program runs. \
         `mycelium sessions` says how it stands",
        "a hold a session presents in"
    );
    present.leave();
    let early = refused(&machine).await;
    assert!(
        early.starts_with(
            "01a1 isn't regrown yet: the program in its hold 5e551011 hasn't presented, and \
             a hold is ended only once the node judges it so: at 45 s where its program \
             stands still, later where it works, next at "
        ) && early.ends_with(". Ask again after that"),
        "a hold whose program has just been seen not presenting: {early}"
    );
    // A parked hold runs no program to ask from, so the hold beside
    // it asks.
    asks_from_the_hold_beside(dir.path());
    parks(&machine, true);
    assert_eq!(
        refused(&machine).await,
        "01a1 isn't regrown: its hold 5e551011 is parked and its holder keeps it, so a line \
         sent to 4UHC5Q wakes it",
        "a hold that is parked"
    );
    assert!(hold.exists(), "the hold stands through each");
    assert!(!given.exists(), "and nothing began");
}

// On 16 December 2026 a lead session's hold ran a program that
// stood at a question on a terminal nobody had, and no cell could
// bring it back. Once the judge says that program has run not
// presenting for its bound, a session in another hold asks, with no
// root: the hold is ended, the session begun again by its line, and
// it is told what was ended and who asked.
#[tokio::test]
async fn a_hold_run_not_presenting_for_the_judges_bound_is_ended_and_its_session_regrown() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut machine, given, _) = a_machine(dir.path(), "skiff");
    keeps_its_line(&mut machine, dir.path());
    let hold = machine.held.join("5e551011.json");
    let present = connects(&machine);
    let answer = present.be(its_presence());
    assert!(answer.is_ok(), "it is present: {answer:?}");
    present.leave();
    asks_from_the_hold_beside(dir.path());
    let early = refused(&machine).await;
    assert!(
        early.contains("only once the node judges it so: at 45 s") && hold.exists(),
        "inside the judge's bound the hold stands: {early}"
    );

    // The judge's bound passes on the node's clock alone.
    tokio::time::pause();
    tokio::time::advance(Duration::from_secs(46)).await;
    tokio::time::resume();
    let asked = json!({"Regrow": {"session": "4UHC5Q"}});
    let asking = asks_socket(&machine, &asked);
    tokio::pin!(asking);
    // Its new hold's holder is given its start, and its pi says it
    // is present once it has read its log.
    let begun = tokio::time::timeout(Duration::from_secs(60), async {
        loop {
            tokio::select! {
                answered = &mut asking => break Some(answered),
                () = tokio::time::sleep(Duration::from_millis(10)) => {}
            }
            if given.exists() {
                break None;
            }
        }
    })
    .await
    .expect("a regrow starts its session or answers");
    let answered = if let Some(answered) = begun {
        answered
    } else {
        machine.store.start_here("01a1", its_presence(), true);
        machine.read_sessions();
        asking.await
    };

    let regrew = &answered["Ok"]["Regrew"];
    assert_eq!(
        (&regrew["session"], &regrew["address"], &regrew["ended"]),
        (&json!("01a1"), &json!("4UHC5Q"), &json!("5e551011")),
        "the session regrown, and the hold ended for it: {answered}"
    );
    assert!(
        !hold.exists(),
        "the hold whose program was not presenting is ended"
    );
    let words = fs::read_to_string(&given).unwrap_or_default();
    let words: Vec<&str> = words.lines().collect();
    assert!(
        words.windows(2).any(|pair| pair == ["--session", "01a1"]),
        "begun as pi's bare resume of it: {words:?}"
    );
    assert_eq!(
        fenced_by(&given),
        Some("FENCED=fence"),
        "in the fence its line keeps, not its asker's word"
    );
    let told = steered(dir.path());
    assert!(
        told.len() == 1
            && told[0].contains(
                ", asked by the cell OTHER1: your hold 5e551011 ran a program \
                                 that was not presenting, and was ended with it. "
            ),
        "it is told once what was ended and who asked: {told:?}"
    );
}
