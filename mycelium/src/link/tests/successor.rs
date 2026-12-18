//! A link its node keeps, handed on to a successor before the way
//! under it grows old.
//!
//! A way into a machine in a cloud runs through a tunnel its provider ends
//! at the tunnel's twelfth hour, and the link ended with it: every machine
//! of a node whose links began together dropped together, and each was
//! dialled again as a drop. These hold a node to dialling such a way a
//! second time once its link is old enough, and to going on with the
//! newer link as the older lets go, with no mark of a drop at either
//! machine; to leaving the older link standing, unmarked, where the newer
//! one can't be made or never says hello, and making another; to going on
//! with the newer link, no drop marked at the node, where the older ends of
//! itself as the newer is made, and to hearing that end where the
//! newer then never stands, its log saying why it didn't; to
//! hearing the takeover of an older link that a link other than the
//! newer took over, where the newer then never stands; to saying
//! in its log, of a link not handed on, what may still end it; to
//! dialling a link something began to cross as its dial's turn came
//! no later than twenty minutes past when it fell due; to waiting
//! those twenty minutes on a link something crosses before its way
//! is dialled a second time, and no longer than something crosses
//! it; to saying in its log that a link is being handed on with
//! something crossing it only once its way's dial answered, and
//! where the newer one then never stands; to a whole wait after a
//! dial that failed, whatever crosses the link; to never dialling
//! a second time a way nothing ends by age; and hold the moment
//! each way's link moves to the way's name.

use std::collections::BTreeSet;
use std::sync::Mutex;
use std::sync::atomic::Ordering;

use tokio::sync::watch;
use tokio::task::JoinHandle;

use super::successor_stands::kept_by;
use super::taken_over::{carries, taken_over, watched};
use super::*;
use crate::link::budget::IN_FLIGHT;
use crate::link::dial::Dial;
use crate::link::refused::Refusals;
use crate::link::successor::{self, AGAIN_FIRST, IDLE_WITHIN, SPREAD, SUCCEEDED_AT};

/// How a dial of [`Piped`] goes.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Goes {
    /// Kestrel's end of a link runs at its far end.
    Answered,
    /// It fails, as a tunnel that won't open.
    Refused,
    /// It opens, and nothing is ever said at its far end.
    Silent,
    /// It opens over a pipe that holds a few bytes at once, its far
    /// end left to whoever plays it: a link whose far end reads
    /// nothing is held in what it next writes.
    Narrow,
}

/// A way from skiff to kestrel over pipes: each dial makes a pipe of
/// its own, as a fresh tunnel would be, and goes as `goes` says of
/// it, by how many came before, or is answered where that says
/// nothing.
pub(super) struct Piped {
    pub(super) kestrel: Memory,
    goes: Vec<Goes>,
    /// Whether what carries the way ends it at an age of its own.
    ends: bool,
    dialled: watch::Sender<usize>,
    /// Kestrel's end of each dial answered, oldest first.
    far: Mutex<Vec<JoinHandle<io::Result<()>>>>,
    /// The far end of each dial left silent or narrow, held open.
    silent: Mutex<Vec<DuplexStream>>,
}

impl Piped {
    /// A way its provider ends by age, as a tunnel is.
    pub(super) fn to(kestrel: &Memory, goes: &[Goes]) -> Arc<Self> {
        Self::ended(kestrel, goes, true)
    }

    /// A way nothing ends by age, as one over SSH alone is.
    fn that_nothing_ends(kestrel: &Memory) -> Arc<Self> {
        Self::ended(kestrel, &[], false)
    }

    /// A way whose dials go as `goes` says, and that something ends
    /// by age or nothing does, as `ends` says.
    fn ended(kestrel: &Memory, goes: &[Goes], ends: bool) -> Arc<Self> {
        Arc::new(Self {
            kestrel: kestrel.clone(),
            goes: goes.to_vec(),
            ends,
            dialled: watch::channel(0).0,
            far: Mutex::default(),
            silent: Mutex::default(),
        })
    }

