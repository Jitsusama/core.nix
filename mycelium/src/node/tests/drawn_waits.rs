//! The tests of what a way's drawn wait may be (RETRIES.md): no less
//! than half of the whole, so a machine that stays down is dialled
//! at most a third oftener for the drawing, and a stretch drawn
//! after a drop is cut short for the window that asks its turn at
//! that machine, and a way a links file names while its node runs
//! waits the two seconds and no more for a minute. Time stands still
//! in each but for what the test waits on.

use std::sync::atomic::Ordering;

use super::one_budget::{Fails, Keeping, Reached, WREN, keeping};
use super::*;
use crate::link::refused::Bringing;

// Each wait was drawn from two seconds up to its whole, so a way at
// its longest wait, a minute, was dialled every 31 seconds as a
// mean: about twice as often as its waits said, at a machine that
// stayed down.
#[tokio::test(start_paused = true)]
async fn a_way_that_fails_draws_no_wait_from_under_half_of_it() {
    let began = tokio::time::Instant::now();
    let mut node = keeping(
        1,
        Fails::Dialling(Duration::ZERO),
        Bringing::drawing(|| 0.0),
    );
    tokio::time::sleep(Duration::from_secs(130)).await;
    let dialled: Vec<u64> = (node.dialled(began).iter())
        .map(|(_, at)| at.as_secs())
        .collect();
    assert_eq!(
        dialled,
        [0, 2, 4, 8, 16, 32, 62, 92, 122],
        "the least a node draws of waits of 2, 4, 8, 16, 32 and 60 seconds is 2, 2, 4, \
         8, 16 and 30: half of each, or the two seconds every wait keeps"
    );
}

