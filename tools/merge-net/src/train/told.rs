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
//! send outlives the train that started it. Starting its unit is bounded
//! too; where none starts, the telling is kept as not handed and the
//! train goes on, since sending in the landing instead would hold main on
//! the mesh for every rider. The record names each unit, whose journal
//! says how its send ended.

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

/// What starts a send's unit: none in a test, so a case's tellings are
/// kept as not handed and reach no peer.
#[cfg(not(test))]
const SYSTEMD_RUN: &str = "systemd-run";
#[cfg(test)]
const SYSTEMD_RUN: &str = "/nonexistent/systemd-run";

/// How long `mycelium send` may take before it's stopped untold, and how
/// long one that won't stop then has before it's killed.
const WAITED: [&str; 3] = ["-k", "5", "20"];

/// How long starting a send's unit may take, inside a landing, before
/// it's stopped and the telling kept as not handed.
const STARTING: [&str; 3] = ["-k", "2", "5"];

/// The sends this train has handed to units, so two in the same second
/// are each a unit of their own name.
static HANDED: AtomicUsize = AtomicUsize::new(0);

/// The mesh address of whoever asks `ready` now, if any.
pub(super) fn asker() -> Option<String> {
    let set = |name: &str| std::env::var(name).ok().filter(|value| !value.is_empty());
    address(set("MERGE_NET_TELL").as_deref(), set("PI_QUEST").as_deref())
}

