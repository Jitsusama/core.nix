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
//!
//! Each send runs on a thread of its own, so the train never waits on the
//! mesh inside a landing, which merges from outside wait out: a mesh that
//! doesn't answer would otherwise hold main 20 seconds a rider. The train
//! waits for its sends ([`settle`]) only as it ends or hands over, each
//! bounded by `timeout`.

use std::fs::OpenOptions;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Condvar, Mutex, PoisonError};
use std::time::Duration;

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

/// How long `mycelium send` may take before it's stopped untold, and how
/// long one that won't stop then has before it's killed.
const WAITED: [&str; 3] = ["-k", "5", "20"];

/// How many sends are still running, and the signal each gives as it
/// ends, waited on by [`settle`]. A count rather than the threads
/// themselves, so one settling can't take another's to wait on and
/// return while its own still run.
static SENDING: (Mutex<usize>, Condvar) = (Mutex::new(0), Condvar::new());

/// The longest [`settle`] waits: past each send's own bound, 25 seconds,
/// so only a send that lost its count, as a panic would, is given up on,
/// rather than the train never exiting and nothing merging behind it.
const SETTLED_LONGEST: Duration = Duration::from_secs(30);

/// One running send's share of [`SENDING`], given back as it's dropped,
/// so a send that panics gives it back too.
struct Sending;

impl Sending {
    fn start() -> Self {
        *SENDING.0.lock().unwrap_or_else(PoisonError::into_inner) += 1;
        Self
    }
}

impl Drop for Sending {
    fn drop(&mut self) {
        let (count, ended) = &SENDING;
        let mut running = count.lock().unwrap_or_else(PoisonError::into_inner);
        *running = running.saturating_sub(1);
        ended.notify_all();
    }
}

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
/// `root`, on a thread of its own.
pub(super) fn tell(root: &Path, to: Option<&str>, text: &str) {
    tell_with(root, &[MYCELIUM], to, text);
}

/// [`tell`], by `program` as [`tell_by`] takes it.
fn tell_with(root: &Path, program: &[&str], to: Option<&str>, text: &str) {
    let Some(to) = to else {
        return;
    };
    let sending = Sending::start();
    let (owned_root, owned_to, owned_text): (PathBuf, String, String) =
        (root.into(), to.into(), text.into());
    let owned_program: Vec<String> = program.iter().map(|&word| word.to_owned()).collect();
    let spawned = std::thread::Builder::new()
        .name("merge-net-tell".to_owned())
        .spawn(move || {
            let _sending = sending;
            let program: Vec<&str> = owned_program.iter().map(String::as_str).collect();
            tell_by(&owned_root, &program, Some(&owned_to), &owned_text);
        });
    // A thread the system refuses would otherwise end the train mid-landing
    // over an fyi, so the send goes here instead, bounded as ever. The
    // refused closure, and the share it held, are dropped with the error.
    if spawned.is_err() {
        tell_by(root, program, Some(to), text);
    }
}

/// Wait for every send still running, so none is cut short as the train
/// ends or hands over.
pub(super) fn settle() {
    let (count, ended) = &SENDING;
    let running = count.lock().unwrap_or_else(PoisonError::into_inner);
    let (left, waited) = ended
        .wait_timeout_while(running, SETTLED_LONGEST, |running| *running > 0)
        .unwrap_or_else(PoisonError::into_inner);
    if waited.timed_out() {
        let _ = writeln!(
            std::io::stderr(),
            "merge-net: {} of the train's tells still ran after {} s, so it went on without them",
            *left,
            SETTLED_LONGEST.as_secs()
        );
    }
}

/// Tell `to` `text` by `program`, its words before `send`, as
/// `mycelium send` takes it.
fn tell_by(root: &Path, program: &[&str], to: Option<&str>, text: &str) {
    let Some(to) = to else {
        return;
    };
    let sent = Command::new("timeout")
        .args(WAITED)
        .args(program)
        .args(["send", "--from", "merge-net", "--intent", "fyi"])
        .args(["--text", text, &format!("peer.{to}")])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|status| status.success());
    // Written rather than printed, since a full disk under the train's log
    // would panic eprintln, here or in the landing that sends inline.
    if !sent {
        let _ = writeln!(
            std::io::stderr(),
            "merge-net: {to} wasn't told on the mesh: {text}"
        );
    }
    let line = json!({"at": crate::state::now(), "to": to, "text": text, "sent": sent});
    let kept = OpenOptions::new()
        .create(true)
        .append(true)
        .open(folder(root).join("told.jsonl"))
        .and_then(|mut file| file.write_all(format!("{line}\n").as_bytes()));
    if let Err(error) = kept {
        let _ = writeln!(
            std::io::stderr(),
            "merge-net: telling {to} wasn't kept: {error}"
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // A send that panics, as eprintln does on a full disk, gives its share
    // back as it unwinds, so the train settles rather than never exiting.
    #[test]
    fn a_send_that_panics_leaves_the_train_to_settle() {
        let sending = Sending::start();
        let panicked = std::thread::spawn(move || {
            let _sending = sending;
            panic!("a send that can't write");
        })
        .join();
        assert!(panicked.is_err(), "the stand-in send didn't panic");
        let began = std::time::Instant::now();
        settle();
        assert!(
            began.elapsed() < SETTLED_LONGEST,
            "settle waited out its bound on a send that had panicked"
        );
    }

    // A send still running holds the train's end until it ends, and its
    // end wakes the train at once, rather than settle returning mid-send
    // or waiting out its bound.
    #[test]
    fn the_train_settles_as_its_send_ends() {
        let root = super::super::tests::root("told-settles");
        std::fs::create_dir_all(folder(&root)).unwrap();
        let program = root.join("mycelium");
        // A send that takes a second, long past settle's start, so a guard
        // dropped early lets settle return before its line is kept.
        std::fs::write(&program, "sleep 1\n").unwrap();
        let stand_in = program.to_string_lossy();
        tell_with(&root, &["/bin/sh", &stand_in], Some("cgfuht"), "landed");
        let began = std::time::Instant::now();
        settle();
        // A record not yet written reads as no line kept, which the count
        // below says is what went wrong.
        let kept = std::fs::read_to_string(folder(&root).join("told.jsonl")).unwrap_or_default();
        assert_eq!(
            kept.lines().count(),
            1,
            "settle returned before the send it waited on was kept: {kept:?}"
        );
        assert!(
            began.elapsed() < SETTLED_LONGEST,
            "settle waited out its bound rather than being woken as the send ended"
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
        let fell = fell_word(&"c".repeat(40), "jitsusama/x", "it conflicts with main");
        assert!(
            fell.contains("it conflicts with main") && !fell.contains("ready"),
            "a fall wasn't told its why alone, without an order to ask again: {fell}"
        );
        tell_by(&root, &[MYCELIUM], Some("cgfuht"), &fell);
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