    /// Whether the way is dialled `times` times in all, waited on
    /// for two links' whole ages by the clock and no longer.
    async fn is_dialled(&self, times: usize) -> bool {
        let mut dialled = self.dialled.subscribe();
        let enough = dialled.wait_for(|dialled| *dialled >= times);
        matches!(
            tokio::time::timeout(SUCCEEDED_AT * 2, enough).await,
            Ok(Ok(_))
        )
    }

    /// Waits until the way has been dialled `times` times in all.
    pub(super) async fn dialled(&self, times: usize) {
        assert!(
            self.is_dialled(times).await,
            "the way wasn't dialled {times} times within {:?}: it was dialled {} times",
            SUCCEEDED_AT * 2,
            *self.dialled.borrow()
        );
    }

    /// Kestrel's end of the way's first link.
    pub(super) fn first_far(&self) -> JoinHandle<io::Result<()>> {
        self.far.lock().expect("the far ends").remove(0)
    }

    /// The far end of the first dial left silent or narrow.
    pub(super) fn first_silent(&self) -> DuplexStream {
        self.silent.lock().expect("the silent ends").remove(0)
    }

    /// One dial of the way, gone as `goes` says of it.
    fn reached(&self) -> io::Result<Connection> {
        let mut before = 0;
        self.dialled.send_modify(|dialled| {
            before = *dialled;
            *dialled += 1;
        });
        let goes = self.goes.get(before).copied().unwrap_or(Goes::Answered);
        if goes == Goes::Refused {
            return Err(io::Error::other("the tunnel wouldn't open"));
        }
        let holds = if goes == Goes::Narrow { 16 } else { 1 << 16 };
        let (near, far) = tokio::io::duplex(holds);
        if matches!(goes, Goes::Silent | Goes::Narrow) {
            self.silent.lock().expect("the silent ends").push(far);
        } else {
            let far = end(&self.kestrel, "kestrel", far);
            self.far.lock().expect("the far ends").push(far);
        }
        let (reading, writing) = tokio::io::split(near);
        Ok(connection(reading, writing))
    }
}

impl Dial for Piped {
    fn describe(&self) -> String {
        "kestrel over a pipe".to_owned()
    }

    fn dial(&self, _realm: &str) -> impl Future<Output = io::Result<Connection>> + Send {
        std::future::ready(self.reached())
    }

    fn ends_by_age(&self) -> bool {
        self.ends
    }

    fn there(&self, words: &[String]) -> Vec<String> {
        words.to_vec()
    }

    fn machine(&self) -> Option<String> {
        Some("kestrel".to_owned())
    }
}

/// Skiff and kestrel, each with a session of its own, and skiff's
/// node keeping a link to kestrel over `way` from now on, in `dir`:
/// the link stands, each carrying the other's session. The third is
/// skiff's keeping of the way, which ends only as its last link does.
async fn kept(way: &Arc<Piped>, dir: &std::path::Path) -> (Memory, Memory, Keeping) {
    kept_by(way, dir, Refusals::default()).await
}

/// Skiff's keeping of a way, as [`kept`] began it.
pub(super) type Keeping = JoinHandle<io::Result<()>>;

/// How skiff's keeping of a way ended, waited on no longer than
/// [`PATIENCE`] of the machine's own clock, which a keeping that
/// never ends would otherwise hold its run for.
pub(super) async fn ended(keeping: Keeping) -> io::Result<()> {
    let Some(ended) = within_patience(keeping).await else {
        panic!("skiff's keeping of the way didn't end within {PATIENCE:?} of the machine's clock");
    };
    ended.expect("skiff's keeping of the way")
}

/// Holds that skiff still keeps its way, `when` saying what has
/// happened to its link.
fn still_kept(keeping: &Keeping, when: &str) {
    assert!(
        !keeping.is_finished(),
        "skiff's keeping of the way ended {when}, where a link of it should stand"
    );
}

