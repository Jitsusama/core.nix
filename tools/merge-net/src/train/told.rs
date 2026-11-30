//! Each rider's asker, told on the mesh when the train lands its change or
//! lets it fall. A rider learned either only by asking `ready` again: on
//! 30 November SS241B heard of #7327's 13:21 landing at 15:08, and #7484
//! fell twice before its owner, NCFYOK, heard it had fallen once.
//!
//! `ready` keeps the asker's mesh address in its rider's file as `tell`:
//! `MERGE_NET_TELL` when it's set, as for a run asked on another's behalf,
//! or else the last part of the quest `PI_QUEST` names, the address its
//! sessions answer to. The train sends that address one fyi by
//! `mycelium send` as the rider lands or falls, and keeps each in
//! `train/told.jsonl`, saying whether it went. A rider with no address,
//! asked outside a session, is told nothing, as before.

use std::fs::OpenOptions;
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

use serde_json::json;

use super::folder;
use crate::state::short;

/// The most characters a mesh address holds: a quest's six, or a
/// session's eight.
const LONGEST: usize = 12;

/// What tells the mesh: none in a test, so a case's riders reach no peer.
#[cfg(not(test))]
const MYCELIUM: &str = "mycelium";
#[cfg(test)]
const MYCELIUM: &str = "/nonexistent/mycelium";

/// How long `mycelium send` may take before the train goes on untold.
const WAITED: &str = "20";

/// The mesh address of whoever asks `ready` now, if any.
pub(super) fn asker() -> Option<String> {
    let set = |name: &str| std::env::var(name).ok().filter(|value| !value.is_empty());
    address(set("MERGE_NET_TELL").as_deref(), set("PI_QUEST").as_deref())
}

/// The address an asker named by `told`, or on the quest `quest`, is
/// reached at, lowercased as the mesh names its groups; none for a word
/// that isn't one, so nothing reaches `mycelium` as an option.
fn address(told: Option<&str>, quest: Option<&str>) -> Option<String> {
    let word = told.or_else(|| quest?.rsplit('-').next())?;
    let fits = (4..=LONGEST).contains(&word.len())
        && word.chars().all(|letter| letter.is_ascii_alphanumeric());
    fits.then(|| word.to_ascii_lowercase())
}

/// What a rider at `head` from `branch` is told as it lands, main then at
/// `landed`.
pub(super) fn landed_word(head: &str, branch: &str, landed: &str) -> String {
    format!(
        "merge-net's train landed {branch} at {} on main, which holds it from {} on; \
         nothing more to ask of it.",
        short(head),
        short(landed)
    )
}

/// What a rider at `head` from `branch` is told as it falls, `why`.
pub(super) fn fell_word(head: &str, branch: &str, why: &str) -> String {
    format!(
        "merge-net's train let {branch} at {} fall, so it runs again alone: {why}. Ask \
         `merge-net ready` of it again to start that run.",
        short(head)
    )
}

/// Tell `to` `text` on the mesh, keeping it in the train's record under
/// `root`.
pub(super) fn tell(root: &Path, to: Option<&str>, text: &str) {
    tell_by(root, &[MYCELIUM], to, text);
}

/// Tell `to` `text` by `program`, its words before `send`, as
/// `mycelium send` takes it.
fn tell_by(root: &Path, program: &[&str], to: Option<&str>, text: &str) {
    let Some(to) = to else {
        return;
    };
    let sent = Command::new("timeout")
        .arg(WAITED)
        .args(program)
        .args(["send", "--from", "merge-net", "--intent", "fyi"])
        .args(["--text", text, &format!("peer.{to}")])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|status| status.success());
    if !sent {
        eprintln!("merge-net: {to} wasn't told on the mesh: {text}");
    }
    let line = json!({"at": crate::state::now(), "to": to, "text": text, "sent": sent});
    let kept = OpenOptions::new()
        .create(true)
        .append(true)
        .open(folder(root).join("told.jsonl"))
        .and_then(|mut file| file.write_all(format!("{line}\n").as_bytes()));
    if let Err(error) = kept {
        eprintln!("merge-net: telling {to} wasn't kept: {error}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_asker_is_told_at_the_address_it_names_or_its_quests() {
        assert_eq!(
            address(Some("CGFUHT"), Some("QEST-1-80ECO2")),
            Some("cgfuht".to_owned()),
            "the address named for the asker wasn't the one told"
        );
        assert_eq!(
            address(None, Some("QEST-20261105-80ECO2")),
            Some("80eco2".to_owned()),
            "an asker on a quest wasn't told at its quest's address"
        );
        assert_eq!(
            address(None, None),
            None,
            "an asker outside a session was told"
        );
        for word in ["--help", "a b", "x", "peer.1234", "0123456789abc"] {
            assert_eq!(
                address(Some(word), None),
                None,
                "{word:?} read as an address"
            );
        }
    }

    #[test]
    fn a_rider_is_told_what_landed_it_or_why_it_fell_and_each_telling_is_kept() {
        let root = super::super::tests::root("told-by");
        std::fs::create_dir_all(folder(&root)).unwrap();
        let heard = root.join("heard");
        // A stand-in read by sh rather than run itself, so no test writing
        // a program of its own can leave it busy as it starts.
        let program = root.join("mycelium");
        let script = format!("printf '%s\\n' \"$@\" > '{}'\n", heard.display());
        std::fs::write(&program, script).unwrap();
        let word = landed_word(&"a".repeat(40), "jitsusama/x", "bbbbbbbbbbbb");
        let stand_in = program.to_string_lossy();
        tell_by(&root, &["/bin/sh", &stand_in], Some("cgfuht"), &word);
        let said = std::fs::read_to_string(&heard).unwrap();
        assert_eq!(
            said,
            format!("send\n--from\nmerge-net\n--intent\nfyi\n--text\n{word}\npeer.cgfuht\n"),
            "the asker wasn't sent the landing as mycelium takes it"
        );
        tell_by(&root, &[MYCELIUM], Some("cgfuht"), "fell");
        tell_by(&root, &[MYCELIUM], None, "nobody");
        let kept = std::fs::read_to_string(folder(&root).join("told.jsonl")).unwrap();
        let lines: Vec<serde_json::Value> = kept
            .lines()
            .map(|line| serde_json::from_str(line).unwrap())
            .collect();
        assert_eq!(
            lines.len(),
            2,
            "a rider without an address had a telling kept"
        );
        assert_eq!(
            (lines[0]["sent"].as_bool(), lines[1]["sent"].as_bool()),
            (Some(true), Some(false)),
            "a telling kept didn't say whether it went"
        );
        std::fs::remove_dir_all(&root).unwrap();
    }
}
