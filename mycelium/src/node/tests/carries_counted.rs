//! What a node says in its log, as it starts, of how long its record
//! of carries is, and what it does of one past the mark, as it starts
//! and at a look whose read finds it so: it trims the record to the
//! lines a reader of it still reads, whole and in their order, and
//! says how many it let go.

use super::*;
use crate::carry::kept;

/// The words each line a node says of its record of carries holds.
const OF_ITS_RECORD: &str = "this node's record of carries ";

/// What skiff's node says in its log of its record of carries over
/// one run, stopped as it starts, where `lay` laid what stands at
/// that record's path first.
async fn said_at_a_start(lay: impl FnOnce(&Path)) -> Vec<String> {
    started_over(lay).await.0
}

/// What skiff's node says in its log of its record of carries over
/// one run, stopped as it starts, since a mark taken before that run,
/// and each line that stands at the record's path after it, where
/// `lay` laid what stands there first.
async fn started_over(lay: impl FnOnce(&Path)) -> (Vec<String>, Vec<String>) {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    let bound = bind(&socket).expect("the socket binds");
    let record = socket.with_file_name("carries.jsonl");
    lay(&record);
    let before = crate::lines::said().len();
    let skiff = Realm {
        name: "work".to_owned(),
        machine: "skiff".to_owned(),
    };
    let given = given_beside(&socket, None, None);
    let nobody = Listed::<Ssh>(Vec::new());
    let stopped = std::future::ready(());
    let ran = run(Memory::default(), skiff, nobody, given, bound, stopped);
    tokio::time::timeout(PATIENCE, ran)
        .await
        .expect("wanted the node stopped in time")
        .expect("wanted it stopped with no error");
    let said = crate::lines::said().into_iter().skip(before);
    let stands = fs::read_to_string(&record).unwrap_or_default();
    (
        said.filter(|line| line.contains(OF_ITS_RECORD)).collect(),
        stands.lines().map(str::to_owned).collect(),
    )
}

/// As many lines as the mark and one more, each one that reads and
/// is no line of a carry, so a trim lets each go.
fn past_the_mark() -> Vec<String> {
    vec!["{}".to_owned(); 10_001]
}

/// Lays at a record's path `lines`, each ended, after as many as
/// put it past the mark.
fn after_the_mark(lines: &[String]) -> impl FnOnce(&Path) {
    let laid = [past_the_mark(), lines.to_vec()].concat().join("\n");
    move |record| fs::write(record, laid + "\n").expect("the record is laid")
}

/// When `days` before now was.
fn days_ago(days: i64) -> jiff::Timestamp {
    jiff::Timestamp::now() - jiff::SignedDuration::from_hours(24 * days)
}

/// The id and the line of a carry of `session` from `from` to tern
/// that the person ordered `days` before now.
fn carry_of(session: &str, from: &str, days: i64) -> (String, String) {
    let at = days_ago(days).to_string();
    let line = json!({"at": at, "by": "person", "session": session, "from": from, "to": "tern"});
    (format!("{session}:{at}"), line.to_string())
}

/// What a node says of a trim that took a record of `all` lines to
/// `stand`.
fn trimmed_to(all: usize, stand: usize) -> String {
    let gone = all - stand;
    format!("{OF_ITS_RECORD}is trimmed from {all} lines to {stand}, {gone} let go")
}

/// What the node said of a trim among `said`.
fn of_a_trim(said: Vec<String>) -> Vec<String> {
    let said = said.into_iter();
    said.filter(|line| line.contains(" trimmed")).collect()
}

/// Lays at `record` a file of `lines` lines, each ended.
fn of_lines(lines: usize) -> impl FnOnce(&Path) {
    move |record| fs::write(record, "{}\n".repeat(lines)).expect("the record is laid")
}

#[tokio::test]
async fn a_node_says_how_many_lines_its_record_of_carries_holds_once_as_it_starts() {
    assert_eq!(
        said_at_a_start(of_lines(3)).await,
        ["this node's record of carries holds 3 lines, and a trim of it is owed past 10000 lines"],
        "wanted the record's three lines said once"
    );
}

