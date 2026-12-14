//! A quest shared and waited for, as the harness's spawn runs it: the
//! command prints one JSON line however the wait ends, and exits non-zero
//! unless the machine holds the quest.
//!
//! Long because each test runs the command over a home of its own and
//! reads the line it answers with, and one of a worker stands a node's
//! socket up to answer it.

use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixListener;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

use mycelium::share::ledger::Ledgers;
use serde_json::Value;

const QUEST: &str = "QEST-20261115-5XF89V";

/// `mycelium share` on kestrel, with no node and told no worker
/// socket, its folders under `home`.
fn share(home: &Path, args: &[&str]) -> (Output, Value) {
    on_kestrel(home, "share", args)
}

/// `mycelium COMMAND` of the quest on kestrel, as [`share`].
fn on_kestrel(home: &Path, command: &str, args: &[&str]) -> (Output, Value) {
    let ran = Command::new(env!("CARGO_BIN_EXE_mycelium"))
        .args(["--realm", "work", command, QUEST, "--machine", "kestrel"])
        .args(args)
        .env("HOME", home)
        .env("XDG_RUNTIME_DIR", home.join("r"))
        .env("XDG_STATE_HOME", home.join("s"))
        .env("XDG_DATA_HOME", home.join("d"))
        .env("XDG_CACHE_HOME", home.join("k"))
        .env_remove("MYCELIUM_WORKER_SOCKET")
        .stdin(Stdio::null())
        .output()
        .expect("mycelium runs");
    let [out, said] = [&ran.stdout, &ran.stderr].map(|bytes| String::from_utf8_lossy(bytes));
    let line: Value = serde_json::from_slice(&ran.stdout)
        .unwrap_or_else(|error| panic!("no JSON line ({error}) in {out:?}; it said: {said}"));
    (ran, line)
}

/// The quest's record under `home`, for a share there to find.
fn recorded(home: &Path) {
    let record = home
        .join("d/pi/agentic-harness.pi/quest-workflow/quests")
        .join(QUEST);
    fs::create_dir_all(&record).expect("its record made");
    fs::write(record.join("README.md"), "# Shared\n").expect("its README written");
}

#[test]
fn a_share_to_a_machine_gives_it_the_quest_and_to_no_name_is_refused() {
    let home = tempfile::tempdir().expect("a home");
    let home = home.path();
    let record = home
        .join("d/pi/agentic-harness.pi/quest-workflow/quests")
        .join(QUEST);
    fs::create_dir_all(&record).expect("its record made");
    fs::write(record.join("README.md"), "# Shared\n").expect("its README written");
    let given = home.join("s/mycelium/given");

    let (ran, line) = share(home, &["--to", "skiff", "--wait", "--within", "1"]);
    assert_eq!(line["reason"], "no-node", "with no node: {line}");
    assert!(!ran.status.success(), "and so not held");
    assert!(
        given.join("skiff").join(QUEST).exists(),
        "a share to skiff gives it the quest, so a worker there is served it"
    );

    let (ran, line) = share(home, &["--to", "../tern", "--wait", "--within", "1"]);
    assert!(!ran.status.success(), "a share to no machine's name fails");
    assert_eq!(line["reason"], "refused", "{line}");
    assert!(
        !home.join("s/mycelium/tern").exists(),
        "and writes nothing outside the gifts' folder"
    );
}

#[test]
fn a_wait_says_why_in_a_json_line_and_fails_unless_held() {
    let home = tempfile::tempdir().expect("a home");
    let home = home.path();
    let record = home
        .join("d/pi/agentic-harness.pi/quest-workflow/quests")
        .join(QUEST);
    fs::create_dir_all(&record).expect("its record made");
    fs::write(record.join("README.md"), "# Shared\n").expect("its README written");

    let (ran, line) = share(home, &["--to", "kestrel", "--wait"]);
    assert!(!ran.status.success(), "this machine is refused");
    assert_eq!(line["held"], false);
    assert_eq!(line["reason"], "refused", "{line}");

    let (ran, line) = share(home, &["--to", "skiff", "--wait", "--within", "1"]);
    assert!(
        !ran.status.success(),
        "with no node, nothing is known of skiff"
    );
    assert_eq!(line["reason"], "no-node", "{line}");
    assert_eq!(line["files"], 1, "{line}");
    assert_eq!(line["holding"], 0, "{line}");
    assert_eq!(line["lacking"][0], "record/README.md", "{line}");
    assert!(
        String::from_utf8_lossy(&ran.stderr)
            .contains("so whether a link reaches skiff isn't known"),
        "why is said on stderr too"
    );
}

// WCJQSG 657c58e9 (2): a share begun is stopped with no node restart,
// from one machine or from all, and nothing it shared is deleted.
#[test]
fn an_unshare_takes_a_quest_back_from_one_machine_or_stops_its_share() {
    let home = tempfile::tempdir().expect("a home");
    let home = home.path();
    let record = home
        .join("d/pi/agentic-harness.pi/quest-workflow/quests")
        .join(QUEST);
    fs::create_dir_all(&record).expect("its record made");
    fs::write(record.join("README.md"), "# Shared\n").expect("its README written");
    let (given, ledger) = (
        home.join("s/mycelium/given/skiff").join(QUEST),
        home.join("s/mycelium/shared").join(format!("{QUEST}.json")),
    );
    share(home, &["--to", "skiff", "--wait", "--within", "1"]);
    assert!(
        given.exists() && ledger.exists(),
        "shared, and given to skiff"
    );

    let (out, line) = on_kestrel(home, "unshare", &["--from", "skiff"]);
    assert!(out.status.success(), "{line}");
    assert_eq!(
        line,
        serde_json::json!({"quest": QUEST, "stopped": true, "from": "skiff"})
    );
    assert!(!given.exists(), "skiff is given it no more");
    assert!(ledger.exists(), "and it is shared still");

    let (out, line) = on_kestrel(home, "unshare", &[]);
    assert!(out.status.success(), "{line}");
    assert_eq!(line["from"], Value::Null, "{line}");
    assert!(!ledger.exists(), "it is shared no more");
    assert!(record.join("README.md").exists(), "and its record stays");
}

// Council 000086, 7 December 2026: a quest taken back from a room is
// held against that room's own seats until a person gives it there by
// hand again, and a carry's gift is the mark a person's `--write`
// makes. So the person's command keeps beside the time that it gave
// the quest since, which no carry does, and keeps nothing where none
// was ever taken back.
#[test]
fn a_share_after_an_unshare_keeps_that_the_quest_was_given_by_hand_since() {
    let home = tempfile::tempdir().expect("a home");
    let home = home.path();
    recorded(home);
    let pair = home.join("s/mycelium/siblings/skiff").join(QUEST);
    let since = pair.join("given-since");
    // Shared, with no node to say the machine holds it.
    let to_skiff = || {
        let (_, line) = share(home, &["--to", "skiff", "--wait", "--within", "1"]);
        assert_eq!(line["reason"], "no-node", "{line}");
    };

    // The pair's folder stands on a machine another made, which
    // keeps its maker's word there: nothing is kept in it all the
    // same where the quest was never taken back.
    fs::create_dir_all(&pair).expect("the pair's folder");
    to_skiff();
    assert!(!since.exists(), "never taken back, nothing is kept");
    let (out, line) = on_kestrel(home, "unshare", &["--from", "skiff"]);
    assert!(out.status.success(), "{line}");
    assert!(pair.join("taken-back").exists(), "when is kept: {line}");
    to_skiff();
    assert!(since.exists(), "given by hand since it was taken back");
    let (out, line) = on_kestrel(home, "unshare", &["--from", "skiff"]);
    assert!(out.status.success(), "{line}");
    assert!(!since.exists(), "and taken back again, that goes too");
}

