//! The cases of the pieces: which landings in a row are one, where a
//! run of them ends, and how each is said.

use super::super::tests::{HOUR, TEN, landing, unsaid};
use super::*;

/// What is known where each of `moved` names a change and the files
/// its merge moved.
fn moving(moved: &[(&str, &[&str])]) -> Known {
    Known {
        moved: moved
            .iter()
            .map(|(change, files)| {
                let files = files.iter().map(|file| (*file).to_owned()).collect();
                ((*change).to_owned(), files)
            })
            .collect(),
        ..Known::default()
    }
}

/// How many landings each piece of the one run in `rows` holds, newest
/// first.
fn held(rows: &[Row]) -> Vec<usize> {
    let [row] = rows else {
        panic!("{} runs where one was looked for", rows.len());
    };
    row.pieces.iter().map(|piece| piece.changes.len()).collect()
}

#[test]
fn landings_in_a_row_that_moved_a_file_in_common_are_one_piece() {
    let landed = [
        landing(0, "WRITER1", "core.nix#1", None),
        landing(1, "WRITER1", "core.nix#2", None),
        landing(2, "WRITER1", "core.nix#3", None),
        landing(3, "WRITER1", "core.nix#4", None),
    ];
    let known = moving(&[
        ("core.nix#1", &["modules/a/a.py", "modules/a/tests/a.sh"]),
        ("core.nix#2", &["modules/a/a.py"]),
        ("core.nix#3", &["modules/b/b.rs"]),
        ("core.nix#4", &["modules/b/b.rs", "modules/c/c.rs"]),
    ]);
    assert_eq!(
        held(&rows(&landed, &known)),
        [2, 2],
        "four landings in two places weren't two pieces"
    );
    assert_eq!(
        held(&rows(&landed, &Known::default())),
        [1, 1, 1, 1],
        "landings whose merges aren't known were folded together"
    );
}

#[test]
fn his_rules_line_counts_a_sessions_pieces_and_not_its_landings() {
    // Three by one session, with another's two between them.
    let landed = [
        landing(0, "WRITER1", "core.nix#1", None),
        landing(1, "OTHER01", "core.nix#2", None),
        landing(2, "WRITER1", "core.nix#3", None),
        landing(3, "OTHER01", "world#4", None),
        landing(4, "WRITER1", "core.nix#5", None),
    ];
    let line = |known: &Known| {
        let m = super::super::in_a_row(&landed, known, (TEN + HOUR) / 1000, "OWNER");
        (m.now, m.past().is_some(), m.behind)
    };
    let three = "3 pieces in a row by WRITER1: 1 landing 56 min ago (core.nix#5); 1 landing 58 \
                 min ago (core.nix#3); 1 landing 60 min ago (core.nix#1)";
    assert_eq!(
        line(&Known::default()),
        (3.0, true, vec![three.to_owned()]),
        "with nothing known of the merges a third landing wasn't a third piece, past his \
         rule, with each piece's landings and age on its line"
    );
    let apart = moving(&[
        ("core.nix#1", &["a.rs"]),
        ("core.nix#3", &["b.rs"]),
        ("core.nix#5", &["a.rs"]),
    ]);
    assert_eq!(
        line(&apart).0,
        3.0,
        "two landings that moved one file, with one elsewhere between, were one piece"
    );
    let one = moving(&[
        ("core.nix#1", &["a.rs"]),
        ("core.nix#3", &["a.rs"]),
        ("core.nix#5", &["a.rs"]),
    ]);
    assert_eq!(
        line(&one),
        (2.0, false, Vec::new()),
        "three landings to one place, another session's between them, weren't one piece, \
         so the longest run wasn't the other session's two, within his rule"
    );
}

#[test]
fn a_file_unlike_changes_share_makes_no_piece() {
    for file in [
        "modules/a/checks.nix",
        "AGENTS.md",
        "modules/a/README.md",
        "flake.nix",
        "flake.lock",
        "modules/a/Cargo.lock",
        "docs/glossary.md",
        "harness/docs/a-guide.md",
        "check-descriptions/a-holds.nix",
        "modules/a/check-descriptions/a-holds.nix",
        "harness/pnpm-lock.yaml",
        "harness/package.json",
        "modules/a/Cargo.toml",
    ] {
        let landed = [
            landing(0, "WRITER1", "core.nix#1", None),
            landing(1, "WRITER1", "core.nix#2", None),
        ];
        let known = moving(&[
            ("core.nix#1", &[file, "modules/a/a.rs"]),
            ("core.nix#2", &[file, "modules/b/b.rs"]),
        ]);
        assert_eq!(
            held(&rows(&landed, &known)),
            [1, 1],
            "two changes were one piece by {file} alone"
        );
    }
}

