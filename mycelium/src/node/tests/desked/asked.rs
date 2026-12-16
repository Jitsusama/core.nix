//! The tests of a desk fed only what is asked of the person by name:
//! a change GitHub's receptor says was asked through a team alone is
//! held by no desk, whether one names its author, it would be the
//! rest's, or a quest claims it with no live cell here, while one
//! asked directly, or with no way said, still is, and a live cell
//! whose quest claims a change is fed it however it was asked.

use std::collections::BTreeMap;

use super::rested::{UNARRANGED, desks_and_claimant, rest_beside_desk};
use super::*;

/// What a cell is told after a change asked of the person by name.
const DIRECTLY: &str = ", asked of your person directly";

/// The way of a review asked through the person's team alone.
fn team() -> feed::Asked {
    feed::Asked::Through("jsama/reviewers".to_owned())
}

/// Keeps `changes` of `jsama/tern` as GitHub's receptor's items at
/// `now`, each by its number, its author and how its review was
/// asked, where that is said.
fn kept(stood: &Machine, changes: &[(u64, &str, Option<feed::Asked>)], now: jiff::Timestamp) {
    let named = |number: u64| feed::Named::Change("jsama/tern".to_owned(), number);
    let items: Vec<_> = (changes.iter())
        .map(|(number, by, _)| {
            (
                named(*number),
                feed::Reason::ReviewAsked,
                Some((*by).to_owned()),
            )
        })
        .collect();
    let asked: BTreeMap<_, _> = (changes.iter())
        .filter_map(|(number, _, way)| Some((named(*number), way.clone()?)))
        .collect();
    feed::write_asked(
        &stood.receptors,
        receptor::Source::Github,
        "work",
        &items,
        &asked,
        now,
    )
    .expect("its items are kept");
}

/// The line starting the desk's turn with `change`, by `osprey-dev`
/// and claimed by no quest here.
fn desks_turn(change: &str) -> Line {
    line("mycelium@skiff", "@DESK01", "question", unclaimed(change))
}

// Each way a review can be asked, side by side: a desk acts on what
// is asked of the person by name, so a team's ask must reach neither
// the author's desk nor the desk for the rest, while a direct one and
// one whose receptor says no way must, and asking the team's change
// again by name must make it the desk's.
#[tokio::test]
async fn a_review_asked_through_a_team_alone_feeds_no_desk_until_asked_by_name() {
    let stood = desks_and_claimant();
    let table = stood.table(&rest_beside_desk(None));
    let now = jiff::Timestamp::now();
    kept(
        &stood,
        &[
            (13, "osprey-dev", Some(team())),
            (14, "wren", Some(team())),
            (15, "osprey-dev", Some(feed::Asked::Directly)),
            (16, "wren", None),
        ],
        now,
    );

    for _ in 0..2 {
        stood.feeds(&table, now).await;
    }

    let mut each = vec![
        desks_turn(&format!("jsama/tern#15{DIRECTLY}")),
        line(
            "mycelium@skiff",
            "@REST01",
            "question",
            grounded(UNARRANGED, &desks_words("jsama/tern#16")),
        ),
    ];
    each.sort();
    assert_eq!(
        stood.lines(),
        each,
        "the desk is fed only its author's change asked directly and the rest only the one \
         with no way said; neither is fed a change asked through a team alone"
    );

    // The person is then asked by name on a change a team was asked on.
    kept(
        &stood,
        &[
            (13, "osprey-dev", Some(feed::Asked::Directly)),
            (14, "wren", Some(team())),
            (15, "osprey-dev", Some(feed::Asked::Directly)),
            (16, "wren", None),
        ],
        now,
    );
    // Past the ten minutes a desk's next turn waits out.
    let later = now + jiff::SignedDuration::from_mins(11);
    stood.feeds(&table, later).await;

    let before: BTreeSet<_> = each.into_iter().collect();
    let new: Vec<_> = (stood.lines().into_iter())
        .filter(|one| !before.contains(one))
        .collect();
    assert_eq!(
        new,
        [desks_turn(&format!("jsama/tern#13{DIRECTLY}"))],
        "once asked of the person by name, the change is its author's desk's"
    );
}

// A desk is told which quest claims a change that quest has no live
// cell here for; a team's ask is not the person's to pass on, so it
// must not reach the desk even so, while the direct one beside it
// still does.
#[tokio::test]
async fn a_review_asked_through_a_team_that_a_quest_claims_elsewhere_reaches_no_desk() {
    let stood = machine(
        &[(DESK, "work", &[], &["s-desk"])],
        vec![
            on_quest("s-desk", "DESK01", "skiff", "idle", DESK),
            on_quest("s-worker", "OSPREY1", "osprey", "busy", OSPREY),
        ],
    );
    stood.writes(OSPREY, "work", &["jsama/tern#12"], &["s-worker"]);
    let table = stood.table(&desk_for("osprey-dev"));
    let now = jiff::Timestamp::now();
    kept(
        &stood,
        &[(12, "osprey-dev", Some(team())), (13, "osprey-dev", None)],
        now,
    );

    stood.feeds(&table, now).await;

    assert_eq!(
        stood.lines(),
        [desks_turn("jsama/tern#13")],
        "a change asked through a team alone that a quest claims with no live cell here \
         is no desk's to pass on, so the desk is told only the change asked of the person"
    );
}

// Holding a team's ask from desks must not reach past them: a live
// cell whose quest claims the change is fed it by its own word,
// however the review was asked.
#[tokio::test]
async fn a_review_asked_through_a_team_still_feeds_the_live_cell_whose_quest_claims_it() {
    let stood = desks_and_claimant();
    let table = stood.table(&rest_beside_desk(None));
    let now = jiff::Timestamp::now();
    kept(&stood, &[(12, "osprey-dev", Some(team()))], now);

    stood.feeds(&table, now).await;

    assert_eq!(
        stood.lines(),
        [line(
            "github@skiff",
            "@OSPREY1",
            "fyi",
            claimed("jsama/tern#12, asked of your person through team jsama/reviewers"),
        )],
        "a change a live cell here claims is that cell's however its review was asked, \
         and no desk's"
    );
}