// Council 000088 on that change, 7 December 2026: a share that
// couldn't keep that it gave the quest by hand could have gone
// silent with every test passing, and the person told it went
// through while the room's seats stayed refused.
#[test]
fn a_share_that_cant_keep_that_it_gave_the_quest_by_hand_is_refused_saying_so() {
    let home = tempfile::tempdir().expect("a home");
    let home = home.path();
    recorded(home);
    let since = home.join("s/mycelium/siblings/skiff").join(QUEST);
    let since = since.join("given-since");
    let to_skiff = || share(home, &["--to", "skiff", "--wait", "--within", "1"]);

    to_skiff();
    let (out, line) = on_kestrel(home, "unshare", &["--from", "skiff"]);
    assert!(out.status.success(), "{line}");
    fs::create_dir_all(&since).expect("a folder where it is kept");
    let (out, line) = to_skiff();
    let why = line["why"].as_str().unwrap_or_default();
    assert!(
        line["reason"] == "refused" && why.contains("can't be kept"),
        "it says what it couldn't keep: {line}"
    );
    assert!(why.contains("say it again to keep it"), "and what mends it");
    assert!(!out.status.success(), "and fails: {line}");
}

// The same council: a share that lifted a taking back said nothing
// of it, one that narrows a gift as much as any; and a time that
// couldn't be read refused every share for that machine, told to say
// it again, which reads the same time again.
#[test]
fn a_share_says_where_it_lifts_a_taking_back_and_stands_where_its_time_cant_be_read() {
    let home = tempfile::tempdir().expect("a home");
    let home = home.path();
    recorded(home);
    let pair = home.join("s/mycelium/siblings/skiff").join(QUEST);
    let to_skiff = || {
        let (ran, line) = share(home, &["--to", "skiff", "--wait", "--within", "1"]);
        assert_eq!(line["reason"], "no-node", "shared, with no node: {line}");
        String::from_utf8_lossy(&ran.stderr).into_owned()
    };
    let lifts = "that taking back holds against skiff's own seats no longer";
    let unshare = format!("`mycelium unshare {QUEST} --from skiff`");

    let said = to_skiff();
    assert!(!said.contains(lifts), "never taken back: {said}");
    let (out, line) = on_kestrel(home, "unshare", &["--from", "skiff"]);
    assert!(out.status.success(), "{line}");
    let at = fs::read_to_string(pair.join("taken-back")).expect("when is kept");
    let said = to_skiff();
    assert!(
        said.contains(lifts) && said.contains(&at) && said.contains(&unshare),
        "it says the taking back it lifts, and what takes it back again: {said}"
    );
    assert_eq!(
        fs::read_to_string(pair.join("given-since")).ok(),
        Some(at),
        "and keeps the time it answers"
    );
    let said = to_skiff();
    assert!(
        !said.contains(lifts),
        "said where it lifts, not after: {said}"
    );

    fs::write(pair.join("taken-back"), "soon").expect("words that are no time");
    let said = to_skiff();
    assert!(
        said.contains("can't be read") && said.contains(&format!("{unshare} writes that time")),
        "the gift stands, and it says what writes the time anew: {said}"
    );
}

// Council 000092 and the desk's ruling on it, 7 December 2026: a
// harness's spawn runs this share for a cell and reads its answer
// alone, dropping stderr where it went through, so a share that
// lifted a person's taking back said so where nothing read it. No
// ban holds a cell's spawn; the lift is said in the answer, which
// the harness shows the person.
#[test]
fn a_share_that_lifts_a_taking_back_says_so_in_its_answer_with_when_it_was_taken_back() {
    let home = tempfile::tempdir().expect("a home");
    let home = home.path();
    recorded(home);
    let pair = home.join("s/mycelium/siblings/skiff").join(QUEST);
    let to_skiff = || {
        let (_, line) = share(home, &["--to", "skiff", "--wait", "--within", "1"]);
        assert_eq!(line["reason"], "no-node", "shared, with no node: {line}");
        line
    };

    let line = to_skiff();
    assert_eq!(
        line.get("lifted_taking_back"),
        None,
        "never taken back, it lifts nothing: {line}"
    );
    let (out, line) = on_kestrel(home, "unshare", &["--from", "skiff"]);
    assert!(out.status.success(), "{line}");
    let at = fs::read_to_string(pair.join("taken-back")).expect("when is kept");
    let line = to_skiff();
    assert_eq!(
        (
            &line["lifted_taking_back"],
            &line["machine"],
            &line["quest"]
        ),
        (&Value::from(at), &Value::from("skiff"), &Value::from(QUEST)),
        "the answer says the taking back it lifted, by when, and whose: {line}"
    );
    let line = to_skiff();
    assert_eq!(
        line.get("lifted_taking_back"),
        None,
        "said by the share that lifts it, not by one after: {line}"
    );
}

// KP0L6A fa0993b6, 5 December: a share that says nothing of writing
// leaves a quest given to write as it stands, so taking the writing back
// is asked by name, and said in the answer and on stderr when it took
// any. Council 000078 on that change: the answer said nothing of a
// machine left writing, so it says that too.
#[test]
fn a_share_takes_the_writing_back_only_when_asked_by_name() {
    let home = tempfile::tempdir().expect("a home");
    let home = home.path();
    let record = home
        .join("d/pi/agentic-harness.pi/quest-workflow/quests")
        .join(QUEST);
    fs::create_dir_all(&record).expect("its record made");
    fs::write(record.join("README.md"), "# Shared\n").expect("its README written");
    let mark = || fs::read(home.join("s/mycelium/given/skiff").join(QUEST)).expect("its mark");
    let to_skiff = |more: &[&str]| {
        let (ran, line) = share(
            home,
            &[&["--to", "skiff", "--wait", "--within", "1"], more].concat(),
        );
        assert_eq!(line["reason"], "no-node", "shared, with no node: {line}");
        let said = String::from_utf8_lossy(&ran.stderr).into_owned();
        assert_eq!(
            said.contains("stays given to skiff to write"),
            more.is_empty() && line["writing"] == "given",
            "a share that names no writing says where it leaves a machine writing: {said}"
        );
        (line, said.contains("only to read from now"))
    };

    let (line, said) = to_skiff(&[]);
    assert_eq!(
        (line.get("writing"), said),
        (None, false),
        "a machine that only reads is said nothing of writing: {line}"
    );
    let (line, _) = to_skiff(&["--write"]);
    assert_eq!(mark(), b"write\n", "given to write");
    assert_eq!(line["writing"], "given", "and the answer says so: {line}");
    let (line, said) = to_skiff(&[]);
    assert_eq!(
        mark(),
        b"write\n",
        "a share that names no writing leaves it"
    );
    assert_eq!(
        (&line["writing"], said),
        (&Value::from("given"), false),
        "and says it writes still: {line}"
    );

    let (line, said) = to_skiff(&["--read"]);
    assert_eq!(mark(), b"", "asked by name, the writing is taken back");
    assert_eq!(line["writing"], "taken-back", "the answer says so: {line}");
    assert!(said, "and so does stderr");

    let (line, said) = to_skiff(&["--read"]);
    assert_eq!(mark(), b"", "asked again, it stays given to read");
    assert_eq!(
        (line.get("writing"), said),
        (None, false),
        "and nothing is said taken back that wasn't: {line}"
    );
}

