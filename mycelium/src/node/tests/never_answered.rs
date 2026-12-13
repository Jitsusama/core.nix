//! The looks a node takes at its sessions' processes, where one
//! never answers.
//!
//! Which fence a session shows, which hold it runs in and who asks
//! are read off the machine's processes on a thread of the node's
//! own, and a read there may never end: of a process the kernel
//! won't tell of, or of a folder on a disk that stopped answering.
//! An ask that waited on such a look with no bound was never
//! answered, and each ask after it kept one more thread. So an ask
//! waits only so long and is refused saying so, only so many looks
//! are out at once, one whose ask was let go keeps its place as one
//! waited for does, and the log says once what stands.

use super::nobody_attends::desk::{NeverTold, held_under_a_look, laid_as_a_pipe};
use super::*;
use crate::declared::Kind;
use crate::lines::said_holding;

/// What an ask of the fence a session shows is answered.
type Shown = Result<Kind, String>;

/// Longer, by the node's clock, than an ask waits for its look.
const PAST_A_LOOK: Duration = Duration::from_secs(121);

/// How each refusal of a look ends: when asking again works, whose
/// that is to bring about, and what a session that meets it does.
const ENDS: &str = "asking again works once such a look answers, which is for whoever keeps \
                    skiff to bring about, as no call of a session's does: a session that meets \
                    this tells its orchestrator, as a finding";

/// What the log says of the first ask turned away as no place came
/// to it, so whoever keeps the machine can judge its eight.
const TURNED_AWAY: &str = "skiff turned an ask away for want of a place among the 8 looks it \
                           takes at once at its sessions' processes, 1 since it began: the log \
                           says so again each time that count doubles";

/// What the log says of the first look given up on, and of no other
/// until all have answered.
const FIRST_SAID: &str = "skiff's look at its sessions' processes, asked for the fence it runs \
                          in, gave no answer within 120 s and is waited for no longer: it keeps \
                          its thread until it answers, as each look given up on does, 8 at the \
                          most, and the log says once all have answered";

/// What the log says of a look whose ask was let go before it
/// answered, where it is the first given up on.
const LEFT_SAID: &str = "skiff's look at its sessions' processes, asked for the fence it runs \
                         in, had not answered when its ask was let go and is waited for no \
                         longer: it keeps its thread until it answers, as each look given up on \
                         does, 8 at the most, and the log says once all have answered";

/// What a look that answers says of s-harbour once the pipe is gone:
/// nothing tells when its process started, so nothing proves it.
const UNPROVED: &str = "who owns s-harbour can't be proved here, so the fence it runs in can't \
                        be told";

/// What the log says once every place is kept by a look given up on.
const ALL_SAID: &str = "skiff gave up on all 8 looks it takes at once at its sessions' \
                        processes: an ask that needs one is refused at once until one answers";

/// What an ask of a session's fence is refused with where its own
/// look gave no answer.
fn unanswered() -> String {
    format!(
        "the fence it runs in couldn't be told: the look skiff takes at its sessions' \
         processes gave no answer within 120 s and is waited for no longer; {ENDS}"
    )
}

/// What one is refused with, at once, while every look the node
/// takes at once was given up on and none has answered.
fn none_answers() -> String {
    format!(
        "the fence it runs in couldn't be told: none of the 8 looks skiff takes at once at \
         its sessions' processes has answered, each given up on, so it begins no more until \
         one does; {ENDS}"
    )
}

/// What one is refused with where no place came to it for as long
/// as it waits.
fn no_place() -> String {
    format!(
        "the fence it runs in couldn't be told: skiff had 8 looks at its sessions' processes \
         out, its most at once, and no place among them came to this ask within 120 s; {ENDS}"
    )
}

/// Skiff's node under `dir`, its one session s-harbour, and the pipe
/// laid where the kernel's stand-in tells when that session's process
/// started, which every look at its sessions reads first.
async fn skiff_never_told(dir: &Path) -> (Shared<Memory>, PathBuf) {
    let socket = dir.join("work.sock");
    let skiff = easing_skiff_with(&socket, &["remote"], &json!({}), &harbour_quests()).await;
    (skiff, laid_as_a_pipe(&socket, "stat"))
}