/// Holds that skiff and kestrel each carry the other's first
/// session in reach and count no drop of their link, `when` saying
/// what has happened to it.
fn unmarked(skiff: &Memory, kestrel: &Memory, when: &str) {
    assert_eq!(
        (skiff.endings("kestrel", 0), kestrel.endings("skiff", 0)),
        (0, 0),
        "a drop of the link was counted, at skiff and at kestrel, {when}"
    );
    assert!(
        carries(skiff, "walgit", "kestrel"),
        "skiff no longer carries kestrel's session in reach, {when}: {:?}",
        skiff.presences()
    );
    assert!(
        carries(kestrel, "harbor", "skiff"),
        "kestrel no longer carries skiff's session in reach, {when}: {:?}",
        kestrel.presences()
    );
}

/// Skiff's node keeping a way to kestrel whose first link's far
/// end is played from here, as [`kept_busy`] begins it.
struct Busy {
    /// Skiff's keeping of the way.
    keeping: Keeping,
    /// What skiff's node asks kestrel through.
    asks: starts::Asks,
    /// Where kestrel's end of the first link says what it says.
    far: WriteHalf<DuplexStream>,
    /// Each frame skiff's end of the first link said, as JSON.
    hears: mpsc::UnboundedReceiver<Value>,
    /// Ends once skiff's end of the first link has let its pipe go.
    left: JoinHandle<()>,
}

/// What skiff's node hears of a start it asked kestrel.
type Answer = JoinHandle<Result<Reply, starts::Unsent>>;

impl Busy {
    /// Has skiff's node ask kestrel a start, which crosses the
    /// first link for as long as that stands and nothing answers
    /// it ([`Self::refuses`]): the number skiff's end asked it as,
    /// once it has, and what its node hears of it.
    async fn asks_a_start(&mut self) -> (u64, Answer) {
        let start: Start =
            serde_json::from_value(json!({"work": {}, "command": ["pi"]})).expect("a start");
        let asks = self.asks.clone();
        let answer =
            tokio::spawn(async move { asks.ask_within("kestrel", start, SUCCEEDED_AT * 2).await });
        let asked = async {
            loop {
                let said = self.hears.recv().await.expect("skiff's end says more");
                if let Some(start) = said.get("Start") {
                    return start["ask"].as_u64().expect("a start's ask");
                }
            }
        };
        let ask = tokio::time::timeout(PATIENCE, asked)
            .await
            .expect("skiff's end asks kestrel the start its node asked");
        (ask, answer)
    }

    /// Answers the start skiff's end asked as `ask`, as kestrel:
    /// that it starts nothing.
    async fn refuses(&mut self, ask: u64) {
        let reply = Err("kestrel starts nothing".to_owned());
        says(&mut self.far, &[Frame::Started { ask, reply }]).await;
    }
}

