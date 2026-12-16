//! The tests of the desk for the rest, fed each change no live cell
//! here claims and no desk naming authors holds, and of the ground
//! each feeding says on its first line: claimed by a quest, arranged
//! by a desk's author, or unarranged.

use super::*;

/// The quest of the desk for the rest.
pub(super) const REST: &str = "QEST-20261118-SKIFFS";

/// The ground of a feeding to the desk for the rest.
pub(super) const UNARRANGED: &str = "unarranged, fed to the desk for the rest";

/// A table saying GitHub, naming the desk for `osprey-dev`'s changes
/// and the desk for the rest, which keeps to `within` where it says
/// any repository.
pub(super) fn rest_beside_desk(within: Option<&str>) -> String {
    let within = within.map_or_else(String::new, |repo| format!(r#", "in": ["{repo}"]"#));
    format!(
        r#"{{"say": ["github"], "desks": [
            {{"quest": "{DESK}", "reason": "review-asked", "by": ["osprey-dev"]}},
            {{"quest": "{REST}", "reason": "review-asked", "rest": true{within}}}]}}"#
    )
}

/// The node with the desk's quest and the rest's, each with one live
/// cell, `DESK01` and `REST01`, and [`OSPREY`] with its live cell
/// `OSPREY1` claiming `jsama/tern#12`.
pub(super) fn desks_and_claimant() -> Machine {
    machine(
        &[
            (DESK, "work", &[], &["s-desk"]),
            (REST, "work", &[], &["s-rest"]),
            (OSPREY, "work", &["jsama/tern#12"], &["s-claims"]),
        ],
        vec![
            on_quest("s-desk", "DESK01", "skiff", "idle", DESK),
            on_quest("s-rest", "REST01", "skiff", "idle", REST),
            on_quest("s-claims", "OSPREY1", "skiff", "busy", OSPREY),
        ],
    )
}

#[tokio::test]
async fn a_change_no_cell_claims_and_no_desk_names_goes_to_the_desk_for_the_rest() {
    let stood = desks_and_claimant();
    let table = stood.table(&rest_beside_desk(None));
    let now = jiff::Timestamp::now();
    stood.asked(
        &[
            ("jsama/tern", 12, Some("wren")),
            ("jsama/tern", 13, Some("Osprey-Dev")),
            ("jsama/tern", 14, Some("wren")),
        ],
        now,
    );

    for _ in 0..2 {
        stood.feeds(&table, now).await;
    }

    let mut each = vec![
        line("github@skiff", "@OSPREY1", "fyi", claimed("jsama/tern#12")),
        line(
            "mycelium@skiff",
            "@DESK01",
            "question",
            unclaimed("jsama/tern#13"),
        ),
        line(
            "mycelium@skiff",
            "@REST01",
            "question",
            grounded(UNARRANGED, &desks_words("jsama/tern#14")),
        ),
    ];
    each.sort();
    assert_eq!(
        stood.lines(),
        each,
        "a claimed change is its cell's, one by a desk's author that desk's, and only the \
         one neither holds the rest's, each once and under the ground it was fed on"
    );
}

#[tokio::test]
async fn the_desk_for_the_rest_is_started_once_in_ten_minutes_with_all_that_was_held() {
    let stood = desks_and_claimant();
    let table = stood.table(&rest_beside_desk(None));
    let now = jiff::Timestamp::now();
    stood.asked(
        &[
            ("jsama/tern", 15, Some("wren")),
            ("jsama/tern", 16, Some("egret")),
        ],
        now,
    );
    stood.feeds(&table, now).await;
    stood.asked(
        &[
            ("jsama/tern", 15, Some("wren")),
            ("jsama/tern", 16, Some("egret")),
            ("jsama/tern", 17, Some("wren")),
        ],
        now,
    );
    stood
        .feeds(&table, now + jiff::SignedDuration::from_secs(60))
        .await;

    let words = |change: &str| grounded(UNARRANGED, &desks_words(change));
    assert_eq!(
        stood.lines(),
        [
            line("github@skiff", "@REST01", "fyi", words("jsama/tern#15")),
            line(
                "mycelium@skiff",
                "@REST01",
                "question",
                beside(&words("jsama/tern#16"), &["jsama/tern#15"])
            ),
        ],
        "the rest's cell is started once with both changes, and the third waits out the \
         ten minutes as any desk's does"
    );
}

#[tokio::test]
async fn a_change_with_no_author_said_or_outside_its_repositories_is_never_the_rests() {
    let stood = desks_and_claimant();
    let table = stood.table(&rest_beside_desk(Some("jsama/Tern")));
    let now = jiff::Timestamp::now();
    stood.asked(
        &[
            // One whose author its receptor didn't say.
            ("jsama/tern", 18, None),
            // One outside the repositories the rest keeps to.
            ("jsama/skiff", 19, Some("wren")),
            ("Jsama/tern", 20, Some("wren")),
        ],
        now,
    );

    stood.feeds(&table, now).await;

    assert_eq!(
        stood.lines(),
        [line(
            "mycelium@skiff",
            "@REST01",
            "question",
            grounded(UNARRANGED, &desks_words("Jsama/tern#20")),
        )],
        "the rest takes only a change whose author was said, in what it keeps to"
    );
}