#[test]
fn a_piece_is_told_by_the_landing_before_it_and_not_by_one_further_back() {
    // The third moved what the first did, with another's between.
    let landed = [
        landing(0, "WRITER1", "core.nix#1", None),
        landing(1, "WRITER1", "core.nix#2", None),
        landing(2, "WRITER1", "core.nix#3", None),
    ];
    let known = moving(&[
        ("core.nix#1", &["a.rs"]),
        ("core.nix#2", &["b.rs"]),
        ("core.nix#3", &["a.rs"]),
    ]);
    assert_eq!(
        held(&rows(&landed, &known)),
        [1, 1, 1],
        "a landing joined one it didn't land straight after"
    );
}

#[test]
fn a_landing_that_gave_him_something_is_a_piece_alone_and_ends_the_run() {
    let known = moving(&[
        ("core.nix#1", &["page.qml"]),
        ("core.nix#2", &["page.qml"]),
        ("core.nix#3", &["page.qml"]),
    ]);
    // A page landed with words, then two mends of it that say nothing:
    // the mends are one piece in a row, and not the page's.
    let mended = [
        landing(0, "WRITER1", "core.nix#1", Some("a new page")),
        landing(1, "WRITER1", "core.nix#2", None),
        landing(2, "WRITER1", "core.nix#3", None),
    ];
    assert_eq!(
        held(&rows(&mended, &known)),
        [2],
        "mends after a page he was given joined the page, so one page said once \
         cleared them, or weren't one piece together"
    );
    assert_eq!(
        held(&rows(&mended, &Known::default())),
        [1, 1],
        "mends not known to be of one place weren't a piece each"
    );
    // Two quiet landings to the page, then the page said: none in a row.
    let given = [
        landing(0, "WRITER1", "core.nix#1", None),
        landing(1, "WRITER1", "core.nix#2", None),
        landing(2, "WRITER1", "core.nix#3", Some("a new page")),
    ];
    assert!(
        rows(&given, &known).is_empty(),
        "a session whose newest landing gave him something had a run"
    );
}

#[test]
fn a_piece_holds_only_so_many_landings_and_the_next_begins_another() {
    let changes: Vec<String> = (1..=31).map(|n| format!("core.nix#{n}")).collect();
    let landed: Vec<Landing> = changes
        .iter()
        .zip(0..)
        .map(|(change, minutes)| landing(minutes, "WRITER1", change, None))
        .collect();
    let moved: Vec<(&str, &[&str])> = changes
        .iter()
        .map(|change| (change.as_str(), &["a.rs"][..]))
        .collect();
    let rows = rows(&landed, &moving(&moved));
    assert_eq!(
        held(&rows),
        [PIECE_HOLDS, PIECE_HOLDS, 1],
        "a session that never left one file was counted once however much it landed"
    );
    assert_eq!(
        (
            rows[0].pieces[0].changes[0].as_str(),
            rows[0].pieces[2].changes[0].as_str()
        ),
        ("core.nix#31", "core.nix#1"),
        "the pieces weren't filled from the newest landing back"
    );
}

#[test]
fn a_landing_that_didnt_say_is_in_no_piece_and_parts_none() {
    let landed = [
        landing(0, "WRITER1", "core.nix#1", None),
        unsaid(1, "WRITER1", "core.nix#2"),
        landing(2, "WRITER1", "core.nix#3", None),
    ];
    let known = moving(&[
        ("core.nix#1", &["a.rs"]),
        ("core.nix#2", &["z.rs"]),
        ("core.nix#3", &["a.rs"]),
    ]);
    let rows = rows(&landed, &known);
    assert_eq!(
        held(&rows),
        [2],
        "a landing that didn't say parted the two around it"
    );
    assert_eq!(
        rows[0].pieces[0].changes,
        ["core.nix#3", "core.nix#1"],
        "a landing that didn't say was put in a piece"
    );
}

/// What is known of one piece of two changes, each reached at so many
/// hours after ten where it has, with a look of `by`'s that he opened
/// `opened` hours after ten.
fn reached(first: Option<i64>, second: Option<i64>, by: &str, opened: i64) -> Known {
    let at = |hours: i64| TEN / 1000 + hours * 3600;
    let mut known = moving(&[("core.nix#1", &["a.rs"]), ("core.nix#2", &["a.rs"])]);
    known.reached = [("core.nix#1", first), ("core.nix#2", second)]
        .into_iter()
        .filter_map(|(change, hours)| Some((change.to_owned(), at(hours?))))
        .collect();
    known.opened = vec![Opened {
        by: by.to_owned(),
        at: at(opened),
    }];
    known
}

