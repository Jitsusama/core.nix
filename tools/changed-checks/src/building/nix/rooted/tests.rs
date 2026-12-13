use std::fs::{self, File};
use std::path::Path;

use super::{files, left_behind, own_name};
use crate::scratch::Scratch;

/// A folder in `under` named `name`, holding a link as a hold's does.
fn left(under: &Path, name: &str) {
    let folder = under.join(name);
    fs::create_dir_all(&folder).expect("a hold's folder");
    fs::write(folder.join("held"), "").expect("a link");
}

/// What is in `under`, by name, in order.
fn standing(under: &Path) -> Vec<String> {
    let name = |entry: std::io::Result<fs::DirEntry>| {
        let name = entry.expect("an entry").file_name();
        name.into_string().expect("a name that is text")
    };
    let mut names: Vec<String> = fs::read_dir(under).expect("listed").map(name).collect();
    names.sort();
    names
}

// A run ended by a signal removes nothing, and its links hold their
// files for as long as the temporary folder stands. A run that goes on
// holds its folder by a lock, whatever its number is to another run.
#[test]
fn a_folder_no_run_holds_is_removed_and_one_a_run_holds_is_kept() {
    let scratch = Scratch::new("rooted-left-behind");
    let under = scratch.join("held");
    for name in ["gone", "live"] {
        left(&under, name);
    }
    let live = File::open(under.join("live")).expect("opened");
    live.lock().expect("held as a run holds its own");

    left_behind(&under);

    assert_eq!(
        standing(&under),
        ["live"],
        "only the folder no run held was to go"
    );
}

// A folder being made is empty until its run has locked it, and what
// isn't a folder is no hold's: a sweep that took either would take a
// build's hold as it is made, or a file somebody else put there.
#[test]
fn an_empty_folder_a_file_and_a_link_are_left_as_they_are() {
    let scratch = Scratch::new("rooted-left-alone");
    let (under, elsewhere) = (scratch.join("held"), scratch.join("elsewhere"));
    left(&elsewhere, "kept");
    fs::create_dir_all(under.join("being-made")).expect("a folder");
    fs::write(under.join("notes"), "").expect("a file");
    std::os::unix::fs::symlink(&elsewhere, under.join("linked")).expect("a link");

    left_behind(&under);
    left_behind(&scratch.join("none-yet"));

    assert_eq!(
        (standing(&under), standing(&elsewhere)),
        (
            vec!["being-made".to_owned(), "linked".into(), "notes".into()],
            vec!["kept".to_owned()]
        ),
        "the sweep took what was no hold a run had left"
    );
}

#[test]
fn only_a_word_that_hands_nix_a_file_names_one_to_hold() {
    let words = [
        "/nix/store/a.drv^*".to_owned(),
        "flake#checks.x86_64-linux.a".to_owned(),
        "/nix/store/b.drv".to_owned(),
        "/nix/store/c.drv^*".to_owned(),
    ];
    assert_eq!(
        files(&words),
        ["/nix/store/a.drv", "/nix/store/c.drv"],
        "the files to hold weren't those handed with ^* after them, without it"
    );
}

// Runs that can't see each other's programs can have one number and
// one temporary folder: a name made of the number alone had two builds
// write, and then remove, each other's links.
#[test]
fn two_holds_of_one_run_are_never_named_alike() {
    let (first, second) = (own_name(), own_name());
    assert_ne!(first, second, "two holds of one run shared a folder's name");
    let parts = |name: &str| name.split('-').count();
    assert_eq!(
        (
            parts(&first),
            first.starts_with(&std::process::id().to_string())
        ),
        (3, true),
        "a hold's name wasn't its run's number, the time and a count: {first}"
    );
}
