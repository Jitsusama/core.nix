//! A hold's program in which nothing presents, told apart by what it
//! uses of the processor: one that uses none is judged at 45 s and
//! said to stand still, one that works is given until it stands
//! still or three minutes are over, and each is said for what it is.

use std::fs;
use std::path::Path;

use serde_json::{Value, json};

use super::super::presence;
use super::node_before::closed_before;
use super::not_presenting::{passes, stuck, told};
use super::unsaid::{booked, hangs_up};
use super::{connects, records};
use crate::node::tests::P4242;
use crate::node::worker::Holdings;

/// What the record of a session says it is stuck on where its
/// hold's program stood still from its start.
const STILL_AT_45: &str = "the hold 5e551011 has run a program 45 s with nothing presenting, the \
                           last 30 s using no processor";

/// Another process's number than any the machine of a case names.
const BEGUN_BY_IT: u32 = P4242 + 9;

/// Has the stand-in for `/proc` in `dir` say the process `pid`,
/// begun by `parent`, has used `ticks` clock ticks of the processor.
fn uses(dir: &Path, pid: u32, parent: u32, ticks: u64) {
    let folder = dir.join("proc").join(pid.to_string());
    fs::create_dir_all(&folder).expect("its folder is made");
    // After its name: its state, its parent, nine fields this reads
    // nothing of, and what it used as itself, the fourteenth.
    let stat = format!("{pid} (pi) S {parent} 0 0 0 0 0 0 0 0 0 {ticks} 0 0 0 0\n");
    fs::write(folder.join("stat"), stat).expect("what it used is written");
}

/// Has the process `pid`, begun by `parent`, work through `seconds`
/// from `used` ticks: a second and a half of the processor each ten
/// seconds, as a pi that starts on a loaded machine. Answers what it
/// has used by the end.
async fn works(dir: &Path, (pid, parent): (u32, u32), used: u64, seconds: u64) -> u64 {
    let mut used = used;
    for _ in 0..seconds / 10 {
        used += 150;
        uses(dir, pid, parent, used);
        passes(10).await;
    }
    used
}

/// The words of each finding told of a hold's program in which
/// nothing presents.
fn words(shared: &crate::node::Shared<crate::store::memory::Memory>) -> Vec<String> {
    told(shared).into_iter().map(|(_, text)| text).collect()
}

// On 16 December 2026 a session that began itself again on a loaded
// machine took over 45 seconds to present, and its node told the
// cells of its web that it was not presenting: a false word, since
// it was starting all the while. Measured that day, a pi that
// starts uses over a second of the processor in every second until
// it presents, and one that stands at a question uses none in 75
// seconds. A program that works is not judged at 45 seconds, and
// one that presents while it works is never judged at all.
#[tokio::test(start_paused = true)]
async fn a_program_that_works_through_its_start_is_not_said_stuck_at_45_s() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::worker_machine(dir.path(), None);
    let holdings = Holdings::default();
    booked(&shared);
    hangs_up(&shared, &holdings, Some("lead01"));
    works(dir.path(), (P4242, 1), 0, 60).await;
    assert_eq!(
        stuck(&shared),
        Value::Null,
        "a start that works was said stuck at 45 s: its record says so at 60 s"
    );
    let early = told(&shared);
    assert!(early.is_empty(), "and its web was told: {early:?}");

    let again = connects(&shared, &holdings, Some(500));
    let answer = again.be(presence("05f6", "3WRKR5"));
    assert!(answer.is_ok(), "it presents: {answer:?}");
    passes(600).await;
    assert!(told(&shared).is_empty(), "one that presents is told never");
}

// The judgement at 45 seconds stands where it was true: a program
// that has used no processor for the 30 seconds before it is at a
// question nobody answers. Its record and its notice say that it
// used none and for how long, so a reader knows it is not a start
// that runs late.
#[tokio::test(start_paused = true)]
async fn a_program_that_stands_still_is_judged_at_45_s_and_said_to_use_no_processor() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::worker_machine(dir.path(), None);
    let holdings = Holdings::default();
    booked(&shared);
    uses(dir.path(), P4242, 1, 35);
    hangs_up(&shared, &holdings, Some("lead01"));
    passes(44).await;
    assert_eq!(stuck(&shared), Value::Null, "a start has 45 s to present");

    passes(2).await;
    let said = stuck(&shared);
    assert_eq!(said["why"], "not-presenting", "it is judged at 45 s");
    assert_eq!(
        said["of"],
        json!(STILL_AT_45),
        "its record says nothing of what its program uses"
    );
    let told = words(&shared);
    assert!(!told.is_empty(), "and its web is told");
    let still = "its hold 5e551011 has run a program 45 s with no session, the last 30 s using no \
                 processor.";
    for text in &told {
        assert!(
            text.contains(still),
            "the notice says nothing of what its program uses: {text}"
        );
        assert!(text.chars().count() < 240, "in a line read whole: {text}");
    }
}

