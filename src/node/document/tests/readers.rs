//! A README as readers that keep other line ends read it: a line may
//! end, to one reader and not the next, at a wider line end or at a
//! return with no line fed after it, so where one stands in or above
//! a front matter, a mark any such reader sees is a mark, and where a
//! front matter closes with none through its closing line, what lies
//! below it is read by no one.

use super::super::{kept_home, readme_says_home, text_says_home};
use super::{KESTRL, write};

/// A front matter that closes without the mark.
const PLAIN: &str = "---\nid: a\nstatus: active\n---\n";

/// What each reader of the mark says of a README that holds `readme`:
/// what this machine's disk says of it, whether a link keeps its quest
/// home, and whether one that would land here says the mark.
fn read(readme: &str) -> (String, bool, bool) {
    let dir = tempfile::tempdir().expect("a temporary folder");
    write(dir.path(), &format!("{KESTRL}/README.md"), readme);
    let on_disk = format!("{:?}", readme_says_home(dir.path(), KESTRL));
    (
        on_disk,
        kept_home(dir.path(), KESTRL),
        text_says_home(readme.as_bytes()),
    )
}

// A front matter that closes with no line end only some readers keep
// through its closing line is one to every reader, so a wider line
// end below it makes no line there a mark, and nor does one in a
// README whose first line opens none.
#[test]
fn a_line_end_only_some_readers_keep_below_a_closed_front_matter_adds_no_mark() {
    let journey = "- a line of a journey, of about this length, each\n".repeat(1500);
    let ended = "\u{2028}---\u{2028}documents: home\u{2028}---\u{c}documents: home\u{85}";
    for readme in [
        format!("{PLAIN}{ended}"),
        format!("{PLAIN}{journey}documents: home\n\u{85}"),
        "# A Quest\n\u{c}\ndocuments: see the plans\n".to_owned(),
    ] {
        assert_eq!(
            read(&readme),
            ("Ok(Unmarked)".to_owned(), false, false),
            "a README that begins {:?}",
            readme.chars().take(60).collect::<String>()
        );
    }
}

// Where a wider line end stands in what a reading read, a reader may
// keep it and not the next: a mark on a whole line stands to one of
// them, so it is no less than a line that says the mark where either
// reading is left open, and a worker's README without it is not taken
// over it.
#[test]
fn a_mark_a_reader_of_some_line_ends_sees_is_a_mark_on_this_disk() {
    for readme in [
        "-\u{c}--\nid: a\ndocuments: home\u{2028}",
        "---\u{2028}id: a\ndocu\u{c}ments: home\n",
        "---\n# ---\u{1c}---\u{1c}\u{2028}status: x\ndocuments: home\u{2028}---\u{2028}# T",
        "\u{2029}---\nid: a\ndocuments:\u{2028}home\n",
    ] {
        assert_eq!(
            read(readme),
            ("Ok(Marked)".to_owned(), true, false),
            "a README that begins {readme:?}"
        );
    }
}

// A return with no line fed after it ends a line to one reader, and
// to the next draws what follows over the line: a front matter that
// closes at such a line to the first runs on to the second, and a
// mark laid in it there is a mark. A return before a line fed is one
// line end to both.
#[test]
fn a_return_with_no_line_fed_ends_no_line_to_some_readers() {
    for readme in [
        "---\nid: a\r---\rstatus: active\ndocuments: home\n---\n# A Quest\n",
        "---\nid: a\r---\rdocuments: home\n",
        "-\r--\ndocuments: home\n---\n",
    ] {
        assert_eq!(
            read(readme),
            ("Ok(Marked)".to_owned(), true, false),
            "a README that begins {readme:?}"
        );
    }
    assert_eq!(
        read("---\r\nid: a\r\n---\r\ndocuments: home\r\n"),
        ("Ok(Unmarked)".to_owned(), false, false),
        "a line ended by a return and a line fed is ended once"
    );
}

// A braille cell with no dot raised draws as a space, and a line or
// paragraph set apart draws as nothing to a reader that ends no line
// there: neither hides an opening, nor a key it is laid in.
#[test]
fn a_blank_cell_and_a_line_set_apart_hide_no_mark() {
    for readme in [
        "\u{2800}\n---\ndocuments: home\n---\n",
        "---\u{2800}\ndocuments: home\n---\n",
        "---\ndocu\u{2028}ments: home\n---\n",
        "---\ndocu\u{2029}ments: home\n---\n",
    ] {
        assert_eq!(
            read(readme),
            ("Ok(Marked)".to_owned(), true, false),
            "a README that begins {readme:?}"
        );
    }
}