/// An ask of `skiff` for the fence its session shows, on a task of
/// its own.
fn asked(skiff: &Shared<Memory>) -> tokio::task::JoinHandle<Shown> {
    let skiff = skiff.clone();
    tokio::spawn(async move {
        let shown = skiff.shown_owned("s-harbour").await;
        shown.map(|(fence, _)| fence)
    })
}

/// Has the node's clock, held still, go on past what a look is
/// waited for, a round for each of `rounds`, giving the node's tasks
/// their turn after each: 32 turns, since a clock moved by hand
/// wakes each ask's wait, whose task then lets its look go and
/// answers the task that asked, and nothing outside them says when
/// the last of nine such chains has run. Each chain is a few turns
/// long, so 32 is several times what the longest takes.
async fn clock_goes_past(rounds: usize) {
    for _ in 0..rounds {
        tokio::time::advance(PAST_A_LOOK).await;
        for _ in 0..32 {
            tokio::task::yield_now().await;
        }
    }
}

/// Gives the node's tasks their turn until `skiff` has `out` looks
/// out, by the machine's own clock, the node's being held still: a
/// case fails here where it never has as many.
async fn until_out(skiff: &Shared<Memory>, out: usize) {
    let ends = std::time::Instant::now() + PATIENCE;
    while skiff.looks.out() != out {
        assert!(
            std::time::Instant::now() < ends,
            "skiff has {} looks out and not {out}, {} s after they were waited for",
            skiff.looks.out(),
            PATIENCE.as_secs()
        );
        tokio::task::yield_now().await;
    }
}

/// Waits until `skiff` has no look out, each thread that took one
/// ended, and gives no task of the node its turn meanwhile: an ask
/// waiting for a place begins no look before this answers, whatever
/// place is given back. A case fails here where a look never ends.
fn until_none_out(skiff: &Shared<Memory>) {
    let ends = std::time::Instant::now() + PATIENCE;
    while skiff.looks.out() != 0 {
        assert!(
            std::time::Instant::now() < ends,
            "skiff still has {} looks out, {} s after their pipe was let go",
            skiff.looks.out(),
            PATIENCE.as_secs()
        );
        std::thread::yield_now();
    }
}

/// What `asking` answered, waited for by the machine's own clock: a
/// case fails here where an ask is never answered.
async fn answer_of(asking: tokio::task::JoinHandle<Shown>) -> Shown {
    tokio::time::timeout(PATIENCE, asking)
        .await
        .expect("an ask is answered though the look it waits on never is")
        .expect("it runs whole")
}

/// As many asks of `skiff` as `asks`, made at once and each waited
/// for past its look, which the pipe `at` keeps from ever answering:
/// what each was answered, and the hold on the pipe that keeps their
/// looks waiting. The node's clock runs again once this answers.
async fn never_answered(
    skiff: &Shared<Memory>,
    at: PathBuf,
    asks: usize,
) -> (Vec<Shown>, NeverTold) {
    tokio::time::pause();
    let asking: Vec<_> = (0..asks).map(|_| asked(skiff)).collect();
    let never = held_under_a_look(at).await;
    clock_goes_past(2).await;
    tokio::time::resume();
    let mut answered = Vec::new();
    for asking in asking {
        answered.push(answer_of(asking).await);
    }
    (answered, never)
}

// An ask waits on its look for as long as the bound says and no
// longer: it is refused then, in words that say which machine's
// look gave no answer, for how long, and when asking again works.
#[tokio::test]
async fn an_ask_whose_look_never_answers_is_refused_saying_so() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, at) = skiff_never_told(dir.path()).await;
    tokio::time::pause();
    let asking = asked(&skiff);
    let never = held_under_a_look(at).await;
    clock_goes_past(2).await;
    tokio::time::resume();
    let answered = answer_of(asking).await;
    drop(never);
    assert_eq!(
        answered,
        Err(unanswered()),
        "an ask whose look never answers is refused once it was waited for, saying so"
    );
}

// A look given up on keeps its place among the eight the node takes
// at once, since nothing ends a thread at its read. Once all eight
// are so kept, a look begun would only wait behind them: the ask is
// refused at once, and says that.
#[tokio::test]
async fn an_ask_is_refused_at_once_while_every_look_given_up_on_is_out() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, at) = skiff_never_told(dir.path()).await;
    let (answered, never) = never_answered(&skiff, at, 8).await;
    assert_eq!(
        answered,
        vec![Err(unanswered()); 8],
        "each of the eight is refused as its own look gave no answer"
    );
    // Its answer is waited for less long than a look is, by the
    // machine's own clock, so one that comes was not waited the
    // bound for.
    let ninth = answer_of(asked(&skiff)).await;
    drop(never);
    assert_eq!(
        ninth,
        Err(none_answers()),
        "the ninth is refused at once, its clock never moved, saying none of the eight answers"
    );
}