/// Skiff's node keeping a link to kestrel over `way` from now on,
/// in `dir`, its dials taking their turns from `refusals`, with
/// something crossing that link. The way's first dial is one it
/// leaves silent, and kestrel's end of it is played from here: it
/// says kestrel's hello, as an end that says no machine each
/// minute, and that it holds nothing, then hears all skiff's end
/// says and answers none of it. An end whose hello said it would
/// is taken as gone three minutes of the machine's own clock on,
/// and a case that passes hours on a stopped clock runs longer
/// than that on a busy machine. Skiff's node asks
/// kestrel a start over that link ([`Busy::asks_a_start`]), asked
/// by the time this answers: the second and third are that ask's.
async fn kept_busy(
    way: &Arc<Piped>,
    dir: &std::path::Path,
    refusals: Refusals,
) -> (Busy, u64, Answer) {
    let asks = starts::Asks::default();
    let there: starts::There = Arc::new(|_: &str, words: &[String]| words.to_vec());
    let starting = Starting {
        asking: Some(Asking::Kept(asks.clone(), there)),
        ..starting_in(dir)
    };
    let keeping = tokio::spawn({
        let way = Arc::clone(way);
        async move {
            let first = way.dial("work").await.expect("the way's first dial");
            let (store, skiff) = (Memory::default(), member("skiff"));
            let (ended, _said) =
                successor::run(&*way, (store, &skiff), first, (None, starting), &refusals).await;
            ended.map(|_ending| ())
        }
    });
    way.dialled(1).await;
    let (reading, mut far) = tokio::io::split(way.first_silent());
    let have = Frame::Have {
        messages: Vec::new(),
        living: Some(Vec::new()),
    };
    let hello = Hello {
        facts: false,
        ..realm("kestrel").hello()
    };
    says(&mut far, &[Frame::Hello(hello), have]).await;
    let (frames, hears) = mpsc::unbounded_channel::<Value>();
    let left = tokio::spawn(async move {
        let mut lines = BufReader::new(reading).lines();
        while let Ok(Some(line)) = lines.next_line().await {
            let _ = frames.send(serde_json::from_str(&line).expect("a frame is JSON"));
        }
    });
    let reached = within_patience(async {
        while asks.there("kestrel").is_none() {
            tokio::task::yield_now().await;
        }
    });
    assert!(
        reached.await.is_some(),
        "skiff's node reached kestrel through no link within {PATIENCE:?}"
    );
    let mut busy = Busy {
        keeping,
        asks,
        far,
        hears,
        left,
    };
    let (ask, answer) = busy.asks_a_start().await;
    (busy, ask, answer)
}

#[tokio::test(start_paused = true)]
async fn a_link_of_an_age_to_hand_on_is_handed_on_to_a_newer_one_with_no_drop_marked() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let way = Piped::to(&Memory::default(), &[]);
    let began = tokio::time::Instant::now();
    let (skiff, kestrel, keeping) = kept(&way, dir.path()).await;
    let at_skiff = watched(&skiff, "kestrel");
    let at_kestrel = watched(&kestrel, "skiff");

    way.dialled(2).await;
    let (old, second) = (began.elapsed(), tokio::time::Instant::now());
    let due = SUCCEEDED_AT + successor::spread(&way.describe());
    assert!(
        (due..=due + PATIENCE).contains(&old),
        "the way was dialled a second time {old:?} after its link began, not in the \
         {PATIENCE:?} that follow the {due:?} its name gives"
    );
    taken_over(way.first_far(), "skiff").await;
    // A session begun since crosses only by the newer link, so once
    // skiff holds it that link stands and every mark is as it stays.
    kestrel.start_here("gannet", json!({"session": "gannet"}), true);
    until(&skiff, |store| carries(store, "gannet", "kestrel")).await;

    assert!(
        !at_skiff.load(Ordering::Relaxed),
        "skiff read kestrel out of reach while its link was handed on"
    );
    assert!(
        !at_kestrel.load(Ordering::Relaxed),
        "kestrel read skiff out of reach while its link was handed on"
    );
    unmarked(&skiff, &kestrel, "once the link was handed on");
    still_kept(&keeping, "once the link was handed on");

    way.dialled(3).await;
    let newer = second.elapsed();
    assert!(
        newer >= SUCCEEDED_AT,
        "the way was dialled a third time {newer:?} after its second link began, sooner \
         than the {SUCCEEDED_AT:?} a link is handed on at"
    );
}

#[tokio::test(start_paused = true)]
async fn a_link_that_ends_of_itself_as_its_successor_is_made_marks_no_drop_at_its_node() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let way = Piped::to(&Memory::default(), &[]);
    let (skiff, kestrel, keeping) = kept(&way, dir.path()).await;
    let at_skiff = watched(&skiff, "kestrel");

    way.dialled(2).await;
    // The older link's tunnel dies under it as the newer is made.
    way.first_far().abort();
    kestrel.start_here("gannet", json!({"session": "gannet"}), true);
    until(&skiff, |store| carries(store, "gannet", "kestrel")).await;

    assert!(
        !at_skiff.load(Ordering::Relaxed),
        "skiff read kestrel out of reach as its link ended with a successor being made"
    );
    assert_eq!(
        skiff.endings("kestrel", 0),
        0,
        "skiff counted a drop of a link that ended with its successor being made"
    );
    assert!(
        carries(&skiff, "walgit", "kestrel"),
        "skiff no longer carries kestrel's session in reach: {:?}",
        skiff.presences()
    );
    still_kept(&keeping, "once its link ended with a successor being made");
}

