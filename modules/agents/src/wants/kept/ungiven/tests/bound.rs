//! The cases of what bounds the answers that reached nobody, and of
//! a file of theirs that can't be read: which record is let go for
//! the count, which never is, and what is moved aside whole.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use super::super::*;
use super::{AT, HOUR, NOON, hour, one, scratch};

/// As `one`, answered by a choice: it bears no words he typed.
fn chosen(at: i64) -> One {
    One {
        said: Some(Said::Label("Yes".to_owned())),
        ..one(at)
    }
}

/// `count` records standing, each made by `made` of its number, with
/// the journal's lines of those let go for the count.
fn standing(count: usize, made: impl Fn(i64) -> One) -> (Records, Vec<String>) {
    let mut records = Records::default();
    let mut lines = Vec::new();
    for at in 0..i64::try_from(count).unwrap_or(0) {
        lines.extend(records.made(made(at * 10)));
    }
    (records, lines)
}

/// Past two hundred standing the oldest is let go unread, and the
/// journal says whose it was, what it asked and why it had reached
/// nobody, so he can be told by hand.
#[test]
fn past_the_most_standing_the_oldest_is_let_go_unread_and_said() {
    let (mut records, lines) = standing(STAND_AT_MOST, chosen);
    assert_eq!(lines, Vec::<String>::new(), "one within the most went");
    let lines: Vec<String> = records.made(chosen(9_999)).into_iter().collect();
    assert_eq!(
        lines,
        [format!(
            "agents: an answer of the person's that reached nobody is let go unread, the \
             oldest of more than 200 standing: what SKIFF asked (question) at {AT}: \"Run the \
             deploy?\", answered at 2026-12-15T12:00:00.000Z: \"{NEVER_TAKEN}\""
        )]
    );
    assert_eq!(
        (
            records.all.len(),
            records.all.first().map(|one| one.answered_at)
        ),
        (STAND_AT_MOST, Some(NOON + 10)),
        "the oldest standing wasn't the one let go"
    );
}

/// One let go unread for the count is a wrong, and the hour's line
/// counts it.
#[test]
fn the_hours_line_counts_what_was_let_go_unread_for_the_count() {
    let all = Ungiven::default();
    for at in 0..=i64::try_from(STAND_AT_MOST).unwrap_or(0) {
        let _ = all.held().made(chosen(at * 10));
    }
    assert_eq!(all.said(NOON), None);
    let by_why = format!("201, by why: 201 \"{NEVER_TAKEN}\"");
    assert_eq!(all.said(NOON + HOUR), Some(hour(&by_why, (0, 0, 200, 1))));
}

/// His own words are dropped for no count (VV0WMB, 2026-12-17), and
/// a record that bears them is the one place they stand: past two
/// hundred the oldest that bears none goes, and never one that does
/// (DM2UB0, 2026-12-17).
#[test]
fn a_record_bearing_words_he_typed_is_never_let_go_for_the_count() {
    let typed_first = |at: i64| if at == 0 { one(at) } else { chosen(at) };
    let (mut records, _) = standing(STAND_AT_MOST, typed_first);
    let lines: Vec<String> = records.made(chosen(9_999)).into_iter().collect();
    let answered: Vec<i64> = records.all.iter().map(|one| one.answered_at).collect();
    assert_eq!(
        (lines.len(), answered.len(), &answered[..2]),
        (1, STAND_AT_MOST, &[NOON, NOON + 20][..]),
        "the oldest, which bears words he typed, went for the count, or the oldest that \
         bears none stayed, as (the lines, how many stand, when the two oldest were answered)"
    );
}

/// Where every record bears his words none goes, and the hour's line
/// says the count stands over what it is held to.
#[test]
fn where_every_record_bears_his_words_none_goes_and_the_hour_says_so() {
    let all = Ungiven::default();
    let mut lines = Vec::new();
    for at in 0..=i64::try_from(STAND_AT_MOST).unwrap_or(0) {
        lines.extend(all.held().made(one(at * 10)));
    }
    // Counted where they are held: reading them as records serves them.
    let stand = all.held().all.len();
    assert_eq!(
        (lines, stand),
        (Vec::<String>::new(), STAND_AT_MOST + 1),
        "a record bearing his words went for the count"
    );
    assert_eq!(all.said(NOON), None);
    let by_why = format!("201, by why: 201 \"{NEVER_TAKEN}\"");
    let over = "standing unread: 201, more than the 200 held to, each bearing words the \
                person typed, which are let go for no count";
    assert_eq!(
        all.said(NOON + HOUR),
        Some(hour(&by_why, (0, 0, 201, 0)).replace("standing unread: 201", over)),
        "the hour's line doesn't say the count stands over the bound"
    );
}

