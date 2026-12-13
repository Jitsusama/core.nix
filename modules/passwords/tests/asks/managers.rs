//! What a session's secret ask is told where its reference's manager
//! can't be asked, each read whole as the session reads it: one that
//! stops after the person's yes says to ask again once and then tell,
//! while his row says what came of his yes and nothing of a session's
//! to do; one whose program can't be started, and a listed reference no
//! manager reads, are refused unseen, before any row asks for a yes
//! that mends nothing; and one whose program comes to be there is asked
//! as any other once it starts.

use super::{LISTED, answer, put_up, row_keys, row_of, saying, stored_bash, yes};
use crate::common::{Client, Manager, Running, STOPPING, program, until};
use serde_json::json;

/// What an ask's row says came of it, once it says it couldn't: asked
/// as a watch of its own, which is told the rows as they stand and then
/// each change, so the saying is heard whichever came first.
pub(super) fn couldnt(client: &mut Client, id: &str) -> String {
    let key = format!("row:asks:{id}");
    client.say(&json!({"id": "f", "ask": "watch", "kind": "row"}));
    loop {
        let heard = client.hear();
        let records = heard["records"].as_array().or(heard["changed"].as_array());
        let said = records
            .into_iter()
            .flatten()
            .filter(|record| record["key"] == key)
            .filter_map(|record| record["row"]["drawer"]["facts"].as_array())
            .flatten()
            .filter_map(|fact| fact["said"].as_str())
            .find(|said| said.starts_with("couldn't: "));
        if let Some(said) = said {
            return said.to_owned();
        }
    }
}

/// Says no row was drawn for an ask refused unseen.
fn drew_no_row(running: &Running) {
    let keys = row_keys(&mut running.client());
    assert!(
        !keys.iter().any(|key| key.starts_with("row:asks:")),
        "an ask refused unseen drew a row: {keys:?}"
    );
}

#[test]
fn a_release_whose_manager_stops_says_to_ask_again_once_and_then_tell() {
    let running = Running::releasing_of("asks-stopping", &[LISTED], &Manager::Script(STOPPING));
    let id = "d123456789abcdef0123456789abcdef";
    let argv = saying(&stored_bash());
    let argv: Vec<&str> = argv.iter().map(String::as_str).collect();
    put_up(&running, id, LISTED, &argv);
    let mut client = running.client();
    let row = row_of(&mut client, id);
    let said = client.ask(&yes(&row, 812));
    assert_eq!(said["releasing"], true, "the yes: {said}");
    let answered = answer(&running, id);
    assert_eq!(answered["state"], "failed", "the answer: {answered}");
    assert_eq!(
        answered["why"],
        "1password stopped before it answered; passwords tries to start it again within a \
         minute, so ask again once; if it says this again, tell your orchestrator, as a \
         finding",
        "the answer: {answered}"
    );
    assert_eq!(
        couldnt(&mut client, id),
        "couldn't: 1password stopped before it answered, so nothing was released; the \
         session is told to ask again once",
        "his row says what a session is told, or another thing"
    );
    // The journal says that the release failed, at warning and in the
    // daemon's own fixed words for a manager that stopped, a fault of
    // the machine's own: written whole, a why went where the manager
    // lets none of its words go, and with no why at notice a manager
    // that stopped was said nowhere the machine's keeper reads (a
    // council, 2026-12-13). No stand-in for the journal is bound
    // here, so the line is read as the daemon says it on standard
    // error where the journal can't be told, its level the mark it
    // begins with: this case and one of steered's are what hold that
    // way round, which a case that binds a stand-in never takes.
    let logged = running.logged();
    let failed: Vec<&str> = logged
        .lines()
        .filter(|line| line.contains(&format!("secret-asks: {id} failed after")))
        .collect();
    assert_eq!(
        failed,
        [format!(
            "<4>secret-asks: {id} failed after its yes: its value wasn't read: its password \
             manager stopped before it answered"
        )],
        "the journal's line for a release whose manager stopped: {logged}"
    );
    // The reading of his yes went the same way round, and is counted
    // from nothing else: what is said in its place is the journal's
    // reason, then the reading's own words in quotes, so its word
    // for a yes taken doesn't read as a value released beside the
    // line above, and the fields health counts from (two councils,
    // 2026-12-13).
    let lost: Vec<&str> = logged
        .lines()
        .filter(|line| line.contains("the journal didn't take"))
        .collect();
    assert!(
        lost.len() == 1
            && lost[0].starts_with("<4>secret-asks: the journal didn't take a line: ")
            && lost[0].contains(&format!("; the line said \"{id} released\" ASK_ITEM_HASH="))
            && lost[0].contains(" ASK_ARGV_HASH="),
        "what is said of the one reading the journal didn't take doesn't say its reason, its \
         own words in quotes and what it is counted from: {lost:?}"
    );
}

