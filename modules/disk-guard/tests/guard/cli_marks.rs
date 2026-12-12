//! What a keep, an unkeep and a clear write of the status file's
//! holders, run beside a guard that wrote the file before them: the
//! command knows the asks only by their files, and the guard knows
//! which of them it made.

use crate::cli::{Machine, write_file};
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

/// Every folder asked cleared under `state`, by its asks' files.
pub(crate) fn asked(state: &Path) -> Vec<PathBuf> {
    disk_guard::clears::clearing_but(state, &BTreeSet::new())
}

/// A folder of each of `names` on `machine`, by its whole path.
fn folders<const N: usize>(machine: &Machine, names: [&str; N]) -> [PathBuf; N] {
    names.map(|name| {
        let folder = machine.root.join(name);
        fs::create_dir_all(&folder).unwrap();
        folder.canonicalize().unwrap()
    })
}

/// A status file the guard wrote at `written`, holding each of
/// `folders` with whether it said a clear of it waits or is under way.
fn told(machine: &Machine, written: f64, folders: &[(&Path, bool)]) {
    let holders: Vec<serde_json::Value> = folders
        .iter()
        .map(|(folder, clearing)| {
            serde_json::json!({
                "path": folder, "bytes": 4096, "owner": { "kind": "other", "name": "photos" },
                "name": "~/photos", "clearable": true, "clears": 4096, "clearing": clearing,
                "why": null, "kept": null,
                "says": "~/photos holds 4.0 KiB, of which 4.0 KiB can be cleared now."
            })
        })
        .collect();
    let status = serde_json::json!({
        "version": 2, "heartbeat": written, "says": "", "filesystems": [], "cleared": [],
        "last": null, "frozen": [], "writer": null, "notice": null, "holders_at": 1.0,
        "holders": holders
    });
    write_file(&machine.env.status, &status.to_string());
}

/// Whether each holder of the status file says it clears, in order.
fn clearing(machine: &Machine) -> Vec<bool> {
    let status: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(&machine.env.status).unwrap()).unwrap();
    let holders = status["holders"].as_array().unwrap();
    holders
        .iter()
        .map(|holder| holder["clearing"] == true)
        .collect()
}

// A clear made whose ask's file can't be let go clears no longer, and
// only the guard that made it knows: the command marked by the files
// alone, so any keep, unkeep or clear run while such a file stood
// wrote its holder back as clearing until the guard's next write, up
// to a heartbeat on, and the launcher offered no clear of it then.
// The guard wrote its status with every ask older than it in hand, so
// the command leaves such a folder as the file says it and marks
// only what was asked since.
#[test]
fn a_command_leaves_a_folder_asked_before_the_status_as_the_guard_said_it() {
    let machine = Machine::new();
    let state = &machine.env.state;
    let [made, waits, gone, fresh] = folders(&machine, ["made", "waits", "gone", "fresh"]);
    disk_guard::clears::ask(state, &made, 5.0).unwrap();
    disk_guard::clears::ask(state, &waits, 6.0).unwrap();
    // As the guard wrote it after both: one clear made, its file
    // standing; one waiting; and one whose ask has gone since.
    let said = [
        (made.as_path(), false),
        (waits.as_path(), true),
        (gone.as_path(), true),
        (fresh.as_path(), false),
    ];
    told(&machine, 10.0, &said);
    let kept = machine.run(&format!("keep {} the old camera's copies", gone.display()));
    assert_eq!((kept.0, kept.2.as_str()), (0, ""), "the keep");
    assert_eq!(
        clearing(&machine),
        [false, true, false, false],
        "a keep wrote a made clear's folder back as clearing, or lost one that waits, or \
         kept one whose ask is gone"
    );
    let cleared = machine.run(&format!("clear {}", fresh.display()));
    assert_eq!((cleared.0, cleared.2.as_str()), (0, ""), "the clear");
    assert_eq!(
        clearing(&machine),
        [false, true, false, true],
        "a clear asked since the status isn't marked, or it marked more than its own"
    );
    // A status that says no time it was written is no word on any ask.
    told(&machine, f64::NAN, &said);
    let let_go = machine.run(&format!("unkeep {}", gone.display()));
    assert_eq!((let_go.0, let_go.2.as_str()), (0, ""), "the unkeep");
    assert_eq!(
        clearing(&machine),
        [true, true, false, true],
        "beside a status of no time, each folder asked isn't marked as the files say"
    );
}

// A folder whose clear was made and whose file stays reads as not
// clearing, so it is the one most likely asked for again: the second
// ask is one since the status, and marks it whatever the status says
// of the first. An ask dated the very second the status was written
// is one the guard may not have listed, so it is one asked since.
#[test]
fn a_folder_asked_again_since_the_status_clears_though_an_earlier_asks_file_stays() {
    let machine = Machine::new();
    let state = &machine.env.state;
    let [again, edge, kept] = folders(&machine, ["again", "edge", "kept"]);
    disk_guard::clears::ask(state, &again, 5.0).unwrap();
    disk_guard::clears::ask(state, &again, 20.0).unwrap();
    disk_guard::clears::ask(state, &edge, 10.0).unwrap();
    let said = [again, edge, kept.clone()];
    told(
        &machine,
        10.0,
        &said.each_ref().map(|folder| (folder.as_path(), false)),
    );
    let ran = machine.run(&format!("keep {} the old camera's copies", kept.display()));
    assert_eq!((ran.0, ran.2.as_str()), (0, ""), "the keep");
    assert_eq!(
        clearing(&machine),
        [true, true, false],
        "a folder asked again since the status went by its first ask's file alone, or \
         one asked the second the status was written counted as asked before it"
    );
}

// A clear's ask is dated before its file is saved, so a status the
// guard writes inside that save is later than the ask and holds no
// word of it, as any status is after a clock set back: the command
// ended saying it clears a folder its status said it didn't, until
// the guard's next write. It marks the folder it asked for itself,
// whatever the times say.
#[test]
fn a_clear_marks_its_own_folder_though_the_status_is_dated_after_its_ask() {
    let machine = Machine::new();
    let [own, made] = folders(&machine, ["own", "made"]);
    disk_guard::clears::ask(&machine.env.state, &made, 5.0).unwrap();
    // A status dated long after any clock reads now.
    told(
        &machine,
        1e18,
        &[(own.as_path(), false), (made.as_path(), false)],
    );
    let cleared = machine.run(&format!("clear {}", own.display()));
    assert_eq!((cleared.0, cleared.2.as_str()), (0, ""), "the clear");
    assert_eq!(
        clearing(&machine),
        [true, false],
        "a clear left its own folder unmarked beside a status dated after its ask, or \
         marked one whose clear the guard said it made"
    );
}
