//! The line of a hold, kept as a session is found in it: at the
//! judgement that first finds the seat, and by no clock, the
//! minute's look staying as the sweep that mends one missed.

use super::begins_again::{asked, begun, booted, left_by_a_boot, looks_and_begins_none};
use super::comes_back::{goes, holds, keeping, line, stands_in, stands_unseated};
use super::*;

// What the event rests on: a judgement that finds every seat as the
// one before found it writes nothing, so a line a hand took away
// stays away until the minute's look, which lays it again.
#[tokio::test]
async fn a_judgement_that_finds_no_seat_anew_writes_no_line_and_the_look_mends_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let skiff = keeping(dir.path(), &store);
    holds(dir.path(), "a1", &json!({}));
    stands_in(&store, dir.path(), ("s-a1", "LANE01"), "a1", &json!({}));
    skiff.read_sessions();
    // Taken by a hand, where one was there to take.
    let _ = fs::remove_file(dir.path().join("comes-back").join("a1.json"));

    skiff.read_sessions();
    assert!(
        line(dir.path(), "a1").is_none(),
        "a judgement that seats nobody anew writes nothing"
    );
    skiff.tell_idle();
    let kept = line(dir.path(), "a1").expect("the look lays it again");
    assert_eq!(kept["session"], json!("s-a1"), "{kept}");
}

// On 11 December 2026 a boot test powered a machine off some 25
// seconds after its sessions began, inside the minute before the
// node's look, and its node, left to begin each again, began none:
// no line was kept of them. The judgement that first finds a
// session in a hold keeps its line, with no look run.
#[tokio::test]
async fn a_session_first_found_in_a_hold_has_its_line_kept_with_no_look() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let skiff = keeping(dir.path(), &store);
    holds(dir.path(), "b1", &json!({}));
    let more = json!({"quest": "QEST-20261115-HARBOR", "fence": "fence"});
    stands_in(&store, dir.path(), ("s-b1", "LANE01"), "b1", &more);

    skiff.read_sessions();
    let kept = line(dir.path(), "b1").expect("its line is kept at the judgement");
    let boot = store::folders::boot_id().expect("this boot's id");
    assert_eq!(
        (&kept["session"], &kept["address"], &kept["boot"]),
        (&json!("s-b1"), &json!("LANE01"), &json!(boot)),
        "{kept}"
    );
    assert_eq!(
        (&kept["quest"], &kept["ran"]),
        (&json!("QEST-20261115-HARBOR"), &json!("fence")),
        "what begins it again is all there: {kept}"
    );
}

// A pi a shell runs is seated by its hold's command alone, and the
// hold may be seen before the session says it is here or after: the
// judgement that first has both keeps the line.
#[tokio::test]
async fn a_hold_first_found_naming_a_session_no_hold_seats_has_its_line_kept_with_no_look() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let skiff = keeping(dir.path(), &store);
    stands_unseated(&store, dir.path(), ("s-c1", "LANE01"));
    skiff.read_sessions();
    assert!(line(dir.path(), "c1").is_none(), "no hold yet, so no line");

    holds(
        dir.path(),
        "c1",
        &json!({"command": ["pi", "--session", "s-c1"]}),
    );
    skiff.read_sessions();
    let kept = line(dir.path(), "c1").expect("its line is kept as the hold is found");
    assert_eq!(kept["session"], json!("s-c1"), "{kept}");
}

// Two lines of an earlier boot that name one session begin neither
// after a boot. So a session an older line names, found in another
// hold than that line's, keeps the one line until the look, which
// lays the new one and takes the old away in one pass: a boot in
// between finds one line, and it brings the session back.
#[tokio::test]
async fn a_session_an_older_line_names_keeps_that_line_alone_until_the_look() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let skiff = keeping(dir.path(), &store);
    holds(dir.path(), "d1", &json!({}));
    stands_in(&store, dir.path(), ("s-d1", "LANE01"), "d1", &json!({}));
    skiff.read_sessions();
    assert!(
        line(dir.path(), "d1").is_some(),
        "kept as it is first found"
    );

    goes(dir.path(), "d1");
    holds(dir.path(), "d2", &json!({}));
    stands_in(&store, dir.path(), ("s-d1", "LANE01"), "d2", &json!({}));
    skiff.read_sessions();
    assert_eq!(
        (line(dir.path(), "d1").is_some(), line(dir.path(), "d2")),
        (true, None),
        "one line of it, the older, until the look"
    );

    skiff.tell_idle();
    let kept = line(dir.path(), "d2").expect("the look lays the newer hold's");
    assert_eq!(kept["session"], json!("s-d1"), "{kept}");
    assert_eq!(line(dir.path(), "d1"), None, "and takes the older away");
}