#[tokio::test(start_paused = true)]
async fn a_successor_that_never_stands_leaves_its_node_the_end_of_the_link_before_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let way = Piped::to(&Memory::default(), &[Goes::Answered, Goes::Silent]);
    let (skiff, _kestrel, keeping) = kept(&way, dir.path()).await;

    way.dialled(2).await;
    // The older link's tunnel dies under it as the newer is made,
    // and the newer's far end never says hello.
    way.first_far().abort();
    let ended = ended(keeping).await;

    assert!(
        !matches!(&ended, Err(error) if never_stood(error)),
        "skiff's keeping of a way whose link stood to be handed on ended as one whose link never \
         stood, which its node dials again as a machine never up: {ended:?}"
    );
    assert_eq!(
        skiff.endings("kestrel", 0),
        1,
        "skiff counted other than one drop of a link that ended with no successor to stand"
    );
}

// A node says only the end it is told, which here is the older
// link's: why the newer one never came up was in no line.
#[tokio::test(start_paused = true)]
async fn a_successor_that_never_stands_is_said_in_the_log_with_why() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let way = Piped::to(&Memory::default(), &[Goes::Answered, Goes::Silent]);
    let (_skiff, _kestrel, keeping) = kept(&way, dir.path()).await;

    way.dialled(2).await;
    way.first_far().abort();
    let _ended = ended(keeping).await;

    let said: Vec<String> = crate::lines::said()
        .into_iter()
        .filter(|line| line.starts_with("kestrel over a pipe's newer link "))
        .collect();
    assert_eq!(
        said,
        [format!(
            "kestrel over a pipe's newer link never stood (the other end said nothing within \
             {:?}): its node is told how the link before it ended",
            dial::HELLO_WITHIN
        )],
        "skiff's log says other than once, whole, why its link's successor never stood"
    );
}

// A link taken over as its successor was being made was read as
// handed on to that successor, whichever link took it: where it
// was another and the successor never stood, the node heard the
// end of a link that never came up.
#[tokio::test(start_paused = true)]
async fn a_link_another_took_over_as_its_successor_was_made_is_heard_as_taken_over() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let way = Piped::to(&Memory::default(), &[Goes::Answered, Goes::Silent]);
    let (skiff, kestrel, keeping) = kept(&way, dir.path()).await;

    way.dialled(2).await;
    // Another link of the two machines asks for the claim the older
    // holds, while the successor's far end has said nothing.
    let _other = linked(&skiff, &kestrel, 1 << 16);
    let ended = ended(keeping).await;

    let taker = (ended.as_ref().err()).and_then(|error| taken_over_by(error).map(str::to_owned));
    assert_eq!(
        taker.as_deref(),
        Some("kestrel"),
        "skiff's keeping of a way whose link another link took over, its successor never \
         standing, didn't end as that takeover: {ended:?}"
    );
    assert_eq!(
        skiff.endings("kestrel", 0),
        0,
        "skiff counted a drop of a link another link took over, which carries kestrel in \
         its place"
    );
}

#[tokio::test(start_paused = true)]
async fn a_successor_that_cannot_be_made_leaves_the_link_standing_and_another_is_made() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let goes = [Goes::Answered, Goes::Refused, Goes::Silent];
    let way = Piped::to(&Memory::default(), &goes);
    let (skiff, kestrel, keeping) = kept(&way, dir.path()).await;

    way.dialled(2).await;
    let refused = tokio::time::Instant::now();
    way.dialled(3).await;
    let waited = refused.elapsed();
    assert!(
        waited >= AGAIN_FIRST,
        "the way was dialled again {waited:?} after its dial was refused, sooner than \
         {AGAIN_FIRST:?}"
    );
    unmarked(&skiff, &kestrel, "while a successor's far end said nothing");

    way.dialled(4).await;
    unmarked(
        &skiff,
        &kestrel,
        "once a successor that said nothing was let go",
    );
    taken_over(way.first_far(), "skiff").await;
    kestrel.start_here("gannet", json!({"session": "gannet"}), true);
    until(&skiff, |store| carries(store, "gannet", "kestrel")).await;
    unmarked(&skiff, &kestrel, "once the fourth dial's link took it over");
    still_kept(&keeping, "once the fourth dial's link took it over");
}

