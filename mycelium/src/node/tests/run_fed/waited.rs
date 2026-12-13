//! The wait that holds a fed run's asker, and the cases of it by
//! itself.
//!
//! A run is long by what it carries and a hung one by where it
//! stands, so an asker is waited on for as long as it comes further,
//! and for no longer in all than a ceiling on the whole. A fed run
//! through a node reaches each ending of that wait only by hanging
//! for as long as the wait is, so the cases here ask it of an asker
//! that is a task, under a paused clock.

use tokio::sync::watch;
use tokio::task::JoinHandle;

use super::*;

/// How far an asker came, as it says each time it comes further,
/// for the wait that holds it ([`while_it_comes`]).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Reached {
    /// Whether the node answered the ask.
    pub(super) answered: bool,
    /// How many of what its asker counts it has come by since.
    pub(super) came: usize,
    /// How many bytes the command said on its errors, read back,
    /// where its asker reads them.
    pub(super) errs: usize,
}

impl Reached {
    /// Counts what `came` holds by now, its errors beside its
    /// output: a command that says only errors comes further too.
    pub(super) fn heard(&mut self, came: &Came) {
        self.came = came.out.len();
        self.errs = came.err.len();
    }
}

/// The longest an asker is waited on in all, however often it comes
/// further: twenty times the [`PATIENCE`] it may stand still.
pub(super) const WHOLE: Duration = PATIENCE.saturating_mul(20);

/// Where an asker stood by what it said at `reached`, in `counted`,
/// what its asker counts, for the words a wait fails by.
fn stood(reached: &watch::Receiver<Reached>, counted: &str) -> String {
    let Reached {
        answered,
        came,
        errs,
    } = *reached.borrow();
    let errs = match errs {
        0 => String::new(),
        errs => format!(", and {errs} bytes of the command's errors"),
    };
    format!("the node answered its ask: {answered}, and it stood at {came} {counted}{errs}")
}

/// What `asked`, an asker on a thread of its own, comes to, waited
/// on for as long as it says at `reached` that it came further: a
/// [`PATIENCE`] since it last did, or since it began, and [`WHOLE`]
/// in all. A run is long by what it carries and a hung one by where
/// it stands, so a bound on the whole alone either fails a slow run
/// on a loaded machine or holds a hung one for minutes. This one
/// fails an asker that stood still, one that came further and never
/// ended, and one that said no more and didn't end, each in its own
/// words, saying where it stood in `counted`, what its asker counts.
/// Its failure is reported once the asker's thread ends, which the
/// asker's own read bounds.
pub(super) async fn while_it_comes<T>(
    asked: JoinHandle<T>,
    mut reached: watch::Receiver<Reached>,
    counted: &str,
) -> T {
    let began = tokio::time::Instant::now();
    tokio::pin!(asked);
    loop {
        let left = WHOLE.saturating_sub(began.elapsed());
        assert!(
            !left.is_zero(),
            "the asker did not end within {WHOLE:?}, though it never stood still for \
             {PATIENCE:?}: {}",
            stood(&reached, counted)
        );
        tokio::select! {
            ended = &mut asked => break ended.expect("the asker asks"),
            further = tokio::time::timeout(PATIENCE.min(left), reached.changed()) => {
                let Ok(further) = further else {
                    // Where the whole ran out first, that is said above.
                    assert!(
                        began.elapsed() >= WHOLE,
                        "the asker stood still for {PATIENCE:?}: {}",
                        stood(&reached, counted)
                    );
                    continue;
                };
                // Its asker is over, and says no more.
                if further.is_err() {
                    let ended = tokio::time::timeout(PATIENCE, &mut asked).await;
                    let Ok(ended) = ended else {
                        panic!(
                            "the asker said no more and did not end within {PATIENCE:?}: {}",
                            stood(&reached, counted)
                        );
                    };
                    break ended.expect("the asker asks");
                }
            }
        }
    }
}

/// What the wait comes to over `asker`, which counts lines: what its
/// asker did or the words the wait failed by, and how long the wait
/// took by the paused clock. The wait is itself waited on for twice
/// its ceiling, so one that never ended fails its case.
async fn waited<T: Send + 'static>(
    asker: JoinHandle<T>,
    reached: watch::Receiver<Reached>,
) -> (Result<T, String>, Duration) {
    let began = tokio::time::Instant::now();
    let waiting = tokio::spawn(async move { while_it_comes(asker, reached, "lines").await });
    let waited = tokio::time::timeout(WHOLE * 2, waiting)
        .await
        .expect("the wait ends by twice its ceiling");
    let waited = waited.map_err(|failed| {
        let words = failed.into_panic();
        let words = words.downcast_ref::<String>();
        words.cloned().expect("a wait fails in words")
    });
    (waited, began.elapsed())
}

