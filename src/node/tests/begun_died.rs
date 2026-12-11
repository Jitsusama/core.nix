//! A session begun again whose hold ended before it said it was
//! here: a start is answered as started once its holder holds, so
//! the line read as begun whatever its program then did. The lines
//! and the ends of holds are laid as JSON, as a node and a holder
//! of any build keep them, and the holder is a stand-in.

use super::begins_again::{asked, begun, booted, left_by_a_boot, line};
use super::*;

/// Has skiff's store hold `session` as one that runs here no more,
/// its presence last written `minutes` before now.
fn written_ago(skiff: &Shared<Memory>, session: &str, address: &str, minutes: i64) {
    let at = jiff::Timestamp::now() - jiff::SignedDuration::from_mins(minutes);
    let said = json!({"session": session, "addresses": [address], "groups": [],
                      "busy": false, "at": at.to_string()});
    skiff.store.start_here(session, said, false);
    skiff.read_sessions();
}

/// Has the line `dir` keeps of the hold `id` say its session was
/// last asked `minutes` before now.
fn asked_ago(dir: &Path, id: &str, minutes: i64) {
    let mut kept = line(dir, id).expect("its line");
    let at = jiff::Timestamp::now() - jiff::SignedDuration::from_mins(minutes);
    kept["again"]["at"] = json!(at.to_string());
    let file = dir.join("comes-back").join(format!("{id}.json"));
    fs::write(file, kept.to_string()).expect("its line, aged");
}

/// Two looks of skiff's node at its holds and the lines kept of
/// them, as two minutes bring.
fn looks_twice(skiff: &Shared<Memory>) {
    for _ in 0..2 {
        let sessions = skiff.lock().state.sessions();
        skiff.keep_holds(&sessions, jiff::Timestamp::now());
    }
}

/// Begins again the one session `dir`'s lines keep, in the line
/// `line`, which then reads as begun, and ends the hold it was
/// begun in, which keeps `ended` of how it went where that is an
/// end: the id of that hold.
async fn begun_and_over(
    skiff: &Shared<Memory>,
    dir: &Path,
    line: &str,
    ended: Option<Value>,
) -> String {
    skiff.settle_carries();
    let (first, let_go) = begun(dir, 1).await;
    assert!(asked(dir, line).await["why"].is_null(), "it reads as begun");
    drop(let_go);
    let id = given_after(&first[0], "--id").to_owned();
    let held = dir.join("held");
    for ending in ["json", "sock"] {
        fs::remove_file(held.join(format!("{id}.{ending}"))).expect("its hold is over");
    }
    if let Some(mut ended) = ended {
        let now = jiff::Timestamp::now().to_string();
        ended["id"] = json!(id);
        ended["since"] = json!(now);
        ended["at"] = json!(now);
        fs::write(held.join(format!("{id}.ended")), ended.to_string()).expect("its end");
    }
    id
}

// A hold that was ended as asked, and one whose program ran, said
// it was here and then failed, are their person's: the first was
// ended by a hand, and the second's presence, written since the
// begin, says it ran. Neither line is marked, and nothing begins
// either again.
#[tokio::test]
async fn a_session_begun_again_and_ended_by_a_hand_or_after_it_ran_is_asked_nothing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = booted(dir.path());
    let none = json!({"ran": "none"});
    left_by_a_boot(&skiff, dir.path(), "h1", ("s-hand", "HAND01"), &none);
    written_ago(&skiff, "s-hand", "HAND01", 30);
    let asked_end = json!({"command": ["pi", "--session", "s-hand"], "signal": 15,
                           "asked": true});
    begun_and_over(&skiff, dir.path(), "h1", Some(asked_end)).await;
    looks_twice(&skiff);
    let kept = line(dir.path(), "h1").expect("its line");
    assert!(
        kept["again"]["why"].is_null() && kept["again"]["waits"] == 0 && kept["uncut"].is_null(),
        "one ended as asked stays as begun: {kept}"
    );

    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = booted(dir.path());
    left_by_a_boot(&skiff, dir.path(), "r1", ("s-ran", "RAN001"), &none);
    written_ago(&skiff, "s-ran", "RAN001", 30);
    let fell = json!({"command": ["pi", "--session", "s-ran"], "code": 1});
    begun_and_over(&skiff, dir.path(), "r1", Some(fell)).await;
    // Its harness wrote its presence as it began, and it fell over.
    let at = (jiff::Timestamp::now() + jiff::SignedDuration::from_secs(1)).to_string();
    let said = json!({"session": "s-ran", "addresses": ["RAN001"], "groups": [],
                      "busy": false, "state": "ended", "ended": at, "at": at});
    skiff.store.start_here("s-ran", said, false);
    skiff.read_sessions();
    looks_twice(&skiff);
    let kept = line(dir.path(), "r1").expect("its line");
    assert!(
        kept["again"]["why"].is_null() && kept["again"]["waits"] == 0 && kept["uncut"].is_null(),
        "one that ran since stays as begun: {kept}"
    );
}

