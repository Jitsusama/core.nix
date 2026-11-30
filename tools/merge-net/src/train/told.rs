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
//! `train/told.jsonl`. A rider with no address, asked outside a session,
//! is told nothing, as before.
//!
//! Each send runs in a transient unit of its own, started without waiting
//! for it, so the train never waits on the mesh: inside a landing a mesh
//! that doesn't answer would hold main 20 seconds a rider, and a train
//! that waited for its sends as it ended read as going all the while, so
//! a change that boarded then was left on a train that had stopped. A
//! send outlives the train that started it. Where no unit can be started,
//! the send runs in the train itself, bounded as ever.

use std::fs::OpenOptions;
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};

use serde_json::{Value, json};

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

/// What starts a send's unit: none in a test, so a case's sends run in
/// the test, where they're kept before it reads them.
#[cfg(not(test))]
const SYSTEMD_RUN: &str = "systemd-run";
#[cfg(test)]
const SYSTEMD_RUN: &str = "/nonexistent/systemd-run";

/// How long `mycelium send` may take before it's stopped untold, and how
/// long one that won't stop then has before it's killed.
const WAITED: [&str; 3] = ["-k", "5", "20"];

/// The sends this train has handed to units, so two in the same second
/// are each a unit of their own name.
static HANDED: AtomicUsize = AtomicUsize::new(0);

/// The mesh address of whoever asks `ready` now, if any.
pub(super) fn asker() -> Option<String> {
    let set = |name: &str| std::env::var(name).ok().filter(|value| !value.is_empty());
    address(set("MERGE_NET_TELL").as_deref(), set("PI_QUEST").as_deref())
}

/// The address an asker named by `told`, or on the quest `quest`, is
/// reached at, lowercased as the mesh names its groups; none for a word
/// that isn't one, so nothing reaches `mycelium` as an option or a unit's
/// name as anything but letters and digits.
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

/// What a rider at `head` from `branch` is told as it falls, `why`. It
/// gives no next step, since the why says it where one differs: a rider
/// the train reverted lands again only through a revert of the revert,
/// and asking `ready` of it would gate it alone for nothing.
pub(super) fn fell_word(head: &str, branch: &str, why: &str) -> String {
    format!(
        "merge-net's train let {branch} at {} fall, and it has left the train: {why}.",
        short(head)
    )
}

/// Tell `to` `text` on the mesh, keeping it in the train's record under
/// `root`, in a unit of its own.
pub(super) fn tell(root: &Path, to: Option<&str>, text: &str) {
    tell_with(root, &[SYSTEMD_RUN], &[MYCELIUM], to, text);
}

/// [`tell`], its unit started by `starter` and its send by `program`, each
/// with its words before those it's given.
fn tell_with(root: &Path, starter: &[&str], program: &[&str], to: Option<&str>, text: &str) {
    let Some(to) = to else {
        return;
    };
    let unit = format!(
        "merge-net-tell-{to}-{}-{}",
        crate::state::now(),
        HANDED.fetch_add(1, Ordering::Relaxed)
    );
    // A cgroup that can't be read names no slice, so the send's unit goes
    // in the user's app.slice: it still runs, only not beside the train.
    let cgroup = std::fs::read_to_string("/proc/self/cgroup").unwrap_or_default();
    let slice = crate::rerun::slice_of(&cgroup).unwrap_or("app.slice");
    let path = std::env::var("PATH").unwrap_or_default();
    let (first, rest) = starter.split_first().unwrap_or((&SYSTEMD_RUN, &[]));
    let handed = Command::new(first)
        .args(rest)
        .args(handed_words(&unit, slice, &path))
        .args(send_words(program, to, text))
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|status| status.success());
    if handed {
        keep(
            root,
            &json!({"at": crate::state::now(), "to": to, "text": text, "unit": unit}),
        );
    } else {
        // Without a unit, as where the user's manager can't be reached, the
        // send runs here rather than going untold, bounded as ever.
        tell_by(root, program, Some(to), text);
    }
}

/// The words before a send that start it as the transient unit `unit`,
/// in the slice `slice` the train runs in, finding programs by `path`.
/// It's started without waiting for it, so the train goes on at once. Not
/// collected, so a send that fails stays among the user's failed units,
/// to be seen; one that went is unloaded as it ends.
fn handed_words(unit: &str, slice: &str, path: &str) -> Vec<String> {
    vec![
        "--user".to_owned(),
        "--quiet".to_owned(),
        "--no-block".to_owned(),
        format!("--unit={unit}"),
        format!("--slice={slice}"),
        format!("--setenv=PATH={path}"),
        "--description=merge-net tells a rider's asker how it rode".to_owned(),
        "--".to_owned(),
    ]
}

