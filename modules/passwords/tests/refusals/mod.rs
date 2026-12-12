//! What the daemon says of a manager it can't ask, as the shell hears it
//! for the person at the keys: one the managers file doesn't name, one
//! that names no program, one whose program can't be started and one
//! that stops before it answers. Each is read whole, to its end: what
//! mends it, his trying again or a change to the settings, and never a
//! telling that is a session's to do. What a session's secret ask is
//! told of the same is read in asks/managers.rs.

use crate::common::{Running, program, until};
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
fn a_manager_the_file_doesnt_name_is_refused_saying_where_they_are_named() {
    let running = Running::with("refusals-nobody", &[("stopping", STOPPING)]);
    let refused = running
        .client()
        .ask(&json!({"id": 1, "ask": "let-in", "manager": "nobody"}));
    assert_eq!(refused["error"]["code"], "refused", "{refused}");
    assert_eq!(
        refused["error"]["message"],
        "no password manager is called nobody; passwords' settings name them",
        "{refused}"
    );
}

#[test]
fn a_manager_that_stops_before_it_answers_says_when_trying_again_works() {
    let running = Running::with("refusals-stopping", &[("stopping", STOPPING)]);
    let refused = running
        .client()
        .ask(&json!({"id": 1, "ask": "let-in", "manager": "stopping"}));
    assert_eq!(refused["error"]["code"], "not-ready", "{refused}");
    assert_eq!(
        refused["error"]["message"],
        "stopping stopped before it answered; passwords tries to start it again within a \
         minute, so try again then",
        "{refused}"
    );
}

// Asked as the daemon starts, with no wait for the manager to be stood:
// an ask that comes before its thread has found it out is woken as it
// does, where it waited out two minutes and the client's limit before.
#[test]
fn a_manager_naming_no_program_is_refused_at_once_saying_what_mends_it() {
    let running = Running::run_by("refusals-no-program", "empty", &[]);
    let refused = running
        .client()
        .ask(&json!({"id": 1, "ask": "let-in", "manager": "empty"}));
    assert_eq!(refused["error"]["code"], "refused", "{refused}");
    assert_eq!(
        refused["error"]["message"],
        "empty names no program in passwords' settings, which this machine's configuration \
         sets (jitsusama.passwords.managers); a change there mends it",
        "{refused}"
    );
}

#[test]
fn a_manager_whose_program_isnt_there_is_refused_at_once_with_the_systems_reason() {
    let running = Running::run_by("refusals-unstartable", "gone", &["/no/such/program"]);
    let refused = running
        .client()
        .ask(&json!({"id": 1, "ask": "let-in", "manager": "gone"}));
    assert_eq!(refused["error"]["code"], "refused", "{refused}");
    assert_eq!(
        refused["error"]["message"],
        "gone can't be started (No such file or directory (os error 2)); passwords' settings \
         name its program, which this machine's configuration sets \
         (jitsusama.passwords.managers); a change there mends it",
        "{refused}"
    );
}

/// A manager that lists nothing and says yes to whatever else is asked
/// of it, in POSIX sh, as it's run by its path alone. An ask's id is
/// the last thing on its line.
const LATE: &str = r#"#!/bin/sh
echo '{"state":"answering"}'
while read -r line; do
  id=${line##*:}
  id=${id%?}
  case $line in
    *'"ask":"list"'*) printf '{"id":%s,"entries":[]}\n' "$id" ;;
    *) printf '{"id":%s}\n' "$id" ;;
  esac
done
"#;

/// How one manager stands, as hello says it.
fn standing(running: &Running, manager: &str) -> String {
    let hello = running.client().ask(&json!({"id": 0, "ask": "hello"}));
    hello["sources"][manager]["state"]
        .as_str()
        .unwrap_or("")
        .to_owned()
}

// What kept a manager from starting is forgotten as it starts: the
// daemon tries its program again, so one put there after is let in, and
// not refused for the reason that stood before.
#[test]
fn a_manager_whose_program_comes_to_be_there_is_let_in_once_it_starts() {
    // Beside the tests' folders, which are named `passwords-TEST-`, so
    // under a name none of them takes.
    let late = std::env::temp_dir().join(format!("a-manager-put-there-{}", std::process::id()));
    let _ = std::fs::remove_file(&late);
    let running = Running::run_by("refusals-late", "late", &[late.to_str().unwrap()]);
    until("the manager is said not to start", || {
        standing(&running, "late") == "refused"
    });
    program(&late, LATE);
    until("the manager is said to answer", || {
        standing(&running, "late") == "answering"
    });
    let let_in = running
        .client()
        .ask(&json!({"id": 1, "ask": "let-in", "manager": "late"}));
    let _ = std::fs::remove_file(&late);
    assert_eq!(let_in["let"], true, "{let_in}");
}
