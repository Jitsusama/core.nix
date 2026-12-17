//! How often the log is told that a look's line wasn't kept: once
//! in ten minutes, those between counted and said in the next told.
//!
//! The time a line isn't kept at is made by each case, so none
//! waits ten minutes; the one case that keeps lines in a folder
//! says when nothing, and reads only that the second goes untold.

use std::fs;
use std::time::{Duration, Instant};

use serde_json::json;

use super::now;
use crate::carry::easing::Unkept;

mod again;

/// What the log is told of a line that wasn't kept for `error`,
/// `untold` more having gone untold since it was last told so.
fn said(error: &str, untold: u64) -> String {
    let untold = match untold {
        0 => String::new(),
        untold => format!(
            "; lines that weren't kept since the log was last told of one, and went untold: \
             {untold}"
        ),
    };
    format!("what this machine would do to ease itself isn't kept: {error}{untold}")
}

/// What `unkept` tells the log of a line not kept each of `after`
/// seconds on from one instant, each for a reason that names its
/// second.
fn told_at<const N: usize>(unkept: &mut Unkept, after: [u64; N]) -> [Option<String>; N] {
    let began = Instant::now();
    after.map(|after| {
        let at = began + Duration::from_secs(after);
        unkept.told(&format!("why, {after} s on"), at)
    })
}

// A line that isn't kept sooner than ten minutes after the log was
// told of one is untold.
#[test]
fn a_line_unkept_sooner_than_ten_minutes_after_one_told_is_untold() {
    let told = told_at(&mut Unkept::default(), [0, 1, 599]);

    assert_eq!(
        told,
        [Some(said("why, 0 s on", 0)), None, None],
        "the first is told, and the one a second short of ten minutes on isn't"
    );
}

// Ten minutes after the log was told, the next line that isn't
// kept is told for its own reason, with how many went untold
// between; the ten minutes are counted anew from that line, and so
// is how many go untold.
#[test]
fn a_line_unkept_ten_minutes_after_one_told_is_told_with_those_untold_counted() {
    let told = told_at(&mut Unkept::default(), [0, 60, 120, 600, 1199, 1200, 1800]);

    assert_eq!(
        told,
        [
            Some(said("why, 0 s on", 0)),
            None,
            None,
            Some(said("why, 600 s on", 2)),
            None,
            Some(said("why, 1200 s on", 1)),
            Some(said("why, 1800 s on", 0)),
        ],
        "told at the first, at ten minutes with the two between, at ten minutes from that \
         with the one between, and at ten more with none"
    );
}

// A line that is kept tells the log nothing; of two a folder can't
// keep, one after the other, the log is told once, by the name of
// what couldn't be made.
#[tokio::test]
async fn the_log_is_told_once_of_two_lines_a_folder_cant_keep_and_nothing_of_one_kept() {
    let state = tempfile::tempdir().expect("the node's state");
    let line = json!({"at": now().to_string(), "would": true, "choice": "nothing", "why": "none"});
    let mut unkept = Unkept::default();

    let folder = state.path().join("eases");
    unkept.keep(&folder, now(), line.clone()).await;
    assert_eq!(
        crate::lines::said_holding("isn't kept"),
        [""; 0],
        "a line that is kept tells the log nothing"
    );
    let day = now().to_zoned(jiff::tz::TimeZone::UTC).date();
    let kept = fs::read_dir(&folder).expect("the folder a kept line makes");
    let kept: Vec<_> = kept.map(|file| file.expect("a file").file_name()).collect();
    assert_eq!(
        kept,
        [format!("{day}.jsonl").as_str()],
        "and stands in one file there, named for the day the case's clock says"
    );

    // A file where the folder's parent would be, so none is made.
    fs::write(state.path().join("a file"), "").expect("a file in the way");
    let folder = state.path().join("a file").join("eases");
    let why = fs::create_dir(&folder).expect_err("a folder under a file");
    unkept.keep(&folder, now(), line.clone()).await;
    unkept.keep(&folder, now(), line).await;
    assert_eq!(
        crate::lines::said_holding("isn't kept"),
        [said(&why.to_string(), 0)],
        "the first that isn't kept is told, and the one straight after it isn't"
    );
}
