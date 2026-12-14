//! Where a pass says its seconds went beside its takes, and what it took
//! and never measured: the times it settled, how long settling took,
//! and the listed size of what it took and ended before measuring. Apart
//! from `pass`'s scenarios so neither file passes 800 lines.

use crate::pass::{FakeDisk, temps};
use crate::pass_settles::passed;
use disk_guard::band::Band;
use disk_guard::giving_way::{Way, Writer};
use disk_guard::journal::{Beside, Journal, Line, Passed, Ran};
use disk_guard::pace::Paced;
use disk_guard::pass::{Acted, End, Goal, Outcome, Report, Spent};
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

const GIB: u64 = 1 << 30;

/// What an upkeep pass over four 1 GiB temp files on `disk` reports,
/// stopped once it has taken `stops_after` where that says.
fn upkeep(disk: FakeDisk, stops_after: Option<usize>) -> Report {
    let over = temps(4, GIB);
    passed(disk, &over, Goal::Upkeep, stops_after, BTreeMap::new()).report
}

// On 11 December a healthy laptop's pass took one 682 MB install in 568
// seconds, and its row said the seconds and nothing of where they went:
// a pass that can wait waits out the filesystem's commit at each measure.
// These takes are a gigabyte each, so every batch here is measured: a
// routine pass of smaller ones settles once for many, as
// `pass_settles.rs` has it.
#[test]
fn a_pass_says_how_many_batches_it_settled_and_how_long_that_took() {
    let mut disk = FakeDisk::new(50 * GIB);
    // Three seconds a take ends a batch of five seconds at its second.
    disk.each = 3.0;
    disk.settling = 30.0;
    let report = upkeep(disk, None);
    assert_eq!(report.end, End::Exhausted, "the pass didn't run its course");
    assert_eq!(
        (report.settles, report.settled),
        (2, 60.0),
        "four takes in two batches, each settled for 30 s, were said otherwise"
    );
    assert_eq!(
        (report.freed, report.unmeasured),
        (4 * GIB, 0),
        "a pass that measured every batch said some of it went unmeasured"
    );
}

// That pass was stopped as it settled, and its row said it freed
// nothing, though its one action said it reclaimed 682 MB.
#[test]
fn a_pass_that_fails_as_it_settles_says_what_its_batch_took_unmeasured() {
    let mut disk = FakeDisk::new(50 * GIB);
    disk.settling = 20.0;
    disk.unsettled = Some((1, "it was stopped with the guard"));
    let report = upkeep(disk, None);
    assert_eq!(
        report.end,
        End::Failed("it was stopped with the guard".to_owned()),
        "a settle that failed didn't end the pass as failed"
    );
    assert_eq!(
        (report.freed, report.unmeasured),
        (0, 4 * GIB),
        "a pass cut as it settled didn't say what its batch had taken"
    );
    assert_eq!(
        (report.settles, report.settled),
        (1, 20.0),
        "the settle that failed wasn't counted, nor its seconds"
    );
}

// What went unmeasured is what was taken since the last measure alone,
// here one batch, since each predicts a gigabyte: a pass that measured
// one batch and ended in the next says the first as freed and only the
// second as unmeasured, or a long pass cut at its end would say the
// same bytes twice.
#[test]
fn only_the_batch_a_pass_ended_in_is_said_as_unmeasured() {
    let ended_in_its_second = |unsettled, stops_after| {
        let mut disk = FakeDisk::new(50 * GIB);
        // Three seconds a take ends a batch of five seconds at its second.
        disk.each = 3.0;
        disk.unsettled = unsettled;
        let report = upkeep(disk, stops_after);
        (report.freed, report.unmeasured, report.settles)
    };
    assert_eq!(
        ended_in_its_second(Some((2, "it was stopped with the guard")), None),
        (2 * GIB, 2 * GIB, 2),
        "a pass whose second settle failed said other than its first batch freed and its \
         second unmeasured"
    );
    assert_eq!(
        ended_in_its_second(None, Some(3)),
        (2 * GIB, GIB, 1),
        "a pass stopped a take into its second batch said other than its first batch freed \
         and that take unmeasured"
    );
}

#[test]
fn a_pass_stopped_between_two_takes_says_what_its_batch_took_unmeasured() {
    let report = upkeep(FakeDisk::new(50 * GIB), Some(2));
    assert_eq!(report.end, End::Stopped, "a stop didn't end the pass");
    assert_eq!(
        (report.freed, report.unmeasured, report.settles),
        (0, 2 * GIB, 0),
        "a pass stopped before it settled didn't say what its batch had taken"
    );
}

