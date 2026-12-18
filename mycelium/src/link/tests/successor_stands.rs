//! When a link is said handed on, and its newer link's dial counted
//! as one heard: as the newer link stands and no sooner. Neither is
//! where another link took the older one over and the newer never
//! stood, which the log says with when the older ended, nor where
//! the newer took the older's claim and ended before it stood,
//! which the log says in a line of its own with how the newer
//! ended. And how late a link may be handed on, against the age of
//! the tunnel it may have begun over.

use tokio::io::AsyncReadExt;

use super::successor::{Goes, Keeping, Piped, ended};
use super::taken_over::{carries, taken_over};
use super::*;
use crate::link::dial::Dial;
use crate::link::refused::Refusals;
use crate::link::successor;

/// How old the tunnel under a link may be as the link begins: five
/// hours, since a link begun again rides the tunnel it had, and its
/// provider's program gives a link a tunnel of its own past that.
const TUNNEL_RIDDEN_TO: Duration = Duration::from_secs(5 * 60 * 60);

/// The age a provider ends a tunnel into a machine at.
const TUNNEL_ENDS_AT: Duration = Duration::from_secs(12 * 60 * 60);

/// Skiff and kestrel, each with a session of its own, and skiff's
/// node keeping a link to kestrel over `way` from now on, in `dir`,
/// each dial after its first taking its turn from `refusals`: the
/// link stands, each carrying the other's session. The third is
/// skiff's keeping of the way, which ends only as its last link does.
pub(super) async fn kept_by(
    way: &Arc<Piped>,
    dir: &std::path::Path,
    refusals: Refusals,
) -> (Memory, Memory, Keeping) {
    let (skiff, kestrel) = (Memory::default(), way.kestrel.clone());
    skiff.start_here("harbor", json!({"session": "harbor"}), true);
    kestrel.start_here("walgit", json!({"session": "walgit"}), true);
    let (store, starting, way) = (skiff.clone(), starting_in(dir), Arc::clone(way));
    let keeping = tokio::spawn(async move {
        let first = way.dial("work").await.expect("the way's first dial");
        let skiff = member("skiff");
        let (ended, _said) =
            successor::run(&*way, (store, &skiff), first, (None, starting), &refusals).await;
        ended.map(|_ending| ())
    });
    until(&skiff, |store| carries(store, "walgit", "kestrel")).await;
    until(&kestrel, |store| carries(store, "harbor", "skiff")).await;
    (skiff, kestrel, keeping)
}

/// The lines of this case's log that say the way's link was handed
/// on to a newer one.
fn said_handed_on() -> Vec<String> {
    let said = crate::lines::said().into_iter();
    said.filter(|line| line.starts_with("kestrel over a pipe's link was handed on to a newer one"))
        .collect()
}

/// The lines of this case's log that say when the way's link ended
/// as one taken over while a newer one was being made for it, which
/// is said where none came up for that newer one or it was turned
/// away as it began.
fn said_taken_over() -> Vec<String> {
    let said = crate::lines::said().into_iter();
    said.filter(|line| line.starts_with("kestrel over a pipe's link ended as one taken over, "))
        .collect()
}

/// A way whose second dial is never answered, kept by skiff, whose
/// link another link of the two machines then takes over: how many
/// links the node's budget saw stand before that, the budget's
/// count, and how skiff's keeping of the way ended.
async fn taken_over_by_another() -> (u64, watch::Receiver<u64>, io::Result<()>) {
    let (before, stood, _over, ended) = taken_over_at().await;
    (before, stood, ended)
}

/// As [`taken_over_by_another`], with how long after the way's
/// first link began the older was over, to the second it takes to
/// let go, third.
async fn taken_over_at() -> (u64, watch::Receiver<u64>, Duration, io::Result<()>) {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let way = Piped::to(&Memory::default(), &[Goes::Answered, Goes::Silent]);
    let refusals = Refusals::default();
    let stood = refusals.bringing.budget().stood();
    let began = tokio::time::Instant::now();
    let (skiff, kestrel, keeping) = kept_by(&way, dir.path(), refusals).await;
    let before = *stood.borrow();
    way.dialled(2).await;
    // Another link of the two machines asks for the claim the older
    // holds, while the successor's far end has said nothing.
    let _other = linked(&skiff, &kestrel, 1 << 16);
    let older = within_patience(way.first_far()).await;
    assert!(older.is_some(), "the older link ended within {PATIENCE:?}");
    let over = began.elapsed();
    (before, stood, over, ended(keeping).await)
}