#[test]
fn an_ask_whose_manager_cant_be_started_is_refused_unseen_saying_no_ask_mends_it() {
    let gone = Manager::Command(&["/no/such/program"]);
    let running = Running::releasing_of("asks-unstartable", &[LISTED], &gone);
    // The ask is put up once the daemon has tried the program, so it's
    // never drawn in the moment before.
    until("the manager is said not to start", || {
        let hello = running.client().ask(&json!({"id": 0, "ask": "hello"}));
        hello["sources"]["1password"]["state"] == "refused"
    });
    let id = "e123456789abcdef0123456789abcdef";
    let argv = saying(&stored_bash());
    let argv: Vec<&str> = argv.iter().map(String::as_str).collect();
    put_up(&running, id, LISTED, &argv);
    let answered = answer(&running, id);
    assert_eq!(answered["state"], "refused", "the answer: {answered}");
    assert_eq!(
        answered["why"],
        "1password can't be started (No such file or directory (os error 2)), and no ask \
         mends it; tell your orchestrator, as a finding",
        "the answer: {answered}"
    );
    drew_no_row(&running);
}

/// A manager that lists nothing and says yes to whatever else is asked
/// of it, in POSIX sh, as it's run by its path alone.
const LATE: &str = r#"#!/bin/sh
echo '{"state":"answering"}'
while read -r line; do
  id=${line#*\"id\":}
  id=${id%%[,\}]*}
  case $line in
    *'"ask":"list"'*) printf '{"id":%s,"entries":[]}\n' "$id" ;;
    *) printf '{"id":%s}\n' "$id" ;;
  esac
done
"#;

/// How the one manager stands, as hello says it.
fn standing(running: &Running) -> String {
    let hello = running.client().ask(&json!({"id": 0, "ask": "hello"}));
    hello["sources"]["1password"]["state"]
        .as_str()
        .unwrap_or("")
        .to_owned()
}

// What kept a manager from starting is forgotten as it starts: the
// daemon tries its program again, so once one is put there the person
// is let in and a secret ask is drawn, neither refused for the reason
// that stood before.
#[test]
fn a_manager_whose_program_comes_to_be_there_is_asked_once_it_starts() {
    // Beside the tests' folders, which are named `passwords-TEST-`, so
    // under a name none of them takes.
    let late = std::env::temp_dir().join(format!("a-manager-put-there-{}", std::process::id()));
    let _ = std::fs::remove_file(&late);
    let command = [late.to_str().unwrap()];
    let running = Running::releasing_of("asks-late", &[LISTED], &Manager::Command(&command));
    until("the manager is said not to start", || {
        standing(&running) == "refused"
    });
    program(&late, LATE);
    until("the manager is said to answer", || {
        standing(&running) == "answering"
    });
    let let_in = running
        .client()
        .ask(&json!({"id": 1, "ask": "let-in", "manager": "1password"}));
    let id = "a923456789abcdef0123456789abcdef";
    let argv = saying(&stored_bash());
    let argv: Vec<&str> = argv.iter().map(String::as_str).collect();
    put_up(&running, id, LISTED, &argv);
    let drawn = format!("row:asks:{id}");
    until("the ask is drawn", || {
        row_keys(&mut running.client()).contains(&drawn)
    });
    let _ = std::fs::remove_file(&late);
    assert_eq!(let_in["let"], true, "{let_in}");
}

#[test]
fn a_listed_reference_no_manager_reads_is_refused_unseen_saying_so() {
    let other = Manager::Reading("bw://");
    let running = Running::releasing_of("asks-unread-kind", &[LISTED], &other);
    let id = "f123456789abcdef0123456789abcdef";
    let argv = saying(&stored_bash());
    let argv: Vec<&str> = argv.iter().map(String::as_str).collect();
    put_up(&running, id, LISTED, &argv);
    let answered = answer(&running, id);
    assert_eq!(answered["state"], "refused", "the answer: {answered}");
    assert_eq!(
        answered["why"],
        "listed, but no password manager in passwords' settings reads references of its \
         kind, and no ask changes that; tell your orchestrator, as a finding",
        "the answer: {answered}"
    );
    drew_no_row(&running);
}
