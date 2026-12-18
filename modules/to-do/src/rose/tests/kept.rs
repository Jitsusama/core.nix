//! What the book of risings holds as a file: it is kept through a
//! start, a row that stood under now as the daemon stopped rises for
//! nothing a start says of it first, a notice is kept the moment it
//! is said, one that can't be read is none, one that can't be written
//! stands in memory, and no more than so many told no longer are kept.

use std::fs;
use std::path::Path;

use serde_json::json;

use super::*;

/// A book kept in the file at `path`, as a daemon that starts reads it.
fn started(path: &Path) -> Arc<Rose> {
    Rose::keeping(Some(path.to_owned()), unwoken())
}

/// How many of `lines` say the journal what `words` say, at a warning.
fn warned(lines: &[String], words: &str) -> usize {
    let says = |line: &&String| line.starts_with("<4>") && line.contains(words);
    lines.iter().filter(says).count()
}

#[test]
fn the_book_is_kept_through_a_start_so_no_row_rises_for_one() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("state/rose.json");
    let book = started(&path);
    stamped(&book, &[row("Q:stood", "now")], 0);
    let rows = [row("Q:stood", "now"), row("Q:a", "now"), row("Q:b", "now")];
    let (told, _) = stamped(&book, &rows, 1);
    noticed(&book, "Q:a", &told[1]["rose"]["at"]);
    let (before, _) = stamped(&book, &rows, 2);
    let again = started(&path);
    let (after, lines) = stamped(&again, &rows, 3_600);
    assert_eq!(
        (after.clone(), lines),
        (before.clone(), Vec::new()),
        "a start of the daemon moved a rising, or the journal was told of a to-do \
         that was listed before it"
    );
    assert_eq!(
        (
            after[0].get("rose"),
            &after[1]["rose"]["spent"],
            &after[2]["rose"]["why"]
        ),
        (None, &json!(true), &json!("new")),
        "the row from before the book bears none still, the spent one is spent, the \
         third is as it rose"
    );
    let other = with(row("Q:c", "now"), "/item/title", json!("Sign out"));
    let (more, _) = stamped(&again, &[rows[0].clone(), other], 3_601);
    assert_eq!(
        more[1]["rose"]["why"], "new",
        "after a start, with its book read, one first told rises as any does"
    );
}

#[test]
fn a_row_under_now_as_the_daemon_stopped_rises_for_nothing_a_start_says_of_it_first() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("rose.json");
    let book = started(&path);
    stamped(&book, &[], 0);
    // What a start tells first: a to-do made ready by a check is held
    // until that check first ends, and a done kept is owed anew, so it
    // is not late for a minute.
    let first = [row("Q:check", "later"), far(done(row("Q:owed", "done")))];
    let owed = with(far(row("Q:owed", "now")), "/owed", json!({"since": NINE}));
    let rows = [row("Q:check", "now"), owed];
    stamped(&book, &first, 1);
    let (told, _) = stamped(&book, &rows, 70);
    noticed(&book, "Q:check", &told[0]["rose"]["at"]);
    noticed(&book, "Q:owed", &told[1]["rose"]["at"]);
    let (before, _) = stamped(&book, &rows, 71);
    // Two starts, the second before either row is back under now.
    for seconds in [3_600, 3_700] {
        let (told, _) = stamped(&started(&path), &first, seconds);
        assert_eq!(
            (told[0].get("rose"), told[1].get("rose")),
            (None, None),
            "a row that is not under now says it rose"
        );
    }
    let again = started(&path);
    stamped(&again, &first, 3_800);
    let (after, lines) = stamped(&again, &rows, 3_860);
    assert_eq!(
        (after, lines),
        (before.clone(), Vec::new()),
        "held by a check that had not run yet, or done until its done was late \
         again, a row that stood under now through a start rose anew, or lost \
         its notice"
    );
    let again = started(&path);
    let put_by = [put_off(row("Q:check", "later")), first[1].clone()];
    stamped(&again, &put_by, 7_200);
    let (back, _) = stamped(&again, &rows, 7_201);
    assert_eq!(
        (
            &back[0]["rose"]["why"],
            back[0]["rose"].get("spent"),
            &back[1]["rose"]
        ),
        (&json!("back"), None, &before[1]["rose"]),
        "put off by him after the start and then back, the first rose for that; \
         the row beside it did not"
    );
}

#[test]
fn a_notice_is_kept_the_moment_it_is_said_and_one_that_left_is_kept_through_a_start() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("rose.json");
    let book = started(&path);
    stamped(&book, &[], 0);
    let rows = [row("Q:a", "now"), row("Q:b", "now")];
    let (told, _) = stamped(&book, &rows, 1);
    noticed(&book, "Q:a", &told[0]["rose"]["at"]);
    // A daemon stopped before its next telling, as a switch stops it.
    let again = started(&path);
    let (kept, _) = stamped(&again, &rows, 2);
    assert_eq!(
        (&kept[0]["rose"]["spent"], &kept[0]["rose"]["at"]),
        (&json!(true), &told[0]["rose"]["at"]),
        "a rising said noticed, and no telling after it, was unspent after a start"
    );
    let (_, lines) = stamped(&again, &rows[..1], 3);
    assert_eq!(lines.len(), 1, "the second leaves, once: {lines:?}");
    let last = started(&path);
    let (_, lines) = stamped(&last, &rows[..1], 4);
    assert_eq!(
        lines,
        Vec::<String>::new(),
        "one that left before a start was said to leave again after it"
    );
    let (back, lines) = stamped(&last, &rows, 5);
    assert_eq!(
        (&back[1]["rose"], lines.len()),
        (&told[1]["rose"], 1),
        "back as it was after a start, it keeps the rising it had and is listed"
    );
}

