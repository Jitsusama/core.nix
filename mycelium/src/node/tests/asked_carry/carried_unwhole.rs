//! How many sessions a machine carried off that no settling says
//! whole elsewhere, as the machine's node counts them and says in
//! its record: skiff is the machine left, tern the one a session
//! went to, and a `pi-carry` the test writes stands in for the
//! harness's, saying of each session's record what a case needs.

use super::super::carry_stopped::claimed::{claimed_for_its_carry, mark};
use super::super::makers::MAKER;
use super::settle_asked::{
    asked_to_settle, carried, of_harbour, skiff_left_by_harbour, skiff_settling, stands_in,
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

/// The session each line of that file names that `of` takes, in the
/// file's order; none where there is no file.
fn sessions_written(dir: &Path, of: impl Fn(&Value) -> bool) -> Vec<String> {
    // No file is no carry written down.
    let text = fs::read_to_string(left_unwhole(dir)).unwrap_or_default();
    (text.lines())
        .map(|line| serde_json::from_str::<Value>(line).expect("a line is JSON"))
        .filter(of)
        .map(|line| {
            line["session"]
                .as_str()
                .expect("it names a session")
                .to_owned()
        })
        .collect()
}

/// The session each line of that file names.
fn written_down(dir: &Path) -> Vec<String> {
    sessions_written(dir, |_| true)
}

/// The session of each line of that file that is marked back.
fn marked_back(dir: &Path) -> Vec<String> {
    sessions_written(dir, |line| line.get("back_at").is_some())
}

/// Has `machine` see `session`, one of its own, ended.
fn ended_here(machine: &Shared<Memory>, session: &str) {
    let at = jiff::Timestamp::now().to_string();
    let ended = json!({"session": session, "addresses": ["HARBOR"], "groups": [],
                       "busy": false, "quest": HARBOUR, "at": at});
    machine.store.start_here(session, ended, false);
    machine.read_sessions();
}

/// Writes the done file `session` leaves in skiff's handover, in the
/// scratch under `dir`, as it quits to be carried.
fn wrote_done_file(dir: &Path, session: &str) {
    let handover = dir.join("scratch").join(HARBOUR).join("handover");
    fs::create_dir_all(handover.join("skiff")).expect("its handover");
    let done = json!({"session": session, "at": jiff::Timestamp::now().to_string()});
    let file = handover.join("skiff").join(format!("{session}.done.json"));
    fs::write(file, done.to_string()).expect("its done file");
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
    wrote_done_file(dir.path(), "s-quay");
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

// A session that came back and ended where it left reads, at any
// one count, as one that left: ended here, running nowhere. What
// tells it apart is that it was seen running here after its carry.
// So its carry is marked back in the file and counted no more,
// though the session ends here and the node starts afresh, until
// the session is seen running on another machine.
#[tokio::test]
async fn a_carry_whose_session_came_back_and_ended_here_is_counted_no_more() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = skiff_left_a_week_ago(dir.path(), LACKS_TWO);
    assert_eq!(machine.counts_carried_unwhole(), Some(1), "it is counted");
    assert!(marked_back(dir.path()).is_empty(), "and not marked back");
    seen_on(&machine, "s-harbour", "skiff");
    assert_eq!(
        machine.counts_carried_unwhole(),
        Some(0),
        "seen running here again, it isn't"
    );
    assert_eq!(
        marked_back(dir.path()),
        ["s-harbour"],
        "and its line says it came back"
    );
    ended_here(&machine, "s-harbour");
    assert_eq!(
        machine.counts_carried_unwhole(),
        Some(0),
        "ended here after, it is counted no more"
    );
    let afresh = skiff_settling(dir.path(), LACKS_TWO);
    assert_eq!(
        afresh.counts_carried_unwhole(),
        Some(0),
        "nor by a node started afresh, which reads the mark"
    );
    seen_on(&afresh, "s-harbour", MAKER);
    assert_eq!(
        afresh.counts_carried_unwhole(),
        Some(1),
        "seen running on another machine, it is counted again"
    );
    assert!(marked_back(dir.path()).is_empty(), "its mark taken off");
    assert_eq!(written_down(dir.path()), ["s-harbour"], "its line kept");
}

// A session its node packed where it lay leaves a copy here, in a
// hold claimed for its carry, until the carry's end takes it: a
// presence this machine's own book holds, which is no session come
// back. So its carry is counted on, and isn't marked back, while the
// claim stands; a copy whose claim was lifted stands here as any
// session does.
#[tokio::test]
async fn a_carry_whose_copy_here_is_claimed_for_it_is_counted_on() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut machine = skiff_left_a_week_ago(dir.path(), LACKS_TWO);
    machine.held = dir.path().join("held");
    assert_eq!(machine.counts_carried_unwhole(), Some(1), "it is counted");
    seen_on(&machine, "s-harbour", "skiff");
    let _stand_ins = claimed_for_its_carry(&machine, dir.path(), true);
    assert_eq!(
        machine.counts_carried_unwhole(),
        Some(1),
        "the copy its carry left claimed here is no session come back"
    );
    assert!(
        marked_back(dir.path()).is_empty(),
        "so its carry isn't marked back"
    );
    fs::remove_file(mark(&machine)).expect("the claim is lifted");
    assert_eq!(
        machine.counts_carried_unwhole(),
        Some(0),
        "its claim lifted, it stands here as any session does"
    );
    assert_eq!(
        marked_back(dir.path()),
        ["s-harbour"],
        "and its carry is marked back"
    );
}

