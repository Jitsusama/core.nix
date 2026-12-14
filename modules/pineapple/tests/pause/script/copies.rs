//! How the script another machine runs for a copy of a stop writes
//! it: under a name of the run's own, renamed into place, and with
//! nothing of its own left beside the stops however the run ends.

use std::fs;
use std::io::Write;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::PoisonError;
use std::time::Duration;

use pineapple::pause::carry;
use test_pace::Timed;

use super::super::carry::heard;
use super::super::shell::{on_path, shell};
use super::super::{FORKS, scratch};
use super::kept::{BEGUN, WAITED, bare, pipe};

/// A rename that says it is asked, under a name of its own, waits to
/// be told to go on, and then does what stands where `THEN` does.
const WAITS: &str = "#!/bin/sh\n: >\"$HOME/moving.$$\"\n\
    IFS= read -r by <\"$HOME/moved\"\nTHEN\n";

/// A rename that fails, saying why.
const UNMOVED: &str = "#!/bin/sh\necho 'mv: no room' >&2\nexit 1\n";

/// A rename that sends the shell that asked it the signal `SIG`, as
/// a run is stopped there, and then does what stands where `THEN`
/// does: nothing, a failure of its own, or the real rename.
const ENDS: &str = "#!/bin/sh\nkill -SIG \"$PPID\"\nTHEN\n";

/// What a run a signal stopped says as it ends.
const STOPPED: &str = "pineapple: stopped by a signal\n";

/// A realm no file's name takes as it is, and a shell reads as more.
/// Its slash is what holds that a realm goes as a file's name takes
/// it: the rest is one word to a shell either way, as each of a
/// run's words is.
const ODD: &str = "it's $(: >\"$HOME/ran\") a/b";

/// The real rename, as a script's line.
fn real() -> String {
    format!("exec '{}' \"$@\"", on_path("mv").to_string_lossy())
}

/// A bare path in `home` for a copy's script, with `rename` as its
/// `mv` and no sync.
fn bare_with(home: &Path, rename: &str) {
    let bin = home.join("bare");
    fs::create_dir_all(&bin).expect("a bare bin folder");
    for program in ["sh", "mkdir", "rm"] {
        // The shell the cases run under stands as that path's sh.
        let named = if program == "sh" {
            shell()
        } else {
            program.to_owned()
        };
        std::os::unix::fs::symlink(on_path(&named), bin.join(program)).expect("on the path");
    }
    let _held = FORKS.lock().unwrap_or_else(PoisonError::into_inner);
    crate::shell_written::program(&bin.join("mv"), rename);
}

/// The files in `home`'s stops folder, in name order.
fn kept_in(home: &Path) -> Vec<String> {
    let stops = home.join(".local/state/pineapple/stops");
    let mut files: Vec<String> = fs::read_dir(stops)
        .expect("the stops folder")
        .flatten()
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect();
    files.sort();
    files
}

/// A run of `script` begun under `home`'s bare path, what it says of
/// errors kept to be read.
fn begun(home: &Path, script: &str) -> Child {
    let _held = FORKS.lock().unwrap_or_else(PoisonError::into_inner);
    let bin = home.join("bare");
    Command::new(bin.join("sh"))
        .arg("-c")
        .arg(script)
        .env("HOME", home)
        .env_remove("XDG_STATE_HOME")
        .env("PATH", &bin)
        .stderr(Stdio::piped())
        .spawn()
        .expect("sh runs")
}

/// How many renames under `home` are asked and waiting, each with its
/// copy written, once `runs` are or the wait for them is out.
fn renaming(home: &Path, runs: usize) -> usize {
    let asked = || {
        let files = fs::read_dir(home).expect("the home").flatten();
        let waits = |file: &fs::DirEntry| file.file_name().to_string_lossy().starts_with("moving.");
        files.filter(waits).count()
    };
    let since = Timed::start();
    while since.within(WAITED) && asked() < runs {
        std::thread::sleep(Duration::from_millis(5));
    }
    asked()
}

#[test]
fn two_runs_of_a_copys_script_at_once_each_put_it_whole_and_leave_nothing_beside_it() {
    let rows = [
        // The one case that holds the shell's number in the name: with
        // none, these two would write one file between them.
        ("script copy twice at once", [None, None], ["", ""]),
        (
            "script copy in two realms at once",
            [Some("work"), Some("personal")],
            [".personal", ".work"],
        ),
    ];
    for (folder, realms, own) in rows {
        let home = scratch(folder);
        bare_with(&home, &WAITS.replacen("THEN", &real(), 1));
        let mut moved = pipe(&home, "moved");
        let record = heard("slack:C1:1.000000");
        let runs = realms.map(|realm| {
            let given = carry::script("slack-C1-1.000000", &record, "listener", realm);
            begun(&home, &given)
        });
        let together = renaming(&home, 2);
        // What each wrote its copy under, less its shell's number.
        let written: Vec<String> = kept_in(&home)
            .iter()
            .map(|file| {
                file.trim_end_matches(|c: char| c.is_ascii_digit())
                    .to_owned()
            })
            .collect();
        for _ in 0..2 {
            writeln!(moved).expect("a rename is let go");
        }
        let ended: Vec<(Option<i32>, String)> = runs
            .into_iter()
            .map(|run| {
                let ran = run.wait_with_output().expect("the run ends");
                (
                    ran.status.code(),
                    String::from_utf8_lossy(&ran.stderr).into_owned(),
                )
            })
            .collect();

        let mut copy = record.clone();
        copy["carried_from"] = serde_json::json!("listener");
        let stops = home.join(".local/state/pineapple/stops");
        assert_eq!(
            (
                (together, written),
                ended,
                kept_in(&home),
                fs::read_to_string(stops.join("slack-C1-1.000000.json")).ok()
            ),
            (
                (
                    2,
                    own.map(|realm| format!("slack-C1-1.000000.new{realm}."))
                        .to_vec()
                ),
                vec![(Some(0), BEGUN.to_owned()), (Some(0), BEGUN.to_owned())],
                vec!["slack-C1-1.000000.json".to_owned()],
                Some(format!("{copy}\n"))
            ),
            "two runs of one copy's script, as a machine two realms list is given \
             at once, each write the copy under a name of their own, which holds \
             the realm each is asked in ahead of its shell's number, and rename \
             it into place: neither fails for the other's rename, the copy is \
             whole, and nothing is left beside it ({folder})"
        );
        let _ = fs::remove_dir_all(&home);
    }
}