/// An asker the node answered, which comes a line further every
/// `each` and ends having come `times` lines, or never where
/// `times` is none; and where it says how far it came.
fn comes(each: Duration, times: Option<usize>) -> (JoinHandle<usize>, watch::Receiver<Reached>) {
    let (reaching, reached) = watch::channel(Reached::default());
    let asker = tokio::spawn(async move {
        reaching.send_modify(|reached| reached.answered = true);
        let mut came = 0;
        while Some(came) != times {
            tokio::time::sleep(each).await;
            came += 1;
            reaching.send_modify(|reached| reached.came = came);
        }
        came
    });
    (asker, reached)
}

// An asker that stood still for a patience fails the wait then, and
// the words say where it stood: whether the node had answered, how
// far it had come, and what the command had said on its errors.
#[tokio::test(start_paused = true)]
async fn an_asker_that_stands_still_fails_its_wait_after_a_patience_saying_where_it_stood() {
    let (reaching, reached) = watch::channel(Reached::default());
    let asker = tokio::spawn(async move {
        let stands = Reached {
            answered: true,
            came: 3,
            errs: 2,
        };
        reaching.send_modify(|reached| *reached = stands);
        std::future::pending::<()>().await;
        drop(reaching);
    });
    let (waited, took) = waited(asker, reached).await;
    assert_eq!(
        waited,
        Err(format!(
            "the asker stood still for {PATIENCE:?}: the node answered its ask: true, and it \
             stood at 3 lines, and 2 bytes of the command's errors"
        )),
        "the wait fails by where its asker stood"
    );
    assert_eq!(
        took, PATIENCE,
        "a patience after the asker last came further"
    );
}

// An asker that comes further is waited on past a patience: five
// lines, twenty seconds apart, take a hundred seconds, and the wait
// gives what the asker did.
#[tokio::test(start_paused = true)]
async fn an_asker_that_comes_further_is_waited_on_past_a_patience() {
    let apart = Duration::from_secs(20);
    let (asker, reached) = comes(apart, Some(5));
    let (waited, took) = waited(asker, reached).await;
    assert_eq!(waited, Ok(5), "the wait gives what its asker came to");
    assert_eq!(took, apart * 5, "as soon as the asker ended");
    assert!(took > PATIENCE, "which is longer than it may stand still");
}

// An asker that comes further and never ends is held no longer
// than the ceiling on the whole, and the wait fails then in the
// ceiling's own words: it came a line every seven seconds, so it
// never stood still a patience, and stood at 85 lines by then.
#[tokio::test(start_paused = true)]
async fn an_asker_that_comes_further_and_never_ends_fails_its_wait_at_the_ceiling() {
    let (asker, reached) = comes(Duration::from_secs(7), None);
    let (waited, took) = waited(asker, reached).await;
    assert_eq!(
        waited,
        Err(format!(
            "the asker did not end within {WHOLE:?}, though it never stood still for \
             {PATIENCE:?}: the node answered its ask: true, and it stood at 85 lines"
        )),
        "the wait fails by its ceiling"
    );
    assert_eq!(took, WHOLE, "at the ceiling, and no later");
}

// An asker that says no more, its word let go, is over: the wait
// takes what it comes to, and fails one that doesn't end within a
// patience of that.
#[tokio::test(start_paused = true)]
async fn an_asker_that_says_no_more_is_waited_on_a_patience_for_its_end() {
    let soon = Duration::from_secs(10);
    let (reaching, reached) = watch::channel(Reached::default());
    let asker = tokio::spawn(async move {
        drop(reaching);
        // The paused clock runs on to where the asker ends, well
        // inside the patience it is waited on for.
        tokio::time::sleep(soon).await;
        9
    });
    let (ended, took) = waited(asker, reached).await;
    assert_eq!(ended, Ok(9), "the wait gives what its asker came to");
    assert_eq!(took, soon, "as soon as the asker ended");

    let (reaching, reached) = watch::channel(Reached::default());
    let asker = tokio::spawn(async move {
        drop(reaching);
        std::future::pending::<()>().await;
    });
    let (waited, took) = waited(asker, reached).await;
    assert_eq!(
        waited,
        Err(format!(
            "the asker said no more and did not end within {PATIENCE:?}: the node answered \
             its ask: false, and it stood at 0 lines"
        )),
        "the wait fails an asker that is over and doesn't end"
    );
    assert_eq!(took, PATIENCE, "a patience after it said no more");
}

// What a command says on its errors is counted beside its output,
// so a run that says only errors is seen to come further.
#[test]
fn what_a_command_says_on_its_errors_is_counted_beside_its_output() {
    let came = Came {
        out: vec![0; 3],
        err: vec![0; 2],
        ended: None,
    };
    let mut reached = Reached::default();
    reached.heard(&came);
    let wanted = Reached {
        answered: false,
        came: 3,
        errs: 2,
    };
    assert_eq!(reached, wanted, "three bytes of output and two of errors");
}