#[tokio::test(start_paused = true)]
async fn a_link_not_handed_on_is_said_to_stand_unless_its_successor_asked_for_its_claim() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let way = Piped::to(&Memory::default(), &[Goes::Answered, Goes::Refused]);
    let (_skiff, _kestrel, keeping) = kept(&way, dir.path()).await;

    // The third dial comes only once the second's failure was said.
    way.dialled(3).await;
    let said: Vec<String> = crate::lines::said()
        .into_iter()
        .filter(|line| line.starts_with("kestrel over a pipe's link "))
        .collect();
    assert_eq!(
        said,
        [format!(
            "kestrel over a pipe's link wasn't handed on to a newer one (its way couldn't be \
             dialled: the tunnel wouldn't open): it stands unless the newer had asked for its \
             machine's claim, which ends it as a drop, and the next is made for it in \
             {AGAIN_FIRST:?}"
        )],
        "what skiff's log says of its link once a successor's dial was refused"
    );
    still_kept(&keeping, "once a successor's dial was refused");
}

// What crosses a link as it lets go is dropped with it, so one
// with something crossing it is given twenty minutes past when it
// fell due for that to end.
#[tokio::test(start_paused = true)]
async fn a_link_something_crosses_is_waited_on_twenty_minutes_before_its_way_is_dialled_again() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let way = Piped::to(&Memory::default(), &[Goes::Silent, Goes::Silent]);
    let began = tokio::time::Instant::now();
    let (busy, _ask, answer) = kept_busy(&way, dir.path(), Refusals::default()).await;

    way.dialled(2).await;
    let old = began.elapsed();
    let waited = SUCCEEDED_AT + successor::spread(&way.describe()) + IDLE_WITHIN;
    assert!(
        (waited..=waited + PATIENCE).contains(&old),
        "the way of a link with a start unanswered was dialled a second time {old:?} after \
         its link began, not in the {PATIENCE:?} that follow the {waited:?} its name gives \
         and the {IDLE_WITHIN:?} such a link is waited on"
    );
    assert!(
        !answer.is_finished(),
        "the start was answered or dropped before a newer link stood, so nothing crossed \
         the link as its way was dialled"
    );
    still_kept(&busy.keeping, "as its way was dialled a second time");
}

// The twenty minutes are the most such a link is waited on, not
// how long: its tunnel's end is no further off for the wait.
#[tokio::test(start_paused = true)]
async fn a_link_waited_on_is_dialled_again_as_soon_as_nothing_crosses_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let way = Piped::to(&Memory::default(), &[Goes::Silent, Goes::Silent]);
    let began = tokio::time::Instant::now();
    let (mut busy, ask, _answer) = kept_busy(&way, dir.path(), Refusals::default()).await;

    // Five minutes past when the link fell due, the start still
    // unanswered: its way was dialled once.
    let due = SUCCEEDED_AT + successor::spread(&way.describe());
    tokio::time::sleep_until(began + due + IDLE_WITHIN / 4).await;
    assert_eq!(
        *way.dialled.borrow(),
        1,
        "the way of a link with a start unanswered was dialled again inside the \
         {IDLE_WITHIN:?} such a link is waited on"
    );
    busy.refuses(ask).await;
    let answer = tokio::time::Instant::now();
    way.dialled(2).await;

    let after = answer.elapsed();
    assert!(
        after <= PATIENCE,
        "the way was dialled a second time {after:?} after the last thing crossing its \
         link was answered, not within {PATIENCE:?}"
    );
    still_kept(&busy.keeping, "as its way was dialled a second time");
}