#[test]
fn a_link_begun_on_a_tunnel_five_hours_old_is_handed_on_before_the_tunnel_ends() {
    let latest: Duration = [
        TUNNEL_RIDDEN_TO,
        successor::SUCCEEDED_AT,
        successor::SPREAD,
        successor::IDLE_WITHIN,
        successor::STANDS_WITHIN,
    ]
    .iter()
    .sum();
    assert!(
        latest < TUNNEL_ENDS_AT,
        "a link begun on a tunnel {TUNNEL_RIDDEN_TO:?} old may be handed on with that tunnel \
         {latest:?} old, past the {TUNNEL_ENDS_AT:?} its provider ends it at"
    );
}

// The line was said as the older link ended as one taken over,
// whichever link took it: where it was another and the newer never
// stood, the log said a hand-on, then that the newer never stood,
// then the takeover its node was told.
#[tokio::test(start_paused = true)]
async fn a_link_another_took_over_is_never_said_handed_on_where_its_newer_never_stood() {
    let (_before, _stood, ended) = taken_over_by_another().await;

    assert_eq!(
        said_handed_on(),
        Vec::<String>::new(),
        "skiff's log says its link was handed on to a newer one, though another link took \
         it over and the newer one never stood: its keeping ended {ended:?}"
    );
}

// Where another link took the older one over and the newer never
// stood, no line said when the older ended: the first word of it
// came as the newer ended, by a hello's bound minutes on, and was
// stamped then.
#[tokio::test(start_paused = true)]
async fn a_link_taken_over_whose_newer_never_stood_is_said_with_when_it_ended() {
    let (_before, _stood, over, ended) = taken_over_at().await;

    let said = said_taken_over();
    let [line] = &said[..] else {
        panic!(
            "skiff's log says other than once when its link ended as one taken over, its \
             newer one never standing: its keeping ended {ended:?}, and its log holds {:#?}",
            crate::lines::said()
        );
    };
    assert!(
        line.ends_with(" after it began, as a newer one was being made for it"),
        "the line says other than that a newer link was being made for it: {line}"
    );
    let dated = ended_after(line);
    assert!(
        dated < over + 2 * LOOK_EVERY && over < dated + 2 * LOOK_EVERY,
        "the line dates the older link's end other than by when it was over, {over:?} after \
         it began: {line}"
    );
    let log = crate::lines::said();
    let next = log.iter().skip_while(|said| *said != line).nth(1);
    let never_stood = format!(
        "kestrel over a pipe's newer link never stood (the other end said nothing within \
         {:?}): its node is told how the link before it ended",
        dial::HELLO_WITHIN
    );
    assert_eq!(
        next,
        Some(&never_stood),
        "skiff's log says other than why the newer link never stood right after the line \
         that dates the older link's end: its log holds {log:#?}"
    );
}

// The newer link's dial was counted as one whose link was seen to
// stand as the older ended as one taken over, so a dial that said
// nothing counted against its machine no longer.
#[tokio::test(start_paused = true)]
async fn a_newer_link_that_never_stood_is_never_counted_as_a_dial_heard() {
    let (before, stood, ended) = taken_over_by_another().await;

    assert_eq!(
        *stood.borrow(),
        before,
        "the node's budget counts a link seen to stand since the way's second dial, which \
         nothing answered: skiff's keeping ended {ended:?}"
    );
}

