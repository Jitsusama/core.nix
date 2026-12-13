//! What the daemon's own lines in the journal say of a secret ask, read
//! off a stand-in for the journal's socket in the fields it takes: a
//! release a grant made that came to nothing is said as a grant's,
//! with the fault of the machine's it failed for in the daemon's own
//! fixed words; and nothing an ask's file says begins a line of its
//! own. The daemon is the shell's child, and the shell says again what
//! it reads off the daemon's standard error as a warning of its own,
//! so a line said there alone had no level in the journal (a council,
//! 2026-12-13).

use std::os::unix::net::UnixDatagram;
use std::path::Path;

use super::grants::on_main;
use super::{LISTED, answer, put_up, put_up_in, put_up_saying, row_of, saying, stored_bash, yes};
use crate::common::{Manager, Running, STOPPING};
use serde_json::json;

/// A manager that lists nothing and answers a release as having gone
/// well, with no value.
const VALUELESS: &str = r#"
echo '{"state":"answering"}'
while read -r line; do
  [[ $line =~ \"id\":([0-9]+) ]] && id=${BASH_REMATCH[1]}
  [[ $line =~ \"ask\":\"([a-z-]+)\" ]] && ask=${BASH_REMATCH[1]}
  case $ask in
    list) printf '{"id":%s,"entries":[]}\n' "$id" ;;
    *) printf '{"id":%s}\n' "$id" ;;
  esac
done
"#;

/// What ERRING says of a release, in words of its own.
const ITS_OWN: &str = "words the manager chose";

/// A manager that lists nothing and answers a release with an error
/// in words of its own.
const ERRING: &str = r#"
echo '{"state":"answering"}'
while read -r line; do
  [[ $line =~ \"id\":([0-9]+) ]] && id=${BASH_REMATCH[1]}
  [[ $line =~ \"ask\":\"([a-z-]+)\" ]] && ask=${BASH_REMATCH[1]}
  case $ask in
    list) printf '{"id":%s,"entries":[]}\n' "$id" ;;
    *) printf '{"id":%s,"error":{"code":"refused","message":"%s"}}\n' "$id" "$1" ;;
  esac
done
"#;

/// The fields the journal takes for a line of the daemon's own that
/// says `said` at `level`.
fn line(level: u8, said: &str) -> String {
    format!("PRIORITY={level}\nSYSLOG_IDENTIFIER=secret-asks\nMESSAGE={said}\n")
}

/// Each line of the daemon's own that the journal's stand-in holds
/// now, in its fields, waiting for none; its readings are left out.
fn told(journal: &UnixDatagram) -> Vec<String> {
    let mut told = Vec::new();
    let mut line = [0_u8; 8192];
    journal
        .set_nonblocking(true)
        .expect("the journal stand-in reads without waiting");
    while let Ok(length) = journal.recv(&mut line) {
        told.push(String::from_utf8_lossy(&line[..length]).into_owned());
    }
    told.retain(|one| !one.contains("ASK_OUTCOME="));
    told
}

/// Says yes to an ask of `id` put up where `manager` reads the listed
/// reference, and answers the journal's lines for what its release
/// failed for, and all the daemon told it and said on its standard
/// error, once its answer is written.
fn failed_under(name: &str, manager: &str, id: &str) -> (Vec<String>, String) {
    let running = Running::releasing_of(name, &[LISTED], &Manager::Script(manager));
    let journal = running.journal();
    let argv = saying(&stored_bash());
    let argv: Vec<&str> = argv.iter().map(String::as_str).collect();
    put_up(&running, id, LISTED, &argv);
    let mut client = running.client();
    let row = row_of(&mut client, id);
    let said = client.ask(&yes(&row, 812));
    assert_eq!(said["releasing"], true, "the yes: {said}");
    let answered = answer(&running, id);
    assert_eq!(answered["state"], "failed", "the answer: {answered}");
    let told = told(&journal);
    let logged = format!("{told:?}, and on its standard error {:?}", running.logged());
    let failed = told
        .into_iter()
        .filter(|line| line.contains(&format!("MESSAGE={id} failed after")))
        .collect();
    (failed, logged)
}

#[test]
fn a_manager_that_answers_with_no_value_is_a_warning_in_the_daemons_words() {
    // A manager that says a release went well and gives nothing is
    // broken, which is the machine's keeper's to hear.
    let id = "4423456789abcdef0123456789abcdef";
    let (failed, logged) = failed_under("asks-journal-valueless", VALUELESS, id);
    assert_eq!(
        failed,
        [line(
            4,
            &format!(
                "{id} failed after its yes: its value wasn't read: its password manager \
                 answered with no value"
            )
        )],
        "the journal's line for a release whose manager gave no value: {logged}"
    );
}

#[test]
fn a_managers_own_error_is_a_notice_and_none_of_its_words_reach_the_journal() {
    // A manager keeps its words out of every log, since an answer of
    // its may carry a secret, and its own no is an everyday end: a
    // prompt left alone is said so.
    let id = "4523456789abcdef0123456789abcdef";
    let erring = ERRING.replace("$1", ITS_OWN);
    let (failed, logged) = failed_under("asks-journal-erring", &erring, id);
    assert_eq!(
        failed,
        [line(
            5,
            &format!(
                "{id} failed after its yes: its value wasn't read, by no fault of the \
                 machine's that its releaser names; why is kept from the journal"
            )
        )],
        "the journal's line for a release whose manager said an error of its own: {logged}"
    );
    assert!(
        !logged.contains(ITS_OWN),
        "the journal holds a manager's own words: {logged}"
    );
}

#[test]
fn a_grants_release_that_fails_is_said_as_a_grants_with_its_fault() {
    // A grant releases with nobody at the desk, so the journal is where
    // a fault of the machine's under one is read. Nothing held that
    // its line says a grant released it, and a manager that stopped was
    // a notice with no why (a council, 2026-12-13).
    let stopping = Manager::Script(STOPPING);
    let running = Running::releasing_of("asks-journal-grant", &[LISTED], &stopping);
    let journal = running.journal();
    let tree = on_main(&running);
    let argv = saying(&stored_bash());
    let argv: Vec<&str> = argv.iter().map(String::as_str).collect();
    let (first, later) = (
        "4123456789abcdef0123456789abcdef",
        "4223456789abcdef0123456789abcdef",
    );
    put_up_in(&running, &tree, first, LISTED, &argv);
    let mut client = running.client();
    let row = row_of(&mut client, first);
    let said = client.ask(&yes(&row, 812));
    assert_eq!(said["releasing"], true, "the yes: {said}");
    let answered = answer(&running, first);
    assert_eq!(
        answered["state"], "failed",
        "the answer to the yes: {answered}"
    );
    put_up_in(&running, &tree, later, LISTED, &argv);
    let answered = answer(&running, later);
    assert_eq!(
        (&answered["state"], &answered["granted"]),
        (&json!("failed"), &json!(true)),
        "the same ask later wasn't released by the grant, to fail as the first did: {answered}"
    );
    // The manager is started again within a minute of stopping, so the
    // grant's release finds it not yet running, or running and stopping
    // again: either is a fault of the machine's own.
    let told = told(&journal);
    let failed: Vec<&String> = told
        .iter()
        .filter(|line| line.contains(&format!("MESSAGE={later} failed after")))
        .collect();
    let said = format!(
        "{later} failed after a grant released it: its value wasn't read: its password manager"
    );
    let faults = [
        line(4, &format!("{said} wasn't running")),
        line(4, &format!("{said} stopped before it answered")),
    ];
    assert!(
        failed.len() == 1 && faults.iter().any(|fault| fault == failed[0]),
        "the journal's line for a grant's release whose manager stopped: {told:?}"
    );
}

#[test]
fn nothing_an_asks_file_says_begins_a_line_of_its_own_in_the_journal() {
    // The journal takes each line of a field as the field's end, and
    // each line of a daemon's standard error as a line of its own, at
    // the level its mark says. An ask's file is its asker's to write,
    // and a line break and a mark in its tree began an error of any
    // words there (a council, 2026-12-13).
    let running = Running::releasing("asks-journal-forged", &[LISTED]);
    let journal = running.journal();
    let forged = "<3>secret-asks: forged";
    let tree = running.folder.join(format!("a tree\n{forged}"));
    let id = "4323456789abcdef0123456789abcdef";
    let argv = saying(&stored_bash());
    let argv: Vec<&str> = argv.iter().map(String::as_str).collect();
    put_up_in(&running, Path::new(&tree), id, LISTED, &argv);
    // The line saying who asked is written as the ask is taken in,
    // before its row is drawn.
    row_of(&mut running.client(), id);
    let told = told(&journal);
    let named: Vec<&String> = told.iter().filter(|line| line.contains(forged)).collect();
    // The tree is said in quotes, its line break written as an
    // escape, as each of an asker's fields is.
    assert_eq!(
        named,
        [&line(
            6,
            &format!(
                "{id} asked by \"TESTER\" for {LISTED:?} to run {argv:?} in {:?}",
                tree.display().to_string()
            )
        )],
        "the journal's lines naming a tree with a line break and a mark in it: {told:?}"
    );
    let logged = running.logged();
    assert!(
        !logged.contains(forged),
        "a line the journal took was said on the daemon's standard error too: {logged}"
    );
}

#[test]
fn an_ask_from_another_machine_is_said_with_its_machine_in_quotes() {
    // An ask from another machine names no tree, and its line says
    // the machine where a tree would stand: in quotes as the tree
    // is, so every field a line names is said one way.
    let running = Running::releasing("asks-journal-apart", &[LISTED]);
    let journal = running.journal();
    let id = "4423456789abcdef0123456789abcdef";
    let argv = saying(&stored_bash());
    let argv: Vec<&str> = argv.iter().map(String::as_str).collect();
    put_up_saying(&running, &running.folder, id, LISTED, &argv, Some("room-8"));
    row_of(&mut running.client(), id);
    let told = told(&journal);
    let asked: Vec<&String> = told
        .iter()
        .filter(|line| line.contains(" asked by "))
        .collect();
    assert_eq!(
        asked,
        [&line(
            6,
            &format!(
                "{id} asked by \"TESTER\" for {LISTED:?} to run {argv:?} apart, for \"room-8\""
            )
        )],
        "the journal's lines for an ask from another machine: {told:?}"
    );
}