#[tokio::test]
async fn a_node_with_no_record_of_carries_says_it_holds_no_lines() {
    assert_eq!(
        said_at_a_start(|_| ()).await,
        ["this node's record of carries holds 0 lines, and a trim of it is owed past 10000 lines"],
        "wanted a record that isn't there said as one of no lines"
    );
}

#[tokio::test]
async fn a_last_line_no_newline_ends_is_counted_as_a_line() {
    let lay = |record: &Path| fs::write(record, "{}").expect("the record is laid");
    assert_eq!(
        said_at_a_start(lay).await,
        ["this node's record of carries holds 1 line, and a trim of it is owed past 10000 lines"],
        "wanted the one line counted though nothing ends it"
    );
}

#[tokio::test]
async fn a_record_of_carries_at_the_mark_is_said_as_one_under_it() {
    assert_eq!(
        said_at_a_start(of_lines(10_000)).await,
        [
            "this node's record of carries holds 10000 lines, and a trim of it is owed past 10000 \
          lines"
        ],
        "wanted a record at the mark said as one whose trim isn't owed"
    );
}

#[tokio::test]
async fn a_record_of_carries_past_the_mark_is_said_as_owed_a_trim() {
    assert_eq!(
        said_at_a_start(of_lines(10_001)).await,
        [
            "this node's record of carries holds 10001 lines, past the 10000 at which a trim of it \
          is owed",
            "this node's record of carries is trimmed from 10001 lines to 0, 10001 let go"
        ],
        "wanted a record past the mark said as one whose trim is owed, and then as trimmed"
    );
}

#[tokio::test]
async fn a_record_of_carries_longer_than_a_start_counts_is_said_by_the_lines_counted() {
    let lay = |record: &Path| {
        fs::write(record, "{}\n{}\n").expect("the record is laid");
        let record = fs::File::options().write(true).open(record);
        (record.expect("the record opens"))
            .set_len((16 << 20) + 1)
            .expect("the record is made a byte longer than a start counts");
    };
    assert_eq!(
        said_at_a_start(lay).await,
        [
            "this node's record of carries is longer than the 16777216 bytes a start counts lines \
          in, which hold 2: a trim of it is owed past 10000 lines"
        ],
        "wanted the record said as longer than a start counts, by the lines counted"
    );
}

#[tokio::test]
async fn a_record_of_carries_that_cant_be_read_is_said_with_why() {
    let lay =
        |record: &Path| fs::create_dir(record).expect("a folder stands in the record's place");
    let why = fs::read(std::env::temp_dir()).expect_err("a folder reads as no file");
    assert_eq!(
        why.kind(),
        io::ErrorKind::IsADirectory,
        "wanted a folder read as a file refused as a folder is"
    );
    assert_eq!(
        said_at_a_start(lay).await,
        [format!("{OF_ITS_RECORD}can't be counted: {why}")],
        "wanted the record said as uncounted, with why, and no trim tried"
    );
}

#[tokio::test]
async fn a_record_past_the_mark_is_trimmed_as_its_node_starts_and_the_log_says_what_went() {
    let (_, kept_within_the_week) = carry_of("s-wren", "skiff", 1);
    let lines = [kept_within_the_week];

    let (said, stands) = started_over(after_the_mark(&lines)).await;

    assert_eq!(stands, lines, "wanted the one carry left of the record");
    assert_eq!(
        of_a_trim(said),
        [trimmed_to(10_002, 1)],
        "wanted the trim said once, with what it let go and what stands"
    );
}

#[tokio::test]
async fn a_trim_keeps_each_line_of_a_carry_ordered_within_the_week_whole_and_in_order() {
    let (older, olders) = carry_of("s-wren", "skiff", 6);
    let (newer, newers) = carry_of("s-wren", "skiff", 1);
    let (gone, gones) = carry_of("s-wren", "skiff", 8);
    let said = days_ago(0);
    let failed = |id: &str| kept::failure(id, ("start", "tern took no start"), None, said);
    let lines = [
        gones,
        failed(&gone).to_string(),
        olders.clone(),
        r#"{"at": "20"#.to_owned(),
        failed(&older).to_string(),
        kept::told_failed(&gone, said).to_string(),
        newers.clone(),
        kept::told_failed(&older, said).to_string(),
        kept::started_there(&newer, "h-tern", said).to_string(),
    ];

    let (logged, stands) = started_over(after_the_mark(&lines)).await;

    assert_eq!(
        of_a_trim(logged),
        [trimmed_to(10_010, 5)],
        "wanted the torn line counted among the lines the record held"
    );
    assert_eq!(
        stands,
        [
            olders,
            failed(&older).to_string(),
            newers,
            kept::told_failed(&older, said).to_string(),
            kept::started_there(&newer, "h-tern", said).to_string(),
        ],
        "wanted the week's two carries and each line that names one, as they stood, and \
         neither the older carry, its lines nor the torn line"
    );
}