// On 5 December a held start seated QEST-20261115-FZ9MFJ on a room
// given it only to read, so nothing its seat wrote came home, and the
// one word that gives the writing, `--write`, is the carry's, which
// sent the room the handover whole then. `--seat` gives the writing
// without it: the answer names the gift as it stands, a share that
// names no writing leaves it, `--write` alone widens it and says so,
// a machine given the quest whole is never narrowed by it, and it is
// asked beside none of the other three.
#[test]
fn a_share_gives_a_machine_a_session_and_says_the_gift_as_it_stands() {
    let home = tempfile::tempdir().expect("a home");
    let home = home.path();
    recorded(home);
    scratch_with(home, &["notes"]);
    let mark = || fs::read(home.join("s/mycelium/given/skiff").join(QUEST)).expect("its mark");
    let to_skiff = ["--to", "skiff", "--wait", "--within", "1"];
    let ran = |more: &[&str]| {
        let (ran, line) = share(home, &[&to_skiff[..], more].concat());
        assert_eq!(line["reason"], "no-node", "shared, with no node: {line}");
        (line, String::from_utf8_lossy(&ran.stderr).into_owned())
    };

    let (line, said) = ran(&["--seat", "--scratch", "notes"]);
    assert_eq!(mark(), b"seat\n", "given a seat");
    assert_eq!(line["writing"], "seat", "and the answer says so: {line}");
    let seated = format!("skiff is given a seat on {QUEST}, and whether it is a worker isn't");
    assert!(
        said.contains(&seated) && said.contains("would stay on this machine: \"notes\""),
        "and stderr what a seat is left without: {said}"
    );
    let (line, said) = ran(&[]);
    assert_eq!(mark(), b"seat\n", "a share that names no writing leaves it");
    assert_eq!(line["writing"], "seat", "and says the seat stands: {line}");
    assert!(
        said.contains("stays given to skiff as a seat"),
        "on stderr too: {said}"
    );

    let (line, said) = ran(&["--write"]);
    assert_eq!(mark(), b"write\n", "--write gives a seat the quest whole");
    assert_eq!(line["writing"], "given", "the answer says so: {line}");
    assert!(
        said.contains("is given to skiff whole from now"),
        "and stderr that the seat was widened: {said}"
    );
    let (line, said) = ran(&["--seat"]);
    assert_eq!(mark(), b"write\n", "--seat narrows no writing given whole");
    assert_eq!(
        line["writing"], "given",
        "the answer says it stands: {line}"
    );
    assert!(
        said.contains("stays given to skiff to write whole"),
        "and stderr why, with what narrows it: {said}"
    );

    let (line, _) = ran(&["--read"]);
    assert_eq!(line["writing"], "taken-back", "taken back by name: {line}");
    ran(&["--read", "--attachments"]);
    let (_, said) = ran(&["--seat"]);
    assert_eq!(mark(), b"seat\n", "then --seat gives a seat");
    assert!(
        said.contains("attachments are given to skiff whole no longer"),
        "saying the attachments it was given whole stay home again: {said}"
    );
    let (line, said) = ran(&["--read"]);
    assert_eq!(mark(), b"", "and --read takes a seat's writing back");
    assert_eq!(line["writing"], "taken-back", "the answer says so: {line}");
    assert!(said.contains("only to read from now"), "and stderr: {said}");

    for other in [&["--write"][..], &["--read"], &["--read", "--attachments"]] {
        let ran = Command::new(env!("CARGO_BIN_EXE_mycelium"))
            .args(["--realm", "work", "share", QUEST, "--machine", "kestrel"])
            .args(to_skiff)
            .arg("--seat")
            .args(other)
            .env("HOME", home)
            .env("XDG_STATE_HOME", home.join("s"))
            .env_remove("MYCELIUM_WORKER_SOCKET")
            .stdin(Stdio::null())
            .output()
            .expect("mycelium runs");
        let (said, quiet) = (String::from_utf8_lossy(&ran.stderr), ran.stdout.is_empty());
        assert!(
            ran.status.code() == Some(64) && said.contains("--for-a-session") && quiet,
            "--seat beside {other:?} is refused, by the word help shows: {said}"
        );
        assert_eq!(mark(), b"", "and nothing is given by it");
    }
}

// KP0L6A's reader rule left a worker that only reads a quest without
// its attachments over 256 KiB, and no command gave them: the mark was
// written by hand. `--read --attachments` gives them, a share that
// names neither leaves them, and `--read` alone takes them back.
#[test]
fn a_share_gives_a_reader_its_attachments_and_takes_them_back_by_name() {
    let home = tempfile::tempdir().expect("a home");
    let home = home.path();
    recorded(home);
    let mark = || fs::read(home.join("s/mycelium/given/skiff").join(QUEST)).expect("its mark");
    let to_skiff = |more: &[&str]| {
        let (ran, line) = share(
            home,
            &[&["--to", "skiff", "--wait", "--within", "1"], more].concat(),
        );
        assert_eq!(line["reason"], "no-node", "shared, with no node: {line}");
        let said = String::from_utf8_lossy(&ran.stderr).into_owned();
        let said = (
            said.contains(&format!("skiff is given {QUEST}'s attachments whole")),
            said.contains("attachments are given to skiff whole no longer"),
        );
        (line, said)
    };

    let (line, said) = to_skiff(&["--read", "--attachments"]);
    assert_eq!(mark(), b"attachments\n", "given its attachments");
    assert_eq!(line["attachments"], "given", "the answer says so: {line}");
    assert_eq!(said, (true, false), "and so does stderr");
    // A mark written again reads for a moment as a plain reader's, so
    // one that stands is left as it is: dated, it keeps its date.
    let written = std::time::SystemTime::UNIX_EPOCH + Duration::from_secs(86_400);
    let marked = home.join("s/mycelium/given/skiff").join(QUEST);
    let dated = || fs::metadata(&marked).and_then(|mark| mark.modified());
    let standing = fs::File::options().append(true).open(&marked);
    let standing = standing.expect("its mark opened");
    standing.set_modified(written).expect("its mark dated");
    drop(standing);
    let (line, said) = to_skiff(&["--read", "--attachments"]);
    assert_eq!(mark(), b"attachments\n", "asked again, they stay given");
    assert_eq!(
        dated().expect("its mark read"),
        written,
        "by the mark that stood, not one written again"
    );
    assert_eq!(line["attachments"], "given", "{line}");
    assert_eq!(said, (false, false), "and nothing is said given anew");
    let (line, said) = to_skiff(&[]);
    assert_eq!(mark(), b"attachments\n", "a share naming none leaves them");
    assert_eq!(line["attachments"], "given", "and says so: {line}");
    assert_eq!(said, (false, false), "with nothing said on stderr");

    let (line, said) = to_skiff(&["--read"]);
    assert_eq!(mark(), b"", "--read alone takes them back");
    assert!(line.get("attachments").is_none(), "{line}");
    assert_eq!(said, (false, true), "and stderr says so");
    let (_, said) = to_skiff(&["--read"]);
    assert_eq!(said, (false, false), "once, where there were any");

    let (line, _) = to_skiff(&["--write"]);
    assert_eq!(line["writing"], "given", "given to write: {line}");
    let (line, said) = to_skiff(&["--read", "--attachments"]);
    assert_eq!(mark(), b"attachments\n", "a writer is left to read them");
    assert_eq!(
        (&line["writing"], &line["attachments"]),
        (&Value::from("taken-back"), &Value::from("given")),
        "its writing taken back and its attachments given: {line}"
    );
    assert_eq!(said, (true, false), "which stderr says too");
    let (line, _) = to_skiff(&["--write"]);
    assert_eq!(
        mark(),
        b"write\n",
        "--write gives the writing in their place"
    );
    assert!(line.get("attachments").is_none(), "{line}");
}

