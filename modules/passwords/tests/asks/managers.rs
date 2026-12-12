//! What a session's secret ask is told where its reference's manager
//! can't be asked, each read whole as the session reads it: one that
//! stops after the person's yes says to ask again once and then tell,
//! while his row says what came of his yes and nothing of a session's
//! to do; one whose program can't be started, and a listed reference no
//! manager reads, are refused unseen, before any row asks for a yes
//! that mends nothing.

use super::{LISTED, answer, put_up, row_keys, row_of, saying, stored_bash, yes};
use crate::common::{Client, Manager, Running, until};
use serde_json::json;

/// A manager that lists nothing and stops at the first thing asked of it
/// past its list, as one that crashes on a release does.
const STOPPING: &str = r#"
echo '{"state":"answering"}'
while read -r line; do
  [[ $line =~ \"id\":([0-9]+) ]] && id=${BASH_REMATCH[1]}
  [[ $line =~ \"ask\":\"([a-z-]+)\" ]] && ask=${BASH_REMATCH[1]}
  case $ask in
    list) printf '{"id":%s,"entries":[]}\n' "$id" ;;
    *) exit 0 ;;
  esac
done
"#;

/// What an ask's row says came of it, once it says it couldn't: asked
/// as a watch of its own, which is told the rows as they stand and then
/// each change, so the saying is heard whichever came first.
fn couldnt(client: &mut Client, id: &str) -> String {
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
