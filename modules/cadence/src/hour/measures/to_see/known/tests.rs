//! The cases of what the machine knows of the landings: how core's
//! merges and his looks are read, from git itself and a look's file as
//! the harness writes one, what is asked of when a change reached him,
//! and what an unread source leaves unknown.

use std::fs;
use std::path::PathBuf;

use serde_json::json;

use super::super::tests::{TEN, landing, unsaid};
use super::*;
use crate::axes::landings::mirror::tests::{git, git_dated, look};

/// Ten, in seconds, and so many hours after it.
fn ten(hours: i64) -> i64 {
    TEN / 1000 + hours * 3600
}

/// A repository in `root` standing in for core's mirror: a first commit,
/// then three changes merged in turn as pull requests, each dated a
/// hundred seconds after the one before and the last a hundred before
/// now, so an older merge is told from a newer. The first is two
/// commits, one rewriting a file main held and one adding two, named
/// with a space and with a letter git would quote; the second rewrites
/// the same file and moves another; the third moves nothing. The hour's
/// own case reads it too.
pub(crate) fn mirror(root: &Path) -> PathBuf {
    let dir = root.join("core.git");
    let write = |file: &str, text: &str| {
        let at = dir.join(file);
        fs::create_dir_all(at.parent().expect("a folder")).expect("a folder made");
        fs::write(at, text).expect("a file written");
        git(&dir, &["add", file]);
    };
    let began = crate::now_ms() / 1000 - 400;
    let merge = |number: u32, change: &dyn Fn()| {
        let branch = format!("b{number}");
        let subject = format!("Merge pull request #{number} from J/{branch}");
        git(&dir, &["checkout", "-q", "-b", &branch, "main"]);
        change();
        git(&dir, &["checkout", "-q", "main"]);
        let merged = Some(began + 100 * i64::from(number));
        let merging = ["merge", "-q", "--no-ff", "-m", &subject, &branch];
        git_dated(&dir, merged, &merging);
    };
    fs::create_dir_all(&dir).expect("a repository folder");
    git(&dir, &["init", "-q", "-b", "main"]);
    write("x/a.rs", "as it was");
    write("old/name.rs", "a file to move");
    git_dated(&dir, Some(began), &["commit", "-q", "-m", "the first"]);
    merge(1, &|| {
        write("x/a.rs", "rewritten");
        git(&dir, &["commit", "-q", "-m", "one of its two"]);
        write("y/b c.rs", "added");
        write("y/é.rs", "added");
        git(&dir, &["commit", "-q", "-m", "the other"]);
    });
    merge(2, &|| {
        write("x/a.rs", "rewritten again");
        git(&dir, &["mv", "old/name.rs", "x/name.rs"]);
        git(&dir, &["commit", "-q", "-m", "moved"]);
    });
    merge(3, &|| {
        git(&dir, &["commit", "-q", "--allow-empty", "-m", "nothing"]);
    });
    dir
}

/// The files each change of `main` moved, by change.
fn moved(main: &Main) -> Vec<(&str, Vec<&str>)> {
    main.merged
        .iter()
        .map(|(change, merge)| {
            (
                change.as_str(),
                merge.files.iter().map(String::as_str).collect(),
            )
        })
        .collect()
}

