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
/// none of them, a minute's wait being what it would cost.
///
/// The wait is a blocking task of the test's runtime, which a future
/// let go doesn't end: a caller that bounds this by a timeout of its
/// own fails at that bound, and its runtime's end then waits until
/// the case is over and the runtime of its own has ended or its
/// bound has passed.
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
// 200 ms more to end, as a sweep on a busy machine may; it is over
// when the helper answers. With a runtime that ends this passes at
// any speed. Those 200 ms are what tells a runtime let go in place of
// ended: the helper then answers inside them, and this reads the word
// before the stand-in said it. A helper so slow to answer that they
// pass, or a runtime given that long to end and no longer, passes
// this wrongly. The two cases of an end that outlasts its bound,
// below, tell a runtime let go with no such window: let go, it is
// said ended at once, and each fails for the helper having answered.
#[tokio::test]
async fn a_runtime_that_ends_answers_once_what_ran_off_its_thread_is_over() {
    use std::sync::atomic::{AtomicBool, Ordering};
    let over = Arc::new(AtomicBool::new(false));
    let says = over.clone();
    on_a_runtime_that_ends(move || async move {
        let (started, starts) = tokio::sync::oneshot::channel::<()>();
        let (_case, case_ends) = mpsc::channel::<()>();
        drop(tokio::task::spawn_blocking(move || {
            let _ = started.send(());
            // Nothing is sent: it wakes as the case's own end goes.
            let _ = case_ends.recv();
            std::thread::sleep(Duration::from_millis(200));
            says.store(true, Ordering::SeqCst);
        }));
        // It runs before the case ends, so it is none that waits to.
        starts.await.expect("the stand-in runs");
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

/// The bound the cases below give a runtime's end. It races nothing:
/// what they leave running ends only as the test lets it go, which is
/// after the helper has said the bound passed.
const SOON: Duration = Duration::from_millis(10);

/// How long a stand-in left running by [`left_running`] runs where
/// nothing lets it go: far past [`SOON`], so it outlasts that bound
/// on any machine, and half of [`ENDS_WITHIN`], so a helper that
/// waited that long in place of the bound it was handed sees it end
/// first and answers, as one that lost its bound does.
const LEFT_FOR: Duration = Duration::from_secs(30);

/// What a case says where the helper answered though its runtime's
/// end outlasted the bound it was handed.
const ANSWERED: &str = "the helper answered, though its runtime's end outlasted the bound it was \
                        handed: that bound is lost";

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

// The same of a case that failed: the helper says that it failed and
// where its own words are, and not that it answered.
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

// The helper waits off the test's thread and by the machine's clock,
// so a test whose time is paused is answered as any is. Waited for
// on the test runtime's own timer, as it was until 11 December 2026,
// a paused clock runs on to the bound as soon as the test waits, and
// the helper says the end outlasted it however soon it came. The
// stand-in takes 50 ms to end once its case is over, which is what
// lets a clock that ran on get there first: this passes wrongly on
// a helper whose timer took that long to be reached.
#[tokio::test(start_paused = true)]
async fn a_test_whose_time_is_paused_is_answered_as_any_is() {
    on_a_runtime_that_ends(|| async {
        let (started, starts) = tokio::sync::oneshot::channel::<()>();
        let (_case, case_ends) = mpsc::channel::<()>();
        drop(tokio::task::spawn_blocking(move || {
            let _ = started.send(());
            // Nothing is sent: it wakes as the case's own end goes.
            let _ = case_ends.recv();
            std::thread::sleep(Duration::from_millis(50));
        }));
        starts.await.expect("the stand-in runs");
    })
    .await;
}

/// A bound a case can outlast in under a second, and wide enough
/// that a runtime with nothing left running ends inside it on a busy
/// machine.
const A_WHILE: Duration = Duration::from_millis(300);

// The bound starts as the case is over, and not as it begins: a case
// that takes three times its bound, on a runtime that then ends at
// once, is answered. Bounded from its start, the helper would say
// the end outlasted the bound while the case still ran.
#[tokio::test]
async fn a_case_that_outlasts_the_bound_on_a_runtime_that_ends_is_answered() {
    let answered = on_a_runtime_that_ends_within(A_WHILE, || async {
        std::thread::sleep(A_WHILE * 3);
        "over"
    })
    .await;
    assert_eq!(answered, "over", "the case's own answer");
}
