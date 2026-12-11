//! What uses each source is kept whole and then by what changed since
//! (`src/uses_kept.rs`): what a guard reads of the two as it starts, and
//! what its saves write. The file's own cases hold the two files'
//! every turn; these hold a guard to them.

use crate::daemon::{CALM, Home, NEW, OLD, tick, wall};
use disk_guard::clock::Tick;
use disk_guard::replaced::Uses;
use disk_guard::uses_kept::{self, CHANGED, Saved, WHOLE};
use std::fs;
use std::os::unix::fs::MetadataExt;
use std::path::Path;
use std::sync::Mutex;

/// What the two files hold, and the whole's inode, which every whole
/// written changes; then the answers' inode, which every save changes.
fn written(state: &Path) -> ((Vec<u8>, u64, Vec<u8>), u64) {
    let whole = state.join(WHOLE);
    (
        (
            fs::read(&whole).unwrap(),
            fs::metadata(&whole).unwrap().ino(),
            fs::read(state.join(CHANGED)).unwrap(),
        ),
        fs::metadata(state.join("finished.json")).unwrap().ino(),
    )
}

#[test]
fn a_guard_whose_saves_change_nothing_writes_what_uses_each_source_once() {
    // Nothing fills, so nothing is taken, and the guard never listens,
    // so nothing is heard: what uses each source stays as it was read.
    let home = Home::new();
    let (config, deps) = home.replaced_build("0%");
    let state = home.root.join("state");
    let mut uses = Uses::default();
    uses.watching(&deps, wall() - 3.0 * 86_400.0);
    disk_guard::state::save(&state.join(WHOLE), &uses).unwrap();
    let mut guard = home.guard(config);
    guard.step(&tick(), &CALM).unwrap();
    let (before, mut answers) = written(&state);
    // Each step late enough after the last that the guard saves.
    for after in [400.0, 800.0, 1200.0] {
        let later = Tick {
            wall: wall() + after,
            ..tick()
        };
        guard.step(&later, &CALM).unwrap();
        let (after, saved) = written(&state);
        assert_ne!(
            saved, answers,
            "the guard saved nothing at this step, so this case tests nothing"
        );
        answers = saved;
        assert_eq!(
            after, before,
            "a save where nothing changed wrote what uses each source again"
        );
    }
    assert_eq!(home.uses(), uses, "what the guard kept isn't what it read");
}

#[test]
fn an_open_kept_as_a_change_is_read_by_the_guard_started_next() {
    // Two crates watched for three days: by the whole alone nothing
    // opened either's older build, and both go. One's was opened an
    // hour ago, which only a line of changes says.
    let home = Home::new();
    let (config, deps) = home.replaced_build("100%");
    let unopened = home.replaced_crate("other");
    let state = home.root.join("state");
    let library = deps.join(format!("libapp-{OLD}.rlib"));
    let (uses, mut kept) = uses_kept::read(&state);
    let uses = Mutex::new(uses);
    for watched in [&deps, &unopened] {
        uses.lock()
            .unwrap()
            .watching(watched, wall() - 3.0 * 86_400.0);
    }
    // Many more opened days ago: a whole large beside one change.
    for file in 0..200 {
        let other = home.root.join(format!("elsewhere/lib{file}.rlib"));
        uses.lock().unwrap().opened(&other, wall() - 4.0 * 86_400.0);
    }
    assert_eq!(
        kept.save(&uses, wall() - 7200.0).unwrap(),
        Saved::Whole,
        "a first save wrote no whole"
    );
    uses.lock().unwrap().opened(&library, wall() - 3600.0);
    assert_eq!(
        kept.save(&uses, wall() - 3600.0).unwrap(),
        Saved::Changes,
        "one open beside a large whole wasn't kept as a line, so this case tests nothing"
    );
    let mut guard = home.guard(config);
    guard.step(&tick(), &CALM).unwrap();
    assert!(
        !unopened.join(format!("libother-{OLD}.rlib")).exists(),
        "a replaced build unopened for days stayed, so this case tests nothing"
    );
    assert!(
        library.exists(),
        "a replaced build opened an hour ago, as a change kept says, went as unopened"
    );
    assert!(
        deps.join(format!("libapp-{NEW}.rlib")).exists(),
        "the newest build went"
    );
}
