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
        "home-modules.nix",
        "nixos-modules.nix",
        "darwin-modules.nix",
        "lib-outputs.nix",
        "flake.lock",
        "modules/a/Cargo.lock",
        "docs/glossary.md",
        "harness/docs/a-guide.md",
        "check-descriptions/a-holds.nix",
        "modules/a/check-descriptions/a-holds.nix",
        "harness/pnpm-lock.yaml",
        "harness/package.json",
        "modules/a/Cargo.toml",
        "modules/cadence/good.md",
    ] {
        assert_eq!(
            by_one(file),
            [1, 1],
            "two changes were one piece by {file} alone"
        );
    }
    // Named like one of them, and a file of one place all the same.
    for file in [
        "modules/a/docs.rs",
        "modules/a/mydocs/a.rs",
        "modules/a/lock.rs",
        "modules/a/a.locked",
        "modules/a/my-flake.nix",
        "modules/a/Cargo.toml.rs",
        "modules/a/good.md.rs",
    ] {
        assert_eq!(
            by_one(file),
            [2],
            "{file} was read as a file unlike changes share, by a part of its name"
        );
    }
}

/// How the landings of two changes in a row are held, where their
/// merges moved `file` and nothing else in common.
fn by_one(file: &str) -> Vec<usize> {
    let landed = [
        landing(0, "WRITER1", "core.nix#1", None),
        landing(1, "WRITER1", "core.nix#2", None),
    ];
    let known = moving(&[
        ("core.nix#1", &[file, "modules/a/a.rs"]),
        ("core.nix#2", &[file, "modules/b/b.rs"]),
    ]);
    held(&rows(&landed, &known))
}

