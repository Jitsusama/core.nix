//! What a node says in its log, as it starts, of how long its record
//! of carries is: nothing trims that record, so a start's log is
//! where its length is read.

use super::*;

/// What skiff's node says in its log of its record of carries over
/// one run, stopped as it starts, where `lay` laid what stands at
/// that record's path first.
async fn said_at_a_start(lay: impl FnOnce(&Path)) -> Vec<String> {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    let bound = bind(&socket).expect("the socket binds");
    lay(&socket.with_file_name("carries.jsonl"));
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
    crate::lines::said_holding("this node's record of carries ")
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
          is owed"
        ],
        "wanted a record past the mark said as one whose trim is owed"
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
    assert_eq!(
        said_at_a_start(lay).await,
        ["this node's record of carries can't be counted: Is a directory (os error 21)"],
        "wanted the record said as uncounted, with why"
    );
}
