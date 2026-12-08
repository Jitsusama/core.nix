//! How the scripts another machine runs keep a stop's record there: in
//! its place at once, then synced with its folder behind the script,
//! which waits for no sync, and kept all the same where there is no
//! sync or it fails.

use std::fs;
use std::io::Write;
use std::path::Path;
use std::sync::{PoisonError, mpsc};
use std::time::{Duration, Instant};

use pineapple::pause;
use pineapple::pause::carry;

use super::super::carry::heard;
use super::super::shell::script_bare_with;
use super::super::{FORKS, scratch};

/// A mycelium that says starts stand open, and refused once asked.
const MYCELIUM: &str = "#!/bin/sh\ncase \"$2\" in\n\
    stop) echo '{\"Ok\":{\"Starts\":{\"stopped\":true}}}';;\n\
    *) echo '{\"Ok\":{\"Starts\":{\"stopped\":false}}}';;\nesac\n";

/// A sync that writes down the files in each folder it is asked to
/// sync as it begins, waits at its gate, then writes down what let it
/// go and what it is asked to sync as it stands then: a file's name
/// and first line, or the files in a folder. It is written with
/// nothing but what sh itself does.
const SYNC: &str = "#!/bin/sh\nfor f; do\nif [ -d \"$f\" ]; then\n\
    echo 'begun:' \"$f\"/* >>\"$HOME/synced\"\nfi\ndone\n\
    IFS= read -r by <\"$HOME/gate\"\n{\n\
    echo \"let go $by\"\nfor f; do\nif [ -d \"$f\" ]; then\n\
    echo 'folder:' \"$f\"/*\nelse\nIFS= read -r first <\"$f\"\n\
    echo \"record: ${f##*/} $first\"\nfi\ndone\necho done\n} >>\"$HOME/synced\"\n";

/// A sync that fails, saying why.
const FAILS: &str = "#!/bin/sh\necho 'sync: no such disk' >&2\nexit 1\n";

/// All a script says on its error output where it ends well.
const BEGUN: &str = "pineapple: begun there\n";

/// What lets a sync go once the script that began it has answered.
const ANSWERED: &str = "once the script answered";

/// How long a script that waits for its sync is left waiting before
/// the sync is let go without it, and how long a sync let go has to
/// write down what it synced.
const WAITED: Duration = Duration::from_secs(20);

/// Runs `script` in `home` on the bare path a run of the stop's script
/// made there, answering how it ended and what it said on its error
/// output.
fn bare(home: &Path, script: &str) -> (Option<i32>, String) {
    let _held = FORKS.lock().unwrap_or_else(PoisonError::into_inner);
    let bin = home.join("bare");
    let ran = std::process::Command::new(bin.join("sh"))
        .arg("-c")
        .arg(script)
        .env("HOME", home)
        .env_remove("XDG_STATE_HOME")
        .env("PATH", &bin)
        .output()
        .expect("sh runs");
    (
        ran.status.code(),
        String::from_utf8_lossy(&ran.stderr).into_owned(),
    )
}

/// Runs `run` while the sync in `home` waits at its gate, lets the
/// sync go once `run` has answered, and answers `run`'s answer and
/// what the sync then wrote down. A run that waits for its sync
/// answers only once time alone has let the sync go, which the sync
/// writes down.
fn let_go<T>(home: &Path, run: impl FnOnce() -> T) -> (T, String) {
    let gate = home.join("gate");
    if !gate.exists() {
        let made = std::process::Command::new("mkfifo")
            .arg(&gate)
            .status()
            .expect("mkfifo runs");
        assert!(made.success(), "a gate is made at {}", gate.display());
    }
    // Opened to read as well as write, so neither this nor the sync
    // waits for the other to open it, and a line written is kept until
    // the sync reads it.
    let mut gate = fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(&gate)
        .expect("the gate opens");
    let mut late = gate.try_clone().expect("the gate opens twice");
    let (answered, waits) = mpsc::channel::<()>();
    let tired = std::thread::spawn(move || {
        if waits.recv_timeout(WAITED).is_err() {
            let _ = late.write_all(b"by time alone\n");
        }
    });
    let ran = run();
    let _ = answered.send(());
    writeln!(gate, "{ANSWERED}").expect("the sync is let go");
    let _ = tired.join();
    let by = Instant::now() + WAITED;
    loop {
        // Nothing there yet reads as nothing synced so far.
        let synced = fs::read_to_string(home.join("synced")).unwrap_or_default();
        if synced.ends_with("done\n") || Instant::now() > by {
            let _ = fs::remove_file(home.join("synced"));
            return (ran, synced);
        }
        std::thread::sleep(Duration::from_millis(10));
    }
}