#[test]
fn a_copys_script_writes_a_record_a_shell_could_change_as_it_is() {
    let home = scratch("script copy odd record");
    bare_with(&home, &format!("#!/bin/sh\n{}\n", real()));
    let mut record = heard("slack:C1:1.000000");
    // A break, backslashes an echo may read, marks a printf fills
    // in, and commands a shell would run.
    record["words"] =
        serde_json::json!("one\ntwo \\n \\c %s %d -n $(: >\"$HOME/ran\") `: >\"$HOME/ran\"` it's");
    let given = carry::script("slack-C1-1.000000", &record, "listener", None);

    let (ended, said) = bare(&home, &given);

    let mut copy = record.clone();
    copy["carried_from"] = serde_json::json!("listener");
    let stops = home.join(".local/state/pineapple/stops");
    let kept = fs::read_to_string(stops.join("slack-C1-1.000000.json")).ok();
    assert_eq!(
        (ended, said.as_str(), kept, home.join("ran").exists()),
        (Some(0), BEGUN, Some(format!("{copy}\n")), false),
        "a record whose words hold a line's break, backslashes, a printf's \
         marks and a shell's commands is written to the letter, as one word \
         the script prints and nothing reads: a message from Slack holds any \
         of them"
    );
    let _ = fs::remove_dir_all(&home);
}

#[test]
fn a_copys_script_leaves_none_of_its_own_beside_the_stops_however_it_ends() {
    let ends = |signal: &str, then: &str| ENDS.replace("SIG", signal).replace("THEN", then);
    let kept = vec!["slack-C1-1.000000.json".to_owned()];
    let unmoved = (Some(1), "mv: no room\n", Vec::new());
    let stopped = (Some(1), STOPPED, Vec::new());
    let rows = [
        ("script copy unmoved", UNMOVED.to_owned(), None, unmoved),
        (
            "script copy hung up on",
            ends("HUP", ""),
            None,
            stopped.clone(),
        ),
        (
            "script copy told unread",
            ends("PIPE", ""),
            None,
            stopped.clone(),
        ),
        (
            "script copy stopped",
            ends("TERM", ""),
            None,
            stopped.clone(),
        ),
        // Its rename failing as it is stopped, as one stopped with it.
        (
            "script copy stopped unmoved",
            ends("TERM", "exit 1"),
            None,
            stopped,
        ),
        // Its rename done all the same, the copy is in place.
        (
            "script copy stopped late",
            ends("TERM", &real()),
            None,
            (Some(1), STOPPED, kept.clone()),
        ),
        (
            "script copy odd realm",
            format!("#!/bin/sh\n{}\n", real()),
            Some(ODD),
            (Some(0), "", kept),
        ),
    ];
    for (folder, rename, realm, (ends, why, left)) in rows {
        let home = scratch(folder);
        bare_with(&home, &rename);
        let record = heard("slack:C1:1.000000");
        let given = carry::script("slack-C1-1.000000", &record, "listener", realm);

        let (ended, said) = bare(&home, &given);

        assert_eq!(
            (ended, said, kept_in(&home), home.join("ran").exists()),
            (ends, format!("{BEGUN}{why}"), left, false),
            "a run that wrote its copy and couldn't rename it, or was stopped as \
             it did by a signal its shell can catch, fails, saying why, and takes \
             what it wrote away as it ends, so a failure each minute leaves no \
             file for each; one stopped as its rename lands leaves the copy in \
             place and no other; and a realm is named as a file takes it, so \
             none is a path or a command of the shell's ({folder})"
        );
        let _ = fs::remove_dir_all(&home);
    }
}

#[test]
fn a_copys_run_stopped_with_nobody_left_to_read_it_leaves_nothing_it_wrote() {
    for signal in ["HUP", "TERM"] {
        let home = scratch(&format!("script copy unread {signal}"));
        let ends = format!("kill -{signal} \"$PPID\"");
        bare_with(&home, &WAITS.replacen("THEN", &ends, 1));
        let mut moved = pipe(&home, "moved");
        let record = heard("slack:C1:1.000000");
        let given = carry::script("slack-C1-1.000000", &record, "listener", None);
        let mut run = begun(&home, &given);
        let asked = renaming(&home, 1);
        {
            // No child of this program stands between its fork and
            // its start, holding the reader too, as it is let go.
            let _held = FORKS.lock().unwrap_or_else(PoisonError::into_inner);
            drop(run.stderr.take());
        }

        writeln!(moved).expect("the rename is let go");
        let ended = run.wait().expect("the run ends").code();

        assert_eq!(
            (asked, ended, kept_in(&home)),
            (1, Some(1), Vec::new()),
            "a run stopped once nobody reads what it says, as one whose link \
             dropped, can't say it was stopped, and ends all the same by itself, \
             taking what it wrote away, and never of the signal its own words \
             raise ({signal})"
        );
        let _ = fs::remove_dir_all(&home);
    }
}