/// The address an asker named by `told`, or on the quest `quest`, is
/// reached at, lowercased as the mesh names its groups. A named address
/// may carry the mesh's own `peer.` before it; one that isn't an address
/// leaves the quest's, and none at all is none, so nothing reaches
/// `mycelium` as an option or a unit's name as anything but letters and
/// digits.
fn address(told: Option<&str>, quest: Option<&str>) -> Option<String> {
    let fits = |word: &str| {
        (4..=LONGEST).contains(&word.len())
            && word.chars().all(|letter| letter.is_ascii_alphanumeric())
    };
    told.map(|word| word.strip_prefix("peer.").unwrap_or(word))
        .filter(|word| fits(word))
        .or_else(|| quest?.rsplit('-').next().filter(|word| fits(word)))
        .map(str::to_ascii_lowercase)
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

/// What a rider at `head` from `branch` is told when it fell, `why`, and
/// the train could keep no trace of it: the one place that is said where
/// its asker reads it, since the disk that refused the trace refuses the
/// train's log its words too.
pub(super) fn stays_word(head: &str, branch: &str, why: &str) -> String {
    format!(
        "merge-net's train let {branch} at {} fall and could keep no trace of it, as on \
         a full disk under its state, so it stays aboard and the train starts no run \
         until one is kept, when you are told it left: {why}.",
        short(head)
    )
}

/// What a rider at `head` from `branch` is told when its train stops
/// with it aboard, its ride failed as `why` says: no train goes for it
/// until a `ready` starts one, and it was told at boarding to wait.
pub(super) fn stopped_word(head: &str, branch: &str, why: &str) -> String {
    format!(
        "merge-net's train stopped with {branch} at {} still aboard, as its ride failed: \
         {why}. No train goes for it now: ask merge-net ready of it again, which starts \
         one.",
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
    let words = starting_words(starter, &unit, slice, &path, program, to, text);
    let handed = Command::new(&words[0])
        .args(&words[1..])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|status| status.success());
    // Written rather than printed, since a full disk under the train's log
    // would panic eprintln, here in the landing that sends.
    if !handed {
        let _ = writeln!(
            std::io::stderr(),
            "merge-net: no unit started to tell {to} on the mesh: {text}"
        );
    }
    keep(
        root,
        &json!({"at": crate::state::now(), "to": to, "text": text, "unit": unit, "handed": handed}),
    );
}

/// The words that start, by `starter` and bounded by [`STARTING`], the
/// unit `unit` telling `to` `text` by `program`: [`handed_words`], then
/// [`send_words`].
fn starting_words(
    starter: &[&str],
    unit: &str,
    slice: &str,
    path: &str,
    program: &[&str],
    to: &str,
    text: &str,
) -> Vec<String> {
    ["timeout"]
        .into_iter()
        .chain(STARTING)
        .chain(starter.iter().copied())
        .map(str::to_owned)
        .chain(handed_words(unit, slice, path))
        .chain(send_words(program, to, text))
        .collect()
}

/// The words before a send that start it as the transient unit `unit`,
/// in the slice `slice` the train runs in, finding programs by `path`.
/// It's started without waiting for it, so the train goes on at once.
/// Collected, so a send that fails leaves no failed unit behind for
/// cadence to count as down for good; its journal, under the name the
/// record keeps, says how it ended.
fn handed_words(unit: &str, slice: &str, path: &str) -> Vec<String> {
    vec![
        "--user".to_owned(),
        "--quiet".to_owned(),
        "--no-block".to_owned(),
        "--collect".to_owned(),
        // The text as told, never with the manager's environment put in
        // for a `$` it holds.
        "--expand-environment=no".to_owned(),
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

    /// The words the stand-in starter under `root` heard on its `n`th
    /// start, split at `--` into the unit's options and its send.
    fn heard(root: &Path, n: usize) -> (Vec<String>, Vec<String>) {
        let said: Vec<String> = std::fs::read_to_string(root.join(format!("heard-{n}")))
            .unwrap()
            .lines()
            .map(str::to_owned)
            .collect();
        let at = said
            .iter()
            .position(|word| word == "--")
            .unwrap_or(said.len());
        let (options, sent) = said.split_at(at);
        (options.to_vec(), sent.iter().skip(1).cloned().collect())
    }

    // A send goes to a unit of its own, collected, in the train's slice and
    // the user's manager, that the train doesn't wait for, and the record
    // names the unit.
    #[test]
    fn a_telling_is_handed_to_a_unit_of_its_own_or_kept_as_not_handed() {
        let root = super::super::tests::root("told-handed");
        std::fs::create_dir_all(folder(&root)).unwrap();
        // A stand-in read by sh rather than run itself, so no test writing
        // a program of its own can leave it busy as it starts. It writes
        // each start's words to a file of their own.
        let starter = root.join("systemd-run");
        let script = format!(
            "n=$(ls '{0}' | grep -c '^heard-')\nprintf '%s\\n' \"$@\" > '{0}/heard-'\"$n\"\n",
            root.display()
        );
        std::fs::write(&starter, script).unwrap();
        let stand_in = starter.to_string_lossy();
        let starting = ["/bin/sh", &*stand_in];
        tell_with(&root, &starting, &["mycelium"], Some("cgfuht"), "landed");
        tell_with(&root, &starting, &["mycelium"], Some("cgfuht"), "again");
        let (options, sent) = heard(&root, 0);
        let (later, _) = heard(&root, 1);
        let unit_of = |options: &[String]| {
            options
                .iter()
                .find_map(|word| word.strip_prefix("--unit=").map(str::to_owned))
        };
        let unit = unit_of(&options).unwrap_or_default();
        assert!(
            unit.starts_with("merge-net-tell-cgfuht-") && unit_of(&later) != Some(unit.clone()),
            "two sends to one asker weren't each a unit of its own name: {options:?} {later:?}"
        );
        for word in [
            "--user",
            "--no-block",
            "--collect",
            "--expand-environment=no",
        ] {
            assert!(
                options.iter().any(|said| said == word),
                "the send's unit wasn't started with {word}: {options:?}"
            );
        }
        assert!(
            options.iter().any(|word| word.starts_with("--slice=")),
            "the send's unit wasn't put in the train's slice: {options:?}"
        );
        assert_eq!(
            sent,
            send_words(&["mycelium"], "cgfuht", "landed"),
            "the unit wasn't given the send"
        );
        let lines = kept(&root);
        assert!(
            lines.len() == 2 && lines[0]["unit"] == unit.as_str() && lines[0]["handed"] == true,
            "a handed send didn't name its unit: {lines:?}"
        );
        std::fs::remove_dir_all(&root).unwrap();
    }

    // A unit that can't be started leaves the telling kept as not handed,
    // with nothing sent from the landing, then or a little after, as a
    // send spawned there would be.
    #[test]
    fn a_telling_no_unit_took_sends_nothing_from_the_landing() {
        let root = super::super::tests::root("told-not-handed");
        std::fs::create_dir_all(folder(&root)).unwrap();
        let mark = root.join("sent-here");
        let mycelium = root.join("mycelium");
        std::fs::write(&mycelium, format!("touch '{}'\n", mark.display())).unwrap();
        let marking = mycelium.to_string_lossy();
        let program = ["/bin/sh", &*marking];
        // The send's own words leave the mark when they run, so its absence
        // below says they didn't.
        let words = send_words(&program, "ncfyok", "fell");
        let ran = Command::new(&words[0]).args(&words[1..]).status().unwrap();
        assert!(
            ran.success() && mark.exists(),
            "the send's words left no mark when run"
        );
        std::fs::remove_file(&mark).unwrap();
        tell_with(&root, &["/bin/false"], &program, Some("ncfyok"), "fell");
        for _ in 0..10 {
            assert!(
                !mark.exists(),
                "a telling no unit took was sent from the landing"
            );
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
        let lines = kept(&root);
        assert!(
            lines.len() == 1 && lines[0]["handed"] == false && lines[0]["to"] == "ncfyok",
            "a telling no unit took wasn't kept as such: {lines:?}"
        );
        std::fs::remove_dir_all(&root).unwrap();
    }

    // Starting the unit and the send in it are each stopped past their
    // bound, so neither a manager nor a mesh that doesn't answer holds a
    // landing.
    #[test]
    fn starting_a_send_and_the_send_itself_are_each_bounded() {
        let words = starting_words(
            &["systemd-run"],
            "u",
            "s.slice",
            "/bin",
            &["m"],
            "a1b2",
            "t",
        );
        assert_eq!(
            words[..5],
            ["timeout", "-k", "2", "5", "systemd-run"],
            "starting the send's unit wasn't bounded"
        );
        let at = words
            .iter()
            .position(|word| word == "--")
            .unwrap_or(words.len());
        assert_eq!(
            words[at + 1..at + 5],
            ["timeout", "-k", "5", "20"],
            "the send in its unit wasn't bounded"
        );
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
        assert_eq!(
            address(Some("peer.CGFUHT"), None),
            Some("cgfuht".to_owned()),
            "an address named as the mesh names it wasn't the one told"
        );
        for word in ["--help", "a b", "x", "peer.--help", "0123456789abc"] {
            assert_eq!(
                address(Some(word), None),
                None,
                "{word:?} read as an address"
            );
            assert_eq!(
                address(Some(word), Some("QEST-1-80ECO2")),
                Some("80eco2".to_owned()),
                "{word:?}, refused, left its asker's quest untold"
            );
        }
    }

    #[test]
    fn a_telling_goes_as_mycelium_takes_it_and_a_fall_gives_only_its_why() {
        let root = super::super::tests::root("told-by");
        std::fs::create_dir_all(folder(&root)).unwrap();
        let word = landed_word(&"a".repeat(40), "jitsusama/x", &"b".repeat(40));
        assert!(
            word.contains(&format!("jitsusama/x at {}", "a".repeat(12)))
                && word.contains(&format!("from {} on", "b".repeat(12))),
            "a landing didn't name its branch, its head and main's commit: {word}"
        );
        let said = send_words(&["mycelium"], "cgfuht", &word);
        let sending = [
            "mycelium",
            "send",
            "--from",
            "merge-net",
            "--intent",
            "fyi",
            "--text",
        ];
        assert!(
            said[4..11] == sending && said[11] == word && said[12] == "peer.cgfuht",
            "the asker wasn't sent the landing as mycelium takes it: {said:?}"
        );
        let fell = fell_word(&"c".repeat(40), "jitsusama/x", "it conflicts with main");
        assert!(
            fell.contains("it conflicts with main") && !fell.contains("ready"),
            "a fall wasn't told its why alone, without an order to ask again: {fell}"
        );
        tell_with(&root, &["/bin/true"], &[MYCELIUM], None, "nobody");
        assert!(
            !folder(&root).join("told.jsonl").exists(),
            "a rider without an address had a telling kept"
        );
        std::fs::remove_dir_all(&root).unwrap();
    }
}
