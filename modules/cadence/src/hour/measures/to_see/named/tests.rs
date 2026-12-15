//! The cases of the work named for a session: whose landings leave the
//! count of landings in a row, how their run is said, what file names
//! the work, and what an hour told of no file says.

use std::fs;

use super::super::tests::{HOUR, TEN, all, landing, mesh, note, put, ruled, unknown};
use super::super::{UNSAID, measures, unread_alone, untold};
use super::*;
use crate::mesh::Mesh;

/// The work `named` names, each a session's address and its words.
fn work(named: &[(&str, &str)]) -> Named {
    Named(
        named
            .iter()
            .map(|&(session, work)| (session.to_owned(), work.to_owned()))
            .collect(),
    )
}

/// Four in a row by NAMED01 that gave him nothing, three by WRITER1 and
/// one by OTHER1, in the order they landed.
fn landed() -> Vec<Landing> {
    vec![
        landing(1, "NAMED01", "core.nix#1", None),
        landing(2, "WRITER1", "core.nix#2", None),
        landing(3, "NAMED01", "core.nix#3", None),
        landing(4, "WRITER1", "harness#4", None),
        landing(5, "NAMED01", "core.nix#5", None),
        landing(6, "OTHER1", "core.nix#6", None),
        landing(7, "WRITER1", "core.nix#7", None),
        landing(8, "NAMED01", "mycelium#8", None),
    ]
}

// The count of landings in a row asked the orchestrator to steer a
// session whose many landings were one piece of work asked of it.
#[test]
fn a_session_on_named_work_leaves_the_count_and_its_run_is_said_with_the_work() {
    let named = work(&[("NAMED01", "the words split")]);
    let (on, rest) = named.split(&landed());
    let held = ruled(&rest, "ORCH01");
    assert_eq!(
        (held.now, &held.behind),
        (
            3.0,
            &vec![
                "3 pieces in a row by WRITER1: 1 landing 53 min ago (core.nix#7); 1 landing \
                 56 min ago (harness#4); 1 landing 58 min ago (core.nix#2)"
                    .to_owned()
            ]
        ),
        "a session on named work was counted with the others, or one with none named \
         wasn't"
    );
    let said = in_a_row(&on, "ORCH01", &named);
    assert_eq!(
        (
            said.key.as_str(),
            said.class,
            said.now,
            said.target,
            said.owner.as_str(),
            &said.behind
        ),
        (
            KEY,
            Class::Ship,
            4.0,
            None,
            "ORCH01",
            &vec![
                "4 in a row by NAMED01, on the words split: mycelium#8, core.nix#5, \
                 core.nix#3 and 1 more"
                    .to_owned()
            ]
        ),
        "the run of a session on named work wasn't said apart, never judged, with its \
         length, the work's name and its changes"
    );
    // With none named, every session is counted and nothing is said apart.
    let none = Named::default();
    let (on, rest) = none.split(&landed());
    let (held, said) = (ruled(&rest, "ORCH01"), in_a_row(&on, "ORCH01", &none));
    assert_eq!(
        (held.now, held.behind.len(), said.now, said.behind.len()),
        (4.0, 2, 0.0, 0),
        "with no work named a session left the count, or a run was said apart"
    );
}

// Every session named is said each hour with its own work's words:
// those with a run the longest first, whatever its length, then those
// with none. A name left in after its work ended was out of sight until
// its session's run passed the bound.
#[test]
fn each_session_named_is_said_with_its_own_work_whatever_its_run() {
    let named = work(&[
        ("IDLE01", "a rename"),
        ("NAMED01", "the words split"),
        ("OTHER1", "a page"),
    ]);
    let (on, rest) = named.split(&landed());
    let others: Vec<&str> = rest.iter().map(|landing| landing.by.as_str()).collect();
    let said = in_a_row(&on, "ORCH01", &named);
    assert_eq!(
        (others, said.now, said.target, said.behind),
        (
            vec!["WRITER1"; 3],
            4.0,
            None,
            vec![
                "4 in a row by NAMED01, on the words split: mycelium#8, core.nix#5, \
                 core.nix#3 and 1 more"
                    .to_owned(),
                "1 in a row by OTHER1, on a page: core.nix#6".to_owned(),
                "none in a row by IDLE01, on a rename".to_owned(),
            ]
        ),
        "a session named wasn't said with its own work, a run within the bound or a \
         session with none went unsaid, or one with none named left the count"
    );
}