#[test]
fn each_merge_of_cores_main_is_read_with_the_files_it_moved() {
    let root = tempfile::tempdir().expect("a scratch folder");
    let dir = mirror(root.path());
    let now = crate::now_ms() / 1000;
    let main = main_read(&dir, now).expect("the mirror read");
    assert_eq!(
        moved(&main),
        [
            ("core.nix#1", vec!["x/a.rs", "y/b c.rs", "y/é.rs"]),
            ("core.nix#2", vec!["old/name.rs", "x/a.rs", "x/name.rs"]),
            ("core.nix#3", vec![]),
        ],
        "a merge wasn't read with every file its branch moved against main, each by its \
         name as it is, or a file moved wasn't read at both its places"
    );
    assert_eq!(
        main.commits.len(),
        4,
        "main's commits weren't its first parents alone, newest first: {:?}",
        main.commits
    );
    let newest = git(&dir, &["rev-parse", "main"]);
    assert_eq!(
        (main.commits.first(), &main.merged["core.nix#3"].sha),
        (Some(&newest), &newest),
        "the newest merge wasn't first, or wasn't its change's"
    );
    let at: Vec<i64> = main.merged.values().map(|merge| merge.at).collect();
    assert!(
        at.iter().all(|at| (now - 3600..=now).contains(at))
            && at.windows(2).all(|two| two[1] - two[0] == 100),
        "a merge wasn't read with when it was made: {at:?}"
    );
    // Read from two days and an hour on, the merges are before the days read.
    assert_eq!(
        main_read(&dir, now + READ + SLACK + 120),
        Ok(Main::default()),
        "a merge from before the days the landings are read from was read"
    );
    let none = main_read(&root.path().join("none.git"), now);
    assert!(
        none.as_ref()
            .is_err_and(|why| why.contains("none.git weren't read, so each landing is a piece")),
        "a mirror that isn't there didn't say so with what that leaves unknown: {none:?}"
    );
}

/// A journalctl that must not be run.
fn never(_: &[&str]) -> Ended {
    panic!("a journal was read with nothing to ask of it")
}

#[test]
fn a_log_is_read_by_its_records_whatever_blank_lines_git_lays_between() {
    let (a, b, c, d) = (
        "a".repeat(40),
        "b".repeat(40),
        "c".repeat(40),
        "d".repeat(40),
    );
    let log = format!(
        "\u{1}{a} 400 Merge pull request #7 from J/b\n\nx/a.rs\nx/b.rs\n\n\u{1}{b} 300 A squash \
         (#8)\n\ny/c.rs\n\u{1}{c} 200 the first\n\nz\n\u{1}{d} 100 Merge pull request #7 from \
         J/older\n\nw\n\u{1}no commit's name 50 Merge pull request #9 from J/b\n\nv\n"
    );
    let main = main(&log);
    let files = |change: &str| -> Vec<&str> {
        main.merged[change]
            .files
            .iter()
            .map(String::as_str)
            .collect()
    };
    assert_eq!(
        main.commits,
        [a.clone(), b, c, d],
        "main's commits weren't every record that names one, in the log's order"
    );
    assert_eq!(
        main.merged.keys().collect::<Vec<_>>(),
        ["core.nix#7", "core.nix#8"],
        "a commit that merged no change was kept as one, or a record naming no commit was"
    );
    assert_eq!(
        (&main.merged["core.nix#7"].sha, main.merged["core.nix#7"].at),
        (&a, 400),
        "an older merge of a change won over its newest"
    );
    assert_eq!(
        (files("core.nix#7"), files("core.nix#8")),
        (vec!["x/a.rs", "x/b.rs"], vec!["y/c.rs"]),
        "a merge's files weren't its own, or a squash's subject named no change"
    );
}

