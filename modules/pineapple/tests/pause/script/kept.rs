//! How the scripts another machine runs keep a stop's record there:
//! synced before it takes its place and its folder after, and kept all
//! the same where there is no sync or it fails.

use std::fs;
use std::path::Path;
use std::sync::PoisonError;

use pineapple::pause;
use pineapple::pause::carry;

use super::super::carry::heard;
use super::super::shell::script_bare_with;
use super::super::{FORKS, scratch};

/// A mycelium that says starts stand open, and refused once asked.
const MYCELIUM: &str = "#!/bin/sh\ncase \"$2\" in\n\
    stop) echo '{\"Ok\":{\"Starts\":{\"stopped\":true}}}';;\n\
    *) echo '{\"Ok\":{\"Starts\":{\"stopped\":false}}}';;\nesac\n";

/// A sync that writes down what it is asked to sync as it stands then:
/// a file's name and first line, or the files in a folder. It is
/// written with nothing but what sh itself does.
const SYNC: &str = "#!/bin/sh\nfor f; do\nif [ -d \"$f\" ]; then\n\
    echo 'folder:' \"$f\"/*\nelse\nIFS= read -r first <\"$f\"\n\
    echo \"record: ${f##*/} $first\"\nfi\ndone >>\"$HOME/synced\"\n";

/// A sync that fails, saying why.
const FAILS: &str = "#!/bin/sh\necho 'sync: no such disk' >&2\nexit 1\n";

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

/// What the sync in `home` wrote down, forgotten once read.
fn synced(home: &Path) -> String {
    let synced = fs::read_to_string(home.join("synced")).unwrap_or_default();
    let _ = fs::remove_file(home.join("synced"));
    synced
}

#[test]
fn a_record_another_machine_keeps_is_synced_before_it_is_in_place_and_its_folder_after() {
    let home = scratch("script-kept-synced");
    let stops = home.join(".local/state/pineapple/stops");
    let at = |file: &str| stops.join(file).to_string_lossy().into_owned();
    let said = pause::record("stop-all-1", "here", 1);
    let made = [("mycelium", MYCELIUM), ("sync", SYNC)];
    let stop = script_bare_with(&home, &said, "stop", None, &made);
    assert_eq!(stop.ended, Some(0), "the stop takes: {:?}", stop.said);
    assert_eq!(
        synced(&home),
        format!(
            "record: stop-all-1.new {said}\nfolder: {} {}\n",
            at("stop-all-1.json"),
            at("stop-all-1.realms-noted")
        ),
        "a stop's record is synced whole beside its place, and its folder once it is in \
         place with nothing left beside it"
    );

    let record = heard("slack:C1:1.000000");
    let mut copy = record.clone();
    copy["carried_from"] = serde_json::json!("listener");
    let (ended, told) = bare(
        &home,
        &carry::script("slack-C1-1.000000", &record, "listener"),
    );
    assert_eq!(ended, Some(0), "the copy is kept: {told:?}");
    assert_eq!(
        synced(&home),
        format!(
            "record: slack-C1-1.000000.new {copy}\nfolder: {} {} {} {}\n",
            at("slack-C1-1.000000.json"),
            at("stop-all-1.json"),
            at("stop-all-1.realms-noted"),
            at("stop-all-1.stopped")
        ),
        "and so is the copy of a stop a reader gives it"
    );
    let _ = fs::remove_dir_all(&home);
}

#[test]
fn a_record_is_kept_there_unsaid_where_its_sync_fails_or_there_is_none() {
    let said = pause::record("stop-all-1", "here", 1);
    let record = heard("slack:C1:1.000000");
    for (name, sync) in [("script-kept-unsynced", FAILS), ("script-kept-no-sync", "")] {
        let home = scratch(name);
        let stops = home.join(".local/state/pineapple/stops");
        let made = [("mycelium", MYCELIUM), ("sync", sync)];
        let stop = script_bare_with(&home, &said, "stop", None, &made);
        assert_eq!(
            (stop.ended, stop.said.contains("sync")),
            (Some(0), false),
            "a stop whose record can't be synced ({name}) takes all the same, with nothing \
             said of the sync: {:?}",
            stop.said
        );
        assert_eq!(
            fs::read_to_string(stops.join("stop-all-1.json")).ok(),
            Some(format!("{said}\n")),
            "its record in place ({name})"
        );
        let (ended, told) = bare(
            &home,
            &carry::script("slack-C1-1.000000", &record, "listener"),
        );
        assert_eq!(
            (ended, told.contains("sync")),
            (Some(0), false),
            "and so does a copy given ({name}): {told:?}"
        );
        assert!(
            stops.join("slack-C1-1.000000.json").exists() && !home.join("synced").exists(),
            "which is in place too, by no sync that wrote anything down ({name})"
        );
        let _ = fs::remove_dir_all(&home);
    }
}
