//! A quest shared and waited for, as the harness's spawn runs it: the
//! command prints one JSON line however the wait ends, and exits non-zero
//! unless the machine holds the quest.

use std::fs;
use std::path::Path;
use std::process::{Command, Output, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use mycelium::share::ledger::Ledgers;
use serde_json::Value;

const QUEST: &str = "QEST-20261115-5XF89V";

/// `mycelium share` on kestrel, with no node, its folders under `home`.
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
        .stdin(Stdio::null())
        .output()
        .expect("mycelium runs");
    let line: Value = serde_json::from_slice(&ran.stdout).unwrap_or_else(|error| {
        panic!(
            "no JSON line ({error}): {}",
            String::from_utf8_lossy(&ran.stdout)
        )
    });
    (ran, line)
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
        (&line["writing"], said),
        (&Value::Null, false),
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
        (&line["writing"], said),
        (&Value::Null, false),
        "and nothing is said taken back that wasn't: {line}"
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
        line
    };

    let (_, line) = share(home, &[&to_skiff[..], &["--write"]].concat());
    assert_eq!(line["writing"], "given", "given to write: {line}");
    let line = refused(&[]);
    assert_eq!(mark(), b"write\n", "a share refused leaves the writing");
    assert_eq!(line["writing"], "given", "and says it stands: {line}");

    let line = refused(&["--read"]);
    assert_eq!(mark(), b"", "refused, it took the writing back as asked");
    assert_eq!(line["writing"], "taken-back", "and says so: {line}");
    let line = refused(&[]);
    assert_eq!(
        line["writing"],
        Value::Null,
        "and nothing of it after: {line}"
    );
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