// The line is the one record that a node went on knowing something
// crossed a link, so it is said where the newer one never stands.
#[tokio::test(start_paused = true)]
async fn a_busy_link_whose_newer_one_never_stands_is_said_crossed_in_the_log_all_the_same() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let way = Piped::to(&Memory::default(), &[Goes::Silent; 3]);
    let (busy, _ask, _answer) = kept_busy(&way, dir.path(), Refusals::default()).await;

    // The third dial comes only once the second's link never stood.
    way.dialled(3).await;
    let said = crate::lines::said();
    let at = |words: &str| said.iter().position(|line| line.contains(words));
    let (crossed, stands) = (at("crossing it still"), at("wasn't handed on"));
    assert!(
        crossed.is_some() && crossed < stands,
        "skiff's log says something crosses the link at line {crossed:?}, not ahead of line \
         {stands:?}, where it says the link wasn't handed on: {said:?}"
    );
    still_kept(&busy.keeping, "once its newer link never stood");
}

// Only a turn let go is tried again by the twenty minutes' end: a
// dial that failed past them waits its whole minute.
#[tokio::test(start_paused = true)]
async fn a_busy_links_refused_dial_is_made_again_a_whole_wait_on() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let goes = [Goes::Silent, Goes::Refused, Goes::Silent];
    let way = Piped::to(&Memory::default(), &goes);
    let (busy, _ask, _answer) = kept_busy(&way, dir.path(), Refusals::default()).await;

    way.dialled(2).await;
    let refused = tokio::time::Instant::now();
    way.dialled(3).await;
    let waited = refused.elapsed();
    assert!(
        (AGAIN_FIRST..=AGAIN_FIRST + PATIENCE).contains(&waited),
        "the way of a link with a start unanswered was dialled again {waited:?} after its \
         dial was refused, not in the {PATIENCE:?} that follow {AGAIN_FIRST:?}"
    );
    still_kept(&busy.keeping, "as its way was dialled a third time");
}

// The log said a link «is handed on with something crossing it
// still» before its way was dialled: of a hand-on that never came
// where the dial then failed, and once more at each dial after.
#[tokio::test(start_paused = true)]
async fn a_link_is_said_being_handed_on_with_something_crossing_it_once_its_dial_answers() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let goes = [Goes::Silent, Goes::Refused, Goes::Answered];
    let way = Piped::to(&Memory::default(), &goes);
    let (busy, _ask, _answer) = kept_busy(&way, dir.path(), Refusals::default()).await;

    way.dialled(3).await;
    let left = tokio::time::timeout(PATIENCE, busy.left).await;
    assert!(
        matches!(left, Ok(Ok(()))),
        "skiff's end of the older link held its pipe {PATIENCE:?} past the dial of a newer \
         one that answers: {left:?}"
    );

    let said = crate::lines::said();
    let at = |words: &str| said.iter().position(|line| line.contains(words));
    let crossing: Vec<&String> =
        (said.iter().filter(|line| line.contains("crossing it"))).collect();
    let [line] = crossing.as_slice() else {
        panic!(
            "skiff's log says other than once, of a way whose second dial was refused and \
             third answered, that something crosses the link: {crossing:?}"
        );
    };
    assert_eq!(
        line.as_str(),
        "kestrel over a pipe's link is being handed on with something crossing it still, \
         1200s or more after it was first due: what crosses it is dropped if it lets go",
        "what skiff's log says of a link handed on with a start unanswered"
    );
    let (refused, told) = (at("its way couldn't be dialled"), at("crossing it"));
    assert!(
        refused.is_some_and(|refused| Some(refused) < told),
        "skiff's log says something crosses the link at line {told:?}, not after line \
         {refused:?}, where it says the dial before was refused"
    );
    still_kept(&busy.keeping, "once its link was handed on");
}