#[test]
fn a_piece_is_told_by_the_landing_before_it_and_not_by_one_further_back() {
    // The third moved what the first did, with the session's own second,
    // which moved another file, between them.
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
    // Each of four shares a file with the one before, the first and the
    // last none: heads that each mend what the last one left.
    let landed = [
        landed[0].clone(),
        landed[1].clone(),
        landed[2].clone(),
        landing(3, "WRITER1", "core.nix#4", None),
    ];
    let chain = moving(&[
        ("core.nix#1", &["a.rs"]),
        ("core.nix#2", &["a.rs", "b.rs"]),
        ("core.nix#3", &["b.rs", "c.rs"]),
        ("core.nix#4", &["c.rs"]),
    ]);
    assert_eq!(
        held(&rows(&landed, &chain)),
        [4],
        "a chain of landings, each sharing a file with the one before, wasn't one piece"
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

/// `known`, with each of `reached` a change and how many hours after
/// ten it reached his machine, and a look of `by`'s that he opened
/// `opened` hours after ten.
fn looked(mut known: Known, reached: &[(&str, i64)], by: &str, opened: i64) -> Known {
    let at = |hours: i64| TEN / 1000 + hours * 3600;
    known.reached = reached
        .iter()
        .map(|(change, hours)| ((*change).to_owned(), at(*hours)))
        .collect();
    known.opened = vec![Opened {
        by: by.to_owned(),
        at: at(opened),
        look: "a".to_owned(),
        state: "opened".to_owned(),
        field: "openedAt",
    }];
    known
}

/// What is known of two changes to one file, each reached at so many
/// hours after ten where it has, with a look as [`looked`] makes it.
fn reached(first: Option<i64>, second: Option<i64>, by: &str, opened: i64) -> Known {
    let reached: Vec<(&str, i64)> = [("core.nix#1", first), ("core.nix#2", second)]
        .into_iter()
        .filter_map(|(change, hours)| Some((change, hours?)))
        .collect();
    let known = moving(&[("core.nix#1", &["a.rs"]), ("core.nix#2", &["a.rs"])]);
    looked(known, &reached, by, opened)
}

#[test]
fn a_landing_on_his_machine_is_seen_once_he_opens_a_look_of_its_sessions() {
    let landed = [
        landing(0, "WRITER1", "core.nix#1", None),
        landing(1, "WRITER1", "core.nix#2", None),
    ];
    // How many landings each piece of the session's run holds, if any.
    let run = |known: &Known| -> Vec<usize> {
        let rows = rows(&landed, known);
        if rows.is_empty() {
            Vec::new()
        } else {
            held(&rows)
        }
    };
    assert_eq!(
        run(&reached(Some(2), Some(3), "WRITER1", 3)),
        [0; 0],
        "the newest landing, on his machine with a look opened then, wasn't seen"
    );
    assert_eq!(
        run(&reached(Some(2), Some(3), "WRITER1", 2)),
        [1],
        "a look opened before the newest landing reached him saw it, or the older one \
         it did see was still in the run"
    );
    assert_eq!(
        run(&reached(Some(2), None, "WRITER1", 9)),
        [1],
        "a landing not on his machine was seen, or the one before it, seen, was still \
         in the run"
    );
    assert_eq!(
        run(&reached(Some(2), Some(3), "OTHER01", 4)),
        [2],
        "another session's look saw a landing"
    );
    let mut unopened = reached(Some(2), Some(3), "WRITER1", 4);
    unopened.opened.clear();
    assert_eq!(
        run(&unopened),
        [2],
        "a landing was seen with no look opened"
    );
}

#[test]
fn a_seen_landing_is_given_by_the_look_the_launcher_dated_and_said_as_its_file_dates_it() {
    let landed = [
        landing(0, "WRITER1", "core.nix#1", None),
        landing(1, "WRITER1", "core.nix#2", None),
    ];
    // The newest reached him three hours after ten, and a session's
    // clock stamped a look of its session's opened an hour on.
    let known = reached(Some(2), Some(3), "WRITER1", 4);
    let at = |hours: i64| TEN / 1000 + hours * 3600;
    // One the launcher dated is said as marked so, the file's word,
    // and neither as a key of his nor as the launcher's own writing:
    // the launcher dates a walk's Open as it does his press, and a
    // session can write the file. One that only shows, which a
    // session resolved as seen, holds no stamp of its opening
    // and is said by the resolving its time is; one he answered is
    // said by the stamp of its opening, as one that stands opened is.
    let said = |state: &str, field: &'static str| {
        let mut dated = ended_seen(&landed, &known)[0].clone();
        dated.look.state = state.to_owned();
        dated.look.field = field;
        let line = dated.journal();
        let from = line.find("the look a ").unwrap_or_default();
        line[from..].to_owned()
    };
    assert_eq!(
        [
            said("opened", "resolvedAt"),
            said("resolved", "resolvedAt"),
            said("resolved", "openedAt"),
        ],
        [
            format!(
                "the look a (opened, by its resolvedAt) was marked as opened in the \
                 launcher after, at {}, each in seconds",
                at(4)
            ),
            format!(
                "the look a (resolved, by its resolvedAt) was resolved as seen after, at \
                 {} by a session, a time that follows its opening and can run late, \
                 each in seconds",
                at(4)
            ),
            format!(
                "the look a (resolved, by its openedAt) was stamped as opened after, at \
                 {}, by a session's clock, which can run late, each in seconds",
                at(4)
            ),
        ],
        "the hour's journal didn't say a look as its file dates it, in the words \
         `cadence landed` says it: marked opened in the launcher, resolved as seen by a \
         session, which is no stamp of its opening, or stamped as opened by one's clock"
    );
    // Of two looks opened after it reached him, the one the launcher
    // dated is the one given, though a session's clock stamped the
    // other earlier: a clock's stamp is said only where nothing surer
    // shows the landing.
    let mut both = known.clone();
    both.opened.push(Opened {
        at: at(5),
        look: "b".to_owned(),
        field: "resolvedAt",
        ..known.opened[0].clone()
    });
    let surer = |known: &Known| {
        let seen = ended_seen(&landed, known);
        let look = seen.first().map(|seen| &seen.look);
        look.map(|look| (look.look.clone(), look.in_launcher()))
    };
    assert_eq!(
        [surer(&known), surer(&both)],
        [Some(("a".to_owned(), false)), Some(("b".to_owned(), true))],
        "a landing shown by a look the launcher dated was given by an earlier one a \
         session's clock stamped, or one with no such look wasn't given by the first"
    );
    // One the launcher dated before the newest landing reached him
    // shows nothing of it, so the clock-stamped look after it is still
    // the one. It was dated as the older landing reached him, and that
    // one it shows.
    both.opened[1].at = at(2);
    let shown = |change: &str| {
        let look = both.seen_by("WRITER1", change);
        look.map(|look| look.look.as_str())
    };
    assert_eq!(
        [shown("core.nix#2"), shown("core.nix#1")],
        [Some("a"), Some("b")],
        "a look the launcher dated before a landing reached him was taken to show it, \
         or one dated as a landing reached him wasn't"
    );
}

#[test]
fn of_looks_alike_in_kind_the_earliest_is_the_one_given_and_of_those_the_first_by_id() {
    // A change that reached him two hours after ten, and three looks
    // of its session's opened after, of one kind, the latest listed
    // first and the two earliest dated alike.
    let known = reached(Some(2), None, "WRITER1", 5);
    let at = |hours: i64| TEN / 1000 + hours * 3600;
    let given = |field: &'static str| {
        let mut known = known.clone();
        known.opened[0].field = field;
        for (look, hours) in [("c", 4), ("b", 4)] {
            known.opened.push(Opened {
                at: at(hours),
                look: look.to_owned(),
                ..known.opened[0].clone()
            });
        }
        let look = known.seen_by("WRITER1", "core.nix#1");
        look.map(|look| look.look.clone())
    };
    assert_eq!(
        [given("resolvedAt"), given("openedAt")],
        [Some("b".to_owned()), Some("b".to_owned())],
        "of looks dated by one kind of time, the one given wasn't the earliest, or of \
         two dated alike it was whichever the folder listed first"
    );
}

