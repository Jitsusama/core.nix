//! The end of a claim on a worker machine: a parked session was
//! carried to tern under a claim on its parked hold here, and its
//! node ends what it holds of the copy. The presence it kept for the
//! parked hold is let go, each steer unread in the session's inbox
//! here is sent on to tern and leaves only once tern says it was
//! told, and the hold starts the program that settles the carry,
//! which ends it; where that can't start the node ends the hold.
//!
//! Tern is the far end of a link over a pipe, which writes each steer
//! it takes into an inbox of its own, or a stand-in that refuses
//! every ask. The hold has no holder: a case does by hand what a
//! holder does of a wake, a start and an end.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use serde_json::{Value, json};

use super::super::reads;
use super::kept::{rests, said_as};
use super::last_word::piped;
use super::rouse::{hold_of, looked, parks_again};
use super::{connects, records, says, stands};
use crate::carry::kept::Kept;
use crate::guarded::Guarded;
use crate::hold::holder::claimed::{self, Claim};
use crate::hold::outcome::unstarted::{self, Failed, Named, Unstarted};
use crate::hold::outcome::{self, Outcome};
use crate::link::membership::Realm;
use crate::link::starts::{Asking, Starting, There};
use crate::node::Shared;
use crate::node::ended::sessions_held::named_by;
use crate::steer::Steer;
use crate::store::memory::Memory;
use crate::{facts, hold, link};

/// The session that was carried, the address it answers to, the hold
/// it lay parked in here and the hypha it works on.
const SESSION: &str = "05f6";
const ADDRESS: &str = "3WRKR5";
const HOLD: &str = "5e551011";
const QUEST: &str = "QEST-20261106-3WRKR5";

/// The longest a case waits on what the node does away from it.
const PATIENCE: Duration = Duration::from_secs(60);

/// The carry of [`SESSION`] to tern, as the node keeps its line.
fn carried() -> Kept {
    let at: jiff::Timestamp = "2026-12-18T16:00:00Z".parse().expect("a time");
    Kept {
        id: format!("{SESSION}:{at}"),
        at,
        line: json!({"session": SESSION, "address": ADDRESS, "quest": QUEST, "from": "skiff",
                     "to": "tern", "held": HOLD, "at": at.to_string()}),
    }
}

/// The command that settles the carry of [`SESSION`] in the hold it
/// left.
fn settles() -> Vec<String> {
    ["pi-carry", "settle", QUEST, "--retire", SESSION]
        .map(str::to_owned)
        .to_vec()
}

/// [`settles`], saying `at` of when the claim was made where the
/// claim's mark says it.
fn settles_at(at: Option<&str>) -> Vec<String> {
    let said = at.into_iter().flat_map(|at| ["--claimed-at", at]);
    settles()
        .into_iter()
        .chain(said.map(str::to_owned))
        .collect()
}

/// The command the hold [`HOLD`] is given to start next.
fn given(shared: &Shared<Memory>) -> Vec<String> {
    let named = fs::read(hold::next(&shared.held, HOLD)).expect("a command is named for the hold");
    serde_json::from_slice(&named).expect("the naming is a command")
}

/// Skiff as a worker machine whose session [`SESSION`] parked in
/// [`HOLD`] and is kept by its node, among the node's own holdings.
async fn parked(dir: &Path) -> Shared<Memory> {
    let shared = reads::worker_machine(dir, None);
    let holdings = shared.lanes.clone();
    parks_again(&shared, &holdings).await;
    shared.read_sessions();
    shared
}

/// Lays on [`HOLD`] the claim the carry was packed under, by this
/// process, as the node that packs it does.
fn claims(shared: &Shared<Memory>) {
    let claim = Claim::of_this_process(&carried().id, "packs-05f6").expect("a claim");
    claimed::lay(&shared.held, HOLD, &claim).expect("the mark is laid");
}

