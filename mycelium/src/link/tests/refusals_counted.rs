//! How many of the presences a link's store refuses as not the
//! other end's to say its log says whole, and what it says of the
//! rest.
//!
//! A refusal is said once a session of a link, and a link's opening
//! names every session the other end tells of, so a node that
//! starts beside a store it kept says a line for each of them over
//! each link. The first few in ten minutes are said whole, each
//! with its session and whose it is, and those past them are
//! counted, with the first and the last of them, by the clock once
//! that time is up or as the link ends.

use super::*;

/// The `n`th of the sessions kestrel tells skiff of as tern's.
fn named(n: usize) -> String {
    format!("tern{n:04}")
}

/// Skiff holding `many` sessions as tern's word of another
/// machine's, so kestrel's stub of each as tern's waits behind no
/// word of tern's own and is refused outright.
fn skiff_holding(many: usize) -> Memory {
    let skiff = Memory::default();
    for n in 0..many {
        let relayed = json!({
            "session": named(n), "addresses": [], "groups": [], "relayedFrom": "osprey",
        });
        skiff
            .put_presence(&named(n), "tern", &relayed)
            .expect("tern's word of it, as another machine's");
    }
    skiff
}

/// What kestrel says as its link opens: a stub of each of `many`
/// of tern's sessions, then a session of its own, so all before it
/// are judged once that one is kept.
fn tells_of(many: usize) -> Vec<Frame> {
    let stubs = (0..many).map(|n| stub_of_terns(&named(n)));
    opens_saying("kestrel", stubs.chain([present("kest01")]).collect())
}

/// How often the log says whole that each of `many` was refused.
fn whole(many: usize) -> Vec<usize> {
    let refused = |n| format!("refused {} from kestrel", named(n));
    (0..many).map(|n| said_times(&refused(n))).collect()
}

/// How the count of nine such refusals, the five past the first
/// four, ends, by the clock or as the link ends.
const FIVE: &str = "5 more presences that aren't its to say, each the first of its session, \
                    from tern0004 to tern0008, kept from the log past 4 such lines in 10 minutes";

// A node that started beside the store it kept said 108 such lines
// in its first ten minutes over one link, each of a session whose
// refusal was said for the first time, so the bound of one line a
// session cut none of them.
#[tokio::test]
async fn the_first_few_refusals_a_link_hears_are_said_whole_and_the_rest_counted_as_it_ends() {
    let skiff = skiff_holding(9);
    let (skiff_end, far_reading, mut far_writing) =
        skiff_over(skiff.clone(), |connection| connection, None);
    says(&mut far_writing, &tells_of(9)).await;
    until(&skiff, |store| lives_on(store, "kest01", "kestrel")).await;
    assert_eq!(
        whole(9),
        [1, 1, 1, 1, 0, 0, 0, 0, 0],
        "the first four are said whole, once each, and no other: {:?}",
        crate::lines::said()
    );

    far_writing.shutdown().await.expect("shut");
    drop((far_writing, far_reading));
    let _ended = tokio::time::timeout(PATIENCE, skiff_end)
        .await
        .expect("skiff's end ends");
    let ended = format!("kestrel's link ended with {FIVE}");
    let said = crate::lines::said();
    assert_eq!(
        said.iter().filter(|line| line.ends_with(&ended)).count(),
        1,
        "the five past them are counted as the link ends, with the first and the last: {said:?}"
    );
}

// A link stands for days, so a count kept for its end alone would
// date a burst by nothing: it is said by the clock, at the first
// keep past the ten minutes the lines said whole are counted over,
// and then no more as the link ends. A round moves the link's
// clock a minute and is no count of keeps, so the case reads
// eight rounds as inside that time and twelve as past it.
#[tokio::test(start_paused = true)]
async fn refusals_counted_are_said_by_the_clock_ten_minutes_on_and_no_more_as_the_link_ends() {
    let skiff = skiff_holding(9);
    let (skiff_end, far_reading, mut far_writing) =
        skiff_over(skiff.clone(), |connection| connection, None);
    let mut lines = BufReader::new(far_reading).lines();
    says(&mut far_writing, &tells_of(9)).await;
    until(&skiff, |store| lives_on(store, "kest01", "kestrel")).await;
    let counted = format!("kestrel said {FIVE}");
    let by_the_clock = || {
        let said = crate::lines::said();
        said.iter().filter(|line| line.ends_with(&counted)).count()
    };
    through_keeps(&mut lines, 8).await;
    assert_eq!(by_the_clock(), 0, "nothing is counted inside the time");

    through_keeps(&mut lines, 4).await;
    assert_eq!(
        by_the_clock(),
        1,
        "the five are counted once the time is up: {:?}",
        crate::lines::said()
    );

    far_writing.shutdown().await.expect("shut");
    drop((far_writing, lines));
    let _ended = tokio::time::timeout(PATIENCE, skiff_end)
        .await
        .expect("skiff's end ends");
    assert_eq!(
        said_times("link ended with 5 more presences"),
        0,
        "what the clock counted is counted no more as the link ends: {:?}",
        crate::lines::said()
    );
}