#[tokio::test]
async fn a_trim_keeps_the_newest_carry_of_a_session_and_its_newest_from_this_machine() {
    let (_, from_tern) = carry_of("s-heron", "tern", 20);
    let (_, from_skiff) = carry_of("s-heron", "skiff", 30);
    let (_, older_from_tern) = carry_of("s-heron", "tern", 35);
    let (_, older_from_skiff) = carry_of("s-heron", "skiff", 40);
    let lines = [
        older_from_skiff,
        older_from_tern,
        from_skiff.clone(),
        from_tern.clone(),
    ];

    let (_, stands) = started_over(after_the_mark(&lines)).await;

    assert_eq!(
        stands,
        [from_skiff, from_tern],
        "wanted the session's newest carry and its newest from skiff, however old, and no \
         older one"
    );
}

#[tokio::test]
async fn a_trim_keeps_a_failed_carry_owed_a_start_and_lets_go_one_told_of() {
    let (held, helds) = carry_of("s-kite", "skiff", 60);
    let (untold, untolds) = carry_of("s-kite", "skiff", 65);
    let (told, tolds) = carry_of("s-kite", "skiff", 70);
    let (_, newest) = carry_of("s-kite", "skiff", 50);
    let said = days_ago(49);
    let failed = |id: &str| kept::failure(id, ("start", "tern took no start"), None, said);
    let owed = [
        untolds,
        helds,
        failed(&held).to_string(),
        failed(&untold).to_string(),
        kept::told_failed(&held, said).to_string(),
        kept::held_back(&held, said).to_string(),
        newest,
    ];
    let lines = [
        vec![
            tolds,
            failed(&told).to_string(),
            kept::told_failed(&told, said).to_string(),
        ],
        owed.to_vec(),
    ]
    .concat();

    let (_, stands) = started_over(after_the_mark(&lines)).await;

    assert_eq!(
        stands, owed,
        "wanted the carry held back after its telling, the one never told of and the \
         session's newest, with their lines, and not the one told of and owed nothing"
    );
}

#[tokio::test]
async fn a_trim_keeps_a_start_left_unanswered_within_the_week_and_lets_go_an_older_one() {
    let within = kept::unanswered("carry-s-gull", days_ago(1)).to_string();
    let older = kept::unanswered("carry-s-tern", days_ago(8)).to_string();

    let (_, stands) = started_over(after_the_mark(&[older, within.clone()])).await;

    assert_eq!(
        stands,
        [within],
        "wanted the start left unanswered a day ago kept, and the one of eight days ago gone"
    );
}

#[tokio::test]
async fn a_trimmed_record_is_its_own_accounts_alone_whatever_it_was() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut skiff = forking_skiff(dir.path(), &[], By::Person);
    skiff.carries = dir.path().join("carries.jsonl");
    after_the_mark(&[])(&skiff.carries);
    let open_to_all = fs::Permissions::from_mode(0o644);
    fs::set_permissions(&skiff.carries, open_to_all).expect("the record is opened to others");

    let _read = skiff.carries_looked_at();

    let mode = fs::metadata(&skiff.carries).map(|record| record.permissions().mode() & 0o777);
    assert_eq!(
        mode.ok(),
        Some(0o600),
        "wanted the trimmed record its own account's to read and write and no other's"
    );
}