// A session that ends is no seat found anew: nothing is written
// for it, so a shutdown that ends every session in turn costs no
// write a session.
#[tokio::test]
async fn a_session_that_ends_moves_no_judgement_to_write_a_line() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let skiff = keeping(dir.path(), &store);
    for (id, session, address) in [("e1", "s-e1", "LANE01"), ("e2", "s-e2", "LANE02")] {
        holds(dir.path(), id, &json!({}));
        stands_in(&store, dir.path(), (session, address), id, &json!({}));
    }
    skiff.read_sessions();
    assert!(
        line(dir.path(), "e2").is_some(),
        "kept as it is first found"
    );
    fs::remove_file(dir.path().join("comes-back").join("e2.json")).expect("a hand takes it");

    let ended = json!({"state": "ended", "busy": false});
    stands_in(&store, dir.path(), ("s-e1", "LANE01"), "e1", &ended);
    skiff.read_sessions();
    assert!(
        line(dir.path(), "e2").is_none(),
        "one fewer standing writes nothing"
    );
}

// What laying a hold's line before its session stands there rests
// on: a line of this boot whose hold lies here, with no session
// standing in it yet, is left as it is by the minute's look, and
// the look that begins sessions again passes it by.
#[tokio::test]
async fn a_line_of_a_hold_that_lies_with_no_session_in_it_yet_is_left_by_each_look() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = booted(dir.path());
    let boot = store::folders::boot_id().expect("this boot's id");
    let resumes = json!({"command": ["pi", "--session", "s-one"]});
    holds(dir.path(), "n1", &resumes);
    let laid = json!({"id": "n1", "boot": boot, "since": "2026-12-10T05:00:00Z",
                      "folder": dir.path().join("harbour"), "session": "s-one",
                      "address": "LANE01", "ran": "none", "took": "o1"});
    let folder = dir.path().join("comes-back");
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(&folder)
        .expect("the folder its lines are kept in");
    fs::write(folder.join("n1.json"), laid.to_string()).expect("its line");

    skiff.read_sessions();
    skiff.tell_idle();
    assert!(
        looks_and_begins_none(&skiff, dir.path()).await,
        "nothing is begun by it"
    );
    assert_eq!(
        line(dir.path(), "n1"),
        Some(laid),
        "and it is left as it was laid"
    );
}

// And a line let go for any cause but a hold here resuming its
// session lays none in its place: one whose session runs on
// another machine goes, and no line is left.
#[tokio::test]
async fn a_line_let_go_as_its_session_runs_elsewhere_lays_no_line_in_its_place() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = booted(dir.path());
    let none = json!({"ran": "none"});
    left_by_a_boot(&skiff, dir.path(), "o1", ("s-far", "FAR001"), &none);
    let runs = json!({"session": "s-far", "addresses": ["FAR001"], "groups": [],
                      "busy": false, "state": "listening",
                      "at": jiff::Timestamp::now().to_string()});
    (skiff.store)
        .put_presence("s-far", "tern", &runs)
        .expect("it stands on tern");
    skiff.read_sessions();

    assert!(
        looks_and_begins_none(&skiff, dir.path()).await,
        "it is begun by nothing"
    );
    assert_eq!(line(dir.path(), "o1"), None, "its line is let go");
    let lines: Vec<PathBuf> = fs::read_dir(dir.path().join("comes-back"))
        .expect("the folder its lines are kept in")
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|kind| kind == "json"))
        .collect();
    assert!(lines.is_empty(), "and none is laid in its place: {lines:?}");
}

