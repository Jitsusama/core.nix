//! The cell a node starts for the desk for the rest, which reads a
//! change by an author the person's table names nowhere: begun in the
//! strict fence where this machine declares its launcher, and begun
//! nowhere where it doesn't, so a stranger's change is never read
//! with the person's sign-ins by a cell nobody attends.

use super::*;

/// A table saying GitHub and naming the desk's quest as the desk for
/// the rest, which starts its cells.
fn starting_rest() -> String {
    format!(
        r#"{{"say": ["github"], "desks": [{{"quest": "{DESK}", "reason": "review-asked",
            "rest": true{STARTS}}}]}}"#
    )
}

/// The table naming the desk for the rest, given with the time a
/// change by an author it names nowhere is asked of the person.
fn a_strangers_change_asked(stood: &Machine) -> (Table, jiff::Timestamp) {
    let table = stood.table(&starting_rest());
    let now = jiff::Timestamp::now();
    stood.asked(&[("jsama/tern", 12, Some("wren"))], now);
    (table, now)
}

// The risk desk's read of the desk start: the desk for the rest's cell
// was begun in the agent fence, as a named desk's is, so a stranger's
// change was read, unattended, by a cell holding the person's sign-ins.
#[tokio::test]
async fn the_desk_for_the_rest_has_its_cell_begun_in_the_strict_fence() {
    let stood = starting();
    let (table, now) = a_strangers_change_asked(&stood);

    let (given, ..) = stood.feeds_starting(&table, now).await;

    assert!(
        given.contains("FENCED=strict") && !given.contains("FENCED=fence"),
        "a change by an author no desk names is read outside the strict fence: {given}"
    );
}

#[tokio::test]
async fn the_desk_for_the_rest_has_no_cell_begun_where_no_strict_launcher_is_declared() {
    let stood = starting();
    let declared = &stood.shared.declared;
    let mut said = crate::declared::read(declared).expect("it declares");
    let fences = said.fence.as_mut().expect("its fences");
    fences.remove(&crate::declared::Kind::Strict);
    fs::write(declared, serde_json::to_vec(&said).expect("it is JSON")).expect("it is written");
    let (table, now) = a_strangers_change_asked(&stood);

    stood
        .feeds_starting_none(
            &table,
            now,
            "a stranger's change was begun in a looser fence than the strict one",
        )
        .await;
}
