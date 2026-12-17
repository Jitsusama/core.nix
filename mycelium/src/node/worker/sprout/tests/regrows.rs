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
pub(super) fn its_presence() -> Value {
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
pub(super) fn keeps_its_line(machine: &mut Shared<Memory>, dir: &Path) {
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
pub(super) fn connects(machine: &Shared<Memory>) -> Present<'_, Memory> {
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
pub(super) fn asks_from_the_hold_beside(dir: &Path) {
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
pub(super) async fn refused(machine: &Shared<Memory>) -> String {
    let answered = asks_socket(machine, &json!({"Regrow": {"session": "4UHC5Q"}})).await;
    match answered["Err"].as_str() {
        Some(why) => why.to_owned(),
        None => panic!("it is refused: {answered}"),
    }
}

/// What skiff's node answers a regrow of `4UHC5Q` asked at its
/// worker socket: the session `01a1` is said present once the holder
/// of its new hold is given its start in `given`, as its pi says it
/// once it has read its log.
pub(super) async fn regrown_once_present(machine: &Shared<Memory>, given: &Path) -> Value {
    let asked = json!({"Regrow": {"session": "4UHC5Q"}});
    let asking = asks_socket(machine, &asked);
    tokio::pin!(asking);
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
    if let Some(answered) = begun {
        return answered;
    }
    machine.store.start_here("01a1", its_presence(), true);
    machine.read_sessions();
    asking.await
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
        "01a1 isn't regrown: its hold 5e551011 lives and this node saw no session leave \
         it, so it can't say how long its program hasn't presented and ends no hold on a \
         guess. `mycelium attach 5e551011` shows what it shows",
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
            "01a1 isn't regrown yet: the program in its hold 5e551011 hasn't presented and \
             the node hasn't judged it: it does at 45 s where the program stands still, \
             later where it works. It looks next at "
        ) && early.ends_with("Z; ask again after that"),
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
        early.contains("the node hasn't judged it: it does at 45 s") && hold.exists(),
        "inside the judge's bound the hold stands: {early}"
    );

    // The judge's bound passes on the node's clock alone.
    tokio::time::pause();
    tokio::time::advance(Duration::from_secs(46)).await;
    tokio::time::resume();
    // Its new hold's holder is given its start, and its pi says it
    // is present once it has read its log.
    let answered = regrown_once_present(&machine, &given).await;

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

/// Has the stand-in for `/proc` in `dir` say the process `pid`, a
/// child of `parent`, has used `ticks` clock ticks of processor.
fn uses(dir: &Path, pid: u32, parent: u32, ticks: u64) {
    let process = dir.join("proc").join(pid.to_string());
    fs::create_dir_all(&process).expect("its folder is made");
    let stat = format!("{pid} (pi) S {parent} 1 1 0 -1 0 0 0 0 0 {ticks} 0 0 0 20 0 1 0 50 0\n");
    fs::write(process.join("stat"), stat).expect("its stat is written");
}

/// Has the session `01a1` present in hold `5e551011` and hang up
/// there, its hold's program running on.
pub(super) fn hangs_up(machine: &Shared<Memory>) {
    let present = connects(machine);
    let answer = present.be(its_presence());
    assert!(answer.is_ok(), "it is present: {answer:?}");
    present.leave();
}

/// Has `seconds` pass on the node's clock alone, and the node look
/// as it does when what is held changes.
pub(super) async fn looks_after(machine: &Shared<Memory>, seconds: u64) {
    tokio::time::pause();
    tokio::time::advance(Duration::from_secs(seconds)).await;
    machine.lanes.let_go_ended(machine);
    tokio::time::resume();
}

/// Whether `is` comes to hold within twenty seconds: past the
/// fifteen a regrow waits for the presence of an ended hold to go.
async fn comes(is: impl Fn() -> bool) -> bool {
    let waited = tokio::time::timeout(Duration::from_secs(20), async {
        while !is() {
            // A look at what a task of the node's does meanwhile.
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    });
    waited.await.is_ok()
}

/// Has the session `01a1` hang up and the node look as its judge's
/// timer has it look at a program that stands still: as it first
/// reads what that program uses, and as it judges it.
async fn is_judged_still(machine: &Shared<Memory>) {
    hangs_up(machine);
    looks_after(machine, 16).await;
    looks_after(machine, 30).await;
}

/// Has the session `01a1` hang up and its hold's program stand
/// still for thirty seconds past its judgement, and waits for the
/// log to say what the regrow its node then asks came to.
async fn stands_still_and_is_refused(machine: &Shared<Memory>, dir: &Path) {
    uses(dir, P4242, 1, 35);
    is_judged_still(machine).await;
    looks_after(machine, 31).await;
    assert!(
        comes(|| its_own().len() == 2).await,
        "its node asks, and is refused: {:?}",
        crate::lines::said()
    );
}

/// Each line this node's log says of a regrow it asked of itself.
fn its_own() -> Vec<String> {
    let mut said = crate::lines::said_holding("this node asks the regrow of ");
    said.extend(crate::lines::said_holding("this node's own regrow of "));
    said
}

// The judgement says and ends nothing, and the node itself regrows
// only on proof the program isn't still starting. A pi that stands
// at a question uses no processor: measured, 0.35 s to reach the
// question and none in 75 s after. So a program that still uses it
// past its judgement is left, and one that has used none for thirty
// seconds is regrown by the node, asked by nobody.
#[tokio::test]
async fn a_session_whose_program_stands_still_past_its_judgement_is_regrown_by_its_node() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut machine, given, _) = a_machine(dir.path(), "skiff");
    keeps_its_line(&mut machine, dir.path());
    let hold = machine.held.join("5e551011.json");
    uses(dir.path(), P4242, 1, 35);
    uses(dir.path(), P5151, P4242, 7);

    // It is judged, and its program still reads: a process below it
    // used the processor since.
    is_judged_still(&machine).await;
    uses(dir.path(), P5151, P4242, 62);
    looks_after(&machine, 31).await;
    looks_after(&machine, 29).await;
    assert!(
        its_own().is_empty() && hold.exists() && !given.exists(),
        "a program that used the processor within thirty seconds is left: {:?}",
        its_own()
    );

    // Thirty seconds on from when it last moved, it has used none.
    looks_after(&machine, 2).await;
    assert!(
        comes(|| given.exists()).await,
        "its node begins it again, asked by nobody: {:?}",
        crate::lines::said()
    );
    machine.store.start_here("01a1", its_presence(), true);
    machine.read_sessions();
    assert!(
        comes(|| !steered(dir.path()).is_empty()).await,
        "and it is told once it is present"
    );

    assert!(!hold.exists(), "the hold that stood still is ended");
    let told = steered(dir.path());
    let [once] = told.as_slice() else {
        panic!("it is told once: {told:?}");
    };
    assert!(
        once.contains(
            ", asked by this node itself: your hold 5e551011 ran a program that was not \
             presenting, and was ended with it. "
        ),
        "it is told that its node asked: {once}"
    );
    let asked = its_own();
    let [proof] = asked.as_slice() else {
        panic!("it is asked once: {asked:?}");
    };
    assert!(
        proof.starts_with(
            "this node asks the regrow of 01a1, not presenting in the hold 5e551011: its \
             program used 0 clock ticks of processor in the last 3"
        ),
        "the log says on what proof: {proof}"
    );
    assert!(
        proof.ends_with(" s, so it is starting nothing"),
        "and what that shows: {proof}"
    );
}

// The node's own regrow ends no hold on a guess. Where nothing
// proves the program
// stands still, as on a machine whose kernel says no processor time
// of it, the node regrows nothing however long that lasts, and no
// longer bound asks it all the same; it is regrown once the kernel
// does show it standing still for thirty seconds.
#[tokio::test]
async fn a_program_the_kernel_says_nothing_of_is_regrown_only_once_it_is_shown_still() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut machine, given, _) = a_machine(dir.path(), "skiff");
    keeps_its_line(&mut machine, dir.path());
    hangs_up(&machine);

    looks_after(&machine, 46).await;
    for _ in 0..16 {
        looks_after(&machine, 60).await;
    }
    assert!(
        its_own().is_empty() && !given.exists(),
        "sixteen minutes past its judgement it is left: {:?}",
        its_own()
    );

    uses(dir.path(), P4242, 1, 35);
    looks_after(&machine, 1).await;
    looks_after(&machine, 31).await;
    assert!(
        comes(|| given.exists()).await,
        "shown still for thirty seconds, its node begins it again: {:?}",
        crate::lines::said()
    );
}

