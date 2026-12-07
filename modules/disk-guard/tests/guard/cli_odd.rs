//! The command line on a folder whose name isn't UTF-8, as one unpacked
//! from an old archive is named: `cli`'s keeps and clears reach it by the
//! name it has, and mark it in the status by its bytes.

use crate::cli::{Machine, write_file};
use std::ffi::{OsStr, OsString};
use std::fs;
use std::os::unix::ffi::OsStrExt;
use std::path::Path;
use terminal_kit::Room;

/// Runs the words a shell would hand the guard, put as `main` puts them
/// for the kit, which takes only text.
fn run(machine: &Machine, words: &[&OsStr]) -> (i32, String, String) {
    let given = words.iter().map(|word| OsString::from(*word));
    let words = disk_guard::cli::arguments(given)
        .into_iter()
        .map(|word| word.into_string().expect("a word the kit would refuse"))
        .collect();
    machine.run_words(words, Room::Unbounded)
}

/// A status file whose holders are `folders`, each told as the account's
/// guard tells it: by its text, and by its bytes where they aren't UTF-8.
fn holding(machine: &Machine, folders: &[&Path]) {
    let holders: Vec<serde_json::Value> = folders
        .iter()
        .map(|folder| {
            let mut holder = serde_json::json!({
                "path": folder.to_string_lossy(), "bytes": 4096,
                "owner": { "kind": "other", "name": "photos" }, "name": "~/photos",
                "clearable": true, "clears": 4096, "why": null, "kept": null,
                "says": "~/photos holds 4.0 KiB, of which 4.0 KiB can be cleared now."
            });
            if folder.to_str().is_none() {
                holder["path_raw"] = serde_json::json!(folder.as_os_str().as_bytes());
            }
            holder
        })
        .collect();
    let status = serde_json::json!({
        "version": 2, "heartbeat": 1.0, "says": "", "filesystems": [], "cleared": [],
        "last": null, "frozen": [], "writer": null, "notice": null, "holders_at": 1.0,
        "holders": holders
    });
    write_file(&machine.env.status, &status.to_string());
}

fn holders(machine: &Machine) -> Vec<serde_json::Value> {
    let status: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(&machine.env.status).unwrap()).unwrap();
    status["holders"].as_array().unwrap().clone()
}

// The kit refused a word that isn't UTF-8 before the guard read it, so
// such a folder could be neither kept nor cleared by its name, and the
// keeps' file holding one to the byte was reached by nothing. And the
// status, read back by its text alone, marked the folder beside it whose
// name is that text, a replacement character where the byte was, and
// left the folder kept showing unkept, its clear still offered.
#[test]
fn a_folder_whose_name_isnt_utf8_is_kept_cleared_and_let_go_by_its_name() {
    let machine = Machine::new();
    let odd = machine.root.join(crate::odd(b"caf\xe9"));
    let beside = machine.root.join("caf\u{fffd}");
    fs::create_dir_all(&odd).unwrap();
    fs::create_dir_all(&beside).unwrap();
    holding(&machine, &[&odd, &beside]);
    let shown = odd.to_string_lossy().into_owned();
    let folder = odd.as_os_str();
    let word = OsStr::new;

    let kept = run(
        &machine,
        &[
            word("keeps"),
            folder,
            word("add"),
            word("the"),
            word("only"),
        ],
    );
    assert_eq!(
        kept,
        (0, format!("Kept {shown}: the only.\n"), String::new())
    );
    let keeps = disk_guard::keeps::load(&machine.env.state).unwrap();
    assert_eq!(
        keeps.keys().collect::<Vec<_>>(),
        [&odd],
        "the keep wasn't on the folder named"
    );
    let told = holders(&machine);
    assert_eq!(
        (&told[0]["kept"]["reason"], &told[1]["kept"]),
        (&"the only".into(), &serde_json::Value::Null),
        "the status didn't mark the folder kept, and it alone: {told:?}"
    );
    assert_eq!(
        (&told[0]["path"], &told[0]["path_raw"]),
        (&shown.as_str().into(), &odd.as_os_str().as_bytes().into()),
        "a holder read back and marked lost its text or its bytes: {told:?}"
    );
    assert!(
        told[1].get("path_raw").is_none(),
        "a holder whose path is its text was given bytes: {told:?}"
    );

    let (code, _, err) = run(&machine, &[word("clear"), folder]);
    assert_eq!(code, 1, "{err}");
    assert!(err.contains("you keep it: the only"), "{err}");

    let let_go = run(
        &machine,
        &[word("keeps"), word("--"), folder, word("remove")],
    );
    assert_eq!(
        let_go,
        (0, format!("No longer kept: {shown}.\n"), String::new())
    );
    assert_eq!(
        holders(&machine)[0]["kept"],
        serde_json::Value::Null,
        "a folder no longer kept is still told as kept"
    );

    let cleared = run(&machine, &[word("clear"), word("--json"), folder]);
    assert_eq!(
        (cleared.0, serde_json::from_str(&cleared.1).ok()),
        (
            0,
            Some(serde_json::json!({"schema": "disk-guard.clear/1", "path": shown}))
        ),
        "{}",
        cleared.2
    );
    assert_eq!(disk_guard::clears::clearing(&machine.env.state), [odd]);
    let told = holders(&machine);
    assert_eq!(
        (&told[0]["clearing"], &told[1]["clearing"]),
        (&true.into(), &false.into()),
        "the status didn't mark the folder clearing, and it alone: {told:?}"
    );
}

// Only a path is read by its bytes: a word that is no path and isn't
// UTF-8 is still asked wrongly, as the kit says of any, rather than
// kept as a reason nobody can read.
#[test]
fn a_word_that_isnt_utf8_and_names_no_path_is_still_refused() {
    let machine = Machine::new();
    let photos = machine.root.join("photos");
    fs::create_dir_all(&photos).unwrap();
    let (odd, word) = (crate::odd(b"caf\xe9"), OsStr::new);
    for words in [
        &[
            word("keeps"),
            photos.as_os_str(),
            word("add"),
            odd.as_os_str(),
        ][..],
        &[
            word("keep"),
            photos.as_os_str(),
            word("for"),
            odd.as_os_str(),
        ],
        &[word("journal"), word("--since"), odd.as_os_str()],
        &[odd.as_os_str()],
    ] {
        let (code, out, err) = run(&machine, words);
        assert_eq!((code, out.as_str()), (64, ""), "{words:?}: {err}");
        assert!(
            err.contains("isn't UTF-8 text") && err.contains("caf\u{fffd}"),
            "{words:?} wasn't refused as the kit refuses it: {err}"
        );
    }
    assert_eq!(
        disk_guard::keeps::load(&machine.env.state).unwrap().len(),
        0,
        "a keep was made for a reason nobody can read"
    );
}