// The log says the first look given up on, and that every place is
// kept by one, each once: eight asks refused and a ninth after them
// make no more lines than those two.
#[tokio::test]
async fn looks_given_up_on_are_said_once_in_the_log() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, at) = skiff_never_told(dir.path()).await;
    let (_, never) = never_answered(&skiff, at, 8).await;
    let ninth = answer_of(asked(&skiff)).await;
    drop(never);
    assert_eq!(
        ninth,
        Err(none_answers()),
        "the ninth ask is refused at once, as every place is kept by a look given up on"
    );
    assert_eq!(
        said_holding("waited for no longer"),
        [FIRST_SAID],
        "the first look given up on is said, and the seven after it are not"
    );
    assert_eq!(
        said_holding("refused at once"),
        [ALL_SAID],
        "that every place is kept by a look given up on is said once"
    );
}

// Looks that answer at last give their places back: an ask after
// them is answered by a look of its own again, and the log says, at
// the first look begun once none is out, that all have answered.
#[tokio::test]
async fn an_ask_is_answered_by_its_look_again_once_those_given_up_on_answer() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, at) = skiff_never_told(dir.path()).await;
    let (_, never) = never_answered(&skiff, at, 8).await;
    // The pipe let go, each look reads its end and answers.
    drop(never);
    let ends = std::time::Instant::now() + PATIENCE;
    let back = "skiff's looks given up on have all answered";
    let answered = loop {
        let answered = answer_of(asked(&skiff)).await;
        if !said_holding(back).is_empty() {
            break answered;
        }
        assert!(
            std::time::Instant::now() < ends,
            "the log never said the looks given up on answered; the last ask: {answered:?}"
        );
        tokio::task::yield_now().await;
    };
    assert_eq!(said_holding(back), [back], "said once, in those words");
    assert_eq!(
        answered,
        Err(UNPROVED.to_owned()),
        "the ask that found none out is answered by its own look, which finds no process to \
         tell of"
    );
}

// Nine asks made at once find eight places: the one left without
// waits for a place as long as it would for its look, and is
// refused saying none came free, which is not that its look gave
// no answer, for none was begun.
#[tokio::test]
async fn an_ask_that_finds_no_place_is_refused_saying_so() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, at) = skiff_never_told(dir.path()).await;
    let (answered, never) = never_answered(&skiff, at, 9).await;
    drop(never);
    let (began, without): (Vec<_>, Vec<_>) =
        (answered.into_iter()).partition(|answered| *answered == Err(unanswered()));
    assert_eq!(
        (began.len(), without),
        (8, vec![Err(no_place())]),
        "eight are refused as their looks gave no answer, and one as it found no place"
    );
    assert_eq!(
        said_holding("for want of a place"),
        [TURNED_AWAY],
        "and the log counts the one turned away, where the eight refused are not"
    );
}

// A look that answers gives its place to the ask that waited
// longest. Nine asks behind eight looks that answer take those
// eight places, and the looks they begin never answer: the ninth
// waits its whole bound for a place and is refused saying none came
// to it, though eight looks answered while it waited. That is not
// that every look was given up on, and its words say which.
#[tokio::test]
async fn an_ask_behind_asks_that_took_each_place_given_back_is_refused_for_want_of_one() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, at) = skiff_never_told(dir.path()).await;
    tokio::time::pause();
    let ahead: Vec<_> = (0..8).map(|_| asked(&skiff)).collect();
    let never = held_under_a_look(at.clone()).await;
    until_out(&skiff, 8).await;
    let behind: Vec<_> = (0..9).map(|_| asked(&skiff)).collect();
    for _ in 0..32 {
        tokio::task::yield_now().await;
    }
    // The pipe let go, each of the eight looks answers and gives
    // its place back: one at its read by the pipe's end, and one
    // whose thread had not yet come to the pipe by finding no file
    // there. Only once all eight have ended is a pipe laid again,
    // or such a thread would come to the second and wait at it;
    // and it is laid before any ask behind them has its turn, so
    // the looks those begin wait as the first eight did.
    drop(never);
    until_none_out(&skiff);
    fs::write(&at, "").expect("a file where the pipe was");
    let at = laid_as_a_pipe(&dir.path().join("work.sock"), "stat");
    let never = held_under_a_look(at).await;
    until_out(&skiff, 8).await;
    clock_goes_past(2).await;
    tokio::time::resume();
    let mut answered = Vec::new();
    for asking in ahead.into_iter().chain(behind) {
        answered.push(answer_of(asking).await);
    }
    drop(never);
    let behind = answered.split_off(8);
    assert!(
        answered.iter().all(|ahead| *ahead != Err(unanswered())),
        "each of the first eight is answered by its own look: {answered:?}"
    );
    let (began, without): (Vec<_>, Vec<_>) =
        (behind.into_iter()).partition(|answered| *answered == Err(unanswered()));
    assert_eq!(
        (began.len(), without),
        (8, vec![Err(no_place())]),
        "eight behind them took the places given back, and the ninth found none"
    );
}

