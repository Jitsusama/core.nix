//! The pace of a look's own starts after a boot: the look that began
//! a session asks for the next only once that one says it is here,
//! or a while on where it never does, and each line is read again
//! from its folder after that wait. The lines are laid as JSON and
//! the holder is a stand-in, as in `begins_again.rs`.

use super::begins_again::{asked, begun, booted, judged, left_by_a_boot, line};
use super::*;

/// Two lines an earlier boot left in `dir`: `p1`, of gull's session,
/// held an hour longer than `p2`, of wren's, so a look asks gull's
/// first.
fn two_left(skiff: &Shared<Memory>, dir: &Path) {
    let first = json!({"since": "2026-12-09T05:00:00Z", "ran": "none"});
    left_by_a_boot(skiff, dir, "p1", ("s-gull", "GULL01"), &first);
    let later = json!({"since": "2026-12-09T06:00:00Z", "ran": "none"});
    left_by_a_boot(skiff, dir, "p2", ("s-wren", "WREN01"), &later);
}

/// Has `session`, addressed `address`, say it is here on skiff, and
/// skiff's node judge its sessions.
pub(super) fn says_here(skiff: &Shared<Memory>, session: &str, address: &str) {
    let runs = json!({"session": session, "addresses": [address], "groups": [],
                      "busy": false, "state": "listening",
                      "at": jiff::Timestamp::now().to_string()});
    skiff.store.start_here(session, runs, true);
    skiff.read_sessions();
}

/// Skiff's look begins gull's session, the first of the two an
/// earlier boot left in `dir`, and its line says so; with what lets
/// its hold go.
async fn gull_begun(skiff: &Shared<Memory>, dir: &Path) -> LetGo {
    skiff.settle_carries();
    let (first, let_go) = begun(dir, 1).await;
    assert_eq!(given_after(&first[0], "--session"), "s-gull");
    asked(dir, "p1").await;
    let_go
}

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
    // The first look's own judgements may still run: one more, asked
    // of the node, ends after them and reads wren's line.
    judged(&skiff).await;
    skiff.settle_carries();
    let (second, _two) = begun(dir.path(), 1).await;
    assert_eq!(
        given_after(&second[0], "--session"),
        "s-wren",
        "the look after begins a line laid since, gull's saying nothing still"
    );
    asked(dir.path(), "p2").await;
}

// On 11 December 2026 a laptop held twenty-six sessions, and a look
// asked for the next the moment the holder of the one before
// answered, which is before its pi has read a byte: twenty-six pis
// would have started inside a few seconds, bounded by memory alone.
// His words of 9 December: «we need to protect aggainst thundering
// herds». A look that began a session asks for the next only once
// that one says it is here.
#[tokio::test]
async fn the_next_session_is_begun_once_the_one_before_says_it_is_here() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = booted(dir.path());
    two_left(&skiff, dir.path());
    let _gull = gull_begun(&skiff, dir.path()).await;

    tokio::time::sleep(Duration::from_millis(300)).await;
    assert!(
        !dir.path().join("given").exists(),
        "wren's isn't asked for while gull's, begun before it, says nothing"
    );
    says_here(&skiff, "s-gull", "GULL01");
    let (second, _wren) = begun(dir.path(), 1).await;
    assert_eq!(
        given_after(&second[0], "--session"),
        "s-wren",
        "and is once gull's says it is here"
    );
    asked(dir.path(), "p2").await;
}

// The event leads and the seconds only cap it: a pi that never says
// a presence holds no other back for good. Wren's is asked for with
// gull's saying nothing, and no sooner than a look waits on one,
// which is two seconds in a test.
#[tokio::test]
async fn a_session_that_never_says_it_is_here_holds_the_next_back_a_while_and_no_longer() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = booted(dir.path());
    two_left(&skiff, dir.path());
    let since = std::time::Instant::now();
    skiff.settle_carries();
    let (given, _let_go) = begun(dir.path(), 2).await;
    let waited = since.elapsed();
    let order: Vec<&str> = (given.iter())
        .map(|given| given_after(given, "--session"))
        .collect();
    assert_eq!(order, ["s-gull", "s-wren"], "both at the one look");
    assert!(
        waited >= Duration::from_secs(2),
        "wren's waited on gull's for as long as a look waits on one: {waited:?}"
    );
    asked(dir.path(), "p2").await;
}

// A look that waits lasts minutes where it lasted moments, and the
// minute's keeping of the lines goes on beside it. A line taken away
// while the look waited on the session before it is asked for
// nothing, and nothing writes it again.
#[tokio::test]
async fn a_line_taken_away_while_a_look_waited_is_begun_by_nothing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = booted(dir.path());
    two_left(&skiff, dir.path());
    let _gull = gull_begun(&skiff, dir.path()).await;

    let kept = dir.path().join("comes-back").join("p2.json");
    fs::remove_file(&kept).expect("its line is taken away");
    says_here(&skiff, "s-gull", "GULL01");
    tokio::time::sleep(Duration::from_millis(500)).await;
    assert!(
        !dir.path().join("given").exists(),
        "a line that went while the look waited is asked for nothing"
    );
    assert_eq!(line(dir.path(), "p2"), None, "and nothing writes it again");
}
