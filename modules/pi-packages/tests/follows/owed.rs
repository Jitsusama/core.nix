//! A crossing is noted before the link moves and owed its line until
//! the line is kept, so one whose update was stopped, or whose line
//! couldn't be written, is kept by the next run; one that never landed
//! keeps none. What is read back for a person holds nothing a terminal
//! would act on.

use std::fs;
use std::path::PathBuf;
use std::time::{Duration, UNIX_EPOCH};

use pi_packages::crossing::{self, Crossing};
use pi_packages::run;
use serde_json::json;

use super::common::Fixture;
use super::crossed::dropped;
use super::{JUDGED, following, head, point, update};

/// Where a crossing about to be made is noted until its line is kept.
fn note(fixture: &Fixture) -> PathBuf {
    fixture.place().dir.join("crossing-owed")
}

/// Note a crossing as an update does before it moves the link.
fn owe(fixture: &Fixture, at: u64, from: &str, to: &str) {
    let line = json!({ "at": at, "from": from, "to": to, "branch": "main" });
    fs::write(note(fixture), format!("{line}\n")).expect("a crossing noted");
}

fn made(at: u64, from: &str, to: &str, branch: &str) -> Crossing {
    Crossing {
        at,
        from: from.to_owned(),
        to: to.to_owned(),
        branch: branch.to_owned(),
    }
}

#[test]
fn a_crossing_whose_update_stopped_once_the_link_moved_is_kept_by_the_next_run() {
    // As a kill between the link's move and the line leaves a package:
    // across, its crossing noted and no line kept.
    let fixture = Fixture::new();
    let (config, _, dropped) = dropped(&fixture);
    fixture.change("another second");
    let remade = head(&fixture);
    point(&fixture, JUDGED, &remade);
    update(&config).expect("an update that crosses");
    fs::remove_file(crossing::file(&fixture.place())).expect("its line taken away");
    owe(&fixture, 7, &dropped, &remade);

    update(&config).expect("the next run");

    assert_eq!(
        crossing::kept(&fixture.place()),
        Ok(vec![made(7, &dropped, &remade, "main")]),
        "a crossing that landed with no line kept wasn't kept by the next run, as noted"
    );
    assert!(
        !note(&fixture).exists(),
        "a crossing stayed noted as owed once its line was kept"
    );
}

#[test]
fn a_crossing_whose_update_stopped_once_its_line_was_kept_isnt_kept_twice() {
    // As a kill between the line and the note's end leaves a package:
    // across, its line kept and its crossing still noted.
    let fixture = Fixture::new();
    let (config, _, dropped) = dropped(&fixture);
    fixture.change("another second");
    let remade = head(&fixture);
    point(&fixture, JUDGED, &remade);
    update(&config).expect("an update that crosses");
    let once = crossing::kept(&fixture.place()).expect("the crossings read");
    owe(&fixture, once[0].at, &dropped, &remade);

    update(&config).expect("the next run");

    assert_eq!(
        crossing::kept(&fixture.place()),
        Ok(once),
        "a crossing whose line was kept already was kept again by its note"
    );
    assert!(
        !note(&fixture).exists(),
        "a crossing stayed noted as owed though its line was kept"
    );
}

#[test]
fn a_crossing_noted_that_never_landed_keeps_no_line_and_is_owed_no_more() {
    // As a kill before the link moved leaves a package, or a swap that
    // failed: where it was, a crossing noted.
    let fixture = Fixture::new();
    let config = following(&fixture);
    point(&fixture, JUDGED, &head(&fixture));
    update(&config).expect("an update");
    owe(&fixture, 7, "left", "never taken");

    update(&config).expect("the next run");

    assert_eq!(
        crossing::kept(&fixture.place()),
        Ok(Vec::new()),
        "a crossing that never landed was kept"
    );
    assert!(
        !note(&fixture).exists(),
        "a crossing that never landed stayed noted as owed"
    );
}

#[test]
fn a_crossing_whose_line_cant_be_written_is_kept_once_it_can_with_the_time_it_was_made() {
    let fixture = Fixture::new();
    let (config, _, dropped) = dropped(&fixture);
    fixture.change("another second");
    let remade = head(&fixture);
    point(&fixture, JUDGED, &remade);
    let place = fixture.place();
    fs::create_dir(crossing::file(&place)).expect("a folder where the file would be");
    let then = UNIX_EPOCH + Duration::from_secs(1_700_000_000);

    let failed = run::update_one(&config, &config.packages[0], then, None);
    fs::remove_dir(crossing::file(&place)).expect("the folder out of the way");
    let next = update(&config);

    assert!(
        failed.is_err(),
        "an update whose crossing couldn't be kept didn't fail: {failed:?}"
    );
    assert!(next.is_ok(), "the next run failed: {next:?}");
    assert_eq!(
        crossing::kept(&place),
        Ok(vec![made(1_700_000_000, &dropped, &remade, "main")]),
        "a crossing whose line couldn't be written wasn't kept once it could, with its time"
    );
}

#[test]
fn the_last_crossing_is_the_one_kept_last_and_a_file_that_cant_be_read_is_said() {
    let fixture = Fixture::new();
    fixture.update();
    let place = fixture.place();
    let none = crossing::last(&place);
    for (at, from) in [(1, "first"), (2, "second"), (3, "third")] {
        crossing::keep(&place, &made(at, from, "taken", "main")).expect("a crossing kept");
    }

    let last = crossing::last(&place);
    fs::remove_file(crossing::file(&place)).expect("the file taken away");
    fs::create_dir(crossing::file(&place)).expect("a folder in its place");
    let unread = crossing::last(&place);

    assert_eq!(none, Ok(None), "a package that never crossed has a last");
    assert_eq!(
        last,
        Ok(Some(made(3, "third", "taken", "main"))),
        "the last crossing isn't the one kept last"
    );
    assert!(
        unread
            .as_ref()
            .is_err_and(|why| why.contains(&crossing::file(&place).display().to_string())),
        "a file that couldn't be read wasn't said by its name: {unread:?}"
    );
}

#[test]
fn a_line_that_holds_what_a_terminal_would_act_on_is_left_out() {
    // Git lets no control character into a branch's name and a commit
    // holds none, so a line with one is a hand's, and status would
    // write it to a terminal as it came.
    let fixture = Fixture::new();
    fixture.update();
    let place = fixture.place();
    crossing::keep(&place, &made(1, "left", "taken", "main\u{1b}[2J")).expect("a crossing kept");
    crossing::keep(&place, &made(2, "le\nft", "taken", "main")).expect("a crossing kept");
    crossing::keep(&place, &made(3, "left", "ta\u{7}ken", "main")).expect("a crossing kept");
    crossing::keep(&place, &made(4, "left", "taken", "main")).expect("a crossing kept");

    assert_eq!(
        crossing::kept(&place),
        Ok(vec![made(4, "left", "taken", "main")]),
        "a line that holds a control character was read as a crossing"
    );
}

#[test]
fn a_commit_is_cut_by_its_characters_wherever_the_cut_falls() {
    // A cut by bytes that falls inside a character gives nothing, and
    // the whole of it was shown, at any length.
    let wide = "é".repeat(40);
    let whole = made(1, &wide, "0123456789abcdef", "main");

    let cut = whole.cut(12);

    assert_eq!(
        (cut.from, cut.to),
        ("é".repeat(12), "0123456789ab".to_owned()),
        "a commit wasn't cut to its first twelve characters"
    );
}