// A start that runs late and then stops at a question is the same
// stall, later. It is judged the first time its program has stood
// still for 30 seconds, which the node finds by a read each 30
// seconds from the last it saw the program move.
#[tokio::test(start_paused = true)]
async fn a_program_that_stops_working_is_judged_once_it_has_stood_still_30_s() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::worker_machine(dir.path(), None);
    let holdings = Holdings::default();
    hangs_up(&shared, &holdings, None);
    works(dir.path(), (P4242, 1), 0, 60).await;
    passes(44).await;
    assert_eq!(
        stuck(&shared),
        Value::Null,
        "it worked until 60 s and was read moved at 75 s: it is said stuck by 104 s"
    );

    passes(2).await;
    assert_eq!(
        stuck(&shared)["of"],
        json!(
            "the hold 5e551011 has run a program 105 s with nothing presenting, the last 30 s \
             using no processor"
        ),
        "one that stopped working is not judged once it has stood still 30 s"
    );
}

// A program that works on with nothing presenting is not hidden for
// good: at three minutes it is said whatever it uses, as one still
// working, once, and nothing is ended by that.
#[tokio::test(start_paused = true)]
async fn a_program_still_working_at_three_minutes_is_said_so_then_and_once() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::worker_machine(dir.path(), None);
    let holdings = Holdings::default();
    booked(&shared);
    hangs_up(&shared, &holdings, Some("lead01"));
    let used = works(dir.path(), (P4242, 1), 0, 170).await;
    passes(9).await;
    assert_eq!(
        stuck(&shared),
        Value::Null,
        "one that works has three minutes: its record says it stuck at 179 s"
    );

    uses(dir.path(), P4242, 1, used + 150);
    passes(2).await;
    assert_eq!(
        stuck(&shared)["of"],
        json!("the hold 5e551011 is still working after 180 s with nothing presenting"),
        "one still working at three minutes is not said so"
    );
    let said = words(&shared);
    assert!(!said.is_empty(), "and its web is told then");
    let working = "its hold 5e551011 is still working after 180 s with no session.";
    for text in &said {
        assert!(
            text.contains(working),
            "the notice says not that it works still: {text}"
        );
    }

    works(dir.path(), (P4242, 1), used + 150, 600).await;
    assert_eq!(words(&shared).len(), said.len(), "each is told once");
}

// A pi runs what it started: the processes below a hold's program
// work for it. What they use counts as the program's own, so a
// program that waits on one of them that works is not standing
// still.
#[tokio::test(start_paused = true)]
async fn what_a_program_started_uses_counts_as_its_own() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::worker_machine(dir.path(), None);
    let holdings = Holdings::default();
    uses(dir.path(), P4242, 1, 35);
    hangs_up(&shared, &holdings, None);
    works(dir.path(), (BEGUN_BY_IT, P4242), 0, 60).await;
    assert_eq!(
        stuck(&shared),
        Value::Null,
        "the process its program started works: it is said stuck all the same"
    );
}

// A holder that begins its program again gives it a new number, and
// a new process has used nothing yet: read by its ticks alone it
// would stand as still as the one before. A program whose number
// changed between two reads has worked, and is counted from there.
#[tokio::test(start_paused = true)]
async fn a_program_begun_again_under_another_number_has_worked() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::worker_machine(dir.path(), None);
    let holdings = Holdings::default();
    uses(dir.path(), P4242, 1, 35);
    uses(dir.path(), BEGUN_BY_IT, 1, 35);
    hangs_up(&shared, &holdings, None);
    passes(30).await;
    records(
        &shared.held.join("5e551011.json"),
        "pid",
        json!(BEGUN_BY_IT),
    );
    passes(16).await;
    assert_eq!(
        stuck(&shared),
        Value::Null,
        "its program began again at 30 s: it is said stuck at 45 s"
    );

    passes(30).await;
    assert_eq!(
        stuck(&shared)["of"],
        json!(
            "the hold 5e551011 has run a program 75 s with nothing presenting, the last 30 s \
             using no processor"
        ),
        "the one begun again is not judged once it has stood still 30 s"
    );
}

// A presence the node before this one left is counted from this
// node's first look, and its hold's program is read from then too:
// one that stands still is judged inside a minute of the node's
// start, as a close this node saw is, and said to use no processor.
#[tokio::test(start_paused = true)]
async fn a_program_the_node_before_left_standing_still_is_read_from_this_nodes_start() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::worker_machine(dir.path(), None);
    uses(dir.path(), P4242, 1, 35);
    closed_before(&shared, None);
    let after = Holdings::default();
    after.let_go_ended(&shared);
    passes(46).await;
    assert_eq!(
        stuck(&shared)["of"],
        json!(STILL_AT_45),
        "what the node before left is not read as this node starts"
    );
}