// Only a mark that reads takes a carry out of the count: a line
// with none, and one whose mark is no time said in words, are
// counted.
#[tokio::test]
async fn a_carry_is_out_of_the_count_only_by_a_mark_that_reads() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let at = jiff::Timestamp::now().to_string();
    let lines = [
        json!({"carry": "s-quay:then", "session": "s-quay", "at": at, "back_at": at}),
        json!({"carry": "s-wren:then", "session": "s-wren", "at": at}),
        json!({"carry": "s-tern:then", "session": "s-tern", "at": at, "back_at": 7}),
        json!({"carry": "s-heron:then", "session": "s-heron", "at": at, "back_at": ""}),
    ];
    let written = lines.map(|line| format!("{line}\n")).concat();
    fs::write(left_unwhole(dir.path()), written).expect("the carries written down");
    let machine = skiff_settling(dir.path(), LACKS_TWO);
    assert_eq!(
        machine.counts_carried_unwhole(),
        Some(3),
        "the one marked back is out of the count, and the three not marked are in it"
    );
}

// A carry whose own line the node still reads is marked back only
// as any carry is judged back: its session runs here and wrote its
// done file here since the carry was ordered. One that runs here
// and wrote none is counted on.
#[tokio::test]
async fn a_carry_still_read_is_marked_back_only_as_any_carry_is_judged_back() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut machine = skiff_settling(dir.path(), LACKS_TWO);
    machine.scratch = Some(dir.path().join("scratch"));
    carried(&machine, "s-harbour", ("skiff", MAKER), MINUTE);
    seen_on(&machine, "s-harbour", MAKER);
    assert_eq!(
        machine.counts_carried_unwhole(),
        Some(1),
        "seen where its carry named, it left"
    );
    seen_on(&machine, "s-harbour", "skiff");
    assert_eq!(
        machine.counts_carried_unwhole(),
        Some(1),
        "running here with no done file written since, it isn't judged back"
    );
    assert!(marked_back(dir.path()).is_empty(), "nor marked");
    wrote_done_file(dir.path(), "s-harbour");
    assert_eq!(
        machine.counts_carried_unwhole(),
        Some(0),
        "its done file written here since, it stands back and isn't counted"
    );
    assert_eq!(marked_back(dir.path()), ["s-harbour"], "and is marked");
    ended_here(&machine, "s-harbour");
    assert_eq!(
        machine.counts_carried_unwhole(),
        Some(0),
        "nor once it has ended here"
    );
}

// Where the file holds all it keeps, a carry marked back gives way
// to one found left, which is written down in its place.
#[tokio::test]
async fn a_carry_marked_back_gives_way_to_one_found_left_where_the_file_is_full() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let at = jiff::Timestamp::now().to_string();
    let line = |one: usize| {
        let session = format!("s-{one}");
        let mut line = json!({"carry": format!("{session}:then"), "session": session, "at": at});
        if one == 7 {
            line["back_at"] = json!(at);
        }
        line.to_string()
    };
    let full: Vec<String> = (0..256).map(line).collect();
    fs::write(left_unwhole(dir.path()), full.join("\n") + "\n").expect("a full file");
    let machine = skiff_left_by_harbour(dir.path(), LACKS_TWO);
    assert_eq!(
        machine.counts_carried_unwhole(),
        Some(256),
        "the 255 not marked and the one found left"
    );
    let written = written_down(dir.path());
    assert_eq!(written.len(), 256, "the file keeps as many");
    assert!(
        written.iter().any(|session| session == "s-harbour"),
        "the one found left is written down"
    );
    assert!(
        !written.iter().any(|session| session == "s-7"),
        "in the place of the one marked back"
    );
}