// The line and the count stand as they did where the newer link is
// the one the older let go for: once each, by the time the newer
// link carries a session begun after the node's budget saw it stand.
#[tokio::test(start_paused = true)]
async fn a_link_handed_on_is_said_so_once_and_its_newer_links_dial_counted_once() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let way = Piped::to(&Memory::default(), &[]);
    let refusals = Refusals::default();
    let stood = refusals.bringing.budget().stood();
    let (skiff, kestrel, keeping) = kept_by(&way, dir.path(), refusals).await;
    let before = *stood.borrow();

    way.dialled(2).await;
    taken_over(way.first_far(), "skiff").await;
    let mut counted = stood.clone();
    let seen = within_patience(counted.wait_for(|count| *count > before)).await;
    assert!(
        seen.is_some_and(|seen| seen.is_ok()),
        "the node's budget never counted the newer link as one seen to stand"
    );
    // Read once the newer link carries a session begun since: a
    // line said twice as it stood would be here by then. A second
    // hand-on, which a link only just begun isn't due, is not
    // waited for, and the count is held to one by the budget.
    kestrel.start_here("gannet", json!({"session": "gannet"}), true);
    until(&skiff, |store| carries(store, "gannet", "kestrel")).await;

    let said = said_handed_on();
    assert_eq!(
        said.len(),
        1,
        "skiff's log says other than once that its link was handed on: {said:?}"
    );
    assert_eq!(
        *stood.borrow(),
        before + 1,
        "the node's budget counts other than one link seen to stand since the way's second dial"
    );
    assert_eq!(
        said_taken_over(),
        Vec::<String>::new(),
        "skiff's log dates its link's end as one taken over while a newer one was being \
         made, though it was handed on"
    );
    assert!(
        !keeping.is_finished(),
        "skiff's keeping of the way ended once its link was handed on"
    );
}

/// A way whose second dial reaches a far end played from here over
/// a pipe too narrow for a link's opening, kept by skiff: the far
/// end hears the newer link's hello, says kestrel's and reads no
/// more, so the newer link takes the claim the older holds and is
/// held in its opening. Answers once the older link is over.
async fn held_as_it_opens() -> Held {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let way = Piped::to(&Memory::default(), &[Goes::Answered, Goes::Narrow]);
    let refusals = Refusals::default();
    let stood = refusals.bringing.budget().stood();
    let began = tokio::time::Instant::now();
    let (_skiff, _kestrel, keeping) = kept_by(&way, dir.path(), refusals).await;
    let before = *stood.borrow();
    way.dialled(2).await;
    let (mut reading, mut writing) = tokio::io::split(way.first_silent());
    let mut hello = Vec::new();
    while hello.last() != Some(&b'\n') {
        hello.push(reading.read_u8().await.expect("the newer link says hello"));
    }
    says(&mut writing, &[Frame::Hello(realm("kestrel").hello())]).await;
    let older = within_patience(way.first_far()).await;
    assert!(older.is_some(), "the older link ended within {PATIENCE:?}");
    Held {
        far: (reading, writing),
        keeping,
        over: began.elapsed(),
        stood: (before, stood),
        _dir: dir,
    }
}

/// A newer link held as it opens ([`held_as_it_opens`]), the older
/// one over.
struct Held {
    /// The far end of the newer link, played from here.
    far: Far,
    /// Skiff's keeping of the way.
    keeping: Keeping,
    /// How long after the way's first link began the older was
    /// over, to the second it takes to let go.
    over: Duration,
    /// How many links the node's budget had seen stand before the
    /// way's second dial, and the budget's count.
    stood: (u64, watch::Receiver<u64>),
    /// The folder skiff's keeping runs in, kept for as long as it runs.
    _dir: tempfile::TempDir,
}

/// Both halves of a far end played from here.
type Far = (ReadHalf<DuplexStream>, WriteHalf<DuplexStream>);

/// How long after it began `line` says the older link ended.
fn ended_after(line: &str) -> Duration {
    let said = line
        .split(", ")
        .find_map(|part| part.strip_suffix("s after it began"));
    let seconds = said.and_then(|seconds| seconds.parse().ok());
    Duration::from_secs_f64(seconds.unwrap_or_else(|| panic!("no age in seconds in: {line}")))
}

/// The lines of this case's log that say the way's link ended as
/// one a newer link took over and the newer one ended before it
/// stood, `how` being how the newer one ended.
fn said_never_stood(how: &str) -> Vec<String> {
    let opens = "kestrel over a pipe's link ended as one a newer link took over, ";
    let ends = format!(
        " after it began, and the newer one made for it ended before it stood ({how}): its \
         node is told how the newer one ended"
    );
    let said = crate::lines::said().into_iter();
    said.filter(|line| line.starts_with(opens) && line.ends_with(&ends))
        .collect()
}

