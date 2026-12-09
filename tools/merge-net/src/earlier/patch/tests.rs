//! Cases for reading the pins a patch adds.

use std::fs;

use super::*;
use crate::tests::{commit, git_in, scratch};

/// A pin's line, and what it is read as.
const PIN: &str = "url = \"https://x\";";

/// What reading `patch`, the lines after a file's header, gives.
fn read(patch: &[&str]) -> Result<Vec<(String, String)>, String> {
    let header = ["diff --git a/f.nix b/f.nix", "--- a/f.nix", "+++ b/f.nix"];
    pins_in(&[&header[..], patch].concat().join("\n"))
}

// 9 December: a stand-in's JSON answer inside a Rust test read as a
// pin, and its head waited for a round with no outside code to read.
#[test]
fn a_line_of_rust_qml_javascript_or_python_source_sets_no_pin() {
    let stand_in = r##"        r#"{"ok": true, "url": "https://x.example/"}"#"##;
    let pins_at = |named: &str| {
        let patch = [
            "diff --git a/f b/f",
            "--- /dev/null",
            &format!("+++ {named}"),
            "@@ -0,0 +1,2 @@",
            &format!("+{stand_in}"),
            &format!("+{PIN}"),
        ];
        pins_in(&patch.join("\n")).map(|pins| pins.len())
    };
    let source = [
        "b/modules/x/tests/stand_in/kept.rs",
        "b/modules/x/Row.qml",
        "b/modules/x/rows.js",
        "b/tests/x/test.py",
    ];
    for named in source {
        assert_eq!(pins_at(named), Ok(0), "a line of {named} was read as a pin");
    }
    let rest = [
        "b/modules/x/package.nix",
        "b/modules/x/sources.json",
        "b/modules/x/kept.RS",
        "b/modules/x/kept.rs.lock",
        "b/modules/x/rs",
        "b/modules/x/fetch.sh",
        "b/docs/x.md",
        // As git names a file whose name it quotes.
        "\"b/modules/x/a\\tb.rs\"",
    ];
    for named in rest {
        assert_eq!(pins_at(named), Ok(2), "a pin in {named} wasn't read");
    }
}

#[test]
fn a_hunk_holds_the_lines_its_header_counts() {
    for (counts, lines) in [
        ("1 +1 @@", Some((1, 1))),
        ("7,0 +8 @@ g", Some((0, 1))),
        ("3,2 +3,0 @@", Some((2, 0))),
        ("1,x +1 @@", None),
        ("1 1 @@", None),
        ("1", None),
    ] {
        assert_eq!(hunk(counts), lines, "the hunk under `@@ -{counts}`");
    }
}

// A head's own lines can read as a file's two names. Inside a hunk
// they are lines as any other, so the pin after them is the file's.
#[test]
fn a_pin_is_booked_to_the_file_its_hunk_is_in_whatever_its_lines_read_as() {
    let forged = read(&[
        "@@ -1 +1,2 @@",
        "--- module.nix",
        "+++ b/module.nix",
        &format!("+{PIN}"),
    ]);
    let unended = read(&[
        "@@ -1 +1 @@",
        "-a",
        "\\ No newline at end of file",
        &format!("+{PIN}"),
        "\\ No newline at end of file",
    ]);
    let found = Ok(vec![("f.nix".to_owned(), PIN.to_owned())]);
    assert_eq!(
        forged, found,
        "lines reading as a file's two names moved the pin after them to that file"
    );
    assert_eq!(
        unended, found,
        "git's note that a file ends with no newline was counted as a line of it"
    );
}

// What can't be followed is why not, never a patch with no pin.
#[test]
fn a_patch_that_cant_be_followed_is_no_patch_without_a_pin() {
    let context = read(&["@@ -1,3 +1,3 @@", "-a", "+A", " b", "-c", "+C"]);
    let long = read(&["@@ -1 +1 @@", "-a", "+A", &format!("+{PIN}")]);
    let short = read(&["@@ -1 +1,2 @@", "-a", "+A"]);
    let unmarked = read(&["@@ -1 +1 @@", "-a", "+A", "-stray"]);
    let more = read(&["@@ -1,0 +1 @@", "-a"]);
    let binary = read(&["Binary files a/f.nix and b/f.nix differ"]);
    for (read, how) in [
        (context, "holding a line of context"),
        (long, "adding a line past its hunk's count"),
        (unmarked, "removing a line past its hunk's count"),
        (more, "removing a line its hunk counts none of"),
    ] {
        assert!(
            read.as_ref()
                .is_err_and(|why| why.starts_with("git's patch can't be followed at: ")),
            "a patch {how} was read: {read:?}"
        );
    }
    assert_eq!(
        short,
        Err("git's patch ends inside a hunk".to_owned()),
        "a patch that ends before its hunk does was read"
    );
    assert!(
        binary
            .as_ref()
            .is_err_and(|why| why.starts_with("git read a file only as binary")),
        "a file git only says differs was read: {binary:?}"
    );
}

// With `diff.interHunkContext` set, git joins two changes a line apart
// into one hunk with the line between them as context, even asked for
// none. The patch is asked for with none between hunks either.
#[test]
fn a_pin_past_two_changes_a_line_apart_is_read_whatever_context_the_asker_sets() {
    let repo = scratch("pin-context");
    git_in(&repo, &["config", "diff.interHunkContext", "1"]);
    fs::write(repo.join("f.nix"), "a\nb\nc\nd\ne\nf\ng\nh\n").unwrap();
    git_in(&repo, &["add", "-A"]);
    let base = commit(&repo, "one");
    let moved = format!("A\nb\nC\nd\ne\nf\ng\n{PIN}\nh\n");
    fs::write(repo.join("f.nix"), moved).unwrap();
    git_in(&repo, &["add", "-A"]);
    let head = commit(&repo, "two");
    let pins = added_pins(&repo, &base, &head);
    fs::remove_dir_all(&repo).unwrap();
    assert_eq!(
        pins,
        Ok(vec![("f.nix".to_owned(), PIN.to_owned())]),
        "a pin past two changes a line apart wasn't read where the asker's config \
         gives hunks a line of context between them"
    );
}

// With `diff.noprefix` set git names a file with no `a/` and `b/`
// before it, and a file under a folder named `b` would read as one at
// the top. The patch is asked for with both prefixes whatever is set.
#[test]
fn a_file_is_named_past_the_prefixes_whatever_the_asker_sets() {
    let repo = scratch("pin-prefix");
    git_in(&repo, &["config", "diff.noprefix", "true"]);
    git_in(&repo, &["config", "diff.mnemonicPrefix", "true"]);
    fs::create_dir_all(repo.join("b")).unwrap();
    fs::write(repo.join("b/f.nix"), "a\n").unwrap();
    git_in(&repo, &["add", "-A"]);
    let base = commit(&repo, "one");
    fs::write(repo.join("b/f.nix"), format!("a\n{PIN}\n")).unwrap();
    git_in(&repo, &["add", "-A"]);
    let head = commit(&repo, "two");
    let pins = added_pins(&repo, &base, &head);
    fs::remove_dir_all(&repo).unwrap();
    assert_eq!(
        pins,
        Ok(vec![("b/f.nix".to_owned(), PIN.to_owned())]),
        "a pin in a file under a folder named as a prefix wasn't booked to that file \
         where the asker's config names files with no prefix"
    );
}