/// The words that tell `to` `text` by `program`, its words before `send`,
/// as `mycelium send` takes it, stopped past [`WAITED`].
fn send_words(program: &[&str], to: &str, text: &str) -> Vec<String> {
    let mut words: Vec<String> = ["timeout"]
        .into_iter()
        .chain(WAITED)
        .chain(program.iter().copied())
        .chain(["send", "--from", "merge-net"])
        .chain(["--intent", "fyi", "--text", text])
        .map(str::to_owned)
        .collect();
    words.push(format!("peer.{to}"));
    words
}

/// Tell `to` `text` by `program` here, waiting for it, keeping whether it
/// went.
fn tell_by(root: &Path, program: &[&str], to: Option<&str>, text: &str) {
    let Some(to) = to else {
        return;
    };
    let words = send_words(program, to, text);
    let sent = Command::new(&words[0])
        .args(&words[1..])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|status| status.success());
    // Written rather than printed, since a full disk under the train's log
    // would panic eprintln, here in the landing that sends.
    if !sent {
        let _ = writeln!(
            std::io::stderr(),
            "merge-net: {to} wasn't told on the mesh: {text}"
        );
    }
    keep(
        root,
        &json!({"at": crate::state::now(), "to": to, "text": text, "sent": sent}),
    );
}

/// Keep `line` in the train's record of tellings under `root`, saying in
/// its log when it can't be.
fn keep(root: &Path, line: &Value) {
    let kept = OpenOptions::new()
        .create(true)
        .append(true)
        .open(folder(root).join("told.jsonl"))
        .and_then(|mut file| file.write_all(format!("{line}\n").as_bytes()));
    if let Err(error) = kept {
        let _ = writeln!(
            std::io::stderr(),
            "merge-net: telling {} wasn't kept: {error}",
            line["to"]
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The lines of the record of tellings under `root`, parsed.
    fn kept(root: &Path) -> Vec<Value> {
        std::fs::read_to_string(folder(root).join("told.jsonl"))
            .unwrap()
            .lines()
            .map(|line| serde_json::from_str(line).unwrap())
            .collect()
    }

    // A send goes to a unit of its own that the train doesn't wait for, as
    // systemd-run takes it, and the record names the unit; a unit that
    // can't be started leaves the send to run here.
    #[test]
    fn a_telling_is_handed_to_a_unit_of_its_own_or_sent_here_without_one() {
        let root = super::super::tests::root("told-handed");
        std::fs::create_dir_all(folder(&root)).unwrap();
        let heard = root.join("heard");
        // A stand-in read by sh rather than run itself, so no test writing
        // a program of its own can leave it busy as it starts.
        let starter = root.join("systemd-run");
        let script = format!("printf '%s\\n' \"$@\" > '{}'\n", heard.display());
        std::fs::write(&starter, script).unwrap();
        let stand_in = starter.to_string_lossy();
        let starting = ["/bin/sh", &*stand_in];
        tell_with(&root, &starting, &["mycelium"], Some("cgfuht"), "landed");
        let said: Vec<String> = std::fs::read_to_string(&heard)
            .unwrap()
            .lines()
            .map(str::to_owned)
            .collect();
        let at = said.iter().position(|word| word == "--");
        let (options, sent) = said.split_at(at.unwrap_or(said.len()));
        let named = |word: &String| word.starts_with("--unit=merge-net-tell-cgfuht-");
        assert!(
            options.iter().any(|word| word == "--no-block")
                && options.iter().any(named)
                && options.iter().all(|word| word != "--collect"),
            "the send's unit wasn't started unwaited, by name and kept if it fails: {options:?}"
        );
        // What the send's words are, mycelium's own, the case below pins.
        assert_eq!(
            sent[1..],
            send_words(&["mycelium"], "cgfuht", "landed")[..],
            "the unit wasn't given the send, bounded"
        );
        assert_eq!(
            sent[1..5],
            ["timeout", "-k", "5", "20"],
            "the send wasn't bounded"
        );
        tell_with(&root, &["/bin/false"], &[MYCELIUM], Some("ncfyok"), "fell");
        let lines = kept(&root);
        assert!(
            lines.len() == 2
                && lines[0]["unit"]
                    .as_str()
                    .is_some_and(|unit| options.contains(&format!("--unit={unit}")))
                && lines[1]["sent"] == false
                && lines[1]["to"] == "ncfyok",
            "a handed send didn't name its unit, or one no unit took wasn't sent here: {lines:?}"
        );
        std::fs::remove_dir_all(&root).unwrap();
    }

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
    fn a_telling_goes_as_mycelium_takes_it_and_each_is_kept_saying_whether_it_went() {
        let root = super::super::tests::root("told-by");
        std::fs::create_dir_all(folder(&root)).unwrap();
        let heard = root.join("heard");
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
        let fell = fell_word(&"c".repeat(40), "jitsusama/x", "it conflicts with main");
        assert!(
            fell.contains("it conflicts with main") && !fell.contains("ready"),
            "a fall wasn't told its why alone, without an order to ask again: {fell}"
        );
        tell_by(&root, &[MYCELIUM], Some("cgfuht"), &fell);
        tell_by(&root, &[MYCELIUM], None, "nobody");
        let lines = kept(&root);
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