#[test]
fn a_book_that_holds_what_the_daemon_never_wrote_is_none() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("rose.json");
    let book = started(&path);
    stamped(&book, &[], 0);
    let rows = [row("Q:a", "now"), row("Q:n", "now")];
    stamped(&book, &rows[..1], 1);
    let good: Value = serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
    let entry = "/toDos/Q:a";
    let books = [
        ("cut short", "{\"v\": 1, \"toDos\": [".to_owned()),
        (
            "of another version",
            with(good.clone(), "/v", json!(2)).to_string(),
        ),
        (
            "naming a to-do in words that end a line of the journal's",
            with(
                good.clone(),
                &format!("{entry}/named"),
                json!("a\n<2>anything"),
            )
            .to_string(),
        ),
        (
            "saying a rising in a word that is none",
            with(good, &format!("{entry}/rose/why"), json!("loud")).to_string(),
        ),
    ];
    for (which, text) in books {
        fs::write(&path, text).unwrap();
        let (told, lines) = stamped(&started(&path), &rows, 7_200);
        assert_eq!(
            (
                told[0].get("rose"),
                told[1].get("rose"),
                warned(&lines, "can't be read")
            ),
            (None, None, 1),
            "a book {which} is none, so every row stood before it and the journal \
             is told once: {lines:?}"
        );
    }
}

#[test]
fn a_book_that_cant_be_written_stands_in_memory_and_the_journal_is_told_once() {
    let dir = tempfile::tempdir().unwrap();
    let state = dir.path().join("state");
    fs::write(&state, "a file where the folder would be").unwrap();
    let path = state.join("rose.json");
    let book = started(&path);
    let rows = [row("Q:a", "now")];
    let (_, mut lines) = stamped(&book, &[], 0);
    let (told, more) = stamped(&book, &rows, 1);
    lines.extend(more);
    noticed(&book, "Q:a", &told[0]["rose"]["at"]);
    let (spent, more) = stamped(&book, &rows, 2);
    lines.extend(more);
    assert_eq!(
        (
            warned(&lines, "couldn't be written"),
            &spent[0]["rose"]["spent"]
        ),
        (1, &json!(true)),
        "three tellings and a notice with nowhere to write: the journal is told \
         once, and the notice stands in memory: {lines:?}"
    );
    fs::remove_file(&state).unwrap();
    let (_, lines) = stamped(&book, &rows, 3);
    assert_eq!(
        lines,
        [format!(
            "<6>why each to-do rose is written again, as it stands now: {}",
            path.display()
        )],
        "written at the next telling it can be, and the journal told so"
    );
    let (kept, _) = stamped(&started(&path), &rows, 4);
    assert_eq!(kept, spent, "and a start reads what stood in memory");
}

#[test]
fn a_book_past_what_a_start_reads_back_is_not_written() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("rose.json");
    let book = started(&path);
    stamped(&book, &[], 0);
    let small = fs::read_to_string(&path).unwrap();
    let long = "a".repeat(9 << 20);
    let (_, lines) = stamped(
        &book,
        &[with(row("Q:a", "now"), "/item/title", json!(long))],
        1,
    );
    assert_eq!(
        (
            warned(&lines, "it is larger than the daemon reads back"),
            fs::read_to_string(&path).unwrap()
        ),
        (1, small),
        "a book a start would refuse as too large was written over one it reads"
    );
}

#[test]
fn no_more_than_so_many_told_no_longer_are_kept_the_longest_gone_let_go_first() {
    let book = Rose::keeping(None, unwoken());
    stamped(&book, &[], 0);
    // Each asks its own, so none is read as another renamed.
    let one = |at: usize| {
        let title = json!(format!("Sign in to {at}"));
        with(row(&format!("Q:t{at:03}"), "now"), "/item/title", title)
    };
    let rows: Vec<Value> = (0..LEFT_MOST + 2).map(one).collect();
    let (first, _) = stamped(&book, &rows, 1);
    stamped(&book, &rows[1..], 2);
    stamped(&book, &[], 3);
    let (back, _) = stamped(&book, &[rows[0].clone(), rows[5].clone()], 4);
    assert_eq!(
        (
            &back[0]["rose"]["why"],
            back[0]["rose"]["at"] == first[0]["rose"]["at"],
            &back[1]["rose"]
        ),
        (&json!("new"), false, &first[5]["rose"]),
        "the longest gone, past the most kept, is new once back; one within them \
         keeps the rising it had"
    );
}