// The same ruling: the node ends no hold whose program is using the
// processor, at either of its judge's bounds. One that works past
// the three minutes it is judged at whatever it uses is left for as
// long as it works, and regrown once it has stood still for thirty
// seconds.
#[tokio::test]
async fn a_program_that_works_past_its_judgement_is_regrown_only_once_it_stands_still() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut machine, given, _) = a_machine(dir.path(), "skiff");
    keeps_its_line(&mut machine, dir.path());
    let hold = machine.held.join("5e551011.json");
    uses(dir.path(), P4242, 1, 35);
    hangs_up(&machine);

    // Five minutes of work, a look each ten seconds: judged at
    // three, and working two more.
    for look in 1..=30 {
        uses(dir.path(), P4242, 1, 35 + look * 150);
        looks_after(&machine, 10).await;
    }
    assert!(
        its_own().is_empty() && hold.exists() && !given.exists(),
        "a program that works is left, judged or not: {:?}",
        its_own()
    );

    looks_after(&machine, 29).await;
    assert!(
        its_own().is_empty() && hold.exists(),
        "and inside thirty seconds of its last work: {:?}",
        its_own()
    );
    looks_after(&machine, 2).await;
    assert!(
        comes(|| given.exists()).await,
        "still for thirty seconds, its node begins it again: {:?}",
        crate::lines::said()
    );
}

