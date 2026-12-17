//! The notes of the folders of tests, which list no file: a file says
//! what it holds in its own opening comment, so two changes that each
//! add a test write no line of one note.

use std::path::{Path, PathBuf};

/// Every `README.md` in a folder named `tests`, or under one, below
/// `folder`, which is such a place itself where `within` says so.
fn notes(folder: &Path, within: bool, found: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(folder).expect("a folder of the crate") {
        let path = entry.expect("an entry").path();
        if path.is_dir() {
            let tests = path.file_name().is_some_and(|name| name == "tests");
            notes(&path, within || tests, found);
        } else if within && path.file_name().is_some_and(|name| name == "README.md") {
            found.push(path);
        }
    }
}

/// Whether `line` opens a row: an item of a list, by its mark or its
/// number, or a line of a table.
fn opens_a_row(line: &str) -> bool {
    let line = line.trim_start();
    let numbered = line.trim_start_matches(|letter: char| letter.is_ascii_digit());
    ["- ", "* ", "+ ", "|"]
        .iter()
        .any(|mark| line.starts_with(mark))
        || (numbered.len() < line.len() && numbered.starts_with(". "))
}

/// The first line of each row of `note` that names one of `entries`
/// between backticks, a folder with or without the stroke after it. A
/// row is the line that opens it and the lines after it as far as an
/// empty one or the next row, so a name on a line that carries a row
/// on is read as the row's.
fn rows_that_name(note: &str, entries: &[String]) -> Vec<String> {
    let mut rows: Vec<Vec<&str>> = Vec::new();
    let mut open = false;
    for line in note.lines() {
        if opens_a_row(line) {
            rows.push(vec![line]);
            open = true;
        } else if line.trim().is_empty() {
            open = false;
        } else if open && let Some(row) = rows.last_mut() {
            row.push(line);
        }
    }
    rows.iter()
        .filter(|row| {
            row.join("\n").split('`').skip(1).step_by(2).any(|named| {
                entries
                    .iter()
                    .any(|entry| named == entry || named.strip_suffix('/') == Some(entry))
            })
        })
        .filter_map(|row| row.first())
        .map(|line| line.trim().to_owned())
        .collect()
}

// A reading that took no row for one would pass over any note, and
// one that took prose for a row would refuse a note for saying which
// file its cases share helpers with: held to both.
#[test]
fn a_row_that_names_a_file_of_its_folder_is_told_from_prose_that_names_one() {
    let note = "# Cases\n\nCases of `../wake.rs`, which `boots.rs` shares\nhelpers with.\n\n\
                - `boots.rs`: which boot a marker is of.\n- what a park says, kept in\n  \
                `marks.rs` beside it\n* `elsewhere.rs`: a file of another folder\n\n\
                | `kept/` | what is kept |\n\n1. `kept`, the folder, once more\n\n\
                `marks.rs` again, in prose after the list.\n";
    let entries = ["boots.rs", "marks.rs", "kept"].map(str::to_owned);
    assert_eq!(
        rows_that_name(note, &entries),
        [
            "- `boots.rs`: which boot a marker is of.",
            "- what a park says, kept in",
            "| `kept/` | what is kept |",
            "1. `kept`, the folder, once more",
        ],
        "each row that names an entry of the folder, by its first line, and no prose"
    );
}

// Two changes that each added a test file each added a row to their
// folder's note, and the second to land no longer joined main: 29
// open changes at once clashed so when the rows were taken out, and
// a row came back twice within ten minutes while nothing refused one.
#[test]
fn a_tests_note_lists_no_file_of_its_folder() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut found = Vec::new();
    notes(&root.join("src"), false, &mut found);
    notes(&root.join("tests"), true, &mut found);
    assert!(
        found.len() > 100,
        "the notes of the folders of tests are read: {} found",
        found.len()
    );
    let mut listed = Vec::new();
    for path in &found {
        let folder = path.parent().expect("a note's folder");
        let entries: Vec<String> = std::fs::read_dir(folder)
            .expect("a note's folder")
            .map(|entry| entry.expect("an entry").file_name())
            .filter(|name| name != "README.md")
            .map(|name| name.to_string_lossy().into_owned())
            .collect();
        let note = std::fs::read_to_string(path).expect("a note");
        let said = path.strip_prefix(root).unwrap_or(path).display();
        for row in rows_that_name(&note, &entries) {
            listed.push(format!("{said}: {row}"));
        }
    }
    assert!(
        listed.is_empty(),
        "a tests' note lists no file: say what the file holds in its own //! comment, \
         and take its row out of the note: {listed:#?}"
    );
}