/// A daemon started again holds to the count only once it knows
/// which records bear his words: those the sealed hand-over gives
/// their words back all stand, and with no hand-over, as past a
/// log-out, the oldest goes.
#[test]
fn a_start_lets_none_go_that_is_handed_its_words_back() {
    let path = scratch("bound-read").with_file_name(FILE);
    let (wrote, _) = Ungiven::kept_at(&path);
    for at in 0..=i64::try_from(STAND_AT_MOST).unwrap_or(0) {
        wrote.held().all.push(one(at * 10));
    }
    assert!(wrote.held().write().is_ok(), "the file wasn't written");
    let handed = json!({"ungiven": wrote.answers()});
    let after = |handed: Option<&Value>| {
        let (read, lines) = Ungiven::kept_at(&path);
        read.given_back(handed);
        let stand = read.records();
        (lines, stand.len(), stand[0]["answeredAt"].clone())
    };
    assert_eq!(
        (after(Some(&handed)), after(None)),
        (
            (Vec::new(), STAND_AT_MOST + 1, json!(NOON)),
            (Vec::new(), STAND_AT_MOST, json!(NOON + 10))
        ),
        "a daemon started again, handed his words back and handed nothing, each as (the \
         lines of its reading, how many stand, when the oldest was answered)"
    );
}

/// The files beside `path` that it was moved aside as.
fn asides(path: &Path) -> Vec<PathBuf> {
    let beside = path.parent().and_then(|folder| fs::read_dir(folder).ok());
    let named = format!("{FILE}.unread-");
    beside
        .into_iter()
        .flatten()
        .filter_map(|entry| Some(entry.ok()?.path()))
        .filter(|one| {
            let name = one.file_name().and_then(|name| name.to_str());
            name.is_some_and(|name| name.starts_with(&named))
        })
        .collect()
}

/// A file that can't be read, cut short or naming no list of
/// answers, is what became of answers of his: none stands of it, and
/// it is moved aside whole, never written over, the journal's line
/// ending on where it lies (DM2UB0, 2026-12-17).
#[test]
fn a_file_that_cant_be_read_is_moved_aside_whole_and_said() {
    for (case, text) in [("cut-short", "{\"answers\": ["), ("no-list", "{\"v\": 9}")] {
        let path = scratch(case).with_file_name(FILE);
        fs::write(&path, text).expect("the file written");
        let (read, lines) = Ungiven::kept_at(&path);
        assert_eq!(read.records(), Vec::<Value>::new());
        let aside = asides(&path);
        let moved_to = aside.first().map(|aside| aside.display().to_string());
        let opens = format!(
            "agents: can't read the answers of the person's that reached nobody, {}, so none \
             stands: ",
            path.display()
        );
        let ends = format!(": it lies unchanged at {}", moved_to.unwrap_or_default());
        assert!(
            aside.len() == 1
                && !path.exists()
                && lines.len() == 1
                && lines[0].starts_with(&opens)
                && lines[0].ends_with(&ends),
            "a file {case} isn't moved aside, or the line doesn't say where it lies: \
             {aside:?}, {lines:?}"
        );
        read.laid(chosen(0));
        let kept = |file: &Path| fs::read_to_string(file).unwrap_or_default();
        assert!(
            kept(&aside[0]) == text && kept(&path).contains("SKIFF"),
            "the file moved aside isn't as it was, or no record is kept after it"
        );
    }
}

/// A file that can't be read and can't be moved aside lies where it
/// was, and nothing is written over it: the line says so, and the
/// records are kept as where their file can't be written.
#[test]
fn a_file_that_cant_be_moved_aside_is_written_over_by_nothing() {
    let path = scratch("unmoved").with_file_name(FILE);
    let text = "{\"answers\": [";
    fs::write(&path, text).expect("the file written");
    let folder = path.parent().expect("the file's folder").to_owned();
    let mode = |mode| fs::set_permissions(&folder, fs::Permissions::from_mode(mode));
    mode(0o555).expect("the folder is made read-only");
    let (read, lines) = Ungiven::kept_at(&path);
    mode(0o755).expect("the folder is made writable again");
    assert!(
        lines.len() == 1
            && lines[0].ends_with("), so it lies where it was and nothing is written over it"),
        "a file that can't be moved aside isn't said so: {lines:?}"
    );
    read.laid(chosen(0));
    let cleared = read.cleared(&[chosen(0).key()]);
    assert_eq!(
        (
            fs::read_to_string(&path).unwrap_or_default(),
            cleared.is_err(),
            read.records().len()
        ),
        (text.to_owned(), true, 1),
        "a file that couldn't be moved aside was written over, or a clearing was taken \
         that no file keeps, as (the file, whether the clearing failed, how many stand)"
    );
}
