//! What lies below a README's front matter, and what closes one: the
//! mark that keeps a quest's documents home is read above the line
//! that closes the front matter, so a line, a second front matter,
//! letters that can't be seen and bytes that are no letters below it
//! neither say the mark nor take it off, and a byte of nothing there,
//! which makes the README no text, leaves the mark uncertain. What a
//! line ended as only some readers end one adds below a front matter
//! without the mark is not this file's.

use super::super::{README_READ, kept_home, readme_says_home, text_says_home};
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

/// How many bytes of a README are read.
fn most_read() -> usize {
    usize::try_from(README_READ).expect("a count of bytes")
}

// Council 000095: the byte of nothing was held no deeper than a
// journey in, and one past what is read lay some bytes past it. It
// is read as far as the last byte read, where the README, running
// to that bound, can't be known to hold no mark, and no further.
// Council 000096: under a front matter without the mark, what would
// land answers the same wherever its own reader cuts, and a README
// one byte short of the bound had no case. Under the mark, a byte
// of nothing that is the last byte read takes the mark off what
// would land and the first byte not read does not; without the
// mark, a README that ends in one a byte short of the bound is
// only uncertain.
#[test]
fn a_byte_of_nothing_is_read_as_far_as_the_last_byte_read_and_no_further() {
    let most = most_read();
    let filled = |front: &str, short: usize, last: &[u8]| {
        let body = "x".repeat(most - front.len() - 1 - short);
        [front.as_bytes(), body.as_bytes(), last].concat()
    };
    let long = "x".repeat(most);
    for (what, readme, says) in [
        (
            "it is the last byte read",
            filled(PLAIN, 0, b"\0"),
            ("Ok(Marked)", true, false),
        ),
        (
            "it is the first byte not read",
            filled(PLAIN, 0, b"x\0"),
            ("Ok(Unmarked)", false, false),
        ),
        (
            "it ends a README one byte short of what is read",
            filled(PLAIN, 1, b"\0"),
            ("Ok(Unsure)", true, false),
        ),
        (
            "it is the last byte read, under the mark",
            filled(MARKED, 0, b"\0"),
            ("Ok(Marked)", true, false),
        ),
        (
            "it is the first byte not read, under the mark",
            filled(MARKED, 0, b"x\0"),
            ("Ok(Marked)", true, true),
        ),
        (
            "it begins a body that runs past what is read",
            with(PLAIN, format!("\0{long}").as_bytes()),
            ("Ok(Marked)", true, false),
        ),
        (
            "it lies past what is read, under the mark",
            with(MARKED, format!("{long}\0").as_bytes()),
            ("Ok(Marked)", true, true),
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

// Council 000095: every closing line here had a line end after it.
// One at the end of a README that ends short of what is read closes
// all the same, where the last line of a front matter left open
// says nothing, being cut short for all that is known.
#[test]
fn a_closing_line_closes_with_no_line_end_after_it() {
    for (readme, says) in [
        (
            "---\nid: a\ndocuments: home\n---",
            ("Ok(Marked)", true, true),
        ),
        ("---\nid: a\n---", ("Ok(Unmarked)", false, false)),
        ("---\nid: a\n--", ("Ok(Unsure)", true, false)),
        (
            "---\nid: a\ndocuments: home\n--",
            ("Ok(Marked)", true, false),
        ),
        ("---\nid: a\ndocuments: home", ("Ok(Unsure)", true, false)),
    ] {
        let (on_disk, kept, lands) = says;
        assert_eq!(
            read(readme.as_bytes()),
            (on_disk.to_owned(), kept, lands),
            "a README that holds {readme:?}"
        );
    }
}

/// Each white space that no reader ends a line at.
const SPACES: [char; 18] = [
    ' ', '\t', '\u{a0}', '\u{1680}', '\u{2000}', '\u{2001}', '\u{2002}', '\u{2003}', '\u{2004}',
    '\u{2005}', '\u{2006}', '\u{2007}', '\u{2008}', '\u{2009}', '\u{200a}', '\u{202f}', '\u{205f}',
    '\u{3000}',
];

// Council 000095: the dashes were followed by a space or a tab
// alone. Council 000096: two more were tried and the words said
// any. Each white space that no reader ends a line at closes a
// front matter after the dashes; a letter of no width, before the
// dashes or after, closes none, so a mark below such a line is in
// the front matter still. The five white spaces that some readers
// end a line at are not this file's, as its opening words say.
#[test]
fn a_closing_line_ends_in_white_space_that_ends_no_line_and_in_no_letter_unseen() {
    for space in SPACES {
        assert_eq!(
            read(format!("---\nid: a\n---{space}\ndocuments: home\n---\n").as_bytes()),
            ("Ok(Unmarked)".to_owned(), false, false),
            "a mark below three dashes and {space:?} is below the front matter"
        );
        assert_eq!(
            read(format!("---\nid: a\ndocuments: home\n---{space}\n# A Quest\n").as_bytes()),
            ("Ok(Marked)".to_owned(), true, true),
            "three dashes and {space:?} close a front matter that holds the mark"
        );
    }
    for (readme, says) in [
        (
            "---\nid: a\n---\u{a0}\ndocuments: home\n---\n",
            ("Ok(Unmarked)", false, false),
        ),
        (
            "---\nid: a\n---\u{3000} \ndocuments: home\n---\n",
            ("Ok(Unmarked)", false, false),
        ),
        (
            "---\nid: a\ndocuments: home\n---\u{a0}\n# A Quest\n",
            ("Ok(Marked)", true, true),
        ),
        (
            "---\nid: a\n\u{feff}---\ndocuments: home\n---\n",
            ("Ok(Marked)", true, true),
        ),
        (
            "---\nid: a\n---\u{200b}\ndocuments: home\n---\n",
            ("Ok(Marked)", true, true),
        ),
    ] {
        let (on_disk, kept, lands) = says;
        assert_eq!(
            read(readme.as_bytes()),
            (on_disk.to_owned(), kept, lands),
            "a README that holds {readme:?}"
        );
    }
}

// Council 000095: every front matter here closed within its first
// lines. One that lists a quest's sessions may run to some tens of
// thousands of bytes before it closes: a mark anywhere above that
// line is in it, and one below it is not. Council 000096: none
// closed further in than that. One whose closing line and its line
// end are the last bytes read closes there too.
#[test]
fn a_front_matter_that_closes_far_in_is_read_as_far_as_its_closing_line() {
    let most = most_read();
    let ending = "\n---\n";
    for (what, front, says) in [
        (
            "it holds no mark and a mark lies below",
            "---\nid: a\npad: ",
            ("Ok(Unmarked)", false, false),
        ),
        (
            "it holds the mark",
            "---\ndocuments: home\npad: ",
            ("Ok(Marked)", true, true),
        ),
    ] {
        let pad = "x".repeat(most - front.len() - ending.len());
        let readme = format!("{front}{pad}{ending}documents: home\n");
        assert_eq!(
            read(readme.as_bytes()),
            (says.0.to_owned(), says.1, says.2),
            "where its closing line ends at the last byte read and {what}"
        );
    }
    let sessions = format!("sessions:\n{}", "  - id: 019a242c-167c-70c9\n".repeat(3000));
    assert!(sessions.len() > 78_000, "longer than one that was met");
    for (what, readme, says) in [
        (
            "the mark is its last line",
            format!("---\nid: a\n{sessions}documents: home\n---\n# A Quest\n"),
            ("Ok(Marked)", true, true),
        ),
        (
            "the mark is its first line",
            format!("---\ndocuments: home\n{sessions}---\n# A Quest\n"),
            ("Ok(Marked)", true, true),
        ),
        (
            "it holds no mark",
            format!("---\nid: a\n{sessions}---\n# A Quest\n"),
            ("Ok(Unmarked)", false, false),
        ),
        (
            "the mark is below it",
            format!("---\nid: a\n{sessions}---\ndocuments: home\n"),
            ("Ok(Unmarked)", false, false),
        ),
        (
            "it is left open, the mark its last whole line",
            format!("---\nid: a\n{sessions}documents: home\n"),
            ("Ok(Marked)", true, false),
        ),
    ] {
        let (on_disk, kept, lands) = says;
        assert_eq!(
            read(readme.as_bytes()),
            (on_disk.to_owned(), kept, lands),
            "where {what}"
        );
    }
}
