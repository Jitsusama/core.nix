//! The tests of a desk whose cell runs on another machine of the
//! realm: it is fed as one here is, by the node's own question, which
//! a link carries, at most once in ten minutes, chosen by its quest's
//! README alone; nothing rides to it as a receptor's fyi, which no
//! link carries, so its start names all that was held; and a desk
//! with a cell running anywhere wakes none parked here.

use super::woken::{parked, woken_for};
use super::*;

/// The desk's quest listing `s-far`, whose cell `DESK04` runs on
/// `osprey`, a machine this node's links reach, and none here.
fn desk_afar() -> Machine {
    machine(
        &[(DESK, "work", &[], &["s-far"])],
        vec![on_quest("s-far", "DESK04", "osprey", "idle", DESK)],
    )
}

/// The node's question to the desk's cell on `osprey`, in `words`.
pub(super) fn asks_afar(words: String) -> Line {
    line("mycelium@skiff", "@DESK04", "question", words)
}

/// The `words` a desk's cell on another machine is fed of a change,
/// as the start of its turn, naming each of `changes` held beside it.
fn held_beside(words: &str, changes: &[&str]) -> String {
    words.replacen(
        ". The node feeds",
        &format!(
            ". Held beside it and said in this line alone, each as much your desk's as \
             this: {}. The node feeds",
            changes.join(", ")
        ),
        1,
    )
}

// A desk kept on a worker machine was fed nothing: the node fed a
// desk's cells on its own machine alone, and the desk's keeper went
// back to reading its host for itself (I7WA16, 16 December).
#[tokio::test]
async fn a_desks_cell_running_on_another_machine_is_asked_by_the_nodes_own_question() {
    let stood = desk_afar();
    let table = stood.table(&desk_for("osprey-dev"));
    let now = jiff::Timestamp::now();
    stood.asked(&[("jsama/tern", 12, Some("osprey-dev"))], now);

    for _ in 0..2 {
        stood.feeds(&table, now).await;
    }

    assert_eq!(
        stood.lines(),
        [asks_afar(unclaimed("jsama/tern#12"))],
        "the desk's cell on another machine is asked once, by the node, in fixed words"
    );
    for id in stood.shared.store.message_ids(0) {
        let kept = stood.shared.store.message(&id).expect("it is in the store");
        assert!(
            !mesh::stays_here(&kept, |_| None),
            "the question is its machine's alone, so no link carries it: {kept}"
        );
        let said = mesh::message(&kept).expect("a message in shape");
        assert!(
            stood.shared.takes(&said),
            "the node didn't take the line it asked a desk's cell elsewhere: {kept}"
        );
    }
    let records = stood.shared.fed_records();
    assert_eq!(
        records.keys().collect::<Vec<_>>(),
        vec![&daemon::key(feed::KIND, "github@skiff~DESK04")],
        "who fed whom is served"
    );
}

// A receptor's fyi stays on its machine, so one said to a cell
// elsewhere would lie in this machine's folder unread: the start
// alone is said, and names every change held with it.
#[tokio::test]
async fn a_cell_elsewhere_is_said_no_fyi_and_its_start_names_all_that_was_held() {
    let stood = desk_afar();
    let table = stood.table(&desk_for("osprey-dev"));
    let now = jiff::Timestamp::now();
    let later = |seconds: i64| now + jiff::SignedDuration::from_secs(seconds);
    let by = Some("osprey-dev");
    let mut standing = vec![
        ("jsama/tern", 12, by),
        ("jsama/tern", 13, by),
        ("jsama/tern", 14, by),
    ];
    stood.asked(&standing, now);
    for _ in 0..2 {
        stood.feeds(&table, now).await;
    }

    let first = asks_afar(held_beside(
        &unclaimed("jsama/tern#14"),
        &["jsama/tern#12", "jsama/tern#13"],
    ));
    assert_eq!(
        stood.lines(),
        std::slice::from_ref(&first),
        "three changes read at once are one question that names them all, and no fyi"
    );

    standing.push(("jsama/tern", 15, by));
    stood.asked(&standing, now);
    stood
        .feeds(&table, later(crate::stimuli::QUIET_FOR - 1))
        .await;
    assert_eq!(
        stood.lines(),
        std::slice::from_ref(&first),
        "one read within the ten minutes is held, as for a cell here"
    );

    stood.feeds(&table, later(crate::stimuli::QUIET_FOR)).await;
    let mut both = vec![first, asks_afar(unclaimed("jsama/tern#15"))];
    both.sort();
    assert_eq!(
        stood.lines(),
        both,
        "ten minutes on its turn is started with what was held alone: each change the \
         first start named counts as fed"
    );
}