// On 11 December 2026 a room was booted with three sessions held.
// Each was begun again in a hold whose program exited within a
// second, and each line read as asked for the rest of that boot:
// no hold, no session, no word. The hold kept how it ended, so the
// next look at the lines marks the line as waiting with why, which
// names the program the hold was begun as, and the look that finds
// its wait over asks it again.
#[tokio::test]
async fn a_session_begun_again_whose_hold_died_at_once_waits_with_why_and_is_asked_again() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = booted(dir.path());
    let none = json!({"ran": "none"});
    left_by_a_boot(&skiff, dir.path(), "d1", ("s-died", "DIED01"), &none);
    written_ago(&skiff, "s-died", "DIED01", 30);
    let before = crate::lines::said().len();
    let died = json!({"command": ["/store/outer-door/bin/pi", "--session", "s-died"],
                      "code": 126, "tail": ["pi-fence: no command runs"]});
    let hold = begun_and_over(&skiff, dir.path(), "d1", Some(died)).await;

    looks_twice(&skiff);
    let marked = line(dir.path(), "d1").expect("its line");
    let why = marked["again"]["why"].as_str().unwrap_or_default();
    let named = format!("its hold {hold}, begun as /store/outer-door/bin/pi, exited 126");
    assert!(
        why.starts_with(&named) && why.ends_with("before its session said it was here"),
        "marked with the hold, the program and how it ended: {marked}"
    );
    assert_eq!(
        (marked["again"]["waits"].as_u64(), marked["uncut"].as_u64()),
        (Some(1), Some(1)),
        "as waiting, its first time: {marked}"
    );
    let rows = skiff.holds_kept_told().expect("it tells what it keeps");
    let row = rows.iter().find(|one| one.session == "s-died");
    let row = row.expect("it tells the line");
    assert_eq!(
        (
            row.state.as_str(),
            row.again.as_ref().map(|again| &again["why"])
        ),
        ("waits", Some(&json!(why))),
        "and told as waiting, with why"
    );
    let said = crate::lines::said()[before..].join("\n");
    let told = format!(
        "s-died, which the boot before this one ended in the hold d1, isn't begun again \
         yet, and is asked again while this boot lasts: {why}"
    );
    assert_eq!(said.matches(&told).count(), 1, "said once: {said}");
    let last = format!(
        "the hold {hold} that s-died was begun again in showed last: pi-fence: no command runs"
    );
    assert_eq!(said.matches(&last).count(), 1, "with its last line: {said}");

    // Its wait over, the next look asks its start again: the
    // holder is given the session's resume once more.
    asked_ago(dir.path(), "d1", 2);
    skiff.settle_carries();
    let (second, _held) = begun(dir.path(), 1).await;
    assert_eq!(
        given_after(&second[0], "--session"),
        "s-died",
        "it is begun once more: {second:?}"
    );
    let again = tokio::time::timeout(PATIENCE, async {
        loop {
            let again = line(dir.path(), "d1").expect("its line")["again"].clone();
            if again["waits"] != 1 {
                break again;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .expect("its line is kept again");
    assert!(
        again["why"].is_null() && again["waits"] == 0,
        "and its line reads as begun once more: {again}"
    );
}

// A hold whose holder was killed keeps nothing of how it ended.
// A line with a tree was judged by its session's presence ten
// minutes on, and a line with none never: it is judged the same
// way now, and left as begun until the ten minutes are over.
#[tokio::test]
async fn a_session_begun_again_in_no_tree_and_not_here_ten_minutes_on_is_asked_again() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = booted(dir.path());
    let none = json!({"ran": "none"});
    left_by_a_boot(&skiff, dir.path(), "k1", ("s-gone", "GONE01"), &none);
    written_ago(&skiff, "s-gone", "GONE01", 30);
    begun_and_over(&skiff, dir.path(), "k1", None).await;
    looks_twice(&skiff);
    let kept = line(dir.path(), "k1").expect("its line");
    assert!(
        kept["again"]["why"].is_null() && kept["uncut"].is_null(),
        "left as begun inside the ten minutes: {kept}"
    );

    asked_ago(dir.path(), "k1", 11);
    looks_twice(&skiff);
    let marked = line(dir.path(), "k1").expect("its line");
    let why = marked["again"]["why"].as_str().unwrap_or_default();
    assert!(
        why.starts_with("ten minutes after it was begun again it isn't here")
            && why.ends_with("so it never said it was here"),
        "marked with why once they are over: {marked}"
    );
    assert_eq!(
        (marked["again"]["waits"].as_u64(), marked["uncut"].as_u64()),
        (Some(1), Some(1)),
        "as waiting, its first time: {marked}"
    );
}
