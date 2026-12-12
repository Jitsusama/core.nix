//! What the daemon says of a manager it can't ask, as the shell hears it
//! and a session's secret ask is told it: one the managers file doesn't
//! name, one that names no program and one that stops before it answers.
//! Each is read whole, to its end: the same ask where asking again
//! works, and otherwise that no ask mends it and who to tell.

use crate::common::{Running, until};
use serde_json::json;

/// A manager that lists nothing and stops at the first thing asked of it
/// past its list, as one that crashes on an ask does.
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

#[test]
fn a_manager_the_file_doesnt_name_is_refused_saying_no_ask_adds_one() {
    let running = Running::with("refusals-nobody", &[("stopping", STOPPING)]);
    let refused = running
        .client()
        .ask(&json!({"id": 1, "ask": "let-in", "manager": "nobody"}));
    assert_eq!(refused["error"]["code"], "refused", "{refused}");
    assert_eq!(
        refused["error"]["message"],
        "no password manager is called nobody, and no ask adds one; tell your orchestrator, \
         as a finding",
        "{refused}"
    );
}

#[test]
fn a_manager_that_stops_before_it_answers_says_the_same_ask_works_again() {
    let running = Running::with("refusals-stopping", &[("stopping", STOPPING)]);
    let refused = running
        .client()
        .ask(&json!({"id": 1, "ask": "let-in", "manager": "stopping"}));
    assert_eq!(refused["error"]["code"], "not-ready", "{refused}");
    assert_eq!(
        refused["error"]["message"],
        "stopping stopped before it answered; passwords tries to start it again within a \
         minute, so ask again",
        "{refused}"
    );
}

#[test]
fn a_manager_naming_no_program_is_refused_at_once_saying_no_ask_mends_it() {
    let running = Running::naming_no_program("refusals-no-program", "empty");
    until("the manager is said to name no program", || {
        let hello = running.client().ask(&json!({"id": 0, "ask": "hello"}));
        hello["sources"]["empty"]["reason"] == "it names no program"
    });
    let refused = running
        .client()
        .ask(&json!({"id": 1, "ask": "let-in", "manager": "empty"}));
    assert_eq!(refused["error"]["code"], "refused", "{refused}");
    assert_eq!(
        refused["error"]["message"],
        "empty names no program in passwords' settings, and no ask gives it one; tell your \
         orchestrator, as a finding",
        "{refused}"
    );
}