#[tokio::test]
async fn only_a_cell_elsewhere_that_runs_in_reach_and_its_quests_readme_lists_is_asked() {
    const PERSONAL: &str = "QEST-20261118-TERNSS";
    let stood = machine(
        &[
            (DESK, "work", &[], &["s-far", "s-dark", "s-over"]),
            (PERSONAL, "personal", &[], &["s-personal"]),
        ],
        vec![
            on_quest("s-far", "DESK04", "osprey", "busy", DESK),
            // Its machine is out of reach, so whether it runs isn't known.
            on_quest("s-dark", "DESK05", "osprey", "unreachable", DESK),
            on_quest("s-over", "DESK06", "osprey", "ended", DESK),
            // One that only says it works on the desk's quest.
            on_quest("s-unlisted", "DESK07", "osprey", "idle", DESK),
            on_quest("s-personal", "TERNSS1", "osprey", "idle", PERSONAL),
        ],
    );
    let desks: String = [DESK, PERSONAL]
        .iter()
        .map(|quest| {
            format!(r#"{{"quest": "{quest}", "reason": "review-asked", "by": ["osprey-dev"]}}"#)
        })
        .collect::<Vec<_>>()
        .join(", ");
    let table = stood.table(&format!(r#"{{"say": ["github"], "desks": [{desks}]}}"#));
    let now = jiff::Timestamp::now();
    stood.asked(&[("jsama/tern", 12, Some("osprey-dev"))], now);
    stood.feeds(&table, now).await;

    assert_eq!(
        stood.lines(),
        [asks_afar(unclaimed("jsama/tern#12"))],
        "of the cells elsewhere, only the one that runs in reach and its quest's README \
         lists in this realm is asked"
    );
}

#[tokio::test]
async fn a_desks_cells_here_and_elsewhere_are_each_asked() {
    let stood = machine(
        &[(DESK, "work", &[], &["s-desk", "s-far"])],
        vec![
            on_quest("s-desk", "DESK01", "skiff", "idle", DESK),
            on_quest("s-far", "DESK04", "osprey", "idle", DESK),
        ],
    );
    let table = stood.table(&desk_for("osprey-dev"));
    let now = jiff::Timestamp::now();
    stood.asked(&[("jsama/tern", 12, Some("osprey-dev"))], now);
    stood.feeds(&table, now).await;

    assert_eq!(
        stood.lines(),
        [
            line(
                "mycelium@skiff",
                "@DESK01",
                "question",
                unclaimed("jsama/tern#12")
            ),
            asks_afar(unclaimed("jsama/tern#12")),
        ],
        "each running cell of the desk is asked, wherever it runs"
    );
}

#[tokio::test]
async fn a_desk_with_a_cell_running_elsewhere_wakes_none_parked_here() {
    let stood = machine(
        &[(DESK, "work", &[], &["s-desk", "s-far"])],
        vec![
            parked("s-desk", "DESK01", DESK),
            on_quest("s-far", "DESK04", "osprey", "idle", DESK),
        ],
    );
    let wake = stood.marks("s-desk", "DESK01");
    let table = stood.table(&desk_for("osprey-dev"));
    let now = jiff::Timestamp::now();
    stood.asked(&[("jsama/tern", 12, Some("osprey-dev"))], now);
    stood.feeds(&table, now).await;

    assert_eq!(
        stood.lines(),
        [asks_afar(unclaimed("jsama/tern#12"))],
        "the desk's running cell is asked, and its parked one not a word"
    );
    assert_eq!(woken_for(&wake), None, "and none parked is woken");
}