// A name that is no machine's is given nothing, attachments or not.
#[test]
fn a_share_gives_no_attachments_to_a_name_that_is_no_machines() {
    let home = tempfile::tempdir().expect("a home");
    let home = home.path();
    recorded(home);
    let (ran, line) = share(
        home,
        &[
            &["--to", "../tern", "--wait", "--within", "1"][..],
            &["--read", "--attachments"],
        ]
        .concat(),
    );
    assert!(!ran.status.success(), "a share to no machine's name fails");
    assert_eq!(line["reason"], "refused", "{line}");
    let why = line["why"].as_str().unwrap_or_default();
    assert!(
        why.contains("can't be a machine's name"),
        "refused as no machine's name: {line}"
    );
    // Council 000111: it said a worker there isn't served the quest,
    // of a share that fails to give attachments and nothing else.
    assert!(
        why.contains("its attachments couldn't be given to ../tern whole")
            && !why.contains("isn't served"),
        "and why says what wasn't given, no more: {line}"
    );
    assert!(line.get("attachments").is_none(), "{line}");
    assert!(
        !home.join("s/mycelium/tern").exists(),
        "and writes nothing outside the gifts' folder"
    );

    // A mark's words beside the gifts' folder, where `../tern` leads,
    // are read for no share, and written by none. The gifts' folder
    // stands, as it does once any machine is given a quest, or the
    // name would lead nowhere.
    fs::create_dir_all(home.join("s/mycelium/given")).expect("the gifts' folder");
    let beside = home.join("s/mycelium/tern");
    fs::create_dir_all(&beside).expect("a folder beside");
    fs::write(beside.join(QUEST), "attachments\n").expect("a file there");
    for more in [&[][..], &["--read"], &["--read", "--attachments"]] {
        let to_tern = ["--to", "../tern", "--wait", "--within", "1"];
        let (_, line) = share(home, &[&to_tern[..], more].concat());
        assert_eq!(line["reason"], "refused", "with {more:?}: {line}");
        assert!(
            line.get("attachments").is_none(),
            "no mark is read for it with {more:?}: {line}"
        );
        assert_eq!(
            fs::read(beside.join(QUEST)).expect("the file beside"),
            b"attachments\n",
            "nor is the file written with {more:?}"
        );
    }
}

// Council 000111: a share asked `--read --attachments` takes the
// writing back, waits for the quest's ledger and then wrote its mark
// over whatever stood, so a writing another gave as it waited, as a
// carry of the quest does, was undone with not a word, where a plain
// `--read` leaves it and says so. It is left, and said, the same.
#[test]
fn a_reader_given_attachments_leaves_a_writing_given_as_it_waited() {
    let home = tempfile::tempdir().expect("a home");
    let home = home.path();
    recorded(home);
    let to_skiff = ["--to", "skiff", "--wait", "--within", "1"];
    let (_, line) = share(home, &[&to_skiff[..], &["--write"]].concat());
    assert_eq!(line["writing"], "given", "given to write: {line}");
    let mark = home.join("s/mycelium/given/skiff").join(QUEST);
    let held = Ledgers::in_state(&home.join("s/mycelium"))
        .hold(QUEST)
        .expect("its ledger held");
    let (tell, told) = mpsc::channel();
    let at = home.to_owned();
    let asked = thread::spawn(move || {
        let attached = [&to_skiff[..], &["--read", "--attachments"]].concat();
        let _ = tell.send(share(&at, &attached));
    });

    // Its writing is taken back while the ledger is held, and given
    // again before the ledger is let go, well inside the share's bound.
    let ends = Instant::now() + Duration::from_secs(8);
    while fs::read(&mark).is_ok_and(|mark| !mark.is_empty()) {
        assert!(
            Instant::now() < ends,
            "no writing was taken back within eight seconds of the share's start"
        );
        thread::sleep(Duration::from_millis(20));
    }
    fs::write(&mark, "write\n").expect("given to write again");
    drop(held);
    let (ran, line) = told
        .recv_timeout(Duration::from_secs(30))
        .expect("the share answers");
    asked.join().expect("the share ended");

    assert_eq!(
        fs::read(&mark).expect("its mark"),
        b"write\n",
        "the writing given since is left as it was given"
    );
    assert_eq!(line["reason"], "no-node", "the quest is shared: {line}");
    assert_eq!(line["writing"], "given", "given again since: {line}");
    assert!(
        line.get("attachments").is_none(),
        "and no attachments are said given apart: {line}"
    );
    let stderr = String::from_utf8_lossy(&ran.stderr);
    assert!(
        stderr.contains("is given to skiff to write again"),
        "stderr says the writing was given again: {stderr}"
    );
    assert!(
        !stderr.contains(&format!("skiff is given {QUEST}'s attachments whole")),
        "and says no attachments given, since none were: {stderr}"
    );
}

