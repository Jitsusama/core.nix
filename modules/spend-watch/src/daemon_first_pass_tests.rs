//! What the journal is told of a start and of a pass: a start once its
//! walk is done, the first pass to work after it, always, and any pass
//! that ran past the busiest wait. A start walks every log before its
//! first pass, and a daemon that keeps the history says nothing of itself
//! until that pass has written the status, so whoever reads a start has
//! only the journal to say when it was done and what it cost.

use super::{BUSIEST, Mark, Steps, Used, ended, pass_line, start_line, timed};
use std::time::{Duration, Instant};

/// What a pass's steps are said to have cost, as `Steps::said` would.
fn steps() -> String {
    "logs 1.0 s; picture 2.0 s".into()
}

/// What lay between a start's walk and a pass, as `timed` would say it.
fn between() -> String {
    "between the start's walk and it 0.3 s".into()
}

/// A pass whose steps mustn't be asked for, since nothing is said of it.
fn unasked() -> String {
    panic!("the steps of a pass nothing is said of were put into words")
}

/// The moment `secs` after `from`, the thread having read `megabytes` by
/// then, with nothing else the kernel would count.
fn mark(from: Instant, secs: u64, megabytes: u64) -> Mark {
    Mark {
        at: from + Duration::from_secs(secs),
        used: Used {
            read: Some(megabytes * 1_000_000),
            ..Used::default()
        },
    }
}

/// A start that waited a second for its turn and walked the logs for 36,
/// reading 900 MB as it walked.
fn walked(began: Instant) -> Steps {
    let mut start = Steps::begun_at(mark(began, 0, 0));
    start.ended_at("turn", mark(began, 1, 0));
    start.ended_at("walk", mark(began, 37, 900));
    start
}

// A start says what it took once its walk is done, before any pass: its
// length to its last step, and each step's cost. A start stopped in its
// first pass has then still said what its walk read.
#[test]
fn a_start_says_what_it_took_once_its_walk_is_done() {
    assert_eq!(
        start_line(&walked(Instant::now())),
        "the start took 37.0 s before any pass: turn 1.0 s, 0 MB read; \
         walk 36.0 s, 900 MB read",
        "a start's line isn't its length and its steps as spent"
    );
}

// The first pass to work after a start is said however quick it was: how
// long after the start began it ended, how long it took, what lay
// between the start's walk and it, then what each of its own steps cost.
#[test]
fn the_first_pass_to_work_after_a_start_is_said_however_quick() {
    let said = pass_line(
        Duration::from_millis(3_200),
        Some((Duration::from_millis(41_500), between())),
        steps,
    );
    assert_eq!(
        said.as_deref(),
        Some(
            "the first pass to work ended 41.5 s after the start began and took 3.2 s: \
             between the start's walk and it 0.3 s; in it logs 1.0 s; picture 2.0 s"
        ),
        "a quick first pass after a start wasn't said as it went"
    );
}

// A later pass is said only once it runs past the busiest wait, in the
// words it has had: one as long as that wait is still on time, and its
// steps aren't put into words for nobody.
#[test]
fn a_later_pass_is_said_only_past_the_busiest_wait() {
    assert_eq!(
        pass_line(Duration::from_secs(3), None, unasked),
        None,
        "a quick pass after the first was journalled"
    );
    assert_eq!(
        pass_line(BUSIEST, None, unasked),
        None,
        "a pass as long as the busiest wait was said to be past it"
    );
    let over = BUSIEST + Duration::from_millis(100);
    assert_eq!(
        pass_line(over, None, steps).as_deref(),
        Some(
            "a pass took 120.1 s, past the 120 s a busy wait is capped at, so its warnings \
             came late: logs 1.0 s; picture 2.0 s"
        ),
        "a pass past the busiest wait wasn't said as it has been"
    );
}