/// Lays on [`HOLD`] the claim the carry was packed under as a mark
/// written by hand, which says `at` of when the claim was made, or
/// nothing of it.
fn claims_saying(shared: &Shared<Memory>, at: Option<&str>) {
    let pid = std::process::id();
    let started = crate::receptor::started_at(pid).expect("this system says when it started");
    let mut said = json!({"carry": carried().id, "run": "packs-05f6", "pid": pid,
                          "pid_started": started});
    if let Some(at) = at {
        said["at"] = json!(at);
    }
    fs::write(claimed::mark(&shared.held, HOLD), said.to_string()).expect("the mark is laid");
}

/// What the mark on [`HOLD`] says of when its claim was made.
fn laid_at(shared: &Shared<Memory>) -> Option<String> {
    let mark = fs::read(claimed::mark(&shared.held, HOLD)).expect("a mark stands on the hold");
    let said: Value = serde_json::from_slice(&mark).expect("the mark is JSON");
    said["at"].as_str().map(str::to_owned)
}

/// [`parked`], its hold claimed.
async fn parked_and_claimed(dir: &Path) -> Shared<Memory> {
    let shared = parked(dir).await;
    claims(&shared);
    shared
}

/// Links skiff's node with tern over a pipe, once skiff's node may
/// ask tern: tern's end writes each steer it takes into an inbox of
/// its own, under `dir`. Answers where [`ADDRESS`]'s inbox lies there.
async fn lands_on_tern(shared: &Shared<Memory>, dir: &Path) -> PathBuf {
    let (near, far) = tokio::io::duplex(1 << 16);
    let of_work = |machine: &str| Realm {
        name: "work".to_owned(),
        machine: machine.to_owned(),
    };
    let end = |named: &str, asking: Option<Asking>| Starting {
        guarded: Guarded::of(&[]).into(),
        sources: Some(facts::Sources::declaring(
            dir.join(format!("{named}-declared.json")),
        )),
        node: dir.join(format!("{named}.sock")),
        held: dir.join(format!("{named}-held")),
        asking,
        parked: dir.join(format!("{named}-parked")),
        steers: dir.join(format!("{named}-steer")),
        health: None,
        measure: None,
        lender: None,
        gates: None,
        relays: false,
        shown: None,
    };
    let there: There = Arc::new(|_: &str, words: &[String]| words.to_vec());
    let near_end = end("skiff-end", Some(Asking::Kept(shared.asks.clone(), there)));
    let (near_is, far_is) = (of_work("skiff"), of_work("tern"));
    let store = shared.store.clone();
    tokio::spawn(async move {
        let _ = link::run(store, &near_is, piped(near, false), None, Some(near_end)).await;
    });
    let far_end = end("tern", None);
    tokio::spawn(async move {
        let far = piped(far, false);
        let _ = link::run(Memory::default(), &far_is, far, None, Some(far_end)).await;
    });
    until("skiff's node may ask tern", || {
        shared.asks.there("tern").is_some()
    })
    .await;
    dir.join("tern-steer").join(ADDRESS)
}

/// Stands in for a link to tern that refuses every ask, as an end
/// that carries no steers does. Answers how many asks it refused.
fn refused_by_tern(shared: &Shared<Memory>) -> Arc<AtomicUsize> {
    let mut held = shared.asks.holding_unanswered_as("tern");
    let asked = Arc::new(AtomicUsize::new(0));
    let counted = asked.clone();
    tokio::spawn(async move {
        while let Some(answer) = held.recv().await {
            counted.fetch_add(1, Ordering::SeqCst);
            let _ = answer.send(Err("tern carries no steers over this link".to_owned()));
        }
    });
    asked
}