// G2E0EI's f887d616 and the council on #1844 (8 December 2026): a
// writing given as the share waited may be a carry's own, which that
// carry takes back should its share fail, so a share that answered
// that the writing stands was undone by it ten minutes on. A
// person's word on the gift makes it theirs, as each other does.
#[test]
fn a_reader_given_attachments_makes_a_carrys_gift_given_as_it_waited_theirs() {
    let home = tempfile::tempdir().expect("a home");
    let home = home.path();
    recorded(home);
    let to_skiff = ["--to", "skiff", "--wait", "--within", "1"];
    let (_, line) = share(home, &[&to_skiff[..], &["--write"]].concat());
    assert_eq!(line["writing"], "given", "given to write: {line}");
    let state = home.join("s/mycelium");
    let mark = state.join("given/skiff").join(QUEST);
    let note = state.join("siblings/skiff").join(QUEST).join("carrys-gift");
    let held = Ledgers::in_state(&state)
        .hold(QUEST)
        .expect("its ledger held");
    let (tell, told) = mpsc::channel();
    let at = home.to_owned();
    let asked = thread::spawn(move || {
        let attached = [&to_skiff[..], &["--read", "--attachments"]].concat();
        let _ = tell.send(share(&at, &attached));
    });

    // Its writing is taken back while the ledger is held, and a carry
    // gives it again as its own before the ledger is let go.
    let ends = Instant::now() + Duration::from_secs(8);
    while fs::read(&mark).is_ok_and(|mark| !mark.is_empty()) {
        assert!(
            Instant::now() < ends,
            "no writing was taken back within eight seconds of the share's start"
        );
        thread::sleep(Duration::from_millis(20));
    }
    fs::create_dir_all(note.parent().expect("the pair's folder")).expect("made");
    fs::write(&note, "a carry").expect("noted as that carry's own");
    fs::write(&mark, "write\n").expect("given to write by the carry");
    drop(held);
    let (_, line) = told
        .recv_timeout(Duration::from_secs(30))
        .expect("the share answers");
    asked.join().expect("the share ended");

    assert_eq!(
        line["writing"], "given",
        "the answer says it stands: {line}"
    );
    assert_eq!(
        fs::read(&mark).expect("its mark"),
        b"write\n",
        "and the writing is left as it was given"
    );
    assert!(
        !note.exists(),
        "which is no carry's to take back from then, the person having given their word on it"
    );
}

// Council 000080: `--read` took the writing back only once the quest was
// shared, so one refused for a reason that is none of the writing's left
// the machine writing, and the answer of a share refused said nothing of
// writing, as it does of a machine that only reads. The writing is taken
// back first, and every answer says what stands of it.
#[test]
fn a_share_refused_says_what_stands_of_the_writing_and_takes_it_back_as_asked() {
    let home = tempfile::tempdir().expect("a home");
    let home = home.path();
    let record = home
        .join("d/pi/agentic-harness.pi/quest-workflow/quests")
        .join(QUEST);
    fs::create_dir_all(&record).expect("its record made");
    fs::write(record.join("README.md"), "# Shared\n").expect("its README written");
    let mark = || fs::read(home.join("s/mycelium/given/skiff").join(QUEST)).expect("its mark");
    let to_skiff = ["--to", "skiff", "--wait", "--within", "1"];
    // A folder of its scratch that can't be shared refuses the share.
    let refused = |more: &[&str]| {
        let (ran, line) = share(
            home,
            &[&to_skiff[..], &["--scratch", "../out"], more].concat(),
        );
        assert!(!ran.status.success(), "a share refused fails");
        assert_eq!(line["reason"], "refused", "{line}");
        let said = String::from_utf8_lossy(&ran.stderr).into_owned();
        let said = (
            said.contains("stays given to skiff to write"),
            said.contains("only to read from now"),
            said.contains("attachments are given to skiff whole no longer"),
        );
        (line, said)
    };

    let (_, line) = share(home, &[&to_skiff[..], &["--write"]].concat());
    assert_eq!(line["writing"], "given", "given to write: {line}");
    let (line, said) = refused(&[]);
    assert_eq!(mark(), b"write\n", "a share refused leaves the writing");
    assert_eq!(line["writing"], "given", "and says it stands: {line}");
    assert_eq!(said, (true, false, false), "on stderr too");

    let (line, said) = refused(&["--read"]);
    assert_eq!(mark(), b"", "refused, it took the writing back as asked");
    assert_eq!(line["writing"], "taken-back", "and says so: {line}");
    assert_eq!(said, (false, true, false), "on stderr too");
    let (line, said) = refused(&[]);
    assert!(
        line.get("writing").is_none(),
        "and nothing of it after: {line}"
    );
    assert_eq!(said, (false, false, false), "nor on stderr");

    // Its attachments go as its writing does: a share refused took
    // them back first, and one refused gave none, their mark written
    // only once the quest is shared.
    let attached = ["--read", "--attachments"];
    let (_, line) = share(home, &[&to_skiff[..], &attached].concat());
    assert_eq!(line["attachments"], "given", "given them: {line}");
    let (line, said) = refused(&["--read"]);
    assert_eq!(mark(), b"", "refused, it took the attachments back");
    assert!(line.get("attachments").is_none(), "and says so: {line}");
    // Council 000115: stderr alone says a share refused took them
    // back, the answer saying nothing of attachments either way.
    assert_eq!(said, (false, false, true), "as stderr says");
    let (line, _) = refused(&attached);
    assert_eq!(mark(), b"", "and a share refused gives none");
    assert!(line.get("attachments").is_none(), "nor says any: {line}");
}

// Council 000082: nothing held the mark's reading to the gifts' folder,
// so a name that is no folder's would be answered by a file beside it.
#[test]
fn a_share_to_no_folders_name_reads_no_mark_and_says_nothing_of_writing() {
    let home = tempfile::tempdir().expect("a home");
    let home = home.path();
    recorded(home);
    let within = ["--wait", "--within", "1"];
    let (_, line) = share(home, &[&["--to", "skiff", "--write"], &within[..]].concat());
    assert_eq!(line["writing"], "given", "the gifts' folder stands: {line}");
    // A mark's words beside the gifts' folder, where `../tern` leads.
    let beside = home.join("s/mycelium/tern");
    fs::create_dir_all(&beside).expect("a folder beside");
    fs::write(beside.join(QUEST), "write\n").expect("a file there");

    // Council 000115: a share giving attachments reads the writing's
    // mark once more, after the quest is shared, and is held alike.
    let attached = &["--read", "--attachments"];
    for more in [&[][..], &["--read"], &["--write"], attached] {
        let (ran, line) = share(home, &[&["--to", "../tern"], &within[..], more].concat());
        assert_eq!(line["reason"], "refused", "with {more:?}: {line}");
        assert!(
            line.get("writing").is_none(),
            "no mark is read for it with {more:?}: {line}"
        );
        let said = String::from_utf8_lossy(&ran.stderr);
        assert!(
            !said.contains("stays given") && !said.contains("only to read"),
            "and nothing is said of its writing with {more:?}: {said}"
        );
        assert_eq!(
            fs::read(beside.join(QUEST)).expect("the file beside"),
            b"write\n",
            "nor is the file written with {more:?}"
        );
    }
}

