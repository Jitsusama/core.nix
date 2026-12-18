//! The tests that a rule is given every part of a record whole, and that
//! no record says of itself what a scan passes: gitleaks cuts a long file
//! with no blank line near where its count of bytes falls and finds
//! nothing lying across the cut, and passes any line that holds the words
//! asking it to (pieces.rs, secrets.rs).

use std::collections::{BTreeMap, BTreeSet};

use super::pieces::{PIECE, REACH};
use super::{Finding, Scan, find_secrets};
use crate::records::{Problem, Record};
use crate::testing::{QUEST, Scene, TOKEN, files, hidden_at_both_looks, taken_for_an_image};

/// Where gitleaks 8.30.1 cuts a file that holds no blank line: 100,000
/// bytes in, and the 25,000 more it reads looking for one.
const GITLEAKS_CUTS_AT: usize = 125_000;

/// What a scan says of these records, each a path and its text.
fn scan_of(records: &[(String, String)]) -> Scan {
    let scene = Scene::new();
    let held: Vec<(&str, Record)> = records
        .iter()
        .map(|(path, text)| (path.as_str(), Record::Bytes(text.as_bytes().to_vec())))
        .collect();
    let given: BTreeMap<&str, &Record> =
        held.iter().map(|(path, record)| (*path, record)).collect();
    find_secrets(&scene.tools, &given).unwrap()
}

/// What a scan says of one record holding this text.
fn scan_of_one(text: String) -> Scan {
    scan_of(&[("a/record.md".to_owned(), text)])
}

/// This many bytes of plain lines, none of them blank.
fn plain(bytes: usize) -> String {
    let line = "a line of plain words that holds no secret\n";
    let mut text = line.repeat(bytes / line.len());
    let left = bytes - text.len();
    if left > 0 {
        text.push_str(&"x".repeat(left - 1));
        text.push('\n');
    }
    text
}

/// This many bytes of plain words on one line, with no line break.
fn words(bytes: usize) -> String {
    let mut text = "word ".repeat(bytes / 5 + 1);
    text.truncate(bytes);
    text
}

/// How many lines a text ends.
fn lines(text: &str) -> u64 {
    text.bytes().map(|byte| u64::from(byte == b'\n')).sum()
}

/// The github-pat rule's finding on one line of the record at this path.
fn token_on(path: &str, line: u64) -> Finding {
    Finding {
        path: path.to_owned(),
        rule: "github-pat".to_owned(),
        first_line: line,
        last_line: line,
    }
}

#[test]
fn test_a_secret_is_found_at_any_offset_from_where_gitleaks_cuts_a_file() {
    // A line setting a token, beginning this many bytes before the cut:
    // from 10 to 20 no rule found it, and from 25 to 45 only the rule for
    // any key did, on what the cut left of it.
    let line = format!("token = \"{TOKEN}\"\n");
    let before: Vec<usize> = (0..=line.len() + 5).step_by(5).collect();
    let records: Vec<(String, String)> = before
        .iter()
        .map(|before| {
            let ahead = plain(GITLEAKS_CUTS_AT - before);
            (
                format!("a/{before}.md"),
                format!("{ahead}{line}{}", plain(2_000)),
            )
        })
        .collect();

    let scan = scan_of(&records);

    assert_eq!(scan.unread, BTreeSet::new());
    for (path, text) in &records {
        let ahead = &text[..text.find(TOKEN).unwrap()];
        assert!(
            scan.found.contains(&token_on(path, lines(ahead) + 1)),
            "{path}: {:?}",
            scan.found
                .iter()
                .filter(|finding| &finding.path == path)
                .collect::<Vec<_>>()
        );
    }
}

#[test]
fn test_every_line_of_a_long_record_with_no_blank_line_is_given_to_a_rule_whole() {
    // A token of its own on every line, so a line cut anywhere, by
    // gitleaks or by the run, is a line no rule finds.
    let count = u64::try_from(3 * PIECE / (TOKEN.len() + 1)).unwrap();
    let text = (0..count)
        .map(|line| format!("{}{line:05}\n", &TOKEN[..TOKEN.len() - 5]))
        .collect::<Vec<_>>()
        .concat();

    let scan = scan_of_one(text);

    assert_eq!(scan.unread, BTreeSet::new());
    let found: BTreeSet<u64> = scan
        .found
        .iter()
        .filter(|finding| finding.rule == "github-pat")
        .map(|finding| finding.first_line)
        .collect();
    let missed: Vec<u64> = (1..=count).filter(|line| !found.contains(line)).collect();
    assert_eq!(missed, [] as [u64; 0], "of {count} lines");
    // A line two pieces hold is found in both, and said once.
    let said: BTreeSet<&Finding> = scan.found.iter().collect();
    assert_eq!(said.len(), scan.found.len(), "a finding is said twice");
}