#[test]
fn a_look_he_opened_himself_in_the_days_read_is_one_with_whose_it_was_and_when() {
    let at_ten = r#","openedAt":"2026-12-06T10:00:00.000Z""#;
    let stands = format!(r#","state":"opened"{at_ten}"#);
    let texts = [
        a_look("WRITER1", &stands),
        a_look("WRITER1", r#","state":"opened""#),
        a_look("OTHER01", &stands),
        a_look("WRITER1", r#","state":"opened","openedAt":"ten""#),
        a_look("WRITER1", &format!(r#"{stands},"openedBy":"word""#)),
        a_look("WRITER1", &format!(r#"{stands},"openedBy":"him""#)),
        a_look("WRITER1", &format!(r#"{stands},"openedBy":null"#)),
        a_look("WRITER1", &format!(r#"{stands},"openedBy":"""#)),
        a_look(
            "WRITER1",
            &format!(r#"{stands},"openedBy":{{"kind":"press"}}"#),
        ),
        a_look("OTHER01", &format!(r#"{stands},"openedBy":"him""#)),
        // Ones that would be none whoever they name: cleared, never
        // opened, and opened before the days read.
        a_look(
            "WRITER1",
            &format!(r#","state":"cleared"{at_ten},"openedBy":"him""#),
        ),
        a_look("WRITER1", r#","state":"waiting","openedBy":"him""#),
        a_look(
            "WRITER1",
            r#","state":"opened","openedAt":"2026-11-29T10:00:00.000Z","openedBy":"him""#,
        ),
        a_look("WRITER1", at_ten),
        r#"{"address":"WRITER1","state":"opened","openedAt":"2026-12-06T10:00:00Z"}"#.to_owned(),
        "not a look".to_owned(),
    ];
    let sessions = BTreeSet::from(["WRITER1"]);
    let one = vec![stood("WRITER1", ten(0), "openedAt")];
    let passed = |opener: Value| Passed {
        look: "a".to_owned(),
        by: "WRITER1".to_owned(),
        opener,
    };
    let over = vec![
        passed(json!("him")),
        passed(Value::Null),
        passed(json!("")),
        passed(json!({"kind": "press"})),
    ];
    assert_eq!(
        opened(&texts, &sessions, ten(1)),
        (one, over),
        "only the look he opened himself, of a session asked of, that stands opened \
         with a time that reads, an id and no word of who opened it, is one; or the \
         looks of that session passed over for an opener other than the word from \
         away, a null, an empty name and a record among them, weren't each given \
         with what its file holds as the opener, whole, or another session's was, \
         or one that was cleared, never opened or opened before the days read"
    );
    // A look's file is any session's to write, and its id is said in
    // the hour's journal.
    let forged = format!(
        r#"{{"id":"a\ncadence: b {}","address":"WRITER1"{stands}}}"#,
        "c".repeat(80)
    );
    let forged = &opened(&[forged], &sessions, ten(1)).0[0];
    assert_eq!(
        (forged.look.len(), forged.named()),
        (93, format!("a?cadence??b?{}...", "c".repeat(51))),
        "a look's id wasn't kept whole, or wasn't said as one short word of one line, \
         marked where it was cut"
    );
    let said = |letters: usize| {
        let look = "c".repeat(letters);
        let named = Opened {
            look,
            ..forged.clone()
        }
        .named();
        named.len()
    };
    assert_eq!(
        [said(64), said(65)],
        [64, 67],
        "an id said whole was marked as cut, or one a letter longer wasn't"
    );
    // His own and those naming an opener unknown, as each hour reads.
    let within = |now: i64| {
        let (opened, passed) = opened(&texts, &sessions, now);
        (opened.len(), passed.len())
    };
    assert_eq!(
        [
            within(ten(0)),
            within(ten(0) - 1),
            within(ten(0) + READ + SLACK),
            within(ten(0) + READ + SLACK + 1),
        ],
        [(1, 4), (0, 0), (1, 4), (0, 0)],
        "a look dated ahead of the hour was his, or one from before the days read was, \
         or one of either naming an opener unknown was counted as passed over"
    );
}

/// The look `a` of `by` that stands opened, read as opened at `at` by
/// its `field`.
fn stood(by: &str, at: i64, field: &'static str) -> Opened {
    Opened {
        by: by.to_owned(),
        at,
        look: "a".to_owned(),
        state: "opened".to_owned(),
        field,
    }
}

#[test]
fn a_look_that_stands_opened_is_read_by_the_launchers_time_where_it_wrote_one() {
    let dated = |at: &str| format!(r#","resolvedAt":"2026-12-06T{at}:00.000Z""#);
    let stamped = |at: &str| format!(r#","openedAt":"2026-12-06T{at}:00.000Z""#);
    let stands = |more: &str| {
        let more = format!(r#","state":"opened","how":"opened"{more}"#);
        a_look("WRITER1", &more)
    };
    let sessions = BTreeSet::from(["WRITER1"]);
    let read = |more: String| {
        let (opened, _) = opened(&[stands(&more)], &sessions, ten(3));
        let look = opened.into_iter().next()?;
        Some((look.field, look.at, look.in_launcher()))
    };
    assert_eq!(
        [
            // Opened in the launcher, and not yet stamped by a session.
            read(dated("10:00")),
            // The same, a session's clock having stamped it later.
            read(dated("10:00") + &stamped("11:00")),
            // Opened by a session, which stamps it and writes no
            // time of the launcher's.
            read(stamped("11:00")),
            read(stamped("10:00") + &dated("11:00")),
            read(dated("10:00") + &stamped("10:00")),
            read(dated("ten") + &stamped("11:00")),
        ],
        [
            Some(("resolvedAt", ten(0), true)),
            Some(("resolvedAt", ten(0), true)),
            Some(("openedAt", ten(1), false)),
            Some(("openedAt", ten(0), false)),
            Some(("resolvedAt", ten(0), true)),
            Some(("openedAt", ten(1), false)),
        ],
        "a look that stands opened wasn't read by the earlier of the launcher's time \
         and a session's stamp, by the launcher's where the two are one, or by the \
         one that reads where the other doesn't, or a look's file as the launcher \
         writes it wasn't said as dated by the launcher, or one a session stamped was"
    );
}

/// A look's file as the harness writes one, laid at nine by `address`,
/// with `more` of its fields, each led by a comma.
fn a_look(address: &str, more: &str) -> String {
    format!(
        r#"{{"v":1,"id":"a","at":"2026-12-06T09:00:00.000Z","session":"s",
            "address":"{address}"{more}}}"#
    )
}

#[test]
fn a_look_that_left_his_list_is_one_he_opened_only_where_his_opening_it_took_it_off() {
    let at_ten = r#","openedAt":"2026-12-06T10:00:00.000Z""#;
    let at_eleven = r#","resolvedAt":"2026-12-06T11:00:00.000Z""#;
    let left = |how: &str, more: &str| {
        let more = format!(r#","state":"resolved","how":"{how}"{more}{at_eleven}"#);
        a_look("WRITER1", &more)
    };
    let texts = [
        // One that only shows, opened in the launcher: resolved as seen
        // before the harness's clock stamps when it was opened.
        left("seen", ""),
        // One resolved as seen that does say when it was opened.
        left("seen", at_ten),
        // One whose word of when it was opened doesn't read as a time
        // is read as one that says none.
        left("seen", r#","openedAt":"ten""#),
        left("answered: Keep It", at_ten),
        // One answered from away, by a reader of his list elsewhere,
        // says no time he opened it; nor does one he answers before
        // the clock has stamped it.
        left("answered: Keep It", ""),
        left("seen", &format!(r#"{at_ten},"openedBy":"word""#)),
        left("merged", at_ten),
        left("taken back", ""),
        left("its session ended", at_ten),
        a_look(
            "WRITER1",
            &format!(r#","state":"cleared","how":"cleared by you"{at_ten}{at_eleven}"#),
        ),
        a_look(
            "WRITER1",
            &format!(r#","state":"expired"{at_ten}{at_eleven}"#),
        ),
        a_look("WRITER1", &format!(r#","state":"waiting"{at_ten}"#)),
    ];
    let sessions = BTreeSet::from(["WRITER1"]);
    let (opened, passed) = opened(&texts, &sessions, ten(2));
    let at: Vec<(&str, &str, i64)> = opened
        .iter()
        .map(|look| (look.state.as_str(), look.field, look.at))
        .collect();
    assert!(
        !opened.iter().any(Opened::in_launcher),
        "a look that left his list, whose time a session's clock wrote, was said as \
         dated by the launcher"
    );
    assert_eq!(
        (at.as_slice(), passed.len()),
        (
            &[
                ("resolved", "resolvedAt", ten(1)),
                ("resolved", "openedAt", ten(0)),
                ("resolved", "resolvedAt", ten(1)),
                ("resolved", "openedAt", ten(0)),
            ][..],
            0
        ),
        "a look resolved as seen wasn't read by when it was resolved, where it says no \
         time it was opened that reads, or one he answered \
         by when he opened it, or one that left his list another way, by word from away \
         or by an answer that says no time he opened it, was read as opened by him, or \
         one didn't say its state and the field its time is from, or a look opened by \
         word from away was counted as naming an opener unknown"
    );
}

/// A main of three merges at 100, 200 and 300 seconds, newest first:
/// the first to a module, the second to the harness, the third to both.
fn three() -> Main {
    let merge = |n: usize, files: &[&str]| {
        let merge = Merge {
            sha: n.to_string().repeat(40),
            at: 100 * i64::try_from(n).expect("a small number"),
            files: files.iter().map(|file| (*file).to_owned()).collect(),
        };
        (format!("core.nix#{n}"), merge)
    };
    let merged = BTreeMap::from([
        merge(1, &["modules/a/a.rs"]),
        merge(2, &["harness/lib/b.ts"]),
        merge(3, &["harness/lib/b.ts", "modules/a/a.rs"]),
    ]);
    Main {
        commits: (1..=3)
            .rev()
            .map(|n: usize| n.to_string().repeat(40))
            .collect(),
        merged,
    }
}

#[test]
fn when_a_change_reached_him_is_asked_only_of_a_session_with_a_look_he_opened() {
    let main = three();
    let landed = [
        landing(0, "OTHER01", "core.nix#1", None),
        landing(1, "WRITER1", "core.nix#2", None),
        landing(2, "WRITER1", "core.nix#3", None),
        landing(3, "WRITER1", "world#4", None),
        landing(4, "WRITER1", "core.nix#1", Some("a page")),
        unsaid(5, "WRITER1", "core.nix#1"),
    ];
    let by = |session: &str| {
        vec![Opened {
            by: session.to_owned(),
            at: ten(1),
            look: String::new(),
            state: String::new(),
            field: "",
        }]
    };
    let never = |_: i64| -> Reach { panic!("the machine was read with nothing to ask of it") };
    assert!(
        reached(&landed, &main, &[], never).is_empty()
            && reached(&landed, &main, &by("THIRD01"), never).is_empty()
            && reached(&landed[3..], &main, &by("WRITER1"), never).is_empty(),
        "something reached him with no look opened, or none of a session with a landing, \
         or of a change core's main doesn't hold or one that didn't give him nothing"
    );
    // An update built the newest at 5000; his install is at the second.
    let reach = |since: i64| {
        assert_eq!(
            since, 200,
            "the journals weren't read from the oldest merge asked of, which another \
             session's, older, isn't"
        );
        Reach {
            main: main.commits.clone(),
            updates: vec![look(5000, &main.commits[0])],
            moves: vec![look(6000, &main.commits[1][..8])],
        }
    };
    assert_eq!(
        reached(&landed, &main, &by("WRITER1"), reach),
        BTreeMap::from([("core.nix#2".to_owned(), 6000)]),
        "a quiet change of the session he looked at wasn't asked of by its merge and \
         its files, or another session's was, or one to the harness and a module \
         reached him with his install behind it"
    );
}

#[test]
fn a_change_on_his_machine_with_a_look_opened_after_is_read_through_as_seen() {
    let root = tempfile::tempdir().expect("a scratch folder");
    let dir = mirror(root.path());
    let built = git(&dir, &["rev-parse", "main~2"]);
    let merged: i64 = git(&dir, &["log", "-1", "--format=%ct", "main~2"])
        .parse()
        .expect("when the first change merged");
    let now = crate::now_ms() / 1000 + 1;
    let looks = root.path().join("pi/agentic-harness.pi/looks");
    fs::create_dir_all(&looks).expect("a folder of looks");
    let at = Timestamp::from_second(now - 1).expect("a time");
    let more = format!(r#","state":"opened","openedAt":"{at}""#);
    fs::write(looks.join("a.json"), a_look("WRITER1", &more)).expect("a look written");
    let landed = [
        landing(0, "WRITER1", "core.nix#1", None),
        landing(1, "WRITER1", "core.nix#2", None),
    ];
    let journalctl = updated(&built, merged);
    let read = read(root.path(), root.path(), now, &landed, journalctl);
    assert_eq!(
        (read.unread.as_slice(), read.seen.as_slice()),
        (
            &[] as &[String],
            &[Seen {
                change: "core.nix#1".to_owned(),
                by: "WRITER1".to_owned(),
                reached: merged,
                look: stood("WRITER1", now - 1, "openedAt"),
            }][..]
        ),
        "a journal that read was said unread, or the landing that ended the run by his \
         having seen it wasn't given with when it reached him and the look that saw it"
    );
    let known = &read.known;
    assert_eq!(
        known.reached,
        BTreeMap::from([("core.nix#1".to_owned(), merged)]),
        "what reached his machine wasn't kept as the machine said it of each merge"
    );
    assert_eq!(
        [
            known.seen("WRITER1", "core.nix#1"),
            known.seen("WRITER1", "core.nix#2"),
            known.seen("OTHER01", "core.nix#1"),
        ],
        [true, false, false],
        "a change on his machine, with a look of its session's opened after, wasn't \
         seen, or one not on it was, or it was seen by another session's look"
    );
    // Neither journal reads: nothing reached him, and each says why.
    let failed = |_: &[&str]| -> Ended { Ok((Some(1), String::new())) };
    let read = super::read(root.path(), root.path(), now, &landed, failed);
    let why = "wasn't read, so no landing that waits on it is read as seen: journalctl exited 1";
    assert_eq!(
        (read.known.reached.len(), read.seen.len(), &read.unread),
        (
            0,
            0,
            &vec![
                format!("update-to-main's journal {why}"),
                format!("pi-packages' journal of his install's moves {why}"),
            ]
        ),
        "a journal that didn't read left something reached, or wasn't said unread with why"
    );
}

/// A journalctl of a machine where an update built the commit `built`
/// of core as it merged, at `merged`, and none a later one, and his
/// install hasn't moved. Each journal answers as journalctl writes it,
/// so each is read by its own reader, and each is to be asked from
/// when that change merged.
fn updated(built: &str, merged: i64) -> impl Fn(&[&str]) -> Ended + Copy + '_ {
    move |asked: &[&str]| -> Ended {
        assert!(
            asked.contains(&format!("--since=@{merged}").as_str()),
            "a journal wasn't read from when the oldest change asked of merged: {asked:?}"
        );
        if asked.contains(&"update-to-main.service") {
            let said = format!(r#"{{"step":"done","followed":{{"core":"{built}"}}}}"#);
            Ok((Some(0), format!("{merged}.0 host update[1]: {said}\n")))
        } else {
            Ok((Some(1), "-- No entries --\n".to_owned()))
        }
    }
}

#[test]
fn a_look_the_launcher_opened_before_a_change_reached_him_sees_nothing_of_it() {
    let root = tempfile::tempdir().expect("a scratch folder");
    let dir = mirror(root.path());
    let built = git(&dir, &["rev-parse", "main~2"]);
    let merged: i64 = git(&dir, &["log", "-1", "--format=%ct", "main~2"])
        .parse()
        .expect("when the first change merged");
    let now = crate::now_ms() / 1000 + 1;
    let looks = root.path().join("pi/agentic-harness.pi/looks");
    fs::create_dir_all(&looks).expect("a folder of looks");
    let landed = [landing(0, "WRITER1", "core.nix#1", None)];
    // Whether the change, on his machine since it merged, reads as
    // seen by a look that stands opened with `more` of its fields.
    let seen = |more: String| {
        let more = format!(r#","state":"opened","how":"opened"{more}"#);
        fs::write(looks.join("a.json"), a_look("WRITER1", &more)).expect("a look written");
        let read = read(
            root.path(),
            root.path(),
            now,
            &landed,
            updated(&built, merged),
        );
        (read.seen.len(), read.known.seen("WRITER1", "core.nix#1"))
    };
    let time = |name: &str, at: i64| {
        let at = Timestamp::from_second(at).expect("a time");
        format!(r#","{name}":"{at}""#)
    };
    assert_eq!(
        [
            // Opened in the launcher a second before the change
            // reached him, and stamped by a session's clock long after.
            seen(time("resolvedAt", merged - 1) + &time("openedAt", now - 1)),
            seen(time("resolvedAt", merged) + &time("openedAt", now - 1)),
            seen(time("openedAt", now - 1)),
        ],
        [(0, false), (1, true), (1, true)],
        "a look opened in the launcher before a change reached him read as opened \
         after it by a session's later stamp, and ended its session's run, or one \
         opened as it reached him, or stamped after, didn't"
    );
}

#[test]
fn a_machine_that_reads_nothing_knows_nothing_and_says_no_piece_seen() {
    let root = tempfile::tempdir().expect("a scratch folder");
    let landed = [landing(0, "WRITER1", "core.nix#1", None)];
    let nothing = read(root.path(), root.path(), ten(0), &landed, never);
    assert_eq!(
        (&nothing.known, nothing.seen.len()),
        (&Known::default(), 0),
        "with no mirror and no looks something was known"
    );
    assert!(
        nothing.unread.len() == 2
            && nothing.unread[0].contains("core's merges at")
            && nothing.unread[1].contains("weren't listed, so no landing is seen by one"),
        "a mirror and a folder of looks that aren't there weren't each said unread: {:?}",
        nothing.unread
    );
    let looks = root.path().join("pi/agentic-harness.pi/looks");
    fs::create_dir_all(&looks).expect("a folder of looks");
    fs::write(
        looks.join("a.json"),
        r#"{"id":"a","address":"WRITER1","state":"opened","openedAt":"2026-12-06T10:00:00Z"}"#,
    )
    .expect("a look written");
    assert_eq!(
        read(root.path(), root.path(), ten(0), &landed, never)
            .known
            .opened,
        [stood("WRITER1", ten(0), "openedAt")],
        "a look in the folder wasn't read for a session with a quiet landing"
    );
    // A look that names an opener other than the word from away sees
    // nothing, and the hour says how many such there were.
    fs::write(
        looks.join("b.json"),
        r#"{"id":"b","address":"WRITER1","state":"opened","openedBy":"press",
            "openedAt":"2026-12-06T10:00:00Z"}"#,
    )
    .expect("a look written");
    let named = read(root.path(), root.path(), ten(0), &landed, never);
    let said = named.short_of();
    let of_looks: Vec<&String> = said
        .iter()
        .filter(|line| line.starts_with("looks at "))
        .collect();
    assert_eq!(
        (named.known.opened.len(), of_looks, named.unread.len()),
        (
            1,
            vec![&format!(
                "looks at {} that name an opener this cadence doesn't know, and so see \
                 no landing: 1, 1 of them opened by press, the first of those b of WRITER1",
                looks.display()
            )],
            said.len() - 1
        ),
        "a look naming an opener this cadence doesn't know saw a landing, or wasn't \
         said, once, with what the hour says it didn't read and apart from it, by the \
         opener it names, its id and its session"
    );
}

#[test]
fn the_looks_passed_over_are_said_by_the_opener_the_most_of_them_name() {
    let passed = |look: &str, by: &str, opener: Value| Passed {
        look: look.to_owned(),
        by: by.to_owned(),
        opener,
    };
    let said = |passed: &[Passed]| {
        let said = passed_over(Path::new("/looks"), passed).unwrap_or_default();
        said.rsplit("see no landing: ").next().map(str::to_owned)
    };
    // One odd file whose id comes first, among looks a later harness
    // wrote another way: the odd one neither hides what they name nor
    // is taken for them, and the first of them is the first by its id.
    let odd = passed("0", "FORGER1", json!("x"));
    let later = |look: &str| passed(look, "GATE\n01", json!("press"));
    assert_eq!(
        said(&[odd.clone(), later("c"), later("b")]).as_deref(),
        Some("3, 2 of them opened by press, the first of those b of GATE?01"),
        "the looks passed over weren't said by the opener the most of them name with \
         how many name it, or the first of those wasn't the first by its id, or its \
         session wasn't said as one short word"
    );
    // Openers as many name: the one said doesn't turn on their order.
    for looks in [[later("b"), odd.clone()], [odd.clone(), later("b")]] {
        assert_eq!(
            said(&looks).as_deref(),
            Some("2, 1 of them opened by press, the first of those b of GATE?01"),
            "of two openers as many looks name, the one said turned on the folder's order"
        );
    }
    assert_eq!(
        passed_over(Path::new("/looks"), &[]),
        None,
        "with no look passed over something was said of them"
    );
}

#[test]
fn the_looks_passed_over_are_in_the_order_of_their_ids_whatever_the_folders() {
    let named = |id: &str, by: &str| {
        format!(
            r#"{{"id":"{id}","address":"{by}","state":"opened","openedBy":"press",
                "openedAt":"2026-12-06T10:00:00.000Z"}}"#
        )
    };
    let texts = [
        named("c", "GATE01"),
        named("b", "WRITER1"),
        named("b", "GATE01"),
    ];
    let sessions = BTreeSet::from(["WRITER1", "GATE01"]);
    let (_, passed) = opened(&texts, &sessions, ten(1));
    let order: Vec<(&str, &str)> = passed
        .iter()
        .map(|one| (one.look.as_str(), one.by.as_str()))
        .collect();
    assert_eq!(
        order,
        [("b", "GATE01"), ("b", "WRITER1"), ("c", "GATE01")],
        "the looks passed over were given in the folder's order, which no two reads \
         need give alike, and not by their ids and then their sessions"
    );
}

#[test]
fn an_opener_that_is_no_name_is_said_by_its_kind_and_never_as_nothing() {
    // A record is what a later harness would likeliest write.
    let kinds = [
        Value::Null,
        json!(""),
        json!("a press"),
        json!(true),
        json!(7),
        json!(["press"]),
        json!({"kind": "press"}),
    ];
    let each: Vec<String> = kinds.iter().map(opener_said).collect();
    assert_eq!(
        each,
        [
            "no name",
            "an empty name",
            "a?press",
            "a yes or no, not a name",
            "a number, not a name",
            "a list, not a name",
            "a record, not a name",
        ],
        "an opener that is no name wasn't said by its kind, or an empty one was said \
         as nothing, or a name wasn't said as one short word"
    );
}

#[test]
fn a_day_with_no_quiet_landing_asks_nothing_of_the_machine() {
    let root = tempfile::tempdir().expect("a scratch folder");
    mirror(root.path());
    let now = crate::now_ms() / 1000;
    let quiet = [landing(0, "WRITER1", "core.nix#1", None)];
    assert_eq!(
        read(root.path(), root.path(), now, &quiet, never)
            .known
            .moved
            .len(),
        3,
        "the mirror wasn't read for a day with a quiet landing"
    );
    let gave = [
        landing(0, "WRITER1", "core.nix#1", Some("a page")),
        unsaid(1, "WRITER1", "core.nix#2"),
    ];
    assert_eq!(
        read(root.path(), root.path(), now, &gave, never),
        Read::default(),
        "a day whose landings each gave him something, or didn't say, read the mirror"
    );
}