#[tokio::test]
async fn a_look_whose_read_finds_the_record_past_the_mark_trims_it_and_reads_what_stands() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut skiff = forking_skiff(dir.path(), &[], By::Person);
    skiff.carries = dir.path().join("carries.jsonl");
    let (id, line) = carry_of("s-wren", "skiff", 1);
    after_the_mark(std::slice::from_ref(&line))(&skiff.carries);
    let before = crate::lines::said().len();

    let read = skiff.carries_looked_at();

    let read: Vec<&str> = read.iter().map(|carry| carry.id.as_str()).collect();
    assert_eq!(read, [id], "wanted the look to read the one carry kept");
    let stands = fs::read_to_string(&skiff.carries).expect("the record reads");
    assert_eq!(
        stands,
        line + "\n",
        "wanted the record trimmed to that carry's line"
    );
    let said = crate::lines::said().into_iter().skip(before).collect();
    assert_eq!(
        of_a_trim(said),
        [trimmed_to(10_002, 1)],
        "wanted the look's trim said once"
    );
}

#[tokio::test]
async fn a_record_whose_new_file_cant_be_made_stands_as_it_was_and_the_log_says_why() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut skiff = forking_skiff(dir.path(), &[], By::Person);
    skiff.carries = dir.path().join("carries.jsonl");
    after_the_mark(&[])(&skiff.carries);
    let laid = fs::read(&skiff.carries).expect("the record reads");
    fs::create_dir(dir.path().join("carries.jsonl.new"))
        .expect("a folder stands where a record's new file is set aside");
    let before = crate::lines::said().len();

    let _read = skiff.carries_looked_at();
    let _read_again = skiff.carries_looked_at();

    assert_eq!(
        fs::read(&skiff.carries).ok(),
        Some(laid),
        "wanted the record left as it was laid"
    );
    let said: Vec<String> = crate::lines::said().into_iter().skip(before).collect();
    let untrimmed = format!("{OF_ITS_RECORD}couldn't be trimmed and stands as it was: ");
    assert_eq!(
        said.iter()
            .filter(|line| line.starts_with(&untrimmed))
            .count(),
        1,
        "wanted the log told once over two looks that the record stands untrimmed, and \
         why: {said:?}"
    );
}

#[tokio::test]
async fn a_look_trims_a_record_its_last_trim_left_long_only_once_it_grows_by_the_mark_again() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut skiff = forking_skiff(dir.path(), &[], By::Person);
    skiff.carries = dir.path().join("carries.jsonl");
    let newest_of_each = |n: usize| carry_of(&format!("s-{n}"), "skiff", 30).1;
    let kept: Vec<String> = (0..10_001).map(newest_of_each).collect();
    fs::write(&skiff.carries, "{}\n".to_owned() + &kept.join("\n") + "\n")
        .expect("the record is laid");
    let grown_by = |lines: usize| {
        let stood = fs::read_to_string(&skiff.carries).expect("the record reads");
        fs::write(&skiff.carries, stood + &"{}\n".repeat(lines)).expect("the record grows");
    };
    let held = || fs::read_to_string(&skiff.carries).map(|record| record.lines().count());
    let before = crate::lines::said().len();

    let _trims = skiff.carries_looked_at();
    grown_by(1);
    let _leaves = skiff.carries_looked_at();

    assert_eq!(
        held().ok(),
        Some(10_002),
        "wanted the line added after a trim that left 10001 lines left by the next look"
    );
    grown_by(10_000);
    let _trims_again = skiff.carries_looked_at();
    assert_eq!(
        held().ok(),
        Some(10_001),
        "wanted the record trimmed again once it held the mark more than its last trim left"
    );
    let said = crate::lines::said().into_iter().skip(before).collect();
    assert_eq!(
        of_a_trim(said),
        [trimmed_to(10_002, 10_001), trimmed_to(20_002, 10_001)],
        "wanted the two trims said, and none at the look between them"
    );
}

#[tokio::test]
async fn a_record_at_the_mark_stands_whole_as_its_node_starts() {
    let (_, long_gone) = carry_of("s-wren", "skiff", 90);
    let (_, newest) = carry_of("s-wren", "skiff", 80);
    let lines = [vec!["{}".to_owned(); 9_998], vec![long_gone, newest]].concat();
    let lay =
        |record: &Path| fs::write(record, lines.join("\n") + "\n").expect("the record is laid");

    let (said, stands) = started_over(lay).await;

    assert_eq!(
        stands, lines,
        "wanted each of the record's 10000 lines left as it was laid"
    );
    assert_eq!(
        of_a_trim(said),
        Vec::<String>::new(),
        "wanted no trim said of a record at the mark"
    );
}
