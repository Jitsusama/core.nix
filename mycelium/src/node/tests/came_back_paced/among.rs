//! The look ahead of an order of several sessions at their count:
//! which one it names, and in whose words.
//!
//! The look names one session, the one whose wait ends last, and
//! says its refusal as an order's or as the asker's own carry's.
//! These hold the two choices where they could part: the words are
//! those of the session named, whoever else waits, and of two whose
//! waits end at one minute the one whose id sorts last is named,
//! whichever began later and whichever stands first among those
//! asked.

use super::super::weighed::refused;
use super::asked::{ORDERERS, ago, came_back_from, lifts, skiff_orchestrated};
use super::looked::looks;
use super::*;

/// What an agent's look of the session going by `address` is refused
/// with where the earliest of the three failed carries counted began
/// at `began`.
pub(super) fn waits(address: &str, began: jiff::Timestamp) -> String {
    format!(
        "{address} was closed and run again on skiff by 3 failed carries begun within the hour, \
         so an agent's order to carry it waits until {}: order it again then. Nothing an \
         agent asks lifts that wait: where it must move sooner, a session that meets this \
         tells its orchestrator, as a finding",
        lifts(began)
    )
}

/// What an agent's look is refused with where the session named is
/// the one its own start counts toward, going by `address`, and the
/// earliest of the three failed carries counted began at `began`.
fn own_waits(address: &str, began: jiff::Timestamp) -> String {
    format!(
        "{address} was closed and run again on skiff by 3 failed carries begun within the hour, \
         so an agent's carry of it waits until {}: ask it again then. Nothing you ask \
         lifts that wait: where it must move sooner, tell your orchestrator, as a \
         finding",
        lifts(began)
    )
}

// A look of several with the asker's own session among them. The
// words are chosen by the session named: its own carry's where the
// asker's own wait ends last, and an order's where another's does,
// though its own waits too. The asker's id sorts after the other's,
// so the second half names the one that sorts first.
#[tokio::test]
async fn a_look_of_several_is_refused_in_the_words_of_the_session_it_names() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _) = skiff_orchestrated(dir.path()).await;
    let now = jiff::Timestamp::now();
    let (ospreys, harbours) = (ago(now, 45), ago(now, 50));
    came_back_from(&skiff, "s-osprey", &[ospreys, ago(now, 40), ago(now, 30)]);
    came_back_from(&skiff, "s-harbour", &[harbours, ago(now, 40), ago(now, 30)]);
    for sessions in [["s-osprey", "s-harbour"], ["s-harbour", "s-osprey"]] {
        let said = answered(&skiff, Ok(looks(ORDERERS, &sessions, true))).await;
        assert_eq!(
            refused(&said),
            own_waits("OSPREY", ospreys),
            "the look of {sessions:?} waits for its own, in its own carry's words: {said:?}"
        );
    }
    // Three more noted of HARBOR's, each begun after those before,
    // leave the node counting these alone of it, the earliest begun
    // after the asker's own.
    let harbours = ago(now, 29);
    came_back_from(&skiff, "s-harbour", &[harbours, ago(now, 27), ago(now, 25)]);
    for sessions in [["s-osprey", "s-harbour"], ["s-harbour", "s-osprey"]] {
        let said = answered(&skiff, Ok(looks(ORDERERS, &sessions, true))).await;
        assert_eq!(
            refused(&said),
            waits("HARBOR", harbours),
            "the look of {sessions:?} waits for the other, in an order's words: {said:?}"
        );
    }
}

// A wait is said to the minute, so two sessions whose earliest
// carries began within one minute wait until the same one. The look
// then names the one whose id sorts last: here the one whose carry
// began first, so a look that chose by when each began names the
// other, and it is named whichever stands first among those asked.
#[tokio::test]
async fn a_look_of_two_whose_waits_end_at_one_minute_names_the_id_that_sorts_last() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _) = skiff_orchestrated(dir.path()).await;
    let now = jiff::Timestamp::now();
    let on_the_minute = jiff::TimestampRound::new()
        .smallest(jiff::Unit::Minute)
        .mode(jiff::RoundMode::Floor);
    let minute = ago(now, 50).round(on_the_minute).expect("a minute");
    let jettys = minute + jiff::SignedDuration::from_secs(20);
    let harbours = minute + jiff::SignedDuration::from_secs(40);
    came_back_from(&skiff, "s-jetty", &[jettys, ago(now, 40), ago(now, 30)]);
    came_back_from(&skiff, "s-harbour", &[harbours, ago(now, 40), ago(now, 30)]);
    for sessions in [["s-jetty", "s-harbour"], ["s-harbour", "s-jetty"]] {
        let said = answered(&skiff, Ok(looks(QUEST, &sessions, true))).await;
        assert_eq!(
            refused(&said),
            waits("JETTYS", jettys),
            "the look of {sessions:?} names the id that sorts last: {said:?}"
        );
    }
}