// A link something began to cross as its dial's turn came was
// tried again a minute on, and after each such try twice as long
// on, with no heed to when its twenty minutes ended: one tried so
// seconds before they did was dialled most of a minute past them.
#[tokio::test(start_paused = true)]
async fn a_link_crossed_as_its_dials_turn_came_is_dialled_as_its_twenty_minutes_end() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let way = Piped::to(&Memory::default(), &[Goes::Silent, Goes::Silent]);
    let refusals = Refusals::default();
    let began = tokio::time::Instant::now();
    let (mut busy, ask, _answer) = kept_busy(&way, dir.path(), refusals.clone()).await;
    // Every turn of the node's budget of dials is out, so the
    // way's next dial waits for one.
    let mut turns = Vec::new();
    for number in 0..IN_FLIGHT {
        let machine = format!("rook-{number}");
        turns.push(refusals.bringing.turn(&machine, "a room over a pipe").await);
    }
    let waited = began + SUCCEEDED_AT + successor::spread(&way.describe()) + IDLE_WITHIN;
    tokio::time::sleep_until(waited - Duration::from_secs(15)).await;

    // Nothing crosses the link now, so its way's dial asks for its
    // turn, and something crosses it again before that turn comes.
    busy.refuses(ask).await;
    let waits = || {
        let mut said = crate::lines::said().into_iter();
        said.any(|line| line.starts_with("kestrel over a pipe waits its turn to be dialled"))
    };
    let turn_asked = tokio::time::timeout(Duration::from_secs(5), async {
        while !waits() {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    });
    assert!(
        turn_asked.await.is_ok(),
        "the way's dial asked for no turn within five seconds of nothing crossing its link"
    );
    let (_ask, _answer) = busy.asks_a_start().await;
    drop(turns.pop());

    way.dialled(2).await;
    // A quarter of the first wait a failed try is given: time for
    // the dial's turn to come, and well short of that wait.
    let (now, slack) = (tokio::time::Instant::now(), AGAIN_FIRST / 4);
    assert!(
        (waited..=waited + slack).contains(&now),
        "the way was dialled a second time {:?} after its link began, not in the \
         {slack:?} after the {:?} that a link with something crossing it is waited on \
         until",
        now - began,
        waited - began
    );
    still_kept(&busy.keeping, "as its way was dialled a second time");
}

#[tokio::test(start_paused = true)]
async fn a_link_over_a_way_nothing_ends_by_age_is_never_handed_on() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let way = Piped::that_nothing_ends(&Memory::default());
    let (skiff, kestrel, keeping) = kept(&way, dir.path()).await;

    assert!(
        !way.is_dialled(2).await,
        "a way nothing ends by age was dialled {} times in the {:?} after its link began",
        *way.dialled.borrow(),
        SUCCEEDED_AT * 2
    );
    unmarked(&skiff, &kestrel, "at twice the age a link is handed on at");
    still_kept(&keeping, "at twice the age a link is handed on at");
}

#[test]
fn a_ways_name_alone_says_how_long_past_that_age_its_link_is_handed_on() {
    let ways: Vec<String> = (0..50)
        .map(|number| format!("room-{number} over a tunnel"))
        .collect();
    let spreads: Vec<Duration> = ways.iter().map(|way| successor::spread(way)).collect();
    let again: Vec<Duration> = ways.iter().map(|way| successor::spread(way)).collect();
    assert_eq!(
        spreads, again,
        "a way's link moved at another moment when asked twice"
    );
    let latest = spreads.iter().max().copied().unwrap_or_default();
    assert!(
        latest < SPREAD,
        "a way's link is handed on {latest:?} past the age of one, not inside {SPREAD:?}"
    );
    let (moments, most): (BTreeSet<Duration>, _) =
        (spreads.into_iter().collect(), ways.len() * 4 / 5);
    assert!(
        moments.len() >= most,
        "{} ways' links are handed on at {} moments, fewer than {most}, so many move together",
        ways.len(),
        moments.len()
    );
}
