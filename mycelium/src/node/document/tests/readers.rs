//! A README as readers that keep other line ends read it: a line may
//! end, to one reader and not the next, at a wider line end or at a
//! return with no line fed after it, so where one stands in or above
//! a front matter, a mark any such reader sees is a mark, and where a
//! front matter closes with none through its closing line, what lies
//! below it is read by no one.

use super::super::{README_READ, kept_home, lines_taken, readme_says_home, text_says_home};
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
    // A look takes no line past the one that closes the front matter.
    let dir = tempfile::tempdir().expect("a temporary folder");
    let readme = format!("{PLAIN}{journey}");
    write(dir.path(), &format!("{KESTRL}/README.md"), &readme);
    lines_taken();
    assert!(!kept_home(dir.path(), KESTRL));
    assert_eq!(
        lines_taken(),
        PLAIN.lines().count(),
        "a front matter of four lines is read in four"
    );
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

// Each reading left open keeps a line that says the mark, whichever
// reading read it, and so does a README that is no text whose key
// holds a letter that can't be seen: this machine's disk says the
// mark, where a reading that kept only its own line would say
// nothing certain and let a worker's README be taken over it.
#[test]
fn a_line_that_says_the_mark_under_either_reading_is_kept_on_this_disk() {
    for readme in [
        "---\ndocuments:\u{2028}home\nx",
        "---\nid: a\u{2028}---\u{2028}x\ndocuments: home\n",
        "-\u{2028}--\nid: a\ndocuments: home\n",
        "\0---\ndocu\u{200b}ments: home\n---\n",
    ] {
        assert_eq!(
            read(readme),
            ("Ok(Marked)".to_owned(), true, false),
            "a README that begins {readme:?}"
        );
    }
}

// What would land is read as written above its opening too: a line
// of a letter that can't be seen, or of a space no key lays, is no
// blank line there, so the front matter below it is none and its
// mark is none to every build.
#[test]
fn what_would_land_is_read_as_written_above_its_opening() {
    for readme in [
        "\u{200b}\n---\ndocuments: home\n---\n",
        "\u{a0}\n---\ndocuments: home\n---\n",
        "\u{2800}\n---\ndocuments: home\n---\n",
    ] {
        assert!(
            !text_says_home(readme.as_bytes()),
            "a README that begins {readme:?} lands with no mark"
        );
    }
    assert!(
        text_says_home(b" \t\n\n---\ndocuments: home\n---\n"),
        "a line of spaces and tabs is blank as written"
    );
}

// A README is read a megabyte in: three dashes that are the last
// thing read, with no line end after them, may begin a longer line
// that closes nothing, so where the read ran to its bound they close
// no front matter, and nothing certain is known of a mark below.
#[test]
fn a_closing_line_cut_short_by_what_is_read_closes_nothing() {
    let most = usize::try_from(README_READ).expect("what is read fits");
    let front = "---\nid: a\n";
    let filler = "x".repeat(most - front.len() - "\n---".len());
    for after in ["-\ndocuments: home\n---\n", "x\ndocuments: home\n---\n"] {
        let readme = format!("{front}{filler}\n---{after}");
        assert_eq!(
            read(&readme),
            ("Ok(Marked)".to_owned(), true, false),
            "a README whose closing line is cut before {after:?}"
        );
    }
}

// Five white spaces are line ends only some readers keep: after the
// dashes of a closing line, a reader that ends a line there closes
// the front matter and one that draws them may not, so a mark below
// such a line stays kept.
#[test]
fn a_wider_line_end_after_the_closing_dashes_leaves_a_mark_below_kept() {
    for end in ['\u{b}', '\u{c}', '\u{85}', '\u{2028}', '\u{2029}'] {
        let readme = format!("---\nid: a\n---{end}\ndocuments: home\n---\n");
        assert_eq!(
            read(&readme),
            ("Ok(Marked)".to_owned(), true, false),
            "a README that begins {readme:?}"
        );
    }
}

// The opening may be cut by the read as the closing line may: two
// dashes that are the last thing read may begin the three that open
// a front matter, and half a letter nobody sees may end a blank line
// above one, so where the read ran to its bound on the first line
// that isn't blank, nothing certain is known of a mark below.
#[test]
fn an_opening_line_cut_short_by_what_is_read_says_nothing_certain() {
    let most = usize::try_from(README_READ).expect("what is read fits");
    let below = "\n---\ndocuments: home\n---\n";
    let unseen = "\u{200b}".repeat(most / 3 + 1);
    for readme in [
        format!("{}---\ndocuments: home\n---\n", "\n".repeat(most - 2)),
        format!("{unseen}{below}"),
    ] {
        assert_eq!(
            read(&readme),
            ("Ok(Marked)".to_owned(), true, false),
            "a README whose first line that isn't blank is cut after {:?}",
            readme.chars().take(4).collect::<String>()
        );
    }
}

// A reader may end a line at a wider line end and at a line fed, and
// none at a return alone: a mark laid across such a return, or a key
// with one laid in it, is a mark to that reader where a wider line
// end stands on or above the opening, though no reader that ends a
// line at every return sees one.
#[test]
fn a_mark_laid_across_a_return_is_a_mark_where_a_wider_line_end_opens() {
    for readme in [
        "---\u{2028}id: a\ndocuments:\rhome\n---\n",
        "\u{2029}---\nid: a\ndocuments:\rhome\n",
        "---\u{2028}docu\rments: home\n---\n",
    ] {
        assert_eq!(
            read(readme),
            ("Ok(Marked)".to_owned(), true, false),
            "a README that begins {readme:?}"
        );
    }
}

// A reader that ends a line where one is fed alone reads a mark laid
// across a return as one line, and a closing line ended by a return
// alone as a line that runs on: what lies below such a line is in
// its front matter still, at the megabyte too.
#[test]
fn a_return_alone_on_or_below_the_closing_line_leaves_a_mark_kept() {
    let most = usize::try_from(README_READ).expect("what is read fits");
    let front = "---\nid: a\n";
    let filler = "x".repeat(most - front.len() - "\n---\r".len());
    for readme in [
        "---\nid: a\ndocuments:\rhome\n---\n".to_owned(),
        "---\nid: a\n---\rdocuments: home\n---\n".to_owned(),
        format!("{front}{filler}\n---\rdocuments: home\n---\n"),
    ] {
        assert_eq!(
            read(&readme),
            ("Ok(Marked)".to_owned(), true, false),
            "a README that begins {:?}",
            readme.chars().take(40).collect::<String>()
        );
    }
}

// A closing line cut short by the read closes nothing under any
// reading: where only the reading that ends a line at each wider
// line end opens the front matter, or only the one that ends a line
// where one is fed alone runs it on to the megabyte, the three
// dashes read last close none there either.
#[test]
fn a_closing_line_cut_short_closes_nothing_under_the_other_readings() {
    let most = usize::try_from(README_READ).expect("what is read fits");
    for front in ["---\u{2028}id: a\n", "---\nid: a\n---\rnotes "] {
        let filler = "x".repeat(most - front.len() - "\n---".len());
        let readme = format!("{front}{filler}\n----\ndocuments: home\n---\n");
        assert_eq!(
            read(&readme),
            ("Ok(Marked)".to_owned(), true, false),
            "a README that begins {front:?}"
        );
    }
}