// The ruling's last word: the node's own regrow must not bring back
// a cell that ended itself. Its program standing still is then no
// reason: the regrow the node asks is refused as any is, the log
// says so, and the node asks no more.
#[tokio::test]
async fn a_session_that_ended_itself_is_begun_again_by_no_look_of_its_node() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut machine, given, _) = a_machine(dir.path(), "skiff");
    keeps_its_line(&mut machine, dir.path());
    let hold = machine.held.join("5e551011.json");
    let at = jiff::Timestamp::now().to_string();
    let folder = dir
        .path()
        .join("worker/.local/state/pi/agentic-harness.pi/fallow");
    fs::create_dir_all(&folder).expect("the record's folder");
    let ended = json!({"kind": "end", "by": "itself", "session": "01a1", "at": at});
    fs::write(
        folder.join(format!("{}.jsonl", &at[..10])),
        format!("{ended}\n"),
    )
    .expect("its day");

    stands_still_and_is_refused(&machine, dir.path()).await;
    for _ in 0..3 {
        looks_after(&machine, 60).await;
    }

    let said = its_own();
    let [_, refused] = said.as_slice() else {
        panic!("asked once and refused once, and asked no more: {said:?}");
    };
    assert!(
        refused.starts_with(
            "this node's own regrow of 01a1 came to nothing: 01a1 isn't regrown: it ended \
             itself at "
        ),
        "refused for its own end: {refused}"
    );
    assert!(
        hold.exists() && !given.exists(),
        "its hold stands and nothing began"
    );
}

// The node names the hold it judged as it asks, which no other
// asker does: where the line this node keeps of the session says
// another hold by then, the hold judged holds it no longer, and is
// ended for no regrow.
#[tokio::test]
async fn a_hold_that_holds_its_session_no_longer_is_ended_by_no_regrow_of_the_nodes() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut machine, given, _) = a_machine(dir.path(), "skiff");
    keeps_its_line(&mut machine, dir.path());
    let hold = machine.held.join("5e551011.json");
    let lines = dir.path().join("comes-back");
    let was = fs::read(lines.join("5e551011.json")).expect("its line reads");
    let mut line: Value = serde_json::from_slice(&was).expect("a line");
    line["id"] = json!("b0b0d1ce");
    fs::write(lines.join("b0b0d1ce.json"), line.to_string()).expect("its line, moved");
    fs::remove_file(lines.join("5e551011.json")).expect("the old line goes");

    stands_still_and_is_refused(&machine, dir.path()).await;

    let said = its_own();
    assert_eq!(
        said.last().map(String::as_str),
        Some(
            "this node's own regrow of 01a1 came to nothing: 01a1 isn't regrown: the hold \
             5e551011 holds it no longer"
        )
    );
    assert!(
        hold.exists() && !given.exists(),
        "the hold judged stands and nothing began"
    );
}