// An ask let go while its look is out, as one whose asker hung up
// is, has given up on that look as much as one that waited its
// bound: the look keeps its thread and its place, and the log says
// how it was left, which is not that it was waited for the bound.
#[tokio::test]
async fn a_look_whose_ask_was_let_go_is_said_as_given_up_on() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, at) = skiff_never_told(dir.path()).await;
    let asking = asked(&skiff);
    let never = held_under_a_look(at).await;
    asking.abort();
    let ended = asking.await;
    drop(never);
    assert!(
        ended
            .as_ref()
            .is_err_and(tokio::task::JoinError::is_cancelled),
        "the ask is let go before its look answers: {ended:?}"
    );
    assert_eq!(
        said_holding("waited for no longer"),
        [LEFT_SAID],
        "the log says the look was left by its ask, and not that its bound passed"
    );
}

// The look the node keeps taking at its sessions' fences takes one
// place and no second while its last has not answered: nine rounds
// of it, the first never answered, leave seven places, so an ask
// after them waits for a look of its own.
#[tokio::test]
async fn the_look_at_fences_takes_no_second_place_while_its_last_never_answered() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, at) = skiff_never_told(dir.path()).await;
    tokio::time::pause();
    let seeing = tokio::spawn(skiff.clone().see_fences());
    let never = held_under_a_look(at).await;
    for _ in 0..9 {
        skiff.said.sessions_said();
        clock_goes_past(1).await;
    }
    let asking = asked(&skiff);
    clock_goes_past(2).await;
    tokio::time::resume();
    let answered = answer_of(asking).await;
    seeing.abort();
    drop(never);
    assert_eq!(
        answered,
        Err(unanswered()),
        "an ask after nine rounds of the look at fences waits for a look of its own"
    );
}

// Letting go of the hold on the pipe ends every read of it, however
// many came to read: where a kernel hands the pipe's end to one
// reader alone, seven of eight looks kept their threads for good,
// and the case that made them never ended and said nothing.
#[tokio::test]
async fn letting_the_pipes_hold_go_ends_each_of_eight_reads_of_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (_skiff, at) = skiff_never_told(dir.path()).await;
    let (opened, opens) = std::sync::mpsc::channel();
    let (ended, ends) = std::sync::mpsc::channel();
    for _ in 0..8 {
        let (at, opened, ended) = (at.clone(), opened.clone(), ended.clone());
        std::thread::spawn(move || {
            let mut pipe = fs::File::open(at).expect("a pipe that is held opens to read");
            opened.send(()).expect("the case waits for each open");
            let read = io::Read::read_to_end(&mut pipe, &mut Vec::new());
            ended
                .send(read.ok())
                .expect("the case waits for each read's end");
        });
    }
    let never = held_under_a_look(at).await;
    let opened = (0..8).map_while(|_| opens.recv_timeout(PATIENCE).ok());
    let opened = opened.count();
    drop(never);
    let ended = (0..8).map_while(|_| ends.recv_timeout(PATIENCE).ok());
    let ended: Vec<_> = ended.collect();
    assert_eq!(
        (opened, ended),
        (8, vec![Some(0); 8]),
        "how many of eight readers opened the pipe while it was held, and what each read \
         once its hold was let go, waited for {} s",
        PATIENCE.as_secs()
    );
}
