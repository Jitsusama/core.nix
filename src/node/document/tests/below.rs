//! What lies below a README's front matter, and what closes one: the
//! mark that keeps a quest's documents home is read above the line
//! that closes the front matter, so a line, a second front matter,
//! letters that can't be seen and bytes that are no letters below it
//! neither say the mark nor take it off, and a byte of nothing there,
//! which makes the README no text, leaves the mark uncertain. What a
//! line ended as only some readers end one adds below a front matter
//! without the mark is not this file's.

use super::super::{kept_home, readme_says_home, text_says_home};
use super::{KESTRL, write};

/// A front matter that closes with the mark in it.
const MARKED: &str = "---\nid: a\ndocuments: home\n---\n";

/// A front matter that closes without the mark.
const PLAIN: &str = "---\nid: a\nstatus: active\n---\n";

/// What each reader of the mark says of a README that holds `readme`:
/// what this machine's disk says of it, whether a link keeps its quest
/// home, and whether one that would land here says the mark.
fn read(readme: &[u8]) -> (String, bool, bool) {
    let dir = tempfile::tempdir().expect("a temporary folder");
    write(dir.path(), &format!("{KESTRL}/README.md"), readme);
    let on_disk = format!("{:?}", readme_says_home(dir.path(), KESTRL));
    (
        on_disk,
        kept_home(dir.path(), KESTRL),
        text_says_home(readme),
    )
}

/// `front` with `below` after it.
fn with(front: &str, below: &[u8]) -> Vec<u8> {
    [front.as_bytes(), below].concat()
}

/// A journey of some thousand lines, none of which says the mark.
fn journey() -> String {
    "- a line of a journey, of about this length, each\n".repeat(1500)
}

// The mark is read above the line that closes the front matter: a
// line below that says it, a second front matter that holds it, lines
// ended as an older writer ends them, letters that can't be seen,
// bytes that are no letters and a body longer than is read each leave
// a README without the mark without it, and one with the mark with it.
#[test]
fn what_lies_below_a_front_matter_that_closes_says_nothing_of_the_mark() {
    let journey = journey();
    let past = format!("{}\ndocuments: home\n", "x".repeat(1 << 20));
    let ended = "\u{2028}---\u{2028}documents: home\u{2028}---\u{c}documents: home\u{85}";
    let unseen = "\u{200b}---\ndocu\u{200b}ments: home\n\u{feff}documents: home\n---\n";
    for (what, below) in [
        ("nothing", Vec::new()),
        ("a title", b"# A Quest\n".to_vec()),
        ("a long journey", journey.clone().into_bytes()),
        (
            "the mark on a line",
            b"# A Quest\ndocuments: home\n".to_vec(),
        ),
        ("the mark cut short", b"# A Quest\ndocuments: home".to_vec()),
        (
            "a second front matter that holds the mark",
            b"---\ndocuments: home\n---\n".to_vec(),
        ),
        (
            "a second that is left open",
            b"\n---\ndocuments: home\n".to_vec(),
        ),
        (
            "the mark far below",
            format!("{journey}documents: home\n").into_bytes(),
        ),
        (
            "lines ended as an older writer ends them",
            b"# A Quest\rdocuments: home\r---\r".to_vec(),
        ),
        ("letters that can't be seen", unseen.as_bytes().to_vec()),
        (
            "bytes that are no letters",
            b"# A Quest\n\xff\xfe\ndocuments: home\n\xc3".to_vec(),
        ),
        ("more than is read", past.into_bytes()),
    ] {
        assert_eq!(
            read(&with(PLAIN, &below)),
            ("Ok(Unmarked)".to_owned(), false, false),
            "no mark is read where {what} lies below a front matter without one"
        );
        assert_eq!(
            read(&with(MARKED, &below)),
            ("Ok(Marked)".to_owned(), true, true),
            "the mark stands where {what} lies below the front matter that says it"
        );
    }
    // A line ended as only some readers end one takes no mark off
    // either. What such lines add below a front matter without the
    // mark is not pinned here.
    assert_eq!(
        read(&with(MARKED, ended.as_bytes())),
        ("Ok(Marked)".to_owned(), true, true),
        "the mark stands above lines ended as only some readers end one"
    );
}

// A byte of nothing makes a README no text wherever it lies in what is
// read, however far below a front matter that closes: no line of it
// is then trusted to close one, so its quest is kept home, the mark is
// on the disk where a whole line says it, and a README that would
// land says no mark. One past what is read is not read.
#[test]
fn a_byte_of_nothing_far_below_a_front_matter_leaves_the_mark_uncertain() {
    let journey = journey();
    let past = format!("{}\0", "x".repeat(1 << 20));
    for (what, readme, says) in [
        (
            "a byte of nothing ends a long journey",
            with(PLAIN, format!("{journey}\0").as_bytes()),
            ("Ok(Unsure)", true, false),
        ),
        (
            "one lies in the middle of it",
            with(PLAIN, format!("{journey}a\0b\n{journey}").as_bytes()),
            ("Ok(Unsure)", true, false),
        ),
        (
            "a whole line above one says the mark",
            with(PLAIN, format!("{journey}documents: home\n\0").as_bytes()),
            ("Ok(Marked)", true, false),
        ),
        (
            "the line that says the mark is cut short",
            with(PLAIN, format!("{journey}\0documents: home").as_bytes()),
            ("Ok(Unsure)", true, false),
        ),
        (
            "the front matter says the mark",
            with(MARKED, format!("{journey}\0").as_bytes()),
            ("Ok(Marked)", true, false),
        ),
        (
            "one lies past what is read",
            with(PLAIN, past.as_bytes()),
            ("Ok(Unmarked)", false, false),
        ),
    ] {
        let (on_disk, kept, lands) = says;
        assert_eq!(
            read(&readme),
            (on_disk.to_owned(), kept, lands),
            "where {what}"
        );
    }
}

// A front matter closes at the first line below its opening that is
// three dashes with nothing after them but blanks, and at no line
// that only begins or holds them: a mark above that line is in the
// front matter and one below it is not.
#[test]
fn a_front_matter_closes_at_the_first_line_of_three_dashes_and_blanks() {
    for (readme, says) in [
        (
            "---\nid: a\n---  \ndocuments: home\n---\n",
            ("Ok(Unmarked)", false, false),
        ),
        (
            "---\r\nid: a\r\n---\t\r\ndocuments: home\r\n---\r\n",
            ("Ok(Unmarked)", false, false),
        ),
        (
            "---\nid: a\n---\n---\ndocuments: home\n---\n",
            ("Ok(Unmarked)", false, false),
        ),
        (
            "---\nid: a\n ---\ndocuments: home\n---\n",
            ("Ok(Marked)", true, true),
        ),
        (
            "---\nid: a\n----\ndocuments: home\n---\n",
            ("Ok(Marked)", true, true),
        ),
        (
            "---\nid: a\n--- #\ndocuments: home\n---\n",
            ("Ok(Marked)", true, true),
        ),
        (
            "---\nid: a\n ---\ndocuments: home\n",
            ("Ok(Marked)", true, false),
        ),
        ("---\nid: a\n ---\n# A Quest\n", ("Ok(Unsure)", true, false)),
    ] {
        let (on_disk, kept, lands) = says;
        assert_eq!(
            read(readme.as_bytes()),
            (on_disk.to_owned(), kept, lands),
            "a README that holds {readme:?}"
        );
    }
}
