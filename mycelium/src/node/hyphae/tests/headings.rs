//! Which line of a README is its title, and what is said of one
//! whose read stopped: a heading behind a mark of byte order, a fence
//! that closes only on its own, and a read that fails part way.

use std::io::{self, BufReader};

use super::super::readme::said;
use super::{indexed, write};

/// The title the README `text` is read to say.
fn title(text: &str) -> Option<String> {
    said(text.as_bytes()).expect("read").title
}

#[test]
fn a_first_heading_behind_a_mark_of_byte_order_is_the_title() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = dir.path();
    write(store, "QEST-A/README.md", "\u{feff}# Alder Stands\n");
    write(
        store,
        "QEST-B/README.md",
        "\u{feff}---\nstatus: active\n---\n# Birch Stands\n",
    );
    let records = indexed(store);
    assert_eq!(
        (
            records["hypha:QEST-A"]["title"].as_str(),
            records["hypha:QEST-B"]["title"].as_str(),
            records["hypha:QEST-B"]["status"].as_str(),
        ),
        (Some("Alder Stands"), Some("Birch Stands"), Some("active")),
        "the mark opens the file and is none of its words"
    );
}

#[test]
fn a_fence_closes_only_on_its_own_letter_at_least_as_long_with_nothing_after() {
    for (readme, said) in [
        // A shorter fence inside a longer one is its body.
        (
            "````\n```\n# a comment in the longer fence\n````\n# Alder\n",
            "Alder",
        ),
        // One naming a language closes nothing.
        (
            "```\n```sh\n# a comment in the fence still\n```\n# Birch\n",
            "Birch",
        ),
        // Nor does one of the other letter.
        (
            "~~~\n```\n# a comment in another's fence\n~~~\n# Cedar\n",
            "Cedar",
        ),
        // A longer one of its own letter does.
        ("```\n# a comment\n````\n# Dogwood\n", "Dogwood"),
    ] {
        assert_eq!(title(readme).as_deref(), Some(said), "of {readme:?}");
    }
}

/// Reads what it holds, then fails as a disk does.
struct Failing<'a>(&'a [u8]);

impl io::Read for Failing<'_> {
    fn read(&mut self, into: &mut [u8]) -> io::Result<usize> {
        if self.0.is_empty() {
            return Err(io::Error::other("the disk failed"));
        }
        io::Read::read(&mut self.0, into)
    }
}

#[test]
fn a_readme_whose_read_fails_part_way_says_nothing_of_itself() {
    let failing = BufReader::new(Failing(b"---\nstatus: active\n"));
    assert!(
        said(failing).is_err(),
        "half a README read is none read, so it is read again and never kept as it stood"
    );
}

#[test]
fn a_line_that_is_no_text_ends_what_is_read_of_a_readme_wherever_it_falls() {
    // As the file's end does: what came before it is the README's
    // own, and nothing after it is read, in the front matter or past
    // it.
    for (readme, title, status) in [
        (
            &b"---\nstatus: active\n---\n\xff\xfe\n# Birch\n"[..],
            None,
            Some("active"),
        ),
        (
            &b"---\nstatus: active\n\xff\xfe\n---\n# Birch\n"[..],
            None,
            Some("active"),
        ),
        (&b"\xff\xfe\n# Birch\n"[..], None, None),
        (
            &b"# Alder\n\xff\xfe\n---\nstatus: active\n---\n"[..],
            Some("Alder"),
            None,
        ),
    ] {
        let read = said(readme).expect("read");
        assert_eq!(
            (read.title.as_deref(), read.status.as_deref()),
            (title, status),
            "of {:?}",
            String::from_utf8_lossy(readme)
        );
    }
}
