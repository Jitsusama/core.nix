//! The pace of a look's own starts after a boot: the look that began
//! a session asks for the next only once that one says it is here,
//! or a while on where it never does, and each line is read again
//! from its folder after that wait. The lines are laid as JSON and
//! the holder is a stand-in, as in `begins_again.rs`.

use super::begins_again::{asked, begun, booted, left_by_a_boot};
use super::*;

// A look holds the next look back for as long as it is beginning
// its own. One that waited on the last session it began would hold
// a minute's look back for nothing: a line that came due meanwhile
// would wait a look more. The look after the one that began the
// only line begins a line laid since, at once.
#[tokio::test]
async fn a_look_waits_on_nothing_after_the_last_session_it_begins() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = booted(dir.path());
    let none = json!({"since": "2026-12-09T05:00:00Z", "ran": "none"});
    left_by_a_boot(&skiff, dir.path(), "p1", ("s-gull", "GULL01"), &none);
    skiff.settle_carries();
    let (first, _one) = begun(dir.path(), 1).await;
    assert_eq!(given_after(&first[0], "--session"), "s-gull");
    asked(dir.path(), "p1").await;

    left_by_a_boot(&skiff, dir.path(), "p2", ("s-wren", "WREN01"), &none);
    skiff.settle_carries();
    let (second, _two) = begun(dir.path(), 1).await;
    assert_eq!(
        given_after(&second[0], "--session"),
        "s-wren",
        "the look after begins a line laid since, gull's saying nothing still"
    );
    asked(dir.path(), "p2").await;
}
