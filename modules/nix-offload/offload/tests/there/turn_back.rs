//! A machine's four turns for changed-checks runs of its own, held by
//! the case, and a run here that gives its turn back once its shell says
//! it has evaluated (`src/changed/turns/back.rs`).
//!
//! The cases in `src` prove the watch with a turn made by hand. What
//! joins it to a run is that the run holds the turn it took for as long
//! as its shell goes on, and tells the shell where to say so: a turn
//! dropped as the shell started, or one never watched, passed them all
//! (council 000004 of #12668, F28, F34, F35 and F48).

use super::{Changed, GATE_KEPT, NO_SECOND, SH, executable, git_alone};
use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::Command;

/// Makes `changed`'s machine one that builds for itself with its four
/// turns here held, each naming this test's process as the run holding
/// it, as a run here writes it: the turns, and the folder its marks are
/// in.
pub(super) fn four_held_here(changed: &Changed) -> (Vec<fs::File>, PathBuf) {
    fs::remove_file(changed.offload.join("store")).unwrap();
    executable(&changed.bin.join("sh"), SH);
    fs::write(changed.bin.join("says"), "changed  a\n").unwrap();
    let config = changed.folder.path().join("nix-offload");
    fs::create_dir_all(&config).unwrap();
    fs::write(config.join("builds-itself"), "").unwrap();
    // A runtime folder is used only when it's this account's alone, and
    // a temp folder under one with a default ACL is made open to a group.
    let alone = std::os::unix::fs::PermissionsExt::from_mode(0o700);
    fs::set_permissions(changed.folder.path(), alone).unwrap();
    let turns = changed.folder.path().join("nix-offload-there");
    fs::create_dir_all(&turns).unwrap();
    let held = (1..=4)
        .map(|turn| {
            let mut file = fs::File::create(turns.join(format!("changed_here-{turn}"))).unwrap();
            file.lock().unwrap();
            let pid = std::process::id();
            writeln!(file, "pid {pid}, a changed-checks run here from 1000").unwrap();
            file
        })
        .collect();
    (held, config)
}

/// What has a changed-checks run wait for its turn here, as merge-net's
/// gates and main's keeper set it.
pub(super) const WAITS_HERE: (&str, &str) = ("NIX_OFFLOAD_WAITS_HERE", "1");

/// sh as a run that goes on after it has evaluated: the first started
/// says so where it was told to, if `speaks` stands beside it, says on
/// the `began` pipe that it began, and goes on until a letter comes on
/// the `go` pipe. Any started after it ends at once, as a run with
/// nothing to build.
const GOES_ON: &str = r#"#!/bin/sh
here=$(dirname "$0")
[ "$1" = -c ] || exit 64
cat > /dev/null
if mkdir "$here/first" 2> /dev/null; then
  [ ! -f "$here/speaks" ] || printf e > "$CHANGED_CHECKS_EVALUATED"
  printf b > "$here/began"
  head -c 1 "$here/go" > /dev/null
fi
cat "$here/says"
"#;

/// A pipe at `path`, held open both ways: a letter written to it waits
/// for whoever reads, and a read of it waits for a letter.
fn pipe(path: &Path) -> fs::File {
    let made = Command::new("mkfifo").arg(path).status().unwrap();
    assert!(made.success(), "no pipe at {}", path.display());
    fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(path)
        .unwrap()
}

/// Writes its letter to its pipe when it goes, however it goes: a case
/// that panics on its way still tells whoever waits on the pipe, so it
/// fails by its own words where it would have stood for good with a
/// shell, or its own wait, never told to end (council 000008 of #12763,
/// F42).
struct Says<'pipe>(&'pipe fs::File, u8);

impl Drop for Says<'_> {
    fn drop(&mut self) {
        let mut pipe = self.0;
        let _ = pipe.write_all(&[self.1]);
    }
}