/// Waits, within the case's patience, until `holds`.
async fn until(what: &str, mut holds: impl FnMut() -> bool) {
    // Nothing tells a case when a task of the node's own has written
    // a file, so it looks again every few milliseconds.
    let waited = tokio::time::timeout(PATIENCE, async {
        while !holds() {
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
    });
    waited
        .await
        .unwrap_or_else(|_| panic!("wanted this within the case's patience: {what}"));
}

/// Each steer that stands in the inbox `folder`, by its file's name,
/// oldest first; none where the folder isn't there.
fn steers_in(folder: &Path) -> Vec<Value> {
    let entries = fs::read_dir(folder).into_iter().flatten();
    let mut files: Vec<PathBuf> = (entries.filter_map(|entry| Some(entry.ok()?.path())))
        .filter(|path| path.extension().is_some_and(|kind| kind == "json"))
        .collect();
    files.sort();
    let read = |file: &PathBuf| {
        let said = fs::read(file).expect("a steer's file reads");
        serde_json::from_slice(&said).expect("a steer's file is JSON")
    };
    files.iter().map(read).collect()
}

/// Writes into [`ADDRESS`]'s inbox on skiff a steer that says `said`,
/// as a link's end writes one it took, with no mark laid of it.
fn lies_unread(shared: &Shared<Memory>, said: &Value) {
    let steer = Steer::new(ADDRESS, said).expect("a steer");
    steer
        .deliver(&shared.steers)
        .expect("it is written into its inbox");
}

/// Writes into [`ADDRESS`]'s inbox on skiff the words `text` as the
/// person's, as skiff's node writes a steer it saw the person's own
/// launcher ask: marked. Answers the file's name and the sum of its
/// bytes, which name the mark.
fn lies_marked(shared: &Shared<Memory>, text: &str) -> (String, String) {
    let mut steer = Steer::new(ADDRESS, &json!({"text": text, "from": "person"})).expect("a steer");
    steer.checked = true;
    assert!(
        steer.asked_by("launcher", 1_797_610_000_000),
        "who asked is laid on its line"
    );
    let name = shared
        .marks
        .delivered(&steer, &shared.steers)
        .expect("it is written into its inbox, marked");
    let written = fs::read(shared.steers.join(ADDRESS).join(&name)).expect("its file reads");
    let sum = crate::steer::sum(&written);
    (name, sum)
}

/// Whether skiff's node holds the mark of the steer `named`, which
/// is kept no more once this has asked.
fn marked(shared: &Shared<Memory>, (name, sum): &(String, String)) -> bool {
    shared.marks.was_steered(ADDRESS, name, sum).is_some()
}

/// Does what the holder of [`HOLD`] does as its claim goes with a
/// wake kept: takes the command named for it into its record, and
/// the naming and the wake away.
fn takes_the_command(shared: &Shared<Memory>) {
    let (record, wake, _) = hold_of(shared);
    let named = fs::read(hold::next(&shared.held, HOLD)).expect("a command is named for it");
    let named: Value = serde_json::from_slice(&named).expect("the naming is JSON");
    records(&record, "command", named);
    fs::remove_file(hold::next(&shared.held, HOLD)).expect("the naming is taken away");
    fs::remove_file(wake).expect("the wake is taken away");
}

/// Does what the holder of [`HOLD`] does as its program exits
/// `code`: keeps how it ended, and takes its record and socket away.
fn ends(shared: &Shared<Memory>, code: i32) {
    let ended = Outcome {
        id: HOLD.to_owned(),
        command: settles(),
        since: "2026-11-28T06:00:00Z".to_owned(),
        at: "2026-12-18T16:00:09Z".to_owned(),
        code: Some(code),
        signal: None,
        tail: Vec::new(),
        asked: false,
        typed: false,
        pid: None,
        counted: None,
    };
    outcome::write(&shared.held, &ended).expect("how it ended is kept");
    fs::remove_file(shared.held.join(format!("{HOLD}.sock"))).expect("its socket goes");
    fs::remove_file(hold_of(shared).0).expect("its record goes");
}

// A parked session moved with no pi started, and what was said to
// it meanwhile lay unread on the machine it left: the link's end
// there writes a steer into the inbox whether or not anything reads
// it. Once the landing lists the session the node lets the presence
// it kept go and sends each such steer on, under its own id, with
// nothing added, and the steer leaves the inbox here.
#[tokio::test]
async fn a_steer_laid_under_a_claim_is_told_to_the_landing_and_stands_in_no_inbox_here() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = parked_and_claimed(dir.path()).await;
    let landing = lands_on_tern(&shared, dir.path()).await;
    let said = json!({"text": "the build is green", "from": "OAR001", "id": "talk-9"});
    lies_unread(&shared, &said);

    shared.claim_ended(&carried(), None).await;

    assert_eq!(
        steers_in(&landing),
        [said],
        "the steer stands in the session's inbox on tern, under its own id, nothing added"
    );
    assert!(
        steers_in(&shared.steers.join(ADDRESS)).is_empty(),
        "and in no inbox here"
    );
    assert!(
        !stands(&shared.store, SESSION),
        "the presence skiff's node kept of the session is let go"
    );
    assert!(
        !hold_of(&shared).2.exists(),
        "and the node's mark that it kept one, with it"
    );
}

