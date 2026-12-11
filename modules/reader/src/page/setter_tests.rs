//! What the page is set at first and what it knows when it's set again:
//! the first width, from the window kept last time, and whether the file
//! was edited between two sets, which may renumber its blocks.

use super::{Setter, Width};
use crate::test_folder::TestFolder;

#[test]
fn the_first_width_is_the_kept_windows_or_else_an_unnamed_ones() {
    // Two windows on different measure steps, so a swap would show.
    let (kept_pt, unnamed_pt) = (360.0, 720.0);
    assert_ne!(
        Width::for_window(kept_pt),
        Width::for_window(unnamed_pt),
        "two steps"
    );
    assert_eq!(
        Width::first(Some(kept_pt), unnamed_pt),
        Width::for_window(kept_pt),
        "the window kept last time"
    );
    assert_eq!(
        Width::first(None, unnamed_pt),
        Width::for_window(unnamed_pt),
        "measuring, or with none kept, the unnamed window's"
    );
}

#[test]
fn a_set_that_reads_no_words_ends_his_ask_of_the_page() {
    // Opened by a link, as a page kept elsewhere is: his ask is kept by
    // where the link led, and the link leads nowhere once the file goes.
    let dir = TestFolder::new("setter-unread");
    let (real, file) = (dir.join("real.md"), dir.join("link.md"));
    std::fs::write(&real, "words").expect("the file");
    std::os::unix::fs::symlink(&real, &file).expect("a link to it");
    crate::web::shows(&file, "words");
    assert!(
        crate::web::ask_of(&file),
        "his ask of the page as shown was not taken"
    );
    std::fs::remove_file(&real).expect("the file gone");
    let set = Setter::new(file.to_str().expect("a path")).set();
    assert!(set.is_err(), "a file that isn't there was set");
    // Back as it was: an ask left standing would be taken by its set.
    std::fs::write(&real, "words").expect("the file again");
    assert_eq!(
        (crate::web::ask_over(&file), crate::web::take_lapse(&file)),
        (false, Some(crate::web::Lapse::Unread)),
        "whether his ask stood past a set that read none, and why it is said lapsed"
    );
}

#[test]
fn a_set_says_the_file_was_edited_only_when_its_words_changed() {
    let dir = TestFolder::new("edited");
    let (file, other) = (dir.join("page.md"), dir.join("other.md"));
    std::fs::write(&file, "# One\n\nWords.\n").expect("the file");
    std::fs::write(&other, "# Other\n").expect("the other");
    let mut setter = Setter::new(file.to_str().expect("a path"));
    let mut edited = |change: &dyn Fn(&mut Setter)| {
        change(&mut setter);
        setter.set().expect("set");
        setter.edited()
    };
    let seen = [
        edited(&|_| ()),
        edited(&|setter| setter.fit(Width::for_window(360.0))),
        edited(&|_| std::fs::write(&file, "# Two\n\nOne\n\nWords.\n").expect("saved")),
        edited(&|setter| setter.open(other.to_str().expect("a path"))),
    ];
    assert_eq!(
        seen,
        [false, false, true, false],
        "the first set, a width, a save, another file"
    );
}