/// What a second run that waits `longest` seconds for a turn ended as
/// and said, and what the first run said, where three of the four turns
/// are held and the first run's shell goes on until the second has
/// ended.
fn beside_a_run_that_goes_on(speaks: bool, longest: &str) -> (Option<i32>, String, String) {
    let changed = Changed::new();
    let (mut held, _) = four_held_here(&changed);
    held.pop();
    executable(&changed.bin.join("sh"), GOES_ON);
    if speaks {
        fs::write(changed.bin.join("speaks"), "").unwrap();
    }
    let began = pipe(&changed.bin.join("began"));
    let go = pipe(&changed.bin.join("go"));
    std::thread::scope(|scope| {
        // Dropped where this is left, a panic's way too, and before the
        // scope waits for the first run, whose shell reads it to end.
        let goes = Says(&go, b'g');
        let first = scope.spawn(|| {
            // Wakes the wait below where the shell never began, or the
            // run couldn't be started at all.
            let _wakes = Says(&began, b'x');
            changed.run(&GATE_KEPT).0
        });
        let mut letter = [0_u8; 1];
        (&began).read_exact(&mut letter).unwrap();
        // Judged before the second starts: with the first over and its
        // turn free, the second's shell would be the one that goes on,
        // waiting for a letter this never reaches the writing of.
        if letter != *b"b" {
            let first = first.join().unwrap();
            panic!("the first run's shell never began: {first:?}");
        }
        // A change not committed, so the second sends a commit of its
        // own: a run asked the same at the first's commit is its twin,
        // and would wait for it to end rather than for a turn.
        fs::write(changed.tree.join("flake.nix"), "{ } # the second's").unwrap();
        let waits = [WAITS_HERE, ("NIX_OFFLOAD_WAITS_HERE_LONGEST", longest)];
        let (second, _) = changed.ran(&[], &GATE_KEPT, Path::new(NO_SECOND), &waits);
        let went_on = !first.is_finished();
        // Said before anything is judged, so no case is left waiting on
        // a shell that was never told to end.
        drop(goes);
        let first = first.join().unwrap();
        assert!(went_on, "the first run ended before the second: {first:?}");
        assert_eq!(first.status.code(), Some(0), "{first:?}");
        let said = String::from_utf8_lossy(&first.stderr).into_owned();
        let seconds = String::from_utf8_lossy(&second.stderr).into_owned();
        (second.status.code(), seconds, said)
    })
}

#[test]
fn a_changed_run_here_that_says_it_has_evaluated_lets_a_fifth_run_beside_its_build() {
    let (second, seconds, said) = beside_a_run_that_goes_on(true, "60");
    assert_eq!(
        second,
        Some(0),
        "a run was kept out by one that had evaluated, which said: {said}\n{seconds}"
    );
    assert!(
        said.contains("nix-offload: this run has evaluated, ")
            && said.contains("so its changed-checks turn here is given back while it builds\n"),
        "a turn given back wasn't said: {said}"
    );
    assert!(
        !said.contains("was held to its end"),
        "a turn given back was said to be held to the end: {said}"
    );
}

#[test]
fn a_changed_run_here_that_says_nothing_holds_its_turn_while_its_shell_goes_on() {
    let (second, seconds, said) = beside_a_run_that_goes_on(false, "1");
    assert_eq!(
        second,
        Some(75),
        "a run was let in beside one still evaluating, which said: {said}"
    );
    // Every run nothing took ends 75, so the second says why it did.
    // Not the second it names: a look that lands late on a busy host
    // says 2 s, and would read as another reason (F43).
    assert!(
        seconds.contains("this run waited ")
            && seconds.contains(" s for a changed-checks turn here and none was let go"),
        "the second run ended 75 for another reason than the turn held: {seconds}"
    );
    assert!(
        said.contains(
            "nix-offload: this run's changed-checks turn here was held to its end: no word \
             came that it had evaluated\n"
        ),
        "a turn held to the end wasn't said: {said}"
    );
}

#[test]
fn a_changed_run_here_whose_shell_cant_start_says_nothing_of_a_turn_held() {
    // Council 000007 of #12763, F4 and F10: a run that took a turn and
    // never began held it through nothing, and the words would be the
    // first its asker read of a shell that couldn't start.
    let changed = Changed::new();
    let (mut held, _) = four_held_here(&changed);
    held.pop();
    fs::remove_file(changed.bin.join("sh")).unwrap();
    let path = format!(
        "{}:{}",
        changed.bin.display(),
        git_alone(changed.folder.path()).display()
    );
    let (ran, _) = changed.ran(&[], &GATE_KEPT, Path::new(NO_SECOND), &[("PATH", &path)]);
    let said = String::from_utf8_lossy(&ran.stderr);
    assert!(
        said.contains("changed-checks couldn't be run here: its shell, sh: "),
        "{ran:?}"
    );
    assert!(
        !said.contains("was held to its end"),
        "a run that never began was said to hold its turn to its end: {said}"
    );
}