#[test]
fn test_a_secret_is_found_at_any_offset_from_where_the_run_cuts_a_long_line() {
    // One line, longer than a piece, so the run cuts it where its count
    // falls: the token begins this many bytes before the first piece ends.
    let records: Vec<(String, String)> = (0..=TOKEN.len() + 5)
        .step_by(5)
        .map(|before| {
            let ahead = words(PIECE - before - 1);
            let text = format!("{ahead} {TOKEN} {}\n", words(REACH));
            (format!("a/{before}.md"), text)
        })
        .collect();

    let scan = scan_of(&records);

    assert_eq!(scan.unread, BTreeSet::new());
    let expected: Vec<Finding> = records.iter().map(|(path, _)| token_on(path, 1)).collect();
    let mut found = scan.found;
    found.sort();
    let mut sorted = expected;
    sorted.sort();
    assert_eq!(found, sorted);
}

#[test]
fn test_a_finding_in_a_later_piece_names_the_records_own_line_once() {
    // The first token lies where the first two pieces lie over each
    // other, and the second in the last piece alone.
    let ahead = plain(PIECE - REACH / 2);
    let between = plain(2 * PIECE);
    let token = format!("token = \"{TOKEN}\"\n");
    let text = format!("{ahead}{token}{between}{token}");
    let first = lines(&ahead) + 1;
    let second = first + lines(&between) + 1;

    let scan = scan_of_one(text);

    assert_eq!(scan.unread, BTreeSet::new());
    assert_eq!(
        scan.found,
        [
            token_on("a/record.md", first),
            token_on("a/record.md", second)
        ]
    );
}

#[test]
fn test_a_later_piece_gitleaks_passes_over_is_read_at_a_second_look_or_said_unread() {
    // One line, so the second piece begins where the test knows: the
    // reach before the first ends. The token lies in the second alone.
    let record = |opens: String| {
        let ahead = words(PIECE - REACH);
        format!("{ahead}{opens}{} {TOKEN}\n", words(2 * REACH))
    };

    let read = scan_of_one(record(taken_for_an_image(0)));

    assert_eq!(read.unread, BTreeSet::new());
    assert_eq!(read.found, [token_on("a/record.md", 1)]);

    let hidden = scan_of_one(record(hidden_at_both_looks(0)));

    assert_eq!(hidden.unread, BTreeSet::from(["a/record.md".to_owned()]));
    assert_eq!(hidden.found, []);
}

#[test]
fn test_holds_a_record_whose_secret_lies_across_a_cut_or_asks_to_be_allowed() {
    let scene = Scene::new();
    let token = format!("token = \"{TOKEN}\"");
    let cites = "`attachments/across.md`, `attachments/allowed.md`, `attachments/clean.md`\n";
    let ahead = plain(GITLEAKS_CUTS_AT - 10);
    scene.home.quest(
        QUEST,
        files![
            "README.md" => cites,
            "attachments/across.md" => format!("{ahead}{token}\n{}", plain(2_000)),
            "attachments/allowed.md" => format!("{token} # gitleaks:allow\n"),
            "attachments/clean.md" => plain(GITLEAKS_CUTS_AT + 2_000),
        ],
    );

    let outcome = scene.back_up().unwrap();

    assert_eq!(
        outcome.held,
        [
            (
                format!("quests/{QUEST}/attachments/across.md"),
                Problem::Secret
            ),
            (
                format!("quests/{QUEST}/attachments/allowed.md"),
                Problem::Secret
            ),
        ]
    );
    assert_eq!(
        scene.backed_up("main", false),
        [
            format!("quests/{QUEST}/README.md"),
            format!("quests/{QUEST}/attachments/clean.md")
        ]
    );
}

#[test]
fn test_a_line_that_asks_gitleaks_to_allow_it_is_read_as_any_other() {
    let scan = scan_of_one(format!("token = \"{TOKEN}\" # gitleaks:allow\n"));

    assert_eq!(scan.unread, BTreeSet::new());
    assert_eq!(scan.found, [token_on("a/record.md", 1)]);
}
