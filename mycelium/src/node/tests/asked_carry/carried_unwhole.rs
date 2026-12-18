//! How many sessions a machine carried off that no settling says
//! whole elsewhere, as the machine's node counts them and says in
//! its record: skiff is the machine left, tern the one a session
//! went to, and a `pi-carry` the test writes stands in for the
//! harness's, saying of each session's record what a case needs.

use super::super::makers::MAKER;
use super::settle_asked::{
    HARBOUR, asked_to_settle, carried, of_harbour, seen_on, skiff_left_by_harbour, skiff_settling,
    stands_in,
};
use super::*;

/// What a stand-in says of a carry it settled whose session lacks
/// two things elsewhere.
const LACKS_TWO: &str = r#"echo '{"kind":"settled","session":"s-harbour","let":0}'
echo '{"kind":"record","session":"s-harbour","whole":false,"lacks":["a","b"]}'"#;

/// What a stand-in says of a carry it settled whose session is whole
/// elsewhere.
const WHOLE: &str = r#"echo '{"kind":"settled","session":"s-harbour","let":1}'
echo '{"kind":"record","session":"s-harbour","to":"tern","whole":true}'"#;

/// A minute.
const MINUTE: Duration = Duration::from_secs(60);

/// Eight days: a day past the week settling looks back.
const PAST_THE_WEEK: Duration = Duration::from_secs(8 * 24 * 60 * 60);

/// The file in `dir` of the carries skiff counted as left unwhole.
fn left_unwhole(dir: &Path) -> PathBuf {
    dir.join("left-unwhole.jsonl")
}

/// The session each line of that file names, in the file's order;
/// none where there is no file.
fn written_down(dir: &Path) -> Vec<String> {
    // No file is no carry written down.
    let text = fs::read_to_string(left_unwhole(dir)).unwrap_or_default();
    (text.lines())
        .map(|line| serde_json::from_str::<Value>(line).expect("a line is JSON"))
        .map(|line| {
            line["session"]
                .as_str()
                .expect("it names a session")
                .to_owned()
        })
        .collect()
}

/// Skiff as [`skiff_settling`] makes it in `dir`, having carried
/// HARBOR's session to tern eight days ago, with that carry written
/// down as left unwhole by a run of its node before this one, and
/// seeing the session run on tern.
fn skiff_left_a_week_ago(dir: &Path, answer: &str) -> Shared<Memory> {
    let machine = skiff_settling(dir, answer);
    carried(&machine, "s-harbour", ("skiff", MAKER), PAST_THE_WEEK);
    let carries = kept::read(&machine.carries, jiff::Timestamp::MIN).expect("its carries read");
    let [carry] = carries.as_slice() else {
        panic!("skiff keeps the one carry, not {carries:?}");
    };
    let at = jiff::Timestamp::now().to_string();
    let line = json!({"carry": carry.id, "session": "s-harbour", "at": at});
    fs::write(left_unwhole(dir), format!("{line}\n")).expect("the carry is written down");
    seen_on(&machine, "s-harbour", MAKER);
    machine
}

// A machine's node counts each session it carried from the time it
// left, through a settling that says it isn't whole, until one says
// it whole, and a node that settles no carries says no count.
#[tokio::test]
async fn a_machine_counts_a_session_it_carried_until_a_settling_says_it_whole() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut machine = skiff_left_by_harbour(dir.path(), LACKS_TWO);
    assert_eq!(
        machine.counts_carried_unwhole(),
        Some(1),
        "a session seen where it went, with no settling kept of its carry, is counted"
    );
    asked_to_settle(&machine, of_harbour())
        .await
        .expect("it settles");
    assert_eq!(
        machine.counts_carried_unwhole(),
        Some(1),
        "and still once a settling says it isn't whole"
    );
    stands_in(dir.path(), WHOLE);
    asked_to_settle(&machine, of_harbour())
        .await
        .expect("it settles again");
    assert_eq!(
        machine.counts_carried_unwhole(),
        Some(0),
        "and no more once a later settling says it whole"
    );
    let measured = serde_json::to_value(machine.measure()).expect("a record");
    assert_eq!(
        measured["carried_unwhole"],
        json!(0),
        "and its record says how many, for a node that would stop it to read"
    );
    machine.settles = None;
    assert_eq!(
        machine.counts_carried_unwhole(),
        None,
        "a node that settles no carries says none, which is no count of none"
    );
}