// The same of one that lay unread before the claim was laid: what
// the session never read is swept with the rest.
#[tokio::test]
async fn a_steer_unread_from_before_the_claim_is_swept_with_the_rest() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = parked(dir.path()).await;
    let before = json!({"text": "read this as you wake", "from": "OAR001", "no_turn": true});
    lies_unread(&shared, &before);
    claims(&shared);
    let landing = lands_on_tern(&shared, dir.path()).await;
    let under = json!({"text": "and this", "from": "OAR002"});
    lies_unread(&shared, &under);

    shared.claim_ended(&carried(), None).await;

    assert_eq!(
        steers_in(&landing),
        [before, under],
        "both stand on tern, in the order they were said"
    );
    assert!(
        steers_in(&shared.steers.join(ADDRESS)).is_empty(),
        "and neither here"
    );
}

// A steer leaves the inbox here only once the landing says it was
// told: one tern refuses stays where it lay, the log saying so by
// its file's name, and the end of the claim goes on all the same.
#[tokio::test]
async fn a_steer_the_landing_does_not_answer_told_stays_in_the_inbox_here() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = parked_and_claimed(dir.path()).await;
    let asked = refused_by_tern(&shared);
    let said = json!({"text": "the build is green", "from": "OAR001"});
    lies_unread(&shared, &said);

    shared.claim_ended(&carried(), None).await;

    assert_eq!(asked.load(Ordering::SeqCst), 1, "tern is asked of it, once");
    assert_eq!(
        steers_in(&shared.steers.join(ADDRESS)),
        [said],
        "what tern didn't say it was told stays in the inbox here"
    );
    assert_eq!(
        says("stays: tern didn't say it was told: tern carries no steers over this link"),
        1,
        "and the log says that it stays, and why"
    );
    assert!(
        !claimed::stands(&shared.held, HOLD),
        "the claim is lifted all the same"
    );
}

// A failed carry lifts the claim and moves nothing. Asked of a hold
// no claim stands on, the node lets nothing go, sends nothing on and
// names nothing, and says so.
#[tokio::test]
async fn nothing_is_swept_where_no_claim_stands_on_the_hold() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = parked(dir.path()).await;
    let landing = lands_on_tern(&shared, dir.path()).await;
    let said = json!({"text": "the build is green", "from": "OAR001"});
    lies_unread(&shared, &said);

    shared.claim_ended(&carried(), None).await;

    assert_eq!(
        says("ends no claim here: no claim stands on its hold 5e551011"),
        1,
        "the log says that no claim is ended"
    );
    assert!(steers_in(&landing).is_empty(), "nothing is sent on to tern");
    assert_eq!(
        steers_in(&shared.steers.join(ADDRESS)),
        [said],
        "the steer stays in the inbox here"
    );
    assert!(
        stands(&shared.store, SESSION) && hold_of(&shared).2.exists(),
        "the presence kept for the parked hold stands, and the node's mark of it"
    );
    assert!(
        !hold::next(&shared.held, HOLD).exists(),
        "and no command is named for the hold"
    );
}