// A first pass that also ran past the busiest wait says both in its one
// line: that it was the first, and that its warnings came late.
#[test]
fn a_first_pass_past_the_busiest_wait_says_both() {
    let said = pass_line(
        Duration::from_secs(300),
        Some((Duration::from_secs(420), between())),
        steps,
    );
    assert_eq!(
        said.as_deref(),
        Some(
            "the first pass to work ended 420.0 s after the start began and took 300.0 s, \
             past the 120 s a busy wait is capped at, so its warnings came late: between \
             the start's walk and it 0.3 s; in it logs 1.0 s; picture 2.0 s"
        ),
        "a slow first pass didn't say both that it was first and that it was late"
    );
}

// A start's walk ended 37 seconds in, and the first pass to work began
// two seconds after that and took three. The line counts from the
// start's beginning, not the pass's. The two seconds are in no step of
// the start or the pass, so they are said as their own figure, with what
// was read in them alone: from the start's last step, not its first, to
// the pass's beginning, not its end. The pass's own length is from its
// own beginning. With no start in hand the same pass is quick, and
// nothing is said of it.
#[test]
fn a_first_pass_is_timed_from_the_start_and_says_what_lay_between() {
    let began = Instant::now();
    let start = walked(began);
    let mut steps = Steps::begun_at(mark(began, 39, 950));
    steps.ended_at("logs", mark(began, 40, 960));
    steps.ended_at("cleared", mark(began, 42, 960));
    let now = began + Duration::from_secs(42);
    let (took, said) = timed(&steps, Some(&start), now);
    assert_eq!(
        took,
        Duration::from_secs(3),
        "a pass's length wasn't counted from its own beginning"
    );
    assert_eq!(
        said.as_deref(),
        Some(
            "the first pass to work ended 42.0 s after the start began and took 3.0 s: \
             between the start's walk and it 2.0 s, 50 MB read; in it logs 1.0 s, \
             10 MB read; cleared 2.0 s, 0 MB read"
        ),
        "a first pass wasn't timed from the start, or what lay between wasn't said as spent"
    );
    assert_eq!(
        timed(&steps, None, now),
        (Duration::from_secs(3), None),
        "a quick pass with no start in hand was journalled"
    );
}

// A pass that fails isn't the first to work: the start's steps wait for
// the next, and it ends no step of letting go, having kept nothing. The
// pass that works takes them, once, ends that step, and keeps what it
// showed; a pass after that has none to take, and one that fails then
// leaves what was kept.
#[test]
fn the_first_is_the_first_pass_to_work_and_takes_the_start_once() {
    let began = Instant::now();
    let mut start = Some(Steps::begun_at(mark(began, 0, 0)));
    let mut kept: Option<(&str, Instant, Instant)> = None;
    let mut steps = Steps::begun();
    let busy = || Err("the history was busy".to_owned());
    let named = |steps: &Steps| -> Vec<&str> { steps.spent.iter().map(|step| step.name).collect() };
    let failed = ended(busy(), &mut steps, &mut kept, &mut start);
    assert!(failed.is_none(), "a pass that failed was called the first");
    assert!(
        start.is_some() && kept.is_none(),
        "a pass that failed took the start's steps, or kept a status"
    );
    assert_eq!(
        named(&steps),
        Vec::<&str>::new(),
        "a pass that failed ended a step of letting go"
    );
    let worked = ended(Ok("shown"), &mut steps, &mut kept, &mut start);
    assert_eq!(
        worked.map(|start| start.began.at),
        Some(began),
        "the first pass to work after a failed one wasn't handed the start"
    );
    assert!(
        start.is_none(),
        "the start was left to be handed over twice"
    );
    assert_eq!(
        named(&steps),
        ["cleared"],
        "a pass that worked didn't end the step of letting go"
    );
    let shown = |kept: &Option<(&'static str, Instant, Instant)>| kept.map(|(shown, _, _)| shown);
    assert_eq!(
        shown(&kept),
        Some("shown"),
        "a pass that worked didn't keep what it showed"
    );
    let later = ended(Ok("again"), &mut steps, &mut kept, &mut start);
    assert!(
        later.is_none(),
        "a second pass that worked was called the first"
    );
    let failed = ended(busy(), &mut steps, &mut kept, &mut start);
    assert!(
        failed.is_none(),
        "a pass that failed later was called the first"
    );
    assert_eq!(
        shown(&kept),
        Some("again"),
        "a pass that failed let go of what the pass before it showed"
    );
}