// Only a session that left is counted: one seen where its carry
// named, or one that wrote its done file here since and is seen
// nowhere. One still here, one gone that wrote no done file, and one
// another machine carried, left nothing here by a carry of this
// machine's.
#[tokio::test]
async fn only_a_session_that_left_a_machine_is_counted_there() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut machine = skiff_settling(dir.path(), WHOLE);
    machine.scratch = Some(dir.path().join("scratch"));
    assert_eq!(
        machine.counts_carried_unwhole(),
        Some(0),
        "a machine that carried no session counts none"
    );
    carried(&machine, "s-harbour", ("skiff", MAKER), MINUTE);
    assert_eq!(
        machine.counts_carried_unwhole(),
        Some(0),
        "a session seen nowhere that wrote no done file here isn't known to have left"
    );
    seen_on(&machine, "s-harbour", "skiff");
    assert_eq!(
        machine.counts_carried_unwhole(),
        Some(0),
        "nor is one that still runs here"
    );
    carried(&machine, "s-wren", ("kestrel", MAKER), MINUTE);
    seen_on(&machine, "s-wren", MAKER);
    assert_eq!(
        machine.counts_carried_unwhole(),
        Some(0),
        "and a carry from another machine is no leaving of this one"
    );
    carried(&machine, "s-quay", ("skiff", MAKER), MINUTE);
    let handover = dir.path().join("scratch").join(HARBOUR).join("handover");
    fs::create_dir_all(handover.join("skiff")).expect("its handover");
    let done = json!({"session": "s-quay", "at": jiff::Timestamp::now().to_string()});
    fs::write(
        handover.join("skiff").join("s-quay.done.json"),
        done.to_string(),
    )
    .expect("its done file");
    assert_eq!(
        machine.counts_carried_unwhole(),
        Some(1),
        "a session that wrote its done file here since its carry, seen nowhere yet, has left"
    );
    seen_on(&machine, "s-harbour", MAKER);
    assert_eq!(
        machine.counts_carried_unwhole(),
        Some(2),
        "and so has one seen running where its carry named"
    );
    assert!(
        !dir.path().join("carried-whole.jsonl").exists(),
        "counting makes no file: one is written only as a carry settles"
    );
}

// A carry counted is written down as it is first counted, so a node
// started afresh counts it from the file alone, and counts it still
// once it is older than the week the node reads its carries for.
#[tokio::test]
async fn a_carry_counted_once_is_written_down_and_counted_however_old() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = skiff_left_by_harbour(dir.path(), LACKS_TWO);
    assert_eq!(machine.counts_carried_unwhole(), Some(1), "it is counted");
    assert_eq!(
        written_down(dir.path()),
        ["s-harbour"],
        "and written down as it is"
    );
    assert_eq!(machine.counts_carried_unwhole(), Some(1), "and again");
    assert_eq!(
        written_down(dir.path()),
        ["s-harbour"],
        "with no second line of it"
    );
    let afresh = skiff_settling(dir.path(), LACKS_TWO);
    assert_eq!(
        afresh.counts_carried_unwhole(),
        Some(1),
        "a node started afresh, which sees the session nowhere, counts it by the file"
    );
    let old = tempfile::tempdir().expect("a temporary folder");
    let machine = skiff_left_a_week_ago(old.path(), LACKS_TWO);
    assert_eq!(
        machine.counts_carried_unwhole(),
        Some(1),
        "a carry written down is counted though it is past the week settling looks back"
    );
}

// What takes a carry written down out of the count: the settle its
// session's machine asks, which reaches a carry of any age, saying
// it whole.
#[tokio::test]
async fn a_carry_written_down_leaves_once_a_settling_asked_says_it_whole() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = skiff_left_a_week_ago(dir.path(), LACKS_TWO);
    asked_to_settle(&machine, of_harbour())
        .await
        .expect("it settles a carry past the week");
    assert_eq!(
        machine.counts_carried_unwhole(),
        Some(1),
        "a settling that says it isn't whole leaves it counted"
    );
    assert_eq!(written_down(dir.path()), ["s-harbour"], "and written down");
    stands_in(dir.path(), WHOLE);
    asked_to_settle(&machine, of_harbour())
        .await
        .expect("it settles again");
    assert_eq!(
        machine.counts_carried_unwhole(),
        Some(0),
        "one that says it whole takes it out of the count"
    );
    assert!(
        written_down(dir.path()).is_empty(),
        "and out of the file, so a node started afresh counts none either"
    );
}