// Council 000082: a writing that couldn't be taken back was refused in
// the system's bare words, which said neither what failed nor what stood.
#[test]
fn a_writing_that_cant_be_taken_back_is_said_to_stand() {
    use std::os::unix::fs::PermissionsExt;
    let home = tempfile::tempdir().expect("a home");
    let home = home.path();
    recorded(home);
    let to_skiff = ["--to", "skiff", "--wait", "--within", "1"];
    let (_, line) = share(home, &[&to_skiff[..], &["--write"]].concat());
    assert_eq!(line["writing"], "given", "given to write: {line}");
    let mark = home.join("s/mycelium/given/skiff").join(QUEST);
    fs::set_permissions(&mark, fs::Permissions::from_mode(0o444)).expect("its mark kept");
    let (ran, line) = share(home, &[&to_skiff[..], &["--read"]].concat());
    if fs::read(&mark).expect("its mark").is_empty() {
        // Root writes past a mode, so only another account is kept out.
        assert_eq!(line["writing"], "taken-back", "{line}");
        return;
    }

    assert!(!ran.status.success(), "a share that couldn't fails");
    assert_eq!(line["reason"], "refused", "{line}");
    assert_eq!(line["writing"], "given", "it writes still: {line}");
    let why = line["why"].as_str().unwrap_or_default();
    assert!(
        why.contains("stays given to skiff to write") && why.contains("couldn't be taken back"),
        "and why says what failed and what stands: {line}"
    );

    // Its attachments stand the same way where they can't be taken back.
    let kept = |mode| fs::set_permissions(&mark, fs::Permissions::from_mode(mode));
    kept(0o644).expect("its mark let go");
    let (_, line) = share(
        home,
        &[&to_skiff[..], &["--read", "--attachments"]].concat(),
    );
    assert_eq!(line["attachments"], "given", "given them: {line}");
    kept(0o444).expect("its mark kept");
    let (ran, line) = share(home, &[&to_skiff[..], &["--read"]].concat());
    assert!(!ran.status.success(), "a share that couldn't fails");
    assert_eq!(line["reason"], "refused", "{line}");
    assert_eq!(line["attachments"], "given", "they stay given: {line}");
    let why = line["why"].as_str().unwrap_or_default();
    assert!(
        why.contains("attachments stay given to skiff whole")
            && why.contains("couldn't be taken back"),
        "and why says what failed and what stands: {line}"
    );
}

// Council 000082: the answer of a share held up is made apart from any
// other, and nothing held it to say the writing, nor held `taken-back`
// to the mark as the share answers: writing given again while the share
// waited was said taken back.
#[test]
fn a_share_held_up_says_the_writing_by_the_mark_as_it_answers() {
    let home = tempfile::tempdir().expect("a home");
    let home = home.path();
    recorded(home);
    let machines = ["skiff", "tern"];
    let mark = |machine: &str| home.join("s/mycelium/given").join(machine).join(QUEST);
    for machine in machines {
        let (_, line) = share(
            home,
            &["--to", machine, "--wait", "--within", "1", "--write"],
        );
        assert_eq!(line["writing"], "given", "{machine} writes: {line}");
    }
    let held = Ledgers::in_state(&home.join("s/mycelium"))
        .hold(QUEST)
        .expect("its ledger held");
    let (tell, told) = mpsc::channel();
    let asked = machines.map(|machine| {
        let (at, tell) = (home.to_owned(), tell.clone());
        thread::spawn(move || {
            let read = ["--to", machine, "--wait", "--within", "1", "--read"];
            let _ = tell.send((machine, share(&at, &read)));
        })
    });

    // Each takes the writing back while the ledger is held, and tern is
    // given it again before either answers, ten seconds past its one.
    let ends = Instant::now() + Duration::from_secs(8);
    while machines
        .iter()
        .any(|machine| fs::read(mark(machine)).is_ok_and(|mark| !mark.is_empty()))
    {
        assert!(
            Instant::now() < ends,
            "--read takes the writing back while the quest's ledger is held"
        );
        thread::sleep(Duration::from_millis(20));
    }
    fs::write(mark("tern"), "write\n").expect("given to write again");
    let said: Vec<_> = machines
        .iter()
        .filter_map(|_| told.recv_timeout(Duration::from_secs(30)).ok())
        .collect();
    drop(held);
    for ran in asked {
        ran.join().expect("the share ended");
    }
    let of = |machine: &str| {
        let (_, (ran, line)) = said
            .iter()
            .find(|(named, _)| *named == machine)
            .expect("it says what it found while its ledger is held");
        assert_eq!(line["reason"], "refused", "held up: {line}");
        let said = String::from_utf8_lossy(&ran.stderr).into_owned();
        (line["writing"].clone(), said)
    };

    let (writing, stderr) = of("skiff");
    assert_eq!(writing, "taken-back", "held up, it says what it took");
    assert!(stderr.contains("only to read from now"), "{stderr}");
    assert_eq!(fs::read(mark("skiff")).expect("its mark"), b"");
    let (writing, _) = of("tern");
    assert_eq!(writing, "given", "given again since, tern is said to write");
}

// Council 000084: a --read says as it takes the writing back that the
// machine only reads from now, and said no more when another gave the
// writing again before it answered, as a carry waiting on the same
// ledger does: its stderr promised what its answer's `writing` denied.
#[test]
fn a_read_whose_writing_is_given_again_says_so_as_it_answers() {
    let home = tempfile::tempdir().expect("a home");
    let home = home.path();
    recorded(home);
    let to_skiff = ["--to", "skiff", "--wait", "--within", "1"];
    let (_, line) = share(home, &[&to_skiff[..], &["--write"]].concat());
    assert_eq!(line["writing"], "given", "given to write: {line}");
    let mark = home.join("s/mycelium/given/skiff").join(QUEST);
    let held = Ledgers::in_state(&home.join("s/mycelium"))
        .hold(QUEST)
        .expect("its ledger held");
    let (tell, told) = mpsc::channel();
    let at = home.to_owned();
    let asked = thread::spawn(move || {
        let _ = tell.send(share(&at, &[&to_skiff[..], &["--read"]].concat()));
    });

    // Its writing is taken back while the ledger is held, and given
    // again before the share answers, ten seconds past its one.
    let ends = Instant::now() + Duration::from_secs(8);
    while fs::read(&mark).is_ok_and(|mark| !mark.is_empty()) {
        assert!(
            Instant::now() < ends,
            "no writing was taken back within eight seconds of the share's start"
        );
        thread::sleep(Duration::from_millis(20));
    }
    fs::write(&mark, "write\n").expect("given to write again");
    let said = told.recv_timeout(Duration::from_secs(30));
    drop(held);
    asked.join().expect("the share ended");
    let (ran, line) = said.expect("it says what it found while its ledger is held");
    assert_eq!(line["writing"], "given", "given again since: {line}");
    assert!(
        !ran.status.success() && line["reason"] == "refused",
        "it ends by what its wait found, held up: {line}"
    );
    let stderr = String::from_utf8_lossy(&ran.stderr);
    let took = stderr.find("only to read from now");
    let again = stderr.find("is given to skiff to write again");
    assert!(
        took.is_some() && took < again,
        "what it said as it took the writing back is mended as it answers: {stderr}"
    );
    let takes = format!("`mycelium share {QUEST} --to skiff --wait --read` takes it back");
    assert!(
        stderr[again.unwrap_or_default()..].contains(&takes),
        "with the command that takes it back: {stderr}"
    );

    // Asked again, it takes back what was given since, and none gives it.
    let (ran, line) = share(home, &[&to_skiff[..], &["--read"]].concat());
    assert_eq!(line["writing"], "taken-back", "{line}");
    let stderr = String::from_utf8_lossy(&ran.stderr);
    assert!(
        stderr.contains("only to read from now") && !stderr.contains("to write again"),
        "and a writing that stays taken back is said no more of: {stderr}"
    );
}

