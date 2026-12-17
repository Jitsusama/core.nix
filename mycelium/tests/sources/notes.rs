//! The notes of the folders of tests, which list no file: a file says
//! what it holds in its own opening comment, so two changes that each
//! add a test write no line of one note.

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