// A session that presents here as its carry lands reads its own
// inbox. Its presence is none the node kept for the parked hold, so
// it stands, and nothing in the inbox is sent on.
#[tokio::test]
async fn a_session_present_here_in_another_way_keeps_its_presence_and_its_inbox() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = parked_and_claimed(dir.path()).await;
    let landing = lands_on_tern(&shared, dir.path()).await;
    rests(&hold_of(&shared).0, false);
    let program = connects(&shared, &shared.lanes, Some(500));
    said_as(&program, "idle").expect("woken, it is that session");
    let said = json!({"text": "the build is green", "from": "OAR001"});
    lies_unread(&shared, &said);

    shared.claim_ended(&carried(), None).await;

    assert_eq!(
        says("is present here in another way than kept for its parked hold 5e551011"),
        1,
        "the log says the session is present here"
    );
    assert!(stands(&shared.store, SESSION), "its presence stands");
    assert!(steers_in(&landing).is_empty(), "nothing is sent on to tern");
    assert_eq!(
        steers_in(&shared.steers.join(ADDRESS)),
        [said],
        "the steer stays in the inbox here, where its session reads it"
    );
}

// What the person said mid-move lands with the session. A steer that
// claims the person crosses a link only as one a node checked, and
// the file proves nothing: what is believed is skiff's node's own
// mark of the very bytes it wrote. So a marked steer crosses, and the
// mark is spent as tern says it was told.
#[tokio::test]
async fn a_marked_steer_of_the_persons_crosses_checked_and_its_mark_is_gone_after() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = parked_and_claimed(dir.path()).await;
    let landing = lands_on_tern(&shared, dir.path()).await;
    let named = lies_marked(&shared, "carry on");

    shared.claim_ended(&carried(), None).await;

    assert_eq!(
        steers_in(&landing),
        [json!({"text": "carry on", "from": "person"})],
        "tern's end wrote the person's words, which it writes only of a steer checked"
    );
    assert!(
        steers_in(&shared.steers.join(ADDRESS)).is_empty(),
        "and they stand in no inbox here"
    );
    assert!(
        !marked(&shared, &named),
        "the mark is gone, so it vouches no second time"
    );
}

// The same file with one byte changed is no file skiff's node wrote:
// it is sent neither checked nor demoted, stays, and is said once by
// its address and its name, with no word of its text.
#[tokio::test]
async fn a_marked_steer_with_one_byte_changed_stays_and_says_so() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = parked_and_claimed(dir.path()).await;
    let landing = lands_on_tern(&shared, dir.path()).await;
    let named = lies_marked(&shared, "carry on");
    let file = shared.steers.join(ADDRESS).join(&named.0);
    let changed = fs::read_to_string(&file)
        .expect("the steer reads")
        .replace("carry on", "carry 0n");
    fs::write(&file, &changed).expect("one byte of it is changed");

    shared.claim_ended(&carried(), None).await;

    assert!(steers_in(&landing).is_empty(), "nothing of it reaches tern");
    assert_eq!(
        fs::read_to_string(&file).ok(),
        Some(changed),
        "it stays in the inbox here as it lay"
    );
    let stays = format!(
        "the steer {} that waits unread for {ADDRESS} here stays: it claims the person, and \
         this node holds no mark of that file",
        named.0
    );
    assert_eq!(says(&stays), 1, "the log says so once, by address and name");
    assert!(
        !crate::lines::said()
            .iter()
            .any(|line| line.contains("carry 0n")),
        "with no word of its text"
    );
    assert!(
        marked(&shared, &named),
        "the mark of the file as it was written stands"
    );
}

// A send that fails vouches nothing away: the file stays and so does
// its mark, for the sweep that next finds tern.
#[tokio::test]
async fn a_send_that_fails_leaves_the_file_and_its_mark() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = parked_and_claimed(dir.path()).await;
    let asked = refused_by_tern(&shared);
    let named = lies_marked(&shared, "carry on");

    shared.claim_ended(&carried(), None).await;

    assert_eq!(asked.load(Ordering::SeqCst), 1, "tern is asked of it, once");
    assert_eq!(
        steers_in(&shared.steers.join(ADDRESS)).len(),
        1,
        "the steer stays in the inbox here"
    );
    assert!(marked(&shared, &named), "and its mark stands");
}