// Council 000088: a --read that found no writing to take back, the
// machine given it since by another, as a carry of the quest waiting
// on its ledger gives it, answered `given` with not a word on stderr,
// though the person asked by name that the machine only read. A pipe
// at the mark holds the share at its first look, so the writing is
// given after that look and before any other.
#[test]
fn a_read_that_took_nothing_says_a_writing_given_as_it_waited() {
    use rustix::fs::{Mode, OFlags};
    let home = tempfile::tempdir().expect("a home");
    let home = home.path();
    recorded(home);
    let mark = home.join("s/mycelium/given/skiff").join(QUEST);
    fs::create_dir_all(mark.parent().expect("its folder")).expect("the gifts' folder");
    let piped = Command::new("mkfifo")
        .arg(&mark)
        .status()
        .expect("mkfifo runs");
    assert!(piped.success(), "a pipe");
    let to_skiff = ["--to", "skiff", "--wait", "--within", "1"];
    let (tell, told) = mpsc::channel();
    let at = home.to_owned();
    let asked = thread::spawn(move || {
        let _ = tell.send(share(&at, &[&to_skiff[..], &["--read"]].concat()));
    });
    // A pipe nothing reads can't be opened to write without waiting.
    let ends = Instant::now() + Duration::from_secs(8);
    let looking = loop {
        let flags = OFlags::WRONLY | OFlags::NONBLOCK | OFlags::CLOEXEC;
        if let Ok(opened) = rustix::fs::open(&mark, flags, Mode::empty()) {
            break opened;
        }
        assert!(
            Instant::now() < ends,
            "the share looked at no mark within eight seconds of its start"
        );
        thread::sleep(Duration::from_millis(20));
    };
    // Given under its look, which then reads nothing to take back.
    let given = home.join("given-since");
    fs::write(&given, "write\n").expect("a mark");
    fs::rename(&given, &mark).expect("given to write since");
    drop(looking);
    let (ran, line) = told
        .recv_timeout(Duration::from_secs(30))
        .expect("the share answers");
    asked.join().expect("the share ended");
    assert_eq!(line["writing"], "given", "given since: {line}");
    assert!(
        !ran.status.success() && line["reason"] == "no-node",
        "it ends by what its wait found, no node there: {line}"
    );
    let stderr = String::from_utf8_lossy(&ran.stderr);
    assert!(
        !stderr.contains("only to read from now"),
        "it took no writing back: {stderr}"
    );
    assert!(
        stderr.contains("is given to skiff to write as this share answers, though --read"),
        "and says the machine writes all the same: {stderr}"
    );
    let takes = format!("`mycelium share {QUEST} --to skiff --wait --read` takes it back");
    assert!(
        stderr.contains(&takes),
        "with the command that takes it back: {stderr}"
    );

    // A share that asks no --read is said nothing of taking it back.
    for gift in [&[][..], &["--write"][..]] {
        let (ran, line) = share(home, &[&to_skiff[..], gift].concat());
        assert_eq!(line["writing"], "given", "the writing stands: {line}");
        let stderr = String::from_utf8_lossy(&ran.stderr);
        assert!(
            !stderr.contains("takes it back"),
            "and nothing says what takes it back: {stderr}"
        );
    }
}

// 5HJZ8Z 6ae39bcb: a share waits for whoever on its machine holds the
// quest's ledger, as the node's link does while it reads a handover's
// bundles, and did so before its clock began, so `--within` bound nothing
// and one run under a time of its own was ended having said nothing.
#[test]
fn a_share_held_up_before_its_wait_says_so_by_its_bound() {
    let home = tempfile::tempdir().expect("a home");
    let home = home.path();
    let record = home
        .join("d/pi/agentic-harness.pi/quest-workflow/quests")
        .join(QUEST);
    fs::create_dir_all(&record).expect("its record made");
    fs::write(record.join("README.md"), "# Shared\n").expect("its README written");
    let held = Ledgers::in_state(&home.join("s/mycelium"))
        .hold(QUEST)
        .expect("its ledger held");
    let (tell, told) = mpsc::channel();
    let at = home.to_owned();
    let ran = thread::spawn(move || {
        let _ = tell.send(share(&at, &["--to", "skiff", "--wait", "--within", "1"]));
    });

    // Far past its one second and the ten more it may take to say so.
    let said = told.recv_timeout(Duration::from_secs(30));
    drop(held);
    ran.join().expect("the share ended");
    let (ran, line) = said.expect("it says what it found while its ledger is held");
    assert!(!ran.status.success(), "and so not held");
    assert_eq!(line["held"], false, "{line}");
    assert_eq!(line["reason"], "refused", "{line}");
    assert!(
        line["waited"].as_f64().is_some_and(|waited| waited >= 11.0),
        "its second and the ten it may take past it, as waited: {line}"
    );
    let why = String::from_utf8_lossy(&ran.stderr);
    assert!(
        why.contains("wasn't yet shared") && why.contains("ledger"),
        "why is said on stderr too, as a quest not yet shared: {why}"
    );

    let (_, line) = share(home, &["--to", "skiff", "--wait", "--within", "1"]);
    assert_eq!(line["reason"], "no-node", "let go, it is shared: {line}");
    assert_eq!(line["files"], 1, "{line}");
}

// Council 000090: a --read that found a writing and couldn't take it
// back answered that it stands and why, and was then told on stderr
// that another gave the writing since and that the command it had just
// run takes it back: no other gave it, and that command had just failed.
#[test]
fn a_read_that_couldnt_take_the_writing_back_is_told_of_no_other_giving_it() {
    use std::os::unix::fs::PermissionsExt;
    let home = tempfile::tempdir().expect("a home");
    let home = home.path();
    recorded(home);
    let to_skiff = ["--to", "skiff", "--wait", "--within", "1"];
    let (_, line) = share(home, &[&to_skiff[..], &["--write"]].concat());
    assert_eq!(line["writing"], "given", "given to write: {line}");
    let mark = home.join("s/mycelium/given/skiff").join(QUEST);
    fs::set_permissions(&mark, fs::Permissions::from_mode(0o444)).expect("its mark kept");
    let (ran, line) = share(home, &[&to_skiff[..], &["--read"]].concat());
    if fs::read(&mark).expect("its mark").is_empty() {
        // Root writes past a mode, so only another account is kept out.
        return;
    }

    assert_eq!(line["writing"], "given", "it writes still: {line}");
    let stderr = String::from_utf8_lossy(&ran.stderr);
    assert!(
        stderr.contains("couldn't be taken back"),
        "stderr says why it stands: {stderr}"
    );
    assert!(
        !stderr.contains("gave it since") && !stderr.contains("takes it back"),
        "and nothing of another giving it, nor of a command that takes it back: {stderr}"
    );
}