// A carry written down isn't counted while its session is seen
// running here again, and is once more when it is seen elsewhere;
// a newer carry of its session takes it out of the file, and is the
// one counted from then on.
#[tokio::test]
async fn a_carry_written_down_waits_on_its_session_back_and_goes_with_a_newer_carry() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = skiff_left_a_week_ago(dir.path(), LACKS_TWO);
    assert_eq!(machine.counts_carried_unwhole(), Some(1), "it is counted");
    seen_on(&machine, "s-harbour", "skiff");
    assert_eq!(
        machine.counts_carried_unwhole(),
        Some(0),
        "a session seen running here again left nothing that isn't in use"
    );
    assert_eq!(
        written_down(dir.path()),
        ["s-harbour"],
        "and its carry stays written down"
    );
    seen_on(&machine, "s-harbour", MAKER);
    assert_eq!(
        machine.counts_carried_unwhole(),
        Some(1),
        "so it is counted again once the session is seen elsewhere"
    );
    seen_on(&machine, "s-harbour", "skiff");
    carried(&machine, "s-harbour", ("skiff", MAKER), MINUTE);
    assert_eq!(
        machine.counts_carried_unwhole(),
        Some(0),
        "a newer carry of its session, which hasn't left yet, is the one counted"
    );
    assert!(
        written_down(dir.path()).is_empty(),
        "and the older one is taken out of the file"
    );
    seen_on(&machine, "s-harbour", MAKER);
    assert_eq!(
        machine.counts_carried_unwhole(),
        Some(1),
        "the newer carry is counted once its session has left"
    );
    assert_eq!(written_down(dir.path()), ["s-harbour"], "and written down");
}

// The count a machine's record says holds no clock: it is made anew
// at the measure after what it is made from moved, and its files
// are read again only where one of them moved.
#[tokio::test]
async fn a_record_says_the_count_as_it_is_at_each_measure() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = skiff_settling(dir.path(), WHOLE);
    let said = || machine.measure().carried_unwhole;
    assert_eq!(said(), Some(0), "a machine that carried none says none");
    assert_eq!(said(), Some(0), "and again");
    assert_eq!(
        machine.unwhole_reads(),
        1,
        "its files were read once, as nothing moved between"
    );
    carried(&machine, "s-harbour", ("skiff", MAKER), MINUTE);
    assert_eq!(
        said(),
        Some(0),
        "a session not seen to have left isn't in it"
    );
    assert_eq!(
        machine.unwhole_reads(),
        2,
        "a carry kept has them read anew"
    );
    seen_on(&machine, "s-harbour", MAKER);
    assert_eq!(
        said(),
        Some(1),
        "the measure after a session is seen where it went says it"
    );
    assert_eq!(
        machine.unwhole_reads(),
        2,
        "where a session runs is read at each count, and no file again"
    );
    asked_to_settle(&machine, of_harbour())
        .await
        .expect("it settles");
    assert_eq!(
        said(),
        Some(0),
        "and the measure after a settling says it whole says none"
    );
    assert_eq!(
        machine.unwhole_reads(),
        3,
        "a settling kept has them read anew"
    );
    fs::remove_file(&machine.carries).expect("its carries go");
    fs::create_dir(&machine.carries).expect("a folder in their place");
    assert_eq!(said(), None, "carries that can't be read are no count");
    fs::remove_dir(&machine.carries).expect("the folder goes");
    assert_eq!(said(), Some(0), "and the next measure counts again");
}

// The file keeps 256 carries and no more: a carry that left past
// them is counted beside them while the node reads it, and written
// nowhere.
#[tokio::test]
async fn a_carry_past_those_written_down_is_counted_beside_them() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let at = jiff::Timestamp::now().to_string();
    let line = |one: usize| {
        let session = format!("s-{one}");
        json!({"carry": format!("{session}:then"), "session": session, "at": at})
    };
    let full: Vec<String> = (0..256).map(|one| line(one).to_string()).collect();
    fs::write(left_unwhole(dir.path()), full.join("\n") + "\n").expect("a full file");
    let machine = skiff_left_by_harbour(dir.path(), LACKS_TWO);
    assert_eq!(
        machine.counts_carried_unwhole(),
        Some(257),
        "the carries written down and the one past them"
    );
    assert_eq!(machine.counts_carried_unwhole(), Some(257), "at each count");
    let written = written_down(dir.path());
    assert_eq!(written.len(), 256, "the file keeps no more");
    assert!(
        !written.iter().any(|session| session == "s-harbour"),
        "and the one past them is written nowhere"
    );
}