// A rest in a batch's last take may find what the pass gives way to,
// and nothing asked again before the measure, which waits out the
// filesystem's commit on a pass that can wait: up to 90 seconds more
// for whatever the pass gave way to.
#[test]
fn a_pass_stopped_as_its_batch_ends_settles_nothing_first() {
    let mut disk = FakeDisk::new(50 * GIB);
    // Three seconds a take ends a batch of five seconds at its second.
    disk.each = 3.0;
    disk.settling = 30.0;
    let report = upkeep(disk, Some(2));
    assert_eq!(
        report.end,
        End::Stopped,
        "a stop as a batch ended didn't end the pass"
    );
    assert_eq!(
        (report.freed, report.unmeasured, report.settles),
        (0, 2 * GIB, 0),
        "a pass stopped as its batch ended settled the batch first"
    );
}

/// The row a journal writes for `line`, as read back from its file.
fn journalled(line: &Line) -> serde_json::Value {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("journal.jsonl");
    Journal::new(&path, 1 << 20).write(line).unwrap();
    serde_json::from_str(fs::read_to_string(&path).unwrap().trim()).unwrap()
}

/// The thaw of a writer for `/other`, its name another process's to
/// choose: one with an apostrophe and a line break in it.
fn thaw_of_a_writer_named_as_it_chose() -> Way {
    Way::Thaw {
        path: PathBuf::from("/other"),
        writer: Writer {
            name: "it's\na".to_owned(),
            unit: "app.scope".to_owned(),
        },
    }
}

// A pass's row is made from its report and its seconds in one place,
// which the guard hands both: each figure of the two is said under its
// own name, so none is said as another.
#[test]
fn a_pass_s_row_says_each_figure_of_its_report_and_its_seconds_as_its_own() {
    let acted = |name: &str| Acted {
        path: PathBuf::from(name),
        kind: "temp",
        outcome: Outcome::Reclaimed,
    };
    let report = Report {
        end: End::Stopped,
        band: Band::Filling,
        measured: Some(Band::NearlyFull),
        space: None,
        freed: 11,
        unmeasured: 12,
        settles: 3,
        settled: 4.5,
        due: 5,
        unmeasured_for: None,
        actions: vec![acted("/tmp/one"), acted("/tmp/other")],
    };
    let paced = Paced {
        rested: 8.25,
        strained: 0.75,
        rests: 6,
        unlinks: 4100,
        synced: Some((0.5, 1.5)),
    };
    let spent = Spent {
        seconds: 9.5,
        paced,
    };
    let beside = Beside {
        ran: Ran {
            at: 1_760_000_000.0,
            began: 1_760_000_700.0,
            disk: crate::odd(b"/srv/d\xe9"),
        },
        end: "stopped".to_owned(),
        why: "upkeep",
        offered: 7,
        surveyed: None,
        read: None,
        survey_read: None,
        whole_read: None,
        left_for_sessions: None,
        gave_way: Some(thaw_of_a_writer_named_as_it_chose()),
    };
    let row = journalled(&Line::Pass(Passed::of(&report, &spent, beside)));
    let names = [
        "freed",
        "unmeasured",
        "batches",
        "settled",
        "seconds",
        "rested",
        "strained",
        "rests",
        "unlinks",
        "sync_middle",
        "sync_worst",
        "judged",
        "offered",
        "due",
    ];
    let said: Vec<_> = names.iter().map(|name| row[name].as_f64()).collect();
    assert_eq!(
        said,
        [
            11.0, 12.0, 3.0, 4.5, 9.5, 8.25, 0.75, 6.0, 4100.0, 0.5, 1.5, 2.0, 7.0, 5.0
        ]
        .map(Some),
        "a pass's row said a figure of its report or its seconds as another's: {row}"
    );
    let ended = ["band", "measured", "end"].map(|name| row[name].as_str());
    assert_eq!(
        (ended, row["gave_way"].as_str()),
        (
            [Some("filling"), Some("nearly-full"), Some("stopped")],
            Some(
                "the thaw of \"it\\'s\\na\" (app.scope), frozen for /other, which has room \
                 again"
            )
        ),
        "a row said other than its pass's band, own measure, end and what it gave way to, a \
         writer's name quoted on its one line: {row}"
    );
    // A mount that isn't text is said as its text with its bytes
    // beside it, as each line naming a path says one.
    assert_eq!(
        (
            row["at"].as_f64(),
            row["began"].as_f64(),
            row["disk"].as_str(),
            row["disk_raw"].clone()
        ),
        (
            Some(1_760_000_000.0),
            Some(1_760_000_700.0),
            Some("/srv/d\u{fffd}"),
            serde_json::json!(b"/srv/d\xe9".to_vec())
        ),
        "a pass's row didn't say its step's time, when it began or its disk and bytes: {row}"
    );
}