#[test]
fn a_record_another_machine_keeps_is_in_place_at_once_and_synced_behind_the_script() {
    // A home with a space in its name, which each script must keep whole.
    let home = scratch("script kept synced");
    let stops = home.join(".local/state/pineapple/stops");
    let at = |file: &str| stops.join(file).to_string_lossy().into_owned();
    let said = pause::record("stop-all-1", "here", 1);
    let made = [("mycelium", MYCELIUM), ("sync", SYNC)];
    let marked = format!(
        "{} {} {}",
        at("stop-all-1.json"),
        at("stop-all-1.realms-noted"),
        at("stop-all-1.stopped")
    );
    let (stop, synced) = let_go(&home, || {
        script_bare_with(&home, &said, "stop", None, &made)
    });
    assert_eq!(
        (stop.ended, stop.said.as_str()),
        (Some(0), BEGUN),
        "the stop takes while its sync still waits"
    );
    assert_eq!(
        synced,
        format!(
            "begun: {marked}\nlet go {ANSWERED}\nrecord: stop-all-1.json {said}\n\
             folder: {marked}\ndone\n"
        ),
        "a stop's record is synced whole in its place, then its folder, by a sync begun \
         once its marks were made, which the script didn't wait for"
    );

    let record = heard("slack:C1:1.000000");
    let mut copy = record.clone();
    copy["carried_from"] = serde_json::json!("listener");
    let given = carry::script("slack-C1-1.000000", &record, "listener");
    let (ran, synced) = let_go(&home, || bare(&home, &given));
    assert_eq!(
        (ran.0, ran.1.as_str()),
        (Some(0), BEGUN),
        "the copy is kept while its sync still waits"
    );
    assert_eq!(
        synced,
        format!(
            "begun: {given} {marked}\nlet go {ANSWERED}\n\
             record: slack-C1-1.000000.json {copy}\nfolder: {given} {marked}\ndone\n",
            given = at("slack-C1-1.000000.json")
        ),
        "and so is the copy of a stop a reader gives it"
    );

    let (resume, synced) = let_go(&home, || {
        script_bare_with(&home, &said, "resume", None, &made)
    });
    assert_eq!(
        (resume.ended, resume.said.as_str()),
        (Some(0), BEGUN),
        "the resume takes while its sync still waits"
    );
    assert_eq!(
        synced,
        format!(
            "begun: {resumed}\nlet go {ANSWERED}\nrecord: stop-all-1.json {said}\n\
             folder: {resumed}\ndone\n",
            resumed = format!(
                "{} {} {} {} {}",
                at("slack-C1-1.000000.json"),
                at("stop-all-1.json"),
                at("stop-all-1.realms-noted"),
                at("stop-all-1.resumed"),
                at("stop-all-1.stopped")
            )
        ),
        "and the mark a resume leaves is synced as a stop's are"
    );
    let _ = fs::remove_dir_all(&home);
}

#[test]
fn a_record_is_kept_there_unsaid_where_its_sync_fails_or_there_is_none() {
    let said = pause::record("stop-all-1", "here", 1);
    let record = heard("slack:C1:1.000000");
    let mut copy = record.clone();
    copy["carried_from"] = serde_json::json!("listener");
    for (name, sync) in [("script-kept-unsynced", FAILS), ("script-kept-no-sync", "")] {
        let home = scratch(name);
        let stops = home.join(".local/state/pineapple/stops");
        let kept = |file: &str| fs::read_to_string(stops.join(file)).ok();
        let made = [("mycelium", MYCELIUM), ("sync", sync)];
        let stop = script_bare_with(&home, &said, "stop", None, &made);
        assert_eq!(
            (stop.ended, stop.said.as_str()),
            (Some(0), BEGUN),
            "a stop whose record can't be synced ({name}) takes all the same, and says \
             nothing more than one that can"
        );
        assert_eq!(
            (
                kept("stop-all-1.json"),
                stops.join("stop-all-1.stopped").exists()
            ),
            (Some(format!("{said}\n")), true),
            "its record in place and agents' starts asked refused ({name})"
        );
        let (ended, told) = bare(
            &home,
            &carry::script("slack-C1-1.000000", &record, "listener"),
        );
        assert_eq!(
            (ended, told.as_str()),
            (Some(0), BEGUN),
            "and so does a copy given ({name})"
        );
        assert_eq!(
            (
                kept("slack-C1-1.000000.json"),
                home.join("bare/sync").exists()
            ),
            (Some(format!("{copy}\n")), !sync.is_empty()),
            "which is in place too, with only the sync the case names on its path ({name})"
        );
        let _ = fs::remove_dir_all(&home);
    }
}