// Council 000097: a worker given a quest only to read is sent nothing
// of its scratch, so a share that named a folder for a machine it left
// to read answered held, listing the folder, having sent none of it,
// and only the node's log said so. The share says it on stderr, with
// what sends the folder; one that leaves the machine writing says
// nothing of it. Council 000098: the answer lists the folders the
// quest's ledger holds, one named by an earlier share and its handover
// among them, so the share says those, as it answers, by the mark as
// it stands then; one refused says nothing; and it says what `--write`
// gives besides the scratch.
#[test]
fn a_share_naming_a_folder_for_a_machine_left_to_read_says_a_worker_is_sent_none_of_it() {
    let home = tempfile::tempdir().expect("a home");
    let home = home.path();
    recorded(home);
    let scratch = scratch_with(home, &["notes", "drafts"]);
    let to_skiff = ["--to", "skiff", "--wait", "--within", "1"];
    let ran = |more: &[&str]| {
        let (ran, line) = share(home, &[&to_skiff[..], more].concat());
        (String::from_utf8_lossy(&ran.stderr).into_owned(), line)
    };
    let said = |more: &[&str]| {
        let (stderr, line) = ran(more);
        assert_eq!(line["reason"], "no-node", "shared, with no node: {line}");
        stderr
    };
    let stays = "is sent nothing of its scratch unasked";
    let listed = |folders: &str| format!("would stay on this machine: {folders}. --write");

    let stderr = said(&[]);
    assert!(
        !stderr.contains(stays),
        "a share of a quest with no scratch shared says nothing of it: {stderr}"
    );
    let stderr = said(&["--scratch", "notes"]);
    let reads =
        format!("skiff is given {QUEST} only to read, and whether it is a worker isn't known");
    assert!(
        stderr.contains(&reads) && stderr.contains(stays),
        "one naming a folder says a worker left to read is sent none: {stderr}"
    );
    assert!(
        stderr.contains(&listed("\"notes\"")),
        "naming the folder the answer lists: {stderr}"
    );
    assert!(
        stderr.contains("--write sends a worker the scratch, and takes home what it writes"),
        "and what --write gives besides: {stderr}"
    );
    let stderr = said(&[]);
    assert!(
        stderr.contains(&listed("\"notes\"")),
        "a later share that names none says the folder its answer lists: {stderr}"
    );
    let stderr = said(&["--scratch", "drafts"]);
    assert!(
        stderr.contains(&listed("\"drafts\", \"notes\"")),
        "and each of two: {stderr}"
    );

    let (stderr, line) = ran(&["--scratch", "../out"]);
    assert_eq!(
        line["reason"], "refused",
        "no folder of its scratch: {line}"
    );
    assert!(
        !stderr.contains(stays),
        "a share refused says none: {stderr}"
    );
    let (ran_to, line) = share(home, &["--to", "../tern", "--wait", "--scratch", "notes"]);
    assert_eq!(line["reason"], "refused", "no machine's name: {line}");
    let stderr = String::from_utf8_lossy(&ran_to.stderr);
    assert!(!stderr.contains(stays), "nor one to no machine: {stderr}");

    let stderr = said(&["--scratch", "notes", "--write"]);
    assert!(
        !stderr.contains(stays),
        "one that gives the quest to write says nothing of it: {stderr}"
    );
    let stderr = said(&["--scratch", "notes"]);
    assert!(
        !stderr.contains(stays),
        "nor does one that leaves the machine writing: {stderr}"
    );
    let stderr = said(&["--read"]);
    assert!(
        stderr.contains("only to read from now") && stderr.contains(stays),
        "one that takes the writing back says both: {stderr}"
    );

    fs::create_dir_all(scratch.join("handover/kestrel")).expect("a handover made");
    fs::write(scratch.join("handover/kestrel/one.md"), "one\n").expect("a carry written");
    let stderr = said(&[]);
    assert!(
        stderr.contains(&listed("\"drafts\", \"handover\", \"notes\"")),
        "the handover, shared unnamed, is said with them: {stderr}"
    );
}

/// The quest's scratch under `home`, with each of `folders` in it
/// holding a file.
fn scratch_with(home: &Path, folders: &[&str]) -> PathBuf {
    let scratch = home
        .join("k/pi/agentic-harness.pi/quest-workspace")
        .join(QUEST);
    for folder in folders {
        fs::create_dir_all(scratch.join(folder)).expect("a folder made");
        fs::write(scratch.join(folder).join("plan.md"), "plan\n").expect("a file written");
    }
    scratch
}

/// Serves `socket` as kestrel's node would each ask of its machines:
/// kestrel, and skiff as one a link reaches, as a `worker` or not.
fn node_reaching_skiff(socket: &Path, worker: bool) {
    use mycelium::facts::{self, Readiness, Sources};
    let sources = Sources::here();
    let mut skiff = facts::measure("skiff", &sources);
    skiff.state = Readiness::Ready;
    skiff.worker = worker;
    let machines = vec![facts::measure("kestrel", &sources), skiff];
    let reply: mycelium::wire::Reply = Ok(mycelium::wire::Response::Machines(machines));
    let reply = serde_json::to_string(&reply).expect("a reply");
    let listener = UnixListener::bind(socket).expect("the node listens");
    // Left serving until the test's process ends.
    thread::spawn(move || {
        for client in listener.incoming().flatten() {
            let mut asked = String::new();
            // A client gone before its answer is no one to answer.
            if BufReader::new(&client).read_line(&mut asked).is_ok() {
                let _ = writeln!(&client, "{reply}");
            }
        }
    });
}

// Council 000098: said of every machine, the line told a person whose
// own machine is sent the scratch whole that it is left without, and
// to give it the writing. The share's node knows which machines it
// reached as workers, so a worker is said plainly to be sent none, and
// of a machine a link reaches that is none nothing is said.
#[test]
fn a_share_says_a_worker_is_sent_no_scratch_and_nothing_of_a_machine_that_is_none() {
    let home = tempfile::tempdir().expect("a home");
    let home = home.path();
    recorded(home);
    scratch_with(home, &["notes"]);
    for (worker, name) in [(true, "worker.sock"), (false, "own.sock")] {
        let socket = home.join(name);
        node_reaching_skiff(&socket, worker);
        let socket = socket.to_string_lossy();
        let (ran, line) = share(
            home,
            &[
                &["--socket", &socket, "--scratch", "notes"][..],
                &["--to", "skiff", "--wait", "--within", "1"],
            ]
            .concat(),
        );
        assert_eq!(
            line["reason"], "not-shared",
            "a link reaches skiff, which says nothing of the quest: {line}"
        );
        let stderr = String::from_utf8_lossy(&ran.stderr);
        let plainly = format!(
            "skiff, a worker, is given {QUEST} only to read, so it is sent nothing of its \
             scratch unasked, and what the answer lists as shared stays on this machine: \
             \"notes\". --write"
        );
        assert_eq!(
            stderr.contains(&plainly),
            worker,
            "a worker is said to be sent none, by name: {stderr}"
        );
        assert!(
            !stderr.contains("isn't known") && (worker || !stderr.contains("of its scratch")),
            "and one that is none, nothing of its scratch: {stderr}"
        );
    }
}