#[test]
fn a_piece_on_his_machine_is_seen_once_he_opens_a_look_of_its_sessions() {
    let landed = [
        landing(0, "WRITER1", "core.nix#1", None),
        landing(1, "WRITER1", "core.nix#2", None),
    ];
    let seen = |known: &Known| rows(&landed, known).is_empty();
    assert!(
        seen(&reached(Some(2), Some(3), "WRITER1", 3)),
        "a piece all on his machine, with a look opened then, wasn't seen"
    );
    assert!(
        !seen(&reached(Some(2), Some(3), "WRITER1", 2)),
        "a look opened before the piece's last landing reached him saw it"
    );
    assert!(
        !seen(&reached(Some(2), None, "WRITER1", 9)),
        "a piece not all on his machine was seen"
    );
    assert!(
        !seen(&reached(Some(2), Some(3), "OTHER01", 4)),
        "another session's look saw the piece"
    );
    let mut unopened = reached(Some(2), Some(3), "WRITER1", 4);
    unopened.opened.clear();
    assert!(!seen(&unopened), "a piece was seen with no look opened");
}

#[test]
fn a_piece_seen_ends_the_run_and_the_pieces_after_it_still_count() {
    let landed = [
        landing(0, "WRITER1", "core.nix#1", None),
        landing(1, "WRITER1", "core.nix#2", None),
        landing(60, "WRITER1", "core.nix#3", None),
        landing(61, "WRITER1", "core.nix#4", None),
    ];
    let mut known = reached(Some(2), Some(3), "WRITER1", 4);
    known
        .moved
        .extend(moving(&[("core.nix#3", &["b.rs"]), ("core.nix#4", &["c.rs"])]).moved);
    assert_eq!(
        held(&rows(&landed, &known)),
        [1, 1],
        "a piece he saw didn't end the run, or took the newer pieces with it"
    );
}

#[test]
fn the_longest_run_comes_first_and_each_session_has_its_own() {
    let landed = [
        landing(0, "WRITER1", "core.nix#1", None),
        landing(1, "OTHER01", "core.nix#2", None),
        landing(2, "WRITER1", "core.nix#3", None),
        landing(3, "OTHER01", "core.nix#4", Some("a page")),
        landing(4, "THIRD01", "world#5", None),
    ];
    let rows = rows(&landed, &Known::default());
    let by: Vec<(&str, usize)> = rows
        .iter()
        .map(|row| (row.by.as_str(), row.pieces.len()))
        .collect();
    assert_eq!(
        by,
        [("WRITER1", 2), ("THIRD01", 1)],
        "the runs weren't each session's own, the longest first, with none for a \
         session whose newest piece gave him something"
    );
}

#[test]
fn a_run_is_said_with_each_pieces_landings_and_when_it_began() {
    let landed = [
        landing(0, "WRITER1", "core.nix#1", None),
        landing(60, "WRITER1", "core.nix#2", None),
        landing(120, "WRITER1", "core.nix#3", None),
        landing(180, "WRITER1", "core.nix#4", None),
        landing(240, "WRITER1", "world#5", None),
        landing(300, "WRITER1", "core.nix#6", None),
        landing(301, "WRITER1", "core.nix#7", None),
        landing(302, "WRITER1", "core.nix#8", None),
    ];
    let known = moving(&[
        ("core.nix#1", &["a.rs"]),
        ("core.nix#2", &["a.rs"]),
        ("core.nix#3", &["a.rs"]),
        ("core.nix#4", &["b.rs"]),
    ]);
    let now = (TEN + 7 * HOUR) / 1000;
    let rows = rows(&landed, &known);
    assert_eq!(
        rows[0].line(now),
        "6 pieces in a row by WRITER1: 1 landing 118 min ago (core.nix#8); 1 landing 119 min \
         ago (core.nix#7); 1 landing 2 h ago (core.nix#6) and 3 more pieces",
        "a long run didn't name its newest three pieces and count the rest"
    );
    let oldest = Row {
        by: "WRITER1".to_owned(),
        pieces: rows[0].pieces[4..].to_vec(),
    };
    assert_eq!(
        oldest.line(now),
        "2 pieces in a row by WRITER1: 1 landing 4 h ago (core.nix#4); 3 landings begun 7 h \
         ago (core.nix#3, core.nix#2 and 1 more)",
        "a piece of three wasn't said with its landings, when it began and its newest two"
    );
    let one = Row {
        by: "WRITER1".to_owned(),
        pieces: rows[0].pieces[..1].to_vec(),
    };
    assert!(
        one.line(now).starts_with("1 piece in a row by WRITER1: "),
        "a run of one wasn't said as one piece"
    );
    let four = Row {
        by: "WRITER1".to_owned(),
        pieces: rows[0].pieces[..4].to_vec(),
    };
    assert!(
        four.line(now).ends_with(" and 1 more piece"),
        "one piece past those named wasn't counted as one"
    );
}