// The hold the session left starts next with the program that
// settles its carry, named before the claim is lifted, with a wake
// beside it. Its command names no session, so a holder that can't start it
// has no command of that session's to fall back to and starts no pi:
// the node reads what the holder tried, says it, and ends the hold.
#[tokio::test]
async fn a_claimed_hold_whose_settling_cant_start_starts_no_pi_and_says_what_it_tried() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = parked_and_claimed(dir.path()).await;
    let (record, wake, _) = hold_of(&shared);
    let at = laid_at(&shared);

    shared.claim_ended(&carried(), None).await;

    let named = given(&shared);
    assert_eq!(
        named,
        settles_at(at.as_deref()),
        "the command that settles the carry"
    );
    assert!(
        named_by(&named).is_empty(),
        "which names no session a hold could start: {named:?}"
    );
    // The holder falls back by its own reader, which reads a shell's
    // script too: that is the one a second pi would come by.
    assert_eq!(
        hold::turn::resumed(&named),
        None,
        "nor any its holder would fall back to"
    );
    assert!(wake.exists(), "a wake stands beside it");
    assert!(
        !claimed::stands(&shared.held, HOLD),
        "and the claim is lifted"
    );

    takes_the_command(&shared);
    let tried = Unstarted {
        id: HOLD.to_owned(),
        at: "2026-12-18T16:00:08Z".to_owned(),
        named: Some(Named::Next),
        program: "pi-carry".to_owned(),
        words: 5,
        error: "No such file or directory (os error 2)".to_owned(),
        errno: Some(2),
        failed: Failed::Program,
        build: None,
        as_held: None,
    };
    unstarted::keep(&shared.held, &tried).expect("what its holder tried is kept");
    until("the hold is ended", || !record.exists()).await;
    until("the log says what its holder tried", || {
        says(
            "couldn't start the program that settles its carry (pi-carry: No such file or \
             directory (os error 2)), so it is ended, having started nothing",
        ) == 1
    })
    .await;
}

// The program that settles a carry takes away the marker of the
// park that was packed and of none made after it. It reads which
// that is from no file a fenced command's account writes where it
// is given when the node made its claim, so the node reads that off
// its own mark and the command says it as the mark does.
#[tokio::test]
async fn the_settling_is_given_when_the_claim_was_made_as_its_mark_says() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = parked_and_claimed(dir.path()).await;
    let at = laid_at(&shared).expect("the node's own claim says when it was made");

    shared.claim_ended(&carried(), None).await;

    assert_eq!(
        given(&shared),
        settles_at(Some(&at)),
        "the time follows the session, as the mark says it"
    );
    assert_eq!(says("is given no"), 0, "and the log faults none");
}

// A mark an older node laid says nothing of when its claim was made.
// The node guesses no time for it, from the file or from its clock:
// the program is given none, so it reads the park as it does with
// none, and the log says so.
#[tokio::test]
async fn a_mark_that_says_nothing_of_when_it_was_laid_gives_the_settling_no_time() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = parked(dir.path()).await;
    claims_saying(&shared, None);

    shared.claim_ended(&carried(), None).await;

    assert_eq!(given(&shared), settles(), "no time is named");
    assert_eq!(
        says(
            "says nothing of when it was laid, so the program that settles its carry is \
             given no time"
        ),
        1,
        "and the log says so once"
    );
}

// What reads as no time would stand in a program's command as a
// word that says nothing, or as one read for a flag: it is given as
// none, and the log says so without the words the mark holds.
#[tokio::test]
async fn a_mark_whose_time_reads_as_none_gives_the_settling_none_and_says_so() {
    let unread = [
        "",
        "-2026-12-18T15:59:58Z",
        "yesterday at four",
        "2026-12-18T15:59:58Z\n",
    ];
    for (before, said) in unread.into_iter().enumerate() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let shared = parked(dir.path()).await;
        claims_saying(&shared, Some(said));

        shared.claim_ended(&carried(), None).await;

        assert_eq!(given(&shared), settles(), "no time is named of {said:?}");
        assert_eq!(
            says("says, for when it was laid, what reads as no time"),
            before + 1,
            "and the log says so of {said:?}"
        );
    }
    assert_eq!(
        says("yesterday at four"),
        0,
        "with none of the words the mark holds"
    );
}

