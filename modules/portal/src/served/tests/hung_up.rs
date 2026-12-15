//! A caller the socket hangs up on: said to the journal, where a
//! daemon would say it on standard error, which in a window is the
//! terminal it draws on.

use std::io::Write;

use super::super::hung_up::HungUp;
use super::*;
use crate::journal::tests::{gone, listening, next};

/// How many times the record is told between one look at the
/// journal and the next.
const TOLD: u64 = 500;

/// The most looks: far more lines than a connection nobody reads
/// holds, in its queue and the socket's own room.
const LOOKS: u64 = 40;

#[test]
fn each_whole_line_written_is_an_entry_of_its_own_however_the_writes_cut_it() {
    let (heard, journal, folder) = listening("lines");
    let mut lines = HungUp::to(journal.into());
    // The library writes a line and its end apart, and a line may
    // come in parts: each is said once its end is there.
    lines.write_all(b"one\ntw").expect("it takes a part");
    lines.write_all(b"o").expect("it takes the rest");
    lines.write_all(b"\n").expect("it takes the end");
    let first = next(&heard).unwrap_or_default();
    assert!(first.starts_with("MESSAGE=one\n"), "the first: {first}");
    let second = next(&heard).unwrap_or_default();
    assert!(second.starts_with("MESSAGE=two\n"), "the second: {second}");
    assert_eq!(next(&heard), None, "a line was said twice or in parts");
    gone(&folder);
}

#[test]
fn a_caller_that_reads_no_more_is_hung_up_on_and_the_journal_is_told_which() {
    let state = State::of("sv-h");
    let (heard, journal, folder) = listening("served");
    let mut served = Served::journalled(Some(&state.0), None, journal);
    let mut watcher = caller(&state);
    watcher.ask(&json!({"id": 1, "ask": "watch", "kind": "window"}));
    // From here it reads nothing, and the record moves each second
    // of a clock the case turns.
    let gate = on_the_gate();
    let began = UNIX_EPOCH + Duration::from_secs(1_900_000_000);
    let mut entry = None;
    for look in 0..LOOKS {
        for second in look * TOLD..(look + 1) * TOLD {
            served.touched(began + Duration::from_secs(second));
            served.tell(&gate);
        }
        entry = next(&heard);
        if entry.is_some() {
            break;
        }
    }
    let entry = entry.expect("a caller that read nothing was said nowhere");
    let said = "MESSAGE=ostiole-window: hung up on connection ";
    assert!(
        entry.starts_with(said),
        "what the journal was told: {entry}"
    );
    let which = format!("(pid {}", std::process::id());
    assert!(entry.contains(&which), "which process it was: {entry}");
    assert!(entry.contains("lines unread"), "what it left: {entry}");
    // And one who reads is answered still.
    let stands = listed(&mut caller(&state));
    assert_eq!(stands["key"], key(), "the record after it: {stands}");
    gone(&folder);
}