// A landing is a named session's by whom its note names, not by who
// sent the note, as every landing is: a merger says whose a change was.
// So a note another session words as the named session's lays its
// landing to the named work, where it is seen and asks nobody. This
// holds what is so, which the module's words say; it isn't a wish.
#[test]
fn a_landing_is_on_named_work_by_whom_its_note_names_whoever_sent_it() {
    let worded = "NAMED01 landed core.nix#9. For the person: none.";
    let landed = all([note(1, "OTHER1", worded)]);
    let named = work(&[("NAMED01", "the words split")]);
    let (on, rest) = named.split(&landed);
    assert_eq!(
        (on, rest),
        (vec![landing(1, "NAMED01", "core.nix#9", None)], Vec::new()),
        "a landing another session's note words as a named session's wasn't laid to \
         the named work"
    );
}

/// A mesh on disk under `root` where WRITER1 landed three in a row that
/// gave him nothing, and when to read it, in seconds.
fn three_in_a_row(root: &std::path::Path) -> (Mesh, i64) {
    for nth in 1..=3 {
        let said = mesh("WRITER1", &format!("core.nix#{nth}"), Some("none"), false);
        put(root, "2026-12-06", TEN + nth * HOUR, "WRITER1", &said);
    }
    let there = Mesh {
        root: root.to_owned(),
    };
    (there, (TEN + 4 * HOUR) / 1000)
}