// A link that dropped was dialled again after a stretch drawn up to
// 13.2 seconds where a node keeps 55 ways, and a window that asked
// its turn at that machine meanwhile, for the first time in ten
// minutes, waited the stretch out: an ask cut a wait short only
// where the whole wait was past two seconds, and the wait after a
// drop is two.
#[tokio::test(start_paused = true)]
async fn a_window_asking_in_a_stretch_drawn_after_a_drop_has_its_link_dialled_two_seconds_on() {
    let bringing = Bringing::drawing(|| 1.0);
    let mut node = keeping(0, Fails::Dialling(Duration::ZERO), bringing.clone());
    let wren = Reached::at("wren", &node.tells);
    node.keep(wren.clone());
    for number in 0..54 {
        let reached = Reached::at(&format!("rook-{number:02}"), &node.tells);
        node.keep(reached);
    }
    tokio::time::timeout(PATIENCE, async {
        while node.store.admitted_at("wren").is_none() {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .expect("the link to wren comes up");
    tokio::time::sleep(Duration::from_secs(90)).await;
    wren.drops();
    let dropped = tokio::time::Instant::now();
    node.dialled(dropped);
    tokio::time::sleep(Duration::from_secs(1)).await;
    bringing.budget().watch("wren");
    tokio::time::sleep(Duration::from_secs(20)).await;
    let again = (node.dialled(dropped).into_iter())
        .find(|(machine, _)| *machine == WREN)
        .map(|(_, at)| at);
    assert_eq!(
        again,
        Some(Duration::from_secs(2)),
        "wren is dialled again the two seconds every wait keeps after its link \
         dropped, and not at the 13.2 its node drew"
    );
}

// Where a node keeps many ways, the most a wait is drawn up to is
// no less than two seconds and a window, a fifth of a second for
// each way and one more, so that all who dial a machine reach it
// five a second together. The change that drew every wait from
// half of it laid that window on the half, so a node of 55 ways
// drew a wait of eight seconds up to 15.2 and one of sixteen up to
// 19.2, past the whole of each, which no page said (council 000001
// of 9 December 2026: F21).
#[tokio::test(start_paused = true)]
async fn a_node_of_many_ways_lays_its_window_on_two_seconds_and_not_on_half_the_wait() {
    let began = tokio::time::Instant::now();
    let mut node = keeping(
        0,
        Fails::Dialling(Duration::ZERO),
        Bringing::drawing(|| 1.0),
    );
    let wren = Reached::at("wren", &node.tells);
    wren.up.store(false, Ordering::Relaxed);
    node.keep(wren);
    for number in 0..54 {
        let reached = Reached::at(&format!("rook-{number:02}"), &node.tells);
        node.keep(reached);
    }
    tokio::time::sleep(Duration::from_secs(110)).await;
    let at: Vec<Duration> = (node.dialled(began).into_iter())
        .filter(|(machine, _)| *machine == WREN)
        .map(|(_, at)| at)
        .collect();
    let waited: Vec<u128> = (at.windows(2))
        .map(|pair| pair[1].saturating_sub(pair[0]).as_millis())
        .collect();
    // The first two waits are left out: the other 54 ways are still
    // being dialled for the first time through them, two a second,
    // and wren waits its turn behind those.
    assert_eq!(
        waited.get(2..4),
        Some(&[13_200, 16_000][..]),
        "nothing reaches wren, and the most its node draws of a wait of 8 seconds is \
         the 13.2 its window makes of two, and of 16 the whole: {waited:?}"
    );
}

/// Skiff's node a minute after it began keeping 54 ways, each to an
/// agents' machine its link stands at, drawing the whole of every
/// wait: a way it keeps after that is one of 55, so each wait it
/// draws reaches 11.2 seconds past the two every wait keeps.
async fn among_many_that_stand() -> Keeping {
    let mut node = keeping(
        0,
        Fails::Dialling(Duration::ZERO),
        Bringing::drawing(|| 1.0),
    );
    for rook in (0..54).map(|number| format!("rook-{number:02}")) {
        node.keep_reached(&rook);
    }
    // The minute its ways have stood, on a clock that is paused.
    tokio::time::sleep(Duration::from_secs(60)).await;
    node
}

/// When each dial of the way that tells of itself as `way` began,
/// among `dialled`, in milliseconds.
fn began(dialled: &[(usize, Duration)], way: usize) -> Vec<u128> {
    (dialled.iter())
        .filter(|(machine, _)| *machine == way)
        .map(|(_, at)| at.as_millis())
        .collect()
}

/// A dial that fails the moment it is made.
const AT_ONCE: Fails = Fails::Dialling(Duration::ZERO);

// A machine just started is named to a node that runs before its
// sshd listens. Its first dial hung and died, and the wait drawn
// after it, up to 13.2 seconds where a node keeps 55 ways, lay
// across the moment its sshd first listened: the machine's login
// came 12.3 seconds after that moment where a dial out at it would
// have reached it.
#[tokio::test(start_paused = true)]
async fn a_way_named_as_its_node_runs_is_dialled_again_two_seconds_after_each_dial_that_fails() {
    let mut node = among_many_that_stand().await;
    let named = tokio::time::Instant::now();
    node.dialled(named);
    node.keep_failing(60, Fails::Dialling(Duration::from_secs(13)), 2);
    // Long enough for four dials that each hang thirteen seconds.
    tokio::time::sleep(Duration::from_secs(50)).await;
    assert_eq!(
        began(&node.dialled(named), 60),
        [0, 15_000, 30_000, 45_000],
        "a way a links file's second read names is dialled as it is named, and again two \
         seconds after each dial that hung thirteen seconds and failed: never while one \
         is out, and at no 13.2 seconds its node would draw"
    );
}

// With no bound, every machine of a start of many would be dialled
// each two seconds at once, and the two starts a second a node makes
// in all would go to them alone for a minute.
#[tokio::test(start_paused = true)]
async fn no_more_than_four_ways_named_as_their_node_runs_wait_the_two_seconds_at_one_time() {
    let mut node = among_many_that_stand().await;
    let named = tokio::time::Instant::now();
    node.dialled(named);
    for way in 60..65 {
        node.keep_failing(way, AT_ONCE, 2);
    }
    // Forty seconds of the minute, in which each way is dialled.
    tokio::time::sleep(Duration::from_secs(40)).await;
    let dialled = node.dialled(named);
    let times: Vec<usize> = (60..65).map(|way| began(&dialled, way).len()).collect();
    let often = times.iter().filter(|times| **times > 5).count();
    assert_eq!(
        (often, times.iter().min()),
        (4, Some(&3)),
        "of five ways named at one read, four are dialled again two seconds after each \
         dial that fails and the fifth as any way is, three times in forty seconds: {times:?}"
    );
}

// A machine stopped inside its minute is named no longer, and its
// place is the next machine's being started: held to the minute's
// end, it would keep that one waiting as any way does while nothing
// is dialled in its stead.
#[tokio::test(start_paused = true)]
async fn a_way_named_no_longer_leaves_its_place_among_the_four_to_one_that_waited_as_any() {
    let mut node = among_many_that_stand().await;
    let named = tokio::time::Instant::now();
    node.dialled(named);
    let namings: Vec<_> = (60..65)
        .map(|way| node.keep_failing(way, AT_ONCE, 2))
        .collect();
    // Ten seconds show which of the five waits as any way does.
    tokio::time::sleep(Duration::from_secs(10)).await;
    let dialled = node.dialled(named);
    let before: Vec<usize> = (60..65).map(|way| began(&dialled, way).len()).collect();
    let fifth = (0..5).min_by_key(|way| before[*way]).unwrap_or_default();
    namings[(fifth + 1) % 5].unname();
    // Forty more, in which the place left is another's to take.
    tokio::time::sleep(Duration::from_secs(40)).await;
    let after = began(&node.dialled(named), 60 + fifth).len();
    assert!(
        before[fifth] < 3 && after > 5,
        "of five ways named at one read the one dialled as any way is, {before:?} in ten \
         seconds, takes the place of one of the four named no longer, and is dialled \
         again two seconds after each dial that fails from then: {after} in forty seconds"
    );
}

// A way whose link stood and dropped inside its minute has a machine
// that answers: it is no machine still starting, and every node that
// keeps it dials it then.
#[tokio::test(start_paused = true)]
async fn a_way_named_as_its_node_runs_waits_as_any_way_once_its_link_stood() {
    let mut node = among_many_that_stand().await;
    let wren = Reached::at("wren", &node.tells);
    wren.up.store(false, Ordering::Relaxed);
    let named = tokio::time::Instant::now();
    node.dialled(named);
    node.keep_named(wren.clone(), 2);
    // Wren answers no dial for its first five seconds.
    tokio::time::sleep(Duration::from_secs(5)).await;
    wren.up.store(true, Ordering::Relaxed);
    // Its link comes inside these fifteen and stands to their end.
    tokio::time::sleep(Duration::from_secs(15)).await;
    wren.up.store(false, Ordering::Relaxed);
    wren.drops();
    // Twenty hold the one wait its node draws after the drop.
    tokio::time::sleep(Duration::from_secs(20)).await;
    assert_eq!(
        began(&node.dialled(named), WREN),
        [0, 2_000, 4_000, 6_000, 33_200],
        "wren answers from five seconds after it is named, so the dial six seconds after \
         brings its link; that link dropped twenty seconds after it was named, wren is \
         dialled again the 13.2 seconds its node draws after the drop"
    );
}

// Left to double inside its minute, the wait of a way whose dials
// fail at once would stand at ten minutes as the minute ended, for a
// machine that never came up, and the way would wait five to ten
// minutes then: longer than with no minute at all.
#[tokio::test(start_paused = true)]
async fn a_way_named_as_its_node_runs_starts_doubling_its_waits_as_its_minute_ends() {
    let mut node = among_many_that_stand().await;
    let named = tokio::time::Instant::now();
    node.dialled(named);
    let naming = node.keep_failing(60, AT_ONCE, 2);
    // Half of the way's minute.
    tokio::time::sleep(Duration::from_secs(30)).await;
    naming.afresh(3);
    // The minute's other half, and four waits drawn after it.
    tokio::time::sleep(Duration::from_secs(100)).await;
    let at = began(&node.dialled(named), 60);
    let waited: Vec<u128> = (at.windows(2))
        .map(|pair| pair[1].saturating_sub(pair[0]))
        .collect();
    let short = (waited.iter()).take_while(|wait| **wait <= 3_000).count();
    assert!(
        short >= 25,
        "in its minute the way is dialled again two seconds after each dial that fails at \
         once, or as soon after that as seven dials of one machine unheard in fifteen \
         seconds let it be: {waited:?}"
    );
    assert_eq!(
        waited.get(short..short + 4),
        Some(&[13_200, 13_200, 13_200, 16_000][..]),
        "its minute over, though its file named it again half a minute in, its waits are \
         drawn as any way's and double from two seconds: of 2, 4 and 8 the 13.2 its node's \
         window makes of two, and of 16 the whole: {waited:?}"
    );
}

// A machine whose link rested is dialled again as something is asked
// of it, and where it was stopped meanwhile it is one being started:
// the same wait lay across the moment its sshd first listened.
#[tokio::test(start_paused = true)]
async fn a_way_whose_rest_ends_after_its_file_changed_waits_two_seconds_as_one_of_the_four() {
    let mut node = among_many_that_stand().await;
    let wren = Reached::at("wren", &node.tells);
    let naming = node.keep_named(wren.clone(), 1);
    // Wren's link comes to stand.
    tokio::time::sleep(Duration::from_secs(5)).await;
    naming.afresh(2);
    assert!(
        node.at_rest().ask("wren", "nothing is asked of it"),
        "wren's link stands, and its rest is asked"
    );
    // The rest asked is taken.
    tokio::time::sleep(Duration::from_secs(5)).await;
    wren.up.store(false, Ordering::Relaxed);
    let woken = tokio::time::Instant::now();
    node.dialled(woken);
    assert!(
        node.at_rest().dial("wren", "a start names it"),
        "wren's link rests, and is dialled again"
    );
    for way in 60..64 {
        node.keep_failing(way, AT_ONCE, 2);
    }
    // Half a minute of dials from the moment its rest ended.
    tokio::time::sleep(Duration::from_secs(30)).await;
    let dialled = node.dialled(woken);
    let times: Vec<usize> = (60..64).map(|way| began(&dialled, way).len()).collect();
    let often = times.iter().filter(|times| **times > 5).count();
    assert_eq!(
        (began(&dialled, WREN).len() > 5, often),
        (true, 3),
        "wren, whose file's text changed since its node started, is dialled again two \
         seconds after each dial that fails as its rest ends, and so are three of the four \
         ways named after it and no more: {times:?}"
    );
}
