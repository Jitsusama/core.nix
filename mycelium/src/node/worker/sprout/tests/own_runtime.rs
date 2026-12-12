//! A runtime of its own for a node a case stops before it lays more:
//! the helper the cases of `kept.rs` stop such a node on, and what it
//! promises of that runtime's end.

use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};
use std::sync::mpsc::{self, RecvTimeoutError};

use super::*;

/// How long a runtime's end may take once its case is over, before
/// the test says what it waits on.
const ENDS_WITHIN: Duration = Duration::from_secs(60);

/// The thread a case runs on, by name: what a case says as it fails
/// is said under it in the test's output.
const ITS_THREAD: &str = "a case on a runtime of its own";

/// Runs `case` to its end on a thread and a runtime of their own, and
/// ends that runtime before it answers. A node that stopped may have
/// left a sweep running off its thread, or waiting to, and a sweep
/// believes the book as its node holds it in memory, whatever a case
/// wrote to the file since. On the test's own runtime such a sweep
/// still ran while the case laid what the next node was to find, and
/// ended a sprout that node was to end, or the last one alone (a gate
/// red by it on 11 December 2026). A runtime's end waits out what runs
/// off its thread, and what waited to run there has run or been let
/// go by then, so no sweep of a node run here is left once this
/// answers. What a node started as a process of its own is not the
/// runtime's, and is left as the node left it.
///
/// That holds of a node made inside `case`, whose sweep is started on
/// the runtime it is made on, as `end_orphans` starts it; a node made
/// before `case` is called is the test's runtime's, and no end here
/// waits for it.
///
/// `case` is called on the runtime of its own, so what it starts
/// before it first waits is that runtime's too. A runtime that hasn't
/// ended [`ENDS_WITHIN`] of its case being over, answered or failed,
/// fails the test saying which, and its thread is left behind. The
/// bound starts as the case is over: a case that never ends is waited
/// on with no word. The cases below hold the bound the helper under
/// this one is handed; that this one hands it a bound is held by
/// none of them, a minute's wait being what it would cost. A runtime
/// of its own that can't be built fails the test in that failure's
/// own words, which no case holds either.
///
/// The wait is a blocking task of the test's runtime, which a future
/// let go doesn't end: a caller whose time runs and that bounds this
/// by a timeout of its own fails at that bound, and its runtime's
/// end then waits until the case is over and the runtime of its own
/// has ended or its bound has passed. A caller whose time is paused,
/// and that doesn't move its clock on itself, has no bound of its
/// own on this: a paused clock isn't run on for it while a blocking
/// task of its runtime is out, as this wait is, so its timeout isn't
/// reached before this answers, or fails by the bound it counts on
/// the machine's clock. One that advances its clock past its timeout
/// reaches it as a caller whose time runs does.
pub(super) async fn on_a_runtime_that_ends<T, F>(case: impl FnOnce() -> F + Send + 'static) -> T
where
    T: Send + 'static,
    F: Future<Output = T>,
{
    on_a_runtime_that_ends_within(ENDS_WITHIN, case).await
}

/// As [`on_a_runtime_that_ends`], the runtime's end bounded at
/// `within` of its case being over.
async fn on_a_runtime_that_ends_within<T, F>(
    within: Duration,
    case: impl FnOnce() -> F + Send + 'static,
) -> T
where
    T: Send + 'static,
    F: Future<Output = T>,
{
    let (over, overs) = mpsc::channel::<bool>();
    let (ended, ends) = mpsc::channel::<()>();
    let ran = std::thread::Builder::new()
        .name(ITS_THREAD.to_owned())
        .spawn(move || {
            let its_own = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .expect("a runtime of its own");
            // A case that fails is caught, so the runtime ends by the
            // statement below however its case went.
            let answer = catch_unwind(AssertUnwindSafe(|| {
                its_own.block_on(async move { case().await })
            }));
            // Each is said by a statement of its own, in this order:
            // how the case went, and, once the runtime's end has
            // waited out what ran off its thread, that it ended.
            let _ = over.send(answer.is_ok());
            drop(its_own);
            let _ = ended.send(());
            answer
        })
        .expect("a thread of its own");
    // Waited for off the test's own thread and by the machine's
    // clock: the test's runtime runs on meanwhile, and one whose time
    // is paused is bounded as any is.
    let waited = tokio::task::spawn_blocking(move || {
        let answered = overs.recv();
        (answered, ends.recv_timeout(within))
    });
    let (answered, ended) = waited.await.expect("the wait for its end");
    let went = if matches!(answered, Ok(true)) {
        "answered".to_owned()
    } else {
        format!("failed, saying why under the thread named {ITS_THREAD:?}")
    };
    assert!(
        !matches!(ended, Err(RecvTimeoutError::Timeout)),
        "the case {went}, and what it left running off its runtime's thread, as a stopped \
         node's sweep is, hadn't ended {within:?} on"
    );
    match ran.join() {
        Ok(Ok(answered)) => answered,
        // What the case said as it failed is said here as it was.
        Ok(Err(failed)) | Err(failed) => resume_unwind(failed),
    }
}

// The cases of `kept.rs` that stop a node and lay more rest on one
// thing of [`on_a_runtime_that_ends`]: it answers only once what its
// case left running off the runtime's thread is over. A stand-in for
// a stopped node's sweep runs there, wakes as its case ends and takes
// [`ENDS_IN`] more to end, as a sweep on a busy machine may; it is
// over when the helper answers. With a runtime that ends this passes
// at any speed. That time is what tells a runtime let go in place of
// ended: the helper then answers inside it, and this reads the word
// before the stand-in said it. A helper so slow to answer that it
// passes, or a runtime given that long to end and no longer, passes
// this wrongly. The cases of an end that outlasts its bound, below,
// tell a runtime let go where its word comes inside their bound:
// let go, it is said ended at once, the helper answers, and those
// of a case that answered fail for it, the one of a case that failed
// in its case's own words, where the helper's were looked for.
#[tokio::test]
async fn a_runtime_that_ends_answers_once_what_ran_off_its_thread_is_over() {
    use std::sync::atomic::{AtomicBool, Ordering};
    let over = Arc::new(AtomicBool::new(false));
    let says = over.clone();
    on_a_runtime_that_ends(move || async move {
        // It runs before the case ends, so it is none that waits to.
        let _case = left_ending_saying(ENDS_IN, move || says.store(true, Ordering::SeqCst)).await;
    })
    .await;
    assert!(
        over.load(Ordering::SeqCst),
        "what a case left running off its runtime's thread is over once the helper answers"
    );
}

// A case is called on the thread of its own with its runtime entered,
// and not first there as it is waited on: what it starts as it is
// called, as a node made before the case's first wait starts its
// sweeps, is that runtime's. Called with no runtime entered, the
// start here fails saying none runs.
#[tokio::test]
async fn a_case_is_called_on_its_own_thread_with_its_runtime_entered() {
    on_a_runtime_that_ends(|| {
        assert_eq!(
            std::thread::current().name(),
            Some(ITS_THREAD),
            "a case is called on the thread of its own"
        );
        let started = tokio::task::spawn_blocking(|| ());
        async move {
            started.await.expect("what it started as it was called ran");
        }
    })
    .await;
}

/// The bound the cases below give a runtime's end. On a runtime that
/// ends it races nothing: what they leave running ends only as the
/// test lets it go, which is after the helper has said the bound
/// passed. A runtime let go in place of ended is said ended as its
/// case is over, and is told here only where its thread says so
/// inside this bound, which is why it is no shorter.
const SOON: Duration = Duration::from_millis(100);

/// How long a stand-in left running by [`left_running`] runs where
/// nothing lets it go: far past [`SOON`], so it outlasts that bound
/// on any machine, and half of [`ENDS_WITHIN`], so a helper that
/// waited that long in place of the bound it was handed sees it end
/// first and answers, as one that lost its bound does.
const LEFT_FOR: Duration = Duration::from_secs(ENDS_WITHIN.as_secs() / 2);

// What the cases below count on of their own times, held as they are
// compiled: a stand-in left running far outlasts the short bound, and
// so does one left [`A_WHILE`] to end; and [`A_WHILE`] is far more
// than a stand-in left [`ENDS_IN`] to end takes.
const _: () = assert!(
    LEFT_FOR.as_millis() >= SOON.as_millis() * 100
        && A_WHILE.as_millis() >= SOON.as_millis() * 20
        && A_WHILE.as_millis() >= ENDS_IN.as_millis() * 20,
    "the cases' own times stand too close for what they tell apart"
);

/// What a case says where the helper answered though what its case
/// left running outlasted the bound it was handed: the helper lost
/// its bound, or let its runtime go where it was to end it.
const ANSWERED: &str = "the helper answered, though what its case left running outlasted the \
                        bound it was handed: that bound is lost, or its runtime was let go";

/// Leaves a stand-in for a sweep that doesn't end running off the
/// runtime's thread, and answers once it runs. It ends as the other
/// end of `lets_go` goes, or [`LEFT_FOR`] on: a helper that lost its
/// bound then answers, and its case fails half a minute on, where it
/// would else wait with no word.
async fn left_running(lets_go: mpsc::Receiver<()>) {
    let (started, starts) = tokio::sync::oneshot::channel::<()>();
    drop(tokio::task::spawn_blocking(move || {
        let _ = started.send(());
        let _ = lets_go.recv_timeout(LEFT_FOR);
    }));
    starts.await.expect("the stand-in runs");
}

// A runtime's end that outlasts its bound fails the test in words,
// where it would else wait on that end for as long as it took: the
// helper waited so, with no bound, until 11 December 2026.
#[tokio::test]
#[should_panic(expected = "the case answered, and what it left running off its runtime's thread")]
async fn a_runtime_whose_end_outlasts_its_bound_fails_the_test_saying_so() {
    let (_kept, lets_go) = mpsc::channel::<()>();
    on_a_runtime_that_ends_within(SOON, move || left_running(lets_go)).await;
    panic!("{ANSWERED}");
}

// The same where the test's time is paused. The bound is counted on
// the machine's clock, so it passes though the test's own clock
// stands still while the helper's wait is out. A helper that kept
// that wait a blocking task and bounded it by the test runtime's
// timer has no bound here, a paused clock never reaching it: the
// stand-in then ends [`LEFT_FOR`] on, the helper answers, and this
// fails saying so.
#[tokio::test(start_paused = true)]
#[should_panic(expected = "the case answered, and what it left running off its runtime's thread")]
async fn a_runtime_whose_end_outlasts_its_bound_fails_a_test_whose_time_is_paused() {
    let (_kept, lets_go) = mpsc::channel::<()>();
    on_a_runtime_that_ends_within(SOON, move || left_running(lets_go)).await;
    panic!("{ANSWERED}");
}

// The same of a case that failed: the helper says that it failed and
// where its own words are, and not that it answered. A helper that
// answered here, its bound lost or its runtime let go, fails this in
// the case's own words, which aren't those looked for.
#[tokio::test]
#[should_panic(expected = "the case failed, saying why under the thread named")]
async fn a_case_that_failed_and_whose_runtime_outlasts_its_bound_is_said_to_have_failed() {
    let (_kept, lets_go) = mpsc::channel::<()>();
    on_a_runtime_that_ends_within::<(), _>(SOON, move || async move {
        left_running(lets_go).await;
        panic!("the case's own words");
    })
    .await;
}

// A case that fails on a runtime that ends fails the test in the
// words the case said.
#[tokio::test]
#[should_panic(expected = "the case's own words")]
async fn a_case_that_fails_fails_the_test_in_its_own_words() {
    on_a_runtime_that_ends::<(), _>(|| async { panic!("the case's own words") }).await;
}

/// How long the stand-in [`left_ending`] leaves takes to end once
/// its case is over.
const ENDS_IN: Duration = Duration::from_millis(200);

/// Leaves a stand-in for a sweep running off the runtime's thread
/// that wakes as what this answers is let go and takes [`ENDS_IN`]
/// more to end, and answers once it runs. A case keeps what this
/// answers to its own end and sends nothing by it.
#[must_use = "the stand-in wakes as this is let go, which is to be as its case ends"]
async fn left_ending() -> mpsc::Sender<()> {
    left_ending_saying(ENDS_IN, || ()).await
}

/// As [`left_ending`], the stand-in taking `takes` to end once it
/// wakes and calling `says` as the last thing it does.
#[must_use = "the stand-in wakes as this is let go, which is to be as its case ends"]
async fn left_ending_saying(
    takes: Duration,
    says: impl FnOnce() + Send + 'static,
) -> mpsc::Sender<()> {
    let (started, starts) = tokio::sync::oneshot::channel::<()>();
    let (case, case_ends) = mpsc::channel::<()>();
    drop(tokio::task::spawn_blocking(move || {
        let _ = started.send(());
        // Nothing is sent: it wakes as the case's own end goes.
        let _ = case_ends.recv();
        std::thread::sleep(takes);
        says();
    }));
    starts.await.expect("the stand-in runs");
    case
}

// The helper waits off the test's thread and by the machine's clock,
// so a test whose time is paused is answered as any is. Waited for
// by a future on the test runtime's own timer, as it was until 11
// December 2026, a paused clock runs on to the bound as soon as the
// test waits, and the helper says the end outlasted it however soon
// it came. The stand-in takes [`ENDS_IN`] to end once its case is
// over, which is what lets a clock that ran on get there first: this
// passes wrongly on a helper whose timer took that long to be
// reached. A wait kept a blocking task and bounded by that timer
// holds the paused clock still and passes this; the paused case of
// an end that outlasts its bound, above, tells that one.
#[tokio::test(start_paused = true)]
async fn a_test_whose_time_is_paused_is_answered_as_any_is() {
    on_a_runtime_that_ends(|| async {
        let _case = left_ending().await;
    })
    .await;
}

// What the helper's own doc says of a caller whose time is paused
// and that doesn't move its clock on: a timeout of the caller's
// around the helper isn't reached while the helper's wait is out,
// the paused clock not being run on for it meanwhile, so the helper
// answers though the case took far longer than that timeout by the
// machine's clock. Such a caller's own timeout bounds nothing: the
// helper's bound on its runtime's end is the one there is, and a
// case that never ends has none. This leans on the helper waiting on
// nothing of the test's runtime before its wait is out: a paused
// clock is run on to the timeout wherever the test waits with no
// blocking task out.
#[tokio::test(start_paused = true)]
async fn a_paused_callers_own_timeout_isnt_reached_while_the_helper_waits() {
    let bounded = tokio::time::timeout(
        Duration::from_millis(1),
        on_a_runtime_that_ends(|| async {
            let _case = left_ending().await;
            "over"
        }),
    );
    assert_eq!(
        bounded.await.ok(),
        Some("over"),
        "the helper answers, the caller's own timeout not reached"
    );
}

// The same where the caller advances its paused clock past its own
// timeout: it is reached then, the case still running, which a
// running caller's is too, below. The case gives up [`A_WHILE`] on,
// so a helper that held the test's thread until its case was over
// answers first, and this fails for the answer.
#[tokio::test(start_paused = true)]
async fn a_paused_caller_that_advances_its_clock_reaches_its_own_timeout() {
    let (kept, lets_go) = mpsc::channel::<()>();
    let bounded = tokio::time::timeout(
        SOON,
        on_a_runtime_that_ends(move || async move {
            let _ = lets_go.recv_timeout(A_WHILE);
        }),
    );
    let (answer, ()) = tokio::join!(bounded, tokio::time::advance(SOON * 2));
    assert!(
        answer.is_err(),
        "the caller's own timeout is reached once its clock is advanced past it"
    );
    // Let go, so the end of the test's runtime, which waits out the
    // helper's wait, has a case that is over to wait on.
    drop(kept);
}

/// A bound a case can outlast in a few seconds, and wide enough
/// that a runtime left [`ENDS_IN`] of work ends inside it on a busy
/// machine. It is also how long a case that waits for a word of the
/// test waits before it gives up, and how long a stand-in that
/// outlasts [`SOON`] and no more takes to end.
const A_WHILE: Duration = Duration::from_secs(4);

// The bound starts as the case is over, and not as it begins: a case
// that takes a second more than its bound, on a runtime that then
// takes [`ENDS_IN`] to end, is answered. It is the case's thread, the
// runtime's own, that sleeps that long, by the machine's clock.
// Bounded from its start, the helper would say the end outlasted the
// bound while the case still ran; one that counted from the start
// and gave the runtime's end what was left of the bound, nothing,
// would say so too, the end not yet come when it looks.
#[tokio::test]
async fn a_case_that_outlasts_the_bound_on_a_runtime_that_ends_is_answered() {
    let answered = on_a_runtime_that_ends_within(A_WHILE, || async {
        let _case = left_ending().await;
        std::thread::sleep(A_WHILE + Duration::from_secs(1));
        "over"
    })
    .await;
    assert_eq!(answered, "over", "the case's own answer");
}

// The bound the helper is handed is the one it keeps: a runtime that
// takes [`A_WHILE`] to end, handed [`SOON`], fails the test saying
// so, where a longer bound would have seen it end. A helper that
// kept a bound of its own longer than [`A_WHILE`], whatever it was
// handed, answers here, and this fails saying so. One whose own
// bound is shorter than that and longer than [`ENDS_IN`] passes this
// and the case above, and is told by none.
#[tokio::test]
#[should_panic(expected = "the case answered, and what it left running off its runtime's thread")]
async fn a_runtime_that_ends_after_the_bound_it_was_handed_fails_the_test_saying_so() {
    on_a_runtime_that_ends_within(SOON, || async {
        let _case = left_ending_saying(A_WHILE, || ()).await;
    })
    .await;
    panic!("{ANSWERED}");
}

// The helper waits off the test's thread, so the test's own runtime
// runs on meanwhile: a task of it, started before the helper is
// called and run only once the test waits, sends the word the case
// waits for on its own thread. A helper that held the test's thread
// until its case was over would keep that task from running: the
// case gives up [`A_WHILE`] on and answers that no word came.
#[tokio::test]
async fn a_task_of_the_tests_runtime_runs_while_the_helper_waits() {
    let (word, words) = mpsc::channel::<()>();
    let sends = tokio::spawn(async move {
        let _ = word.send(());
    });
    let heard =
        on_a_runtime_that_ends(move || async move { words.recv_timeout(A_WHILE).is_ok() }).await;
    assert!(
        heard,
        "a task of the test's runtime ran while the helper waited on its case"
    );
    sends.await.expect("the task ran to its end");
}

// What the helper's own doc says of a caller whose time runs: a
// timeout of its own around the helper is reached at that bound, the
// case still running. The case gives up [`A_WHILE`] on, so a helper
// that held the test's thread until its case was over answers the
// first time it is asked, and this fails for the answer.
#[tokio::test]
async fn a_running_callers_own_timeout_is_reached_while_its_case_runs() {
    let (kept, lets_go) = mpsc::channel::<()>();
    let bounded = tokio::time::timeout(
        SOON,
        on_a_runtime_that_ends(move || async move {
            let _ = lets_go.recv_timeout(A_WHILE);
        }),
    );
    assert!(
        bounded.await.is_err(),
        "the caller's own timeout is reached, its case still running"
    );
    // Let go, so the end of the test's runtime, which waits out the
    // helper's wait, has a case that is over to wait on.
    drop(kept);
}