// The hour reads the file its unit names under CADENCE_NAMED_WORK and
// no other name: told of it there, the session named leaves his rule.
// An hour told of none is one run by hand, which names no work: a look
// counts every session and says, on the line of named work, that it was
// handed none.
#[test]
fn an_hour_reads_the_named_work_its_unit_names_and_one_told_of_none_says_so() {
    let dir = tempfile::tempdir().expect("the test's folder couldn't be made");
    let (there, now) = three_in_a_row(dir.path());
    let file = dir.path().join("named.json");
    fs::write(&file, r#"{"WRITER1": "a page of rooms"}"#)
        .expect("the file of named work couldn't be written");
    let file = file.to_string_lossy().into_owned();
    let named = |name: &str| (name == "CADENCE_NAMED_WORK").then(|| file.clone());
    let ([ruled, _, on_named], read) = measures(&there, now, "OWNER", true, named, &unknown);
    assert_eq!(
        (ruled.now, ruled.target, on_named.now, on_named.behind),
        (
            0.0,
            Some(2.0),
            3.0,
            vec![
                "3 in a row by WRITER1, on a page of rooms: core.nix#3, core.nix#2, core.nix#1"
                    .to_owned()
            ]
        ),
        "the hour didn't read the named work from the file its unit names"
    );
    assert_eq!(
        read.map(|m| (m.key, m.now, m.target, m.behind)),
        Some((FILE_UNREAD.to_owned(), 0.0, Some(0.0), Vec::new())),
        "an hour that read its file of named work didn't say so on a judged line, \
         within its target"
    );
    let unread = |m: &Measure| {
        m.says
            .ends_with(" (unread: this hour was handed no named work)")
    };
    let ([looked, passed, on_named], read) =
        measures(&there, now, "OWNER", false, |_| None, &unknown);
    assert_eq!(
        (looked.now, looked.target, unread(&looked), read),
        (3.0, Some(2.0), false, None),
        "a look handed no named work didn't count every session under his rule, or \
         made a line of a file it was never told of"
    );
    assert!(
        unread(&on_named) && unread_alone(&on_named) && on_named.behind.is_empty(),
        "a look handed no named work didn't say so on the line of named work: {}",
        on_named.says
    );
    assert!(
        passed.key == UNSAID && !unread(&passed),
        "the landings that didn't say were left unread by an hour handed no named work"
    );
}

/// What each of `lines` says, without the words before its «(unread: ».
fn whys(lines: &[Measure; 3]) -> [&str; 3] {
    lines
        .each_ref()
        .map(|m| m.says.split_once(" (unread: ").map_or("", |(_, why)| why))
}

// An hour that sends and was handed no named work can't tell work named
// from churn: it leaves his rule unjudged, since it would file the ask
// the timer's hour passes over, and says why in words alone on his rule
// and on the line of named work. The landings that didn't say are read
// as ever. Only this line of his rule is the hand's own.
#[test]
fn an_hour_that_sends_handed_no_named_work_leaves_his_rule_unjudged() {
    let dir = tempfile::tempdir().expect("the test's folder couldn't be made");
    let (there, now) = three_in_a_row(dir.path());
    let (sent, _) = measures(&there, now, "OWNER", true, |_| None, &unknown);
    assert_eq!(
        whys(&sent),
        [
            "this hour was handed no named work)",
            "",
            "this hour was handed no named work)"
        ],
        "an hour that sends, handed no named work, didn't say so on his rule and the \
         named work alone"
    );
    let [ruled, passed, on_named] = &sent;
    assert_eq!(
        (ruled.now, ruled.target, unread_alone(ruled), untold(ruled)),
        (3.0, None, true, true),
        "an hour that sends, handed no named work, judged his rule: it would ask the \
         orchestrator to steer a session the timer's hour passes over"
    );
    assert_eq!(
        (passed.key.as_str(), passed.now, unread_alone(passed)),
        (UNSAID, 0.0, false),
        "the landings that didn't say weren't read by an hour handed no named work"
    );
    assert_eq!(
        (on_named.target, &on_named.behind, unread_alone(on_named)),
        (None, &Vec::new(), true),
        "the line of named work said a run in an hour handed none"
    );
}

// The timer's hour is told of a file. Where that is no path, or a file
// that isn't there, the hour can no more tell work named from churn
// than a hand's: it says its file couldn't be read, and one that sends
// leaves his rule unjudged, where it used to count every session and
// ask the orchestrator to steer one on work asked of it. It isn't the
// hand's line, so the red lines' fall counts it as one gone unread.
// An unjudged line asks nobody, so a file unread every hour left the
// rule off for every session with no one woken: a line of the file's
// own is judged, past its target while it is unread, and cadence's
// keeper is asked; the path and the system's words stay in the journal.
#[test]
fn an_hour_whose_file_of_named_work_is_unread_says_so_and_judges_no_run() {
    let dir = tempfile::tempdir().expect("the test's folder couldn't be made");
    let (there, now) = three_in_a_row(dir.path());
    let gone = dir.path().join("nowhere.json");
    let gone = gone.to_string_lossy().into_owned();
    let why = "this hour's file of named work couldn't be read)";
    for path in [String::new(), gone] {
        let told = |_: &str| Some(path.clone());
        let (sent, file) = measures(&there, now, "OWNER", true, told, &unknown);
        assert_eq!(
            (whys(&sent), sent[0].now, sent[0].target),
            ([why, "", why], 3.0, None),
            "an hour that sends judged his rule with its file of named work at {path:?} \
             unread"
        );
        let file = file.expect("an hour told of a file made no line of whether it read");
        assert_eq!(
            (
                file.key.as_str(),
                file.past(),
                file.owner.as_str(),
                file.class
            ),
            (FILE_UNREAD, Some(1.0), crate::KEEPER, Class::Functional),
            "a file of named work unread at {path:?} wasn't past its target on a line \
             of its own, owed by cadence's keeper"
        );
        assert_eq!(
            (file.says.as_str(), file.behind),
            (
                "files of named work the hour was told of and couldn't read",
                vec!["the hour's journal says the path and what went wrong".to_owned()]
            ),
            "the line of a file unread at {path:?} said the path, or not where why is"
        );
        assert!(
            unread_alone(&sent[0]) && !untold(&sent[0]),
            "a file unread at {path:?} read as a figure, or as the hand's hour's line"
        );
        let (looked, file) = measures(&there, now, "OWNER", false, told, &unknown);
        assert_eq!(
            (whys(&looked), looked[0].now, looked[0].target),
            (["", "", why], 3.0, Some(2.0)),
            "a look with its file of named work at {path:?} unread didn't count every \
             session and say so on the line of named work"
        );
        assert_eq!(
            file.and_then(|m| m.past()),
            Some(1.0),
            "a look with its file of named work at {path:?} unread didn't show the \
             file's line past its target"
        );
    }
}

// Where the mesh itself can't be read, each line says that once and
// nothing of named work after it, whatever the hour was handed: none,
// or a file that doesn't read.
#[test]
fn a_mesh_unread_is_said_once_on_each_line_whatever_named_work_was_handed() {
    let dir = tempfile::tempdir().expect("the test's folder couldn't be made");
    let nowhere = Mesh {
        root: dir.path().join("nowhere"),
    };
    for handed in [None, Some(String::new())] {
        let told = |_: &str| handed.clone();
        let (sent, _) = measures(&nowhere, 4 * HOUR / 1000, "OWNER", true, told, &unknown);
        let [first, ..] = whys(&sent);
        assert!(
            !first.is_empty() && !first.contains("named work") && !first.contains("(unread: "),
            "a mesh unread wasn't said once, alone, on his rule, handed {handed:?}: {}",
            sent[0].says
        );
        assert_eq!(
            (whys(&sent), sent.each_ref().map(|m| m.target)),
            ([first; 3], [None; 3]),
            "a mesh unread wasn't said the same, unjudged, on each of the three lines, \
             handed {handed:?}"
        );
        assert!(
            !untold(&sent[0]),
            "a mesh unread read as the line of a hand's hour handed no named work"
        );
    }
}

// A line is the hand's hour's by the reason the hour wrote at its end.
// A mesh's own reason names a message's file as found on disk, which
// may hold the same words: read anywhere in the line, they made a mesh
// unread the hand's line, which the red lines' fall then treats apart.
#[test]
fn a_line_is_the_hands_by_the_reason_at_its_end_not_by_words_within_it() {
    let rule = || ruled(&[], "OWNER");
    let forged = "1-this hour was handed no named work.json can't be read: no";
    let ends = "x can't be read: this hour was handed no named work";
    let whys = [UNTOLD, forged, UNREAD, ends];
    let lines = whys.map(|why| crate::hour::measures::unread(rule(), why));
    assert_eq!(
        lines.each_ref().map(|m| (untold(m), unread_alone(m))),
        [(true, true), (false, false), (false, true), (false, false)],
        "a line wasn't the hand's by its closing reason alone, or a mesh's reason \
         holding the same words, within it or at its end, was"
    );
}

// The hour hands its landings what its environment names, through the
// one door every reader of the hour goes by: an hour that sends, with
// none named there, leaves his rule unjudged, and a look judges it;
// one that sends, told there of a file, leaves the session it names
// out of his rule.
#[test]
fn the_hour_hands_its_landings_what_its_environment_names() {
    let dir = tempfile::tempdir().expect("the test's folder couldn't be made");
    let (_, now) = three_in_a_row(&dir.path().join("pi/agentic-harness.pi"));
    let file = dir.path().join("named.json");
    fs::write(&file, r#"{"WRITER1": "a page of rooms"}"#)
        .expect("the file of named work couldn't be written");
    let file = file.to_string_lossy().into_owned();
    let untold = crate::hour::measures::uncarried::Source::Untold;
    let ruled = |to: Option<&str>, told: Option<&str>| {
        let mut lines = Vec::new();
        let told = |name: &str| told.filter(|_| name == FILE).map(str::to_owned);
        let none = crate::hour::tests::no_journal;
        crate::hour::read_apart(&mut lines, dir.path(), &untold, to, (now, now), told, none);
        let found = lines.iter().find(|m| m.key == super::super::KEY);
        found.map(|m| (m.now, m.target))
    };
    assert_eq!(
        [
            ruled(Some("O"), None),
            ruled(None, None),
            ruled(Some("O"), Some(&file))
        ],
        [
            Some((3.0, None)),
            Some((3.0, Some(2.0))),
            Some((0.0, Some(2.0)))
        ],
        "the hour didn't hand its landings what its environment names, or whether it \
         sends"
    );
}

// A file that names the work is read as the account's config writes it.
// A line names nothing whose name is no session's address, since the
// card says every name, or whose words no card's line can hold.
#[test]
fn the_named_work_is_read_from_its_file_and_a_line_no_card_can_say_names_none() {
    let dir = tempfile::tempdir().expect("the test's folder couldn't be made");
    let written = dir.path().join("named.json");
    let text = r#"{"NAMED01": "  the words split ", "BLANK01": "  ", "LINES01": "a\nb",
        "abc123": "a name in small letters", "TWO\nLINES": "a name of two lines",
        "FIVE5": "a name too short", "TRAIL01": "words a line end closes\n",
        "EIGHT012": "a name eight long", "NINE01234": "a name too long"}"#;
    fs::write(&written, text).expect("the file of named work couldn't be written");
    // The account's option takes words one line end closes and a name
    // eight long: the hour keeps both, or its session is back under the
    // rule the option said it had left.
    assert_eq!(
        Named::read(&written.to_string_lossy()),
        Ok(work(&[
            ("EIGHT012", "a name eight long"),
            ("NAMED01", "the words split"),
            ("TRAIL01", "words a line end closes")
        ])),
        "the work wasn't read from its file without the blanks round its words, or a \
         line named a piece whose name is no address or whose words no line can hold"
    );
}

// A file that can't be read, or holds anything else, is said unread
// with where it is, and so is a path that names none: no torn file
// reads as a file naming nothing, which would count every session.
#[test]
fn a_file_of_named_work_unread_says_why_and_never_reads_as_naming_none() {
    let dir = tempfile::tempdir().expect("the test's folder couldn't be made");
    let at = |name: &str, text: &str| {
        let path = dir.path().join(name);
        fs::write(&path, text).expect("the file of named work couldn't be written");
        path.to_string_lossy().into_owned()
    };
    assert_eq!(
        Named::read(&at("none.json", "{}")),
        Ok(Named::default()),
        "a file that names no work, as the timer's is where none is named, was unread"
    );
    let gone = dir.path().join("nowhere.json");
    let gone = gone.to_string_lossy().into_owned();
    let (list, torn) = (at("list.json", "[]"), at("torn.json", r#"{"NAMED01": "#));
    for (path, why) in [
        (gone, "a file that isn't there"),
        (list, "a file that holds a list"),
        (torn, "a torn file"),
    ] {
        let opens = format!("the named work at {path} is unread: ");
        let read = Named::read(&path);
        assert!(
            read.as_ref().is_err_and(|said| said.starts_with(&opens)),
            "{why} named some work, or didn't say where it is: {read:?}"
        );
    }
    assert_eq!(
        Named::read(""),
        Err("CADENCE_NAMED_WORK is set and names no file".to_owned()),
        "an hour told of an empty path read a file"
    );
    // A path that was no Unicode reaches here turned, the mark of what
    // couldn't be turned in it, and names another file than the one the
    // hour was told of: a file that reads there is not that one.
    assert_eq!(
        Named::read(&at("turned\u{fffd}.json", "{}")),
        Err("CADENCE_NAMED_WORK names a path that is no Unicode, so no file is opened".to_owned()),
        "a path turned from one that is no Unicode was opened, as a file nobody named"
    );
}