// A hold whose record says a program ran in it under the claim holds
// a second copy of a session that lives where it went: it is given
// no program, which would only start once that one parks, and is
// ended as it stands.
#[tokio::test]
async fn a_claimed_hold_that_isnt_parked_is_ended_and_given_no_program() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = parked_and_claimed(dir.path()).await;
    let (record, wake, _) = hold_of(&shared);
    rests(&record, false);

    shared.claim_ended(&carried(), None).await;

    assert_eq!(
        says("is ended, having started nothing more: a program ran in it under its claim"),
        1,
        "the log says the hold is ended, and why"
    );
    assert!(!record.exists(), "its record is gone");
    assert!(
        !wake.exists() && !claimed::stands(&shared.held, HOLD),
        "and neither a wake nor the claim is left beside it"
    );
}

// A holder killed while that program runs keeps nothing of how it
// went, and what it left would be waited on with no end: the node
// reads that the holder doesn't run, ends the hold, and sweeps the
// inbox
// as after any end.
#[tokio::test]
async fn a_hold_whose_holder_went_as_the_settling_ran_is_ended_and_the_inbox_swept() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = parked_and_claimed(dir.path()).await;
    let landing = lands_on_tern(&shared, dir.path()).await;
    let record = hold_of(&shared).0;

    shared.claim_ended(&carried(), None).await;
    takes_the_command(&shared);
    rests(&record, false);
    let said = json!({"text": "one more thing", "from": "OAR001"});
    lies_unread(&shared, &said);
    let mut gone = std::process::Command::new("true")
        .spawn()
        .expect("a process starts");
    gone.wait().expect("and ends");
    records(&record, "holder", json!(gone.id()));

    until("the hold is ended", || !record.exists()).await;
    until("the steer stands on tern", || {
        steers_in(&landing) == [said.clone()]
    })
    .await;
    assert_eq!(
        says("has no holder this node finds running, so it is ended"),
        1,
        "the log says why the node ended it"
    );
}

// The settling program ends its hold as it exits. The node reads a
// session lost by the command an ended hold ran, and this one names
// none: the hold's end leaves no hold here, no presence of the
// session, and begins nothing again.
#[tokio::test]
async fn the_settling_programs_end_begins_nothing_again_here() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = parked_and_claimed(dir.path()).await;
    let record = hold_of(&shared).0;

    shared.claim_ended(&carried(), None).await;
    takes_the_command(&shared);
    rests(&record, false);
    ends(&shared, 0);

    until("the log says the hold has gone", || {
        says("has gone: the program that settles its carry exited 0") == 1
    })
    .await;
    shared.lanes.let_go_ended(&shared);
    shared.read_sessions();
    looked(&shared).await;
    let holds: Vec<String> = (hold::held(&shared.held).into_iter())
        .map(|one| one.id)
        .collect();
    assert_eq!(
        holds,
        ["b0b0d1ce"],
        "no hold is begun for it, and its own is gone"
    );
    assert!(
        !stands(&shared.store, SESSION),
        "and skiff holds no presence of the session"
    );
}

// A steer that reaches the inbox here while the settling runs
// finds nothing to wake: the session is listed on tern alone and the
// hold runs a program that reads no inbox. It goes with the sweep made
// once the hold has ended.
#[tokio::test]
async fn a_steer_arriving_while_the_settling_runs_wakes_nothing_here_and_goes_after() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = parked_and_claimed(dir.path()).await;
    let landing = lands_on_tern(&shared, dir.path()).await;
    let (record, wake, _) = hold_of(&shared);

    shared.claim_ended(&carried(), None).await;
    takes_the_command(&shared);
    rests(&record, false);
    let said = json!({"text": "one more thing", "from": "OAR001"});
    lies_unread(&shared, &said);
    shared.lanes.let_go_ended(&shared);
    shared.read_sessions();
    looked(&shared).await;
    assert!(!wake.exists(), "nothing here is woken for it");
    assert!(
        steers_in(&landing).is_empty(),
        "and it waits while that program runs"
    );

    ends(&shared, 0);
    until("the steer stands on tern", || {
        steers_in(&landing) == [said.clone()]
    })
    .await;
    assert!(
        steers_in(&shared.steers.join(ADDRESS)).is_empty(),
        "and in no inbox here"
    );
}