// The look that begins sessions again lets a line go where a hold
// here resumes its session already: a hand's start, or a shell's,
// whose pi says no presence until it has read its log. Until 11
// December 2026 the old line went and the new hold had none until
// its session stood, so for those seconds no line named the
// session, and a second boot then lost it with no word. The hold's
// own line is laid first, of the old line and the hold's record,
// naming the line it took over; the minute's look leaves it while
// no session stands there, and the session standing there keeps it.
#[tokio::test]
async fn a_line_let_go_as_a_hold_resumes_its_session_is_laid_as_that_holds_line_first() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = booted(dir.path());
    let boot = store::folders::boot_id().expect("this boot's id");
    let old = json!({"ran": "fence", "quest": "QEST-20261115-HARBOR",
                     "flags": ["--model", "anthropic/claude-opus-5"]});
    left_by_a_boot(&skiff, dir.path(), "o1", ("s-one", "LANE01"), &old);
    let began = jiff::Timestamp::now().to_string();
    let resumes = json!({"command": ["pi", "--session", "s-one"], "since": began});
    holds(dir.path(), "n1", &resumes);

    assert!(
        looks_and_begins_none(&skiff, dir.path()).await,
        "no start is asked beside the hold that resumes it"
    );
    assert_eq!(line(dir.path(), "o1"), None, "the old line is let go");
    let kept = line(dir.path(), "n1").expect("the hold that resumes it has a line of its own");
    assert!(
        kept["boot"] == json!(boot) && kept["since"] == json!(began) && kept["took"] == "o1",
        "of this boot and that hold, naming the line it took over: {kept}"
    );
    assert!(
        kept["session"] == "s-one"
            && kept["address"] == "LANE01"
            && kept["quest"] == "QEST-20261115-HARBOR",
        "with what the old line said of its session: {kept}"
    );
    assert_eq!(kept["ran"], json!("fence"), "its fence no looser: {kept}");
    assert_eq!(
        kept["flags"],
        json!(["--model", "anthropic/claude-opus-5"]),
        "and the model's words, where the new command names none: {kept}"
    );
    assert!(
        dir.path().join("comes-back").join("o1.back").exists(),
        "what the old hold held is kept beside it"
    );

    skiff.read_sessions();
    skiff.tell_idle();
    assert_eq!(
        line(dir.path(), "n1"),
        Some(kept),
        "the minute's look leaves it while no session stands there"
    );
    stands_in(
        &skiff.store,
        dir.path(),
        ("s-one", "LANE01"),
        "n1",
        &json!({}),
    );
    skiff.read_sessions();
    skiff.tell_idle();
    let seated = line(dir.path(), "n1").expect("its line stands as its session does");
    assert!(
        seated["session"] == "s-one" && seated["took"] == "o1" && seated["ran"] == "fence",
        "and the session standing there keeps it: {seated}"
    );
}

// A boot that falls between the laying of the new line and the
// taking of the old leaves two lines of one session, which begin
// it by neither where nothing tells which is the session's own.
// Here one names the other as the line it took over: the look
// takes the named one away and begins the session once, by the
// newer.
#[tokio::test]
async fn two_lines_of_one_session_where_one_took_the_other_over_begin_it_once_by_the_newer() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = booted(dir.path());
    let before = crate::lines::said().len();
    let older = json!({"since": "2026-12-09T01:00:00Z", "ran": "none"});
    left_by_a_boot(&skiff, dir.path(), "o1", ("s-one", "LANE01"), &older);
    let newer = json!({"since": "2026-12-09T02:00:00Z", "ran": "none", "took": "o1"});
    left_by_a_boot(&skiff, dir.path(), "n1", ("s-one", "LANE01"), &newer);

    skiff.settle_carries();
    let neither = "each keep it as theirs";
    let is_begun = tokio::time::timeout(PATIENCE, async {
        loop {
            if dir.path().join("given").exists() {
                break true;
            }
            if crate::lines::said()[before..]
                .iter()
                .any(|said| said.contains(neither))
            {
                break false;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .expect("the look begins it or says why not");
    assert!(is_begun, "it is begun, where one line names the other");
    let (given, _let_go) = begun(dir.path(), 1).await;
    assert_eq!(given_after(&given[0], "--session"), "s-one");
    asked(dir.path(), "n1").await;
    assert_eq!(line(dir.path(), "o1"), None, "the line taken over is gone");
    assert!(
        dir.path().join("comes-back").join("o1.back").exists(),
        "with what its hold held kept beside the lines"
    );
    assert!(
        looks_and_begins_none(&skiff, dir.path()).await,
        "and the session is begun once"
    );
}
