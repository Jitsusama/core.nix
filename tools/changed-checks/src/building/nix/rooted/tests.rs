use std::fs;
use std::path::Path;

use super::{Rooted, left_behind};
use crate::scratch::Scratch;

/// A folder `under` named `name`, holding a link as a hold's does.
fn left(under: &Path, name: &str) {
    let folder = under.join(name);
    fs::create_dir_all(&folder).expect("a hold's folder");
    fs::write(folder.join("held"), "").expect("a link");
}

/// The folders `under`, by name, in order.
fn standing(under: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(under)
        .expect("listed")
        .map(|folder| {
            folder
                .expect("a folder")
                .file_name()
                .into_string()
                .expect("text")
        })
        .collect();
    names.sort();
    names
}

// A run ended by a signal removes nothing, and its links hold their
// files for as long as the temporary folder stands.
#[test]
fn a_hold_left_by_a_run_that_is_gone_is_removed_and_a_live_runs_is_kept() {
    let scratch = Scratch::new("rooted-left-behind");
    let (under, running) = (scratch.join("held"), scratch.join("proc"));
    let own = std::process::id();
    for run in [own, 7] {
        fs::create_dir_all(running.join(run.to_string())).expect("a program that runs");
    }
    let (mine, live) = (format!("{own}-0"), "7-3");
    for name in [
        mine.as_str(),
        live,
        "8-0",
        "8-12",
        "8",
        "8-x",
        "-1",
        "notes",
    ] {
        left(&under, name);
    }

    left_behind(&under, &running);

    let mut kept = vec![mine.as_str(), live, "8", "8-x", "-1", "notes"];
    kept.sort_unstable();
    assert_eq!(
        standing(&under),
        kept,
        "only the folders of the run that is gone, 8-0 and 8-12, were to go"
    );
}

#[test]
fn nothing_is_removed_where_the_machine_names_no_program_that_runs() {
    let scratch = Scratch::new("rooted-no-proc");
    let (under, running) = (scratch.join("held"), scratch.join("proc"));
    fs::create_dir_all(&running).expect("a place that names none");
    left(&under, "8-0");

    left_behind(&under, &running);
    left_behind(&scratch.join("none-yet"), &running);

    assert_eq!(
        standing(&under),
        ["8-0"],
        "a folder was removed where nothing says its run is gone"
    );
}

#[test]
fn words_that_name_no_file_are_held_by_nothing() {
    let words = ["flake#checks.x86_64-linux.a".to_owned()];
    assert!(
        Rooted::of(&words).is_none() && Rooted::of(&[]).is_none(),
        "a hold was made of words that hand Nix no file"
    );
}