#[test]
fn a_landing_seen_ends_the_run_and_no_mend_after_brings_back_what_it_cut_off() {
    // Two unlike landings, then a page in two, all quiet; then, hours
    // on, a mend of the page and a landing elsewhere. The page's two
    // reached him and he opened a look after: nothing else has.
    let landed = [
        landing(0, "WRITER1", "core.nix#1", None),
        landing(1, "WRITER1", "core.nix#2", None),
        landing(2, "WRITER1", "core.nix#3", None),
        landing(3, "WRITER1", "core.nix#4", None),
        landing(300, "WRITER1", "core.nix#5", None),
        landing(301, "WRITER1", "core.nix#6", None),
    ];
    let known = looked(
        moving(&[
            ("core.nix#1", &["r.rs"]),
            ("core.nix#2", &["q.rs"]),
            ("core.nix#3", &["page.qml"]),
            ("core.nix#4", &["page.qml"]),
            ("core.nix#5", &["page.qml"]),
            ("core.nix#6", &["b.rs"]),
        ]),
        &[("core.nix#3", 2), ("core.nix#4", 3)],
        "WRITER1",
        4,
    );
    assert!(
        rows(&landed[..4], &known).is_empty(),
        "a session whose newest landing he has seen had a run, of the unseen ones \
         before it"
    );
    let mended = rows(&landed[..5], &known);
    assert_eq!(
        (held(&mended), mended[0].pieces[0].changes.as_slice()),
        ([1].to_vec(), &["core.nix#5".to_owned()][..]),
        "a quiet mend of a page he has seen joined the page and made it unseen, or \
         brought back the landings the page had cut off"
    );
    assert_eq!(
        held(&rows(&landed, &known)),
        [1, 1],
        "the landings after one he has seen didn't each count"
    );
    let at = |hours: i64| TEN / 1000 + hours * 3600;
    let ended = ended_seen(&landed, &known);
    assert_eq!(
        ended,
        [Seen {
            change: "core.nix#4".to_owned(),
            by: "WRITER1".to_owned(),
            reached: at(3),
            look: known.opened[0].clone(),
        }],
        "the landing that ended the run by his having seen it wasn't given with when it \
         reached him and the look that saw it, or an older one he has seen was given too"
    );
    assert_eq!(
        ended[0].journal(),
        format!(
            "core.nix#4 by WRITER1 is read as seen, so that session's run is counted from \
             after it: it reached his machine at {} and the look a (opened, by its \
             openedAt) was stamped as opened after, at {}, by a session's clock, which can \
             run late, each in seconds",
            at(3),
            at(4)
        ),
        "the hour's journal didn't say a landing read as seen with each time as the \
         journals it was read from give it, or said a session's clock's time as his \
         opening it"
    );

    // A look's id is any session's to write, and the journal's line is
    // one line.
    let mut forged = ended[0].clone();
    forged.look.look = "b\ncadence: c".to_owned();
    assert!(
        forged.journal().contains("the look b?cadence??c (opened"),
        "the hour's journal said a look's id as its file gives it, not as one short \
         word of one line: {}",
        forged.journal()
    );
    // A page that said what it gave him, on his machine before the look.
    let mut worded = landed.to_vec();
    worded.push(landing(302, "WRITER1", "core.nix#7", Some("a page")));
    let mut paged = known.clone();
    paged.reached.insert("core.nix#7".to_owned(), at(3));
    assert!(
        ended_seen(&worded, &paged).is_empty() && ended_seen(&landed, &moving(&[])).is_empty(),
        "a landing he has seen was said to end a run that words ended, or that nothing did"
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
