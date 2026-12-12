//! The tests of a page of a session's entries asked of a node: what
//! its reader is handed of one, what the node says on of a reader's
//! line that names the page, and what an asker is told where a page
//! is cut.
//!
//! Each asker speaks the node's socket in JSON as written, as those
//! of `entries_said` do, whose stand-in reader these share.

use super::entries_said::{entering, entry, handed, reader_saying, rest, skiff};
use super::*;

/// The line a reader says first of a session's log.
const HEADER: &str = "{\"type\":\"header\",\"header\":{\"id\":\"s-a\"}}\n";

// The page a log is first read by names no entry to read before:
// only how many of the last. The reader is handed that count as
// the ask said it and nothing the ask left out, and what it says
// is said on.
#[tokio::test]
async fn an_ask_for_the_last_entries_alone_is_handed_the_reader_as_it_was_said() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let lines = format!("{HEADER}{}{}", entry("e7", 5), entry("e8", 5));
    reader_saying(dir.path(), &lines, "true");
    let _node = skiff(dir.path());

    let asked = json!({"session": "s-a", "last": 2});
    let (said, ended) = rest(&mut entering(dir.path(), &json!({"Entries": asked})).await).await;
    assert_eq!(said, lines, "each line the reader said, unchanged");
    assert_eq!(ended, json!("Ended"), "and then that it ended well");
    assert_eq!(
        handed(dir.path()),
        Some(asked),
        "the reader is handed how many, and no word the ask left out"
    );
}

// A reader that pages says so in a first line of its own, which
// names no entry. The node reads of a line only an entry's id, so
// that line is said on as it is and where the reader said it,
// before every other, and an asker reads by it that a page follows.
#[tokio::test]
async fn a_readers_line_that_names_its_page_is_said_on_first_and_unchanged() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let page = "{\"type\":\"page\",\"last\":2,\"before\":\"e9\",\"lean\":true}\n";
    let caught_up = "{\"type\":\"caught-up\",\"last\":\"e8\"}\n";
    let entries = format!("{}{}", entry("e7", 5), entry("e8", 5));
    let lines = format!("{page}{HEADER}{entries}{caught_up}");
    reader_saying(dir.path(), &lines, "true");
    let _node = skiff(dir.path());

    let asked = json!({"session": "s-a", "last": 2, "before": "e9", "lean": true});
    let (said, ended) = rest(&mut entering(dir.path(), &json!({"Entries": asked})).await).await;
    assert!(
        said.starts_with(page),
        "the page's line comes first: {said}"
    );
    assert_eq!(said, lines, "and each line after it, unchanged");
    assert_eq!(ended, json!("Ended"), "and then that it ended well");
}

// A page before an entry can't be asked on as any other cut says,
// after the entry it names, since an entry to read on after beside
// one to read before is refused. So its cut ends with the command
// that reads on, as it is typed: after that entry, with no entry
// to read before and no count, which says on past where the page
// was to end.
#[tokio::test]
async fn a_page_before_an_entry_that_is_cut_is_told_the_command_that_reads_on() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let each = 100 * 1024;
    let entries: Vec<String> = (1..=5).map(|nth| entry(&format!("e{nth}"), each)).collect();
    reader_saying(dir.path(), &format!("{HEADER}{}", entries.concat()), "true");
    let _node = skiff(dir.path());

    let ask = json!({"Entries": {"session": "s-a", "last": 5, "before": "e9"}});
    let (said, ended) = rest(&mut entering(dir.path(), &ask).await).await;
    assert_eq!(
        said,
        format!("{HEADER}{}", entries[..3].concat()),
        "the lines up to the entry that reached the most, each whole"
    );
    assert_eq!(ended["Cut"]["after"], json!("e3"), "{ended}");
    let why = ended["Cut"]["why"].as_str().unwrap_or_default();
    assert!(
        why.starts_with("an ask for entries is answered ")
            && why.ends_with(
                " bytes at most: a page before an entry is asked on after none, so read on \
                 past this entry, and past where the page was to end, with `mycelium \
                 --realm work entries s-a --after e3`"
            ),
        "{ended}"
    );
}