// A newer link that took the older one's claim was said handed on
// to as the older ended, though it had yet to stand: where its far
// end then went, the log told a hand-on of a way left with no link,
// and then only that its link dropped.
#[tokio::test(start_paused = true)]
async fn a_newer_link_that_ends_before_it_stands_is_said_so_and_never_handed_on_to() {
    let held = held_as_it_opens().await;
    drop(held.far);
    let ended = ended(held.keeping).await;

    assert_eq!(
        said_handed_on(),
        Vec::<String>::new(),
        "skiff's log says its link was handed on to a newer one that never stood: its \
         keeping ended {ended:?}"
    );
    let said = said_never_stood("broken pipe");
    assert_eq!(
        said.len(),
        1,
        "skiff's log says other than once that the newer link ended before it stood, its \
         far end gone: {:#?}",
        crate::lines::said()
    );
    assert_eq!(
        said_taken_over(),
        Vec::<String>::new(),
        "skiff's log dates the older link's end in a line of its own too, though the line \
         of the newer link's end says it"
    );
    assert!(
        (ended.as_ref()).is_err_and(|error| error.kind() == io::ErrorKind::BrokenPipe),
        "skiff's node is told other than how the newer link ended: {ended:?}"
    );
}

// Once the older link is over nothing but a link's own bounds ends
// a newer one that never stands: held in its opening by a far end
// that reads no more, it ends as any link whose far end takes
// nothing, and is said so.
#[tokio::test(start_paused = true)]
async fn a_newer_link_held_as_it_opens_ends_by_a_links_own_bound() {
    let held = held_as_it_opens().await;
    let ended = ended(held.keeping).await;

    assert_eq!(
        said_handed_on(),
        Vec::<String>::new(),
        "skiff's log says its link was handed on to a newer one that never stood: its \
         keeping ended {ended:?}"
    );
    let said = said_never_stood(&format!("the other end took nothing for {SILENT_AFTER:?}"));
    let [line] = &said[..] else {
        panic!(
            "skiff's log says other than once that the newer link ended before it stood, its \
             far end taking nothing: {:#?}",
            crate::lines::said()
        );
    };
    let dated = ended_after(line);
    assert!(
        dated < held.over + 2 * LOOK_EVERY && held.over < dated + 2 * LOOK_EVERY,
        "the line dates the older link's end by when the newer one ended, or by the newer \
         link's own age, where the older was over {:?} after it began: {line}",
        held.over
    );
    assert!(
        (ended.as_ref()).is_err_and(|error| error.kind() == io::ErrorKind::TimedOut),
        "skiff's node is told other than how the newer link ended: {ended:?}"
    );
}

// The wait itself: a newer link that took the older one's claim and
// is held as it opens was said handed on to as the older ended. It
// is handed on to once its far end reads again and it stands, and
// no sooner, in a line that says when the older link ended.
#[tokio::test(start_paused = true)]
async fn a_hand_on_is_said_as_the_newer_link_stands_and_no_sooner() {
    let held = held_as_it_opens().await;
    let (before, mut stood) = held.stood;
    // Well past the second an older link takes to let go, by this
    // case's own clock, and well short of any bound of a link's.
    tokio::time::sleep(4 * LOOK_EVERY).await;
    assert_eq!(
        said_handed_on(),
        Vec::<String>::new(),
        "skiff's log says its link was handed on to a newer one that has yet to stand"
    );
    assert_eq!(
        *stood.borrow(),
        before,
        "the node's budget counts a link seen to stand while the newer one is held as it opens"
    );

    let (mut reading, _writing) = held.far;
    let _read =
        tokio::spawn(async move { tokio::io::copy(&mut reading, &mut tokio::io::sink()).await });
    let seen = within_patience(stood.wait_for(|count| *count > before)).await;
    assert!(
        seen.is_some_and(|seen| seen.is_ok()),
        "the node's budget never counted the newer link as one seen to stand, once its far \
         end read again"
    );
    let said = said_handed_on();
    let [line] = &said[..] else {
        panic!("skiff's log says other than once that its link was handed on: {said:?}");
    };
    let dated = ended_after(line);
    assert!(
        dated < held.over + 2 * LOOK_EVERY && held.over < dated + 2 * LOOK_EVERY,
        "the line dates the older link's end by when the newer one stood, or by the newer \
         link's own age, where the older was over {:?} after it began: {line}",
        held.over
    );
    assert!(
        !held.keeping.is_finished(),
        "skiff's keeping of the way ended once its link was handed on"
    );
}
