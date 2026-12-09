//! Which window each session here is in, served as an `agent-window`
//! record a session, so Windows folds agents' windows into one row and
//! Programs counts them apart from Joel's own, neither guessing which
//! are agents' (VKCF3Z, 2026-11-11). Each says the session's kitty pane,
//! by its kitty's socket and the pane's id, and its window by the windows
//! daemon's key, found as Sessions.qml finds it: the window opened with
//! the session's app id, or of several, the one its own kitty draws; and
//! for a window opened without one, the one window its kitty draws. One
//! that can't be told apart says no window rather than the wrong one, and
//! that it couldn't tell; only Sessions.qml asks kitty which of several a
//! session is in.
//!
//! One the node says is shown in a pane of a window opened for another,
//! or by hand, as the portal shows a cell, with no window of its own,
//! says that kitty's one window apart, as `shown`: said nowhere, `tell`
//! named nobody for the portal's window, and a line said over it went to
//! the void with no session beside it (Joel, 2026-12-09 21:02Z). It's no
//! `window` of the session's, so the portal stays a window of Joel's in
//! Windows and Programs, and no place is kept for the session by it.

use std::collections::{HashMap, HashSet};
use std::hash::BuildHasher;
use std::path::Path;

use daemon_serve::watch::Held;
use serde_json::{Value, json};

use crate::served::PLACE;
use crate::session::{Lives, Session};

/// The kind each record is served as.
pub const KIND: &str = "agent-window";

/// The key a record says it couldn't tell its window from another's by,
/// which arrangement.rs reads, so neither side spells it alone.
pub const UNTOLD: &str = "untold";

/// The key a record says another's window it's shown in by, which tell.rs
/// reads.
pub const SHOWN: &str = "shown";

/// The kitty pane the node says a held session's window is, `(socket,
/// id)`.
fn shown(one: Session) -> Option<(String, String)> {
    let window = &one.0["window"];
    if window["terminal"] != "kitty" {
        return None;
    }
    let within = window["within"]
        .as_str()
        .filter(|within| !within.is_empty())?;
    Some((within.to_owned(), pane_id(&window["id"])?))
}

/// Whether the node says the pane a session is shown in and no app id of
/// that window's own: a window opened for another cell, or by hand, that
/// it was joined in since, as the portal's is. Only by the node's word of
/// the pane, which goes as the window shows another: the terminal its own
/// record says may be one long closed.
fn in_anothers(one: Session) -> bool {
    let named = one.0["window"]["app_id"]
        .as_str()
        .is_some_and(|app| !app.is_empty());
    !named && shown(one).is_some()
}

/// The kitty pane a session runs in, `(socket, id)`: as the node says a
/// held one's window is, else as its record's terminal says.
fn kitty(one: Session) -> Option<(String, String)> {
    if let Some(pane) = shown(one) {
        return Some(pane);
    }
    let terminal = &one.presence()?["terminal"];
    let scope = terminal["scope"]
        .as_str()
        .filter(|scope| !scope.is_empty())?;
    (terminal["driverId"] == "kitty")
        .then(|| pane_id(&terminal["value"]))
        .flatten()
        .map(|id| (scope.to_owned(), id))
}

/// A kitty pane's id, given as text or a number, when it names one.
fn pane_id(id: &Value) -> Option<String> {
    let id = match id {
        Value::String(id) => id.parse::<u64>().ok()?,
        id => id.as_u64()?,
    };
    (id > 0).then(|| id.to_string())
}

/// The process of the kitty a socket belongs to: named in it, as single
/// instance kitty's `unix:@kitty-<pid>` is, else, for one listening on a
/// socket file, as written beside it, `kitty.pid` for `kitty.sock`, since
/// kitty appends no pid to a socket it's given on its command line. The
/// sessions kitty is one (home.nix's pi-sessions, whose unit writes it).
fn kitty_pid(socket: &str) -> Option<u64> {
    if let Some(pid) = socket.strip_prefix("unix:@kitty-") {
        return pid.parse().ok();
    }
    let path = Path::new(socket.strip_prefix("unix:")?);
    if !path.is_absolute() {
        return None;
    }
    let written = std::fs::read_to_string(path.with_extension("pid")).ok()?;
    written.trim().parse().ok()
}

/// The windows daemon's windows, oldest first.
fn listed(windows: &Held) -> Vec<Window<'_>> {
    let mut listed: Vec<Window> = windows
        .records()
        .filter_map(|(key, window)| {
            Some(Window {
                key,
                id: window["id"].as_u64()?,
                pid: window["pid"].as_u64(),
                opened: window["opened"].as_str().unwrap_or(""),
            })
        })
        .collect();
    listed.sort_by_key(|window| window.id);
    listed
}

struct Window<'a> {
    key: &'a str,
    id: u64,
    pid: Option<u64>,
    opened: &'a str,
}

/// The one of `among` a session's window is: the only one, or of several,
/// the only one its kitty draws.
fn one_of<'a>(among: &[&Window<'a>], pid: Option<u64>) -> Option<&'a str> {
    if let [one] = among {
        return Some(one.key);
    }
    let drawn: Vec<_> = among
        .iter()
        .filter(|window| pid.is_some() && window.pid == pid)
        .collect();
    if let [one] = drawn.as_slice() {
        Some(one.key)
    } else {
        None
    }
}

/// The orchestration a session is under, `(address, title)`: the one
/// orchestrating it, or itself where it orchestrates others.
fn over<'a, S: BuildHasher>(
    one: Session<'a>,
    titles: &HashMap<&'a str, String>,
    orchestrating: &HashSet<&str, S>,
) -> Option<(&'a str, String)> {
    let address = if one.under().is_empty() {
        Some(one.address()).filter(|address| orchestrating.contains(address))?
    } else {
        one.under()
    };
    let title = titles
        .get(address)
        .cloned()
        .unwrap_or_else(|| address.to_owned());
    Some((address, title))
}

/// Every session here's `agent-window` record, running or parked, one a
/// session with a kitty pane or a window to say. `orchestrating` holds
/// the addresses laid out as orchestrating others.
pub fn records<S: BuildHasher>(
    sessions: &[Session<'_>],
    windows: &Held,
    orchestrating: &HashSet<&str, S>,
) -> Vec<Value> {
    let windows = listed(windows);
    let titles: HashMap<&str, String> = sessions
        .iter()
        .map(|one| (one.address(), one.named().0))
        .collect();
    // Each kitty's pid is found once a making, as one written in a file is
    // read from it.
    let mut pids: HashMap<String, Option<u64>> = HashMap::new();
    sessions
        .iter()
        .filter(|one| one.here() && matches!(one.lives(), Lives::Running | Lives::Parked))
        .filter(|one| !one.address().is_empty())
        .filter_map(|one| {
            let kitty = kitty(*one);
            let pid = kitty.as_ref().and_then(|(socket, _)| {
                *pids
                    .entry(socket.clone())
                    .or_insert_with(|| kitty_pid(socket))
            });
            let opened = one.opened();
            let drawn = || {
                windows
                    .iter()
                    .filter(|window| pid.is_some() && window.pid == pid)
            };
            let among: Vec<&Window> = if opened.is_empty() {
                drawn().collect()
            } else {
                windows
                    .iter()
                    .filter(|window| window.opened == opened)
                    .collect()
            };
            let window = one_of(&among, pid);
            // With no window of its own, the one its kitty draws where the node
            // says it's shown in another's.
            let shown = (among.is_empty() && in_anothers(*one))
                .then(|| one_of(&drawn().collect::<Vec<_>>(), pid))
                .flatten();
            // One with no kitty and no window has no record, unless it has
            // several it can't tell apart, as a hosted one with two viewers
            // does, which says so below.
            if kitty.is_none() && window.is_none() && among.is_empty() {
                return None;
            }
            let address = one.address();
            let orchestration = over(*one, &titles, orchestrating).map_or(
                Value::Null,
                |(address, title)| json!({"address": address, "title": title}),
            );
            let mut record = json!({
                "key": format!("{KIND}:{PLACE}:{address}"), "kind": KIND,
                "address": address,
                "kitty": kitty.map_or(Value::Null, |(within, id)| {
                    json!({"id": id, "within": within})
                }),
                "app_id": opened, "window": window, "title": titles[address],
                "orchestration": orchestration,
            });
            // One of several it couldn't tell apart says so, so its window
            // isn't taken as closed (arrangement.rs's unwindowed).
            if window.is_none() && !among.is_empty() {
                record[UNTOLD] = json!(true);
            }
            if let Some(shown) = shown {
                record[SHOWN] = json!(shown);
            }
            Some(record)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn held(address: &str, presence: &Value, window: &Value) -> Value {
        let mut presence = presence.clone();
        presence["addresses"] = json!([address]);
        json!({"key": format!("session:{address}"), "standing": "running", "here": true,
            "presence": presence, "window": window})
    }

    fn window(id: u64, pid: u64, opened: &str) -> (String, Value) {
        (
            format!("window:{id}"),
            json!({"id": id, "pid": pid, "opened": opened}),
        )
    }

    fn made(sessions: &[Value], windows: &[(String, Value)]) -> Vec<Value> {
        let sessions: Vec<Session> = sessions.iter().map(Session).collect();
        let mut held = Held::default();
        let records: Vec<_> = windows
            .iter()
            .map(|(key, one)| {
                let mut one = one.clone();
                one["key"] = json!(key);
                one
            })
            .collect();
        held.took(&json!({"records": records}));
        super::records(&sessions, &held, &HashSet::from(["KELP"]))
    }

    fn windows_of(made: &[Value]) -> Vec<(String, Value)> {
        made.iter()
            .map(|one| {
                (
                    one["address"].as_str().unwrap_or("").to_owned(),
                    one["window"].clone(),
                )
            })
            .collect()
    }

    #[test]
    fn a_held_session_is_in_the_window_opened_with_its_app_id() {
        let kitty = json!({"terminal": "kitty", "within": "unix:@kitty-7", "id": 3,
            "app_id": "pi-spawned.1"});
        let made = made(
            &[held(
                "SKIFF",
                &json!({"questInfo": {"title": "Skiff"},
                "orchestratedBy": "KELP"}),
                &kitty,
            )],
            &[window(2, 9, "pi-spawned.1"), window(4, 7, "pi-spawned.1")],
        );
        assert_eq!(
            made,
            vec![
                json!({"key": "agent-window:agents:SKIFF", "kind": "agent-window",
                "address": "SKIFF", "kitty": {"id": "3", "within": "unix:@kitty-7"},
                "app_id": "pi-spawned.1", "window": "window:4", "title": "Skiff",
                "orchestration": {"address": "KELP", "title": "KELP"}})
            ],
            "of two windows opened with its app id, its own kitty's"
        );
    }

    #[test]
    fn a_kitty_on_a_socket_of_its_own_is_known_by_the_pid_written_beside_it() {
        let folder = std::env::temp_dir().join(format!("agents-kitty-{}", std::process::id()));
        std::fs::create_dir_all(&folder).expect("a folder for the socket");
        std::fs::write(folder.join("kitty.pid"), "7\n").expect("the pid written");
        let socket = format!("unix:{}", folder.join("kitty.sock").display());
        let kitty = json!({"terminal": "kitty", "within": socket, "id": 3});
        let made = made(
            &[held("SKIFF", &json!({}), &kitty)],
            &[window(2, 9, ""), window(4, 7, "")],
        );
        std::fs::remove_dir_all(&folder).expect("the folder gone");
        assert_eq!(
            windows_of(&made),
            vec![("SKIFF".to_owned(), json!("window:4"))],
            "the sessions kitty's pid is read from beside its socket (home.nix's pi-sessions)"
        );
    }

    #[test]
    fn one_that_cant_be_told_apart_says_no_window() {
        let kitty = json!({"terminal": "kitty", "within": "unix:@kitty-7", "id": 3});
        let made = made(
            &[
                held("SKIFF", &json!({}), &kitty),
                held(
                    "REEF",
                    &json!({"hosted": true, "session": "s-reef"}),
                    &json!(null),
                ),
            ],
            &[
                window(2, 7, ""),
                window(4, 7, ""),
                window(6, 5, "pi-hosted.s-reef"),
            ],
        );
        assert_eq!(
            windows_of(&made),
            vec![
                ("SKIFF".to_owned(), json!(null)),
                ("REEF".to_owned(), json!("window:6")),
            ],
            "a kitty drawing two windows says neither; a hosted one is its viewer"
        );
        assert_eq!(
            (made[0].get(UNTOLD), made[1].get(UNTOLD)),
            (Some(&json!(true)), None),
            "and says it couldn't tell, so its window isn't taken as closed (arrangement.rs)"
        );
        assert_eq!(
            made[1]["kitty"],
            json!(null),
            "a hosted session runs in no kitty"
        );
    }

    #[test]
    fn one_shown_in_a_window_opened_for_another_says_its_kittys_one_window_apart() {
        // As the portal shows a cell: the node says the pane, and no app id with it.
        let pane = |pid: u64| json!({"terminal": "kitty", "within": format!("unix:@kitty-{pid}"), "id": 1});
        let hosted = |id: &str| json!({"hosted": true, "session": id});
        let spawned = json!({"terminal": "kitty", "within": "unix:@kitty-9", "id": 2,
            "app_id": "pi-spawned.2"});
        let said = json!({"hosted": true, "session": "s-buoy", "terminal":
            {"driverId": "kitty", "scope": "unix:@kitty-5", "value": "1"}});
        let made = made(
            &[
                held("REEF", &hosted("s-reef"), &pane(7)),
                held("ATOLL", &hosted("s-atoll"), &pane(3)),
                held("WHARF", &hosted("s-wharf"), &pane(4)),
                held("SKIFF", &json!({}), &spawned),
                held("BUOY", &said, &json!(null)),
            ],
            &[
                window(2, 7, "portal"),
                window(4, 9, "pi-spawned.1"),
                window(6, 5, ""),
                window(8, 3, "portal"),
                window(10, 3, "portal"),
                window(12, 4, "portal"),
                window(14, 1, "pi-hosted.s-wharf"),
            ],
        );
        let said_of = |key: &str| {
            made.iter()
                .map(|one| one.get(key).cloned().unwrap_or(Value::Null))
                .collect::<Vec<_>>()
        };
        assert_eq!(
            (windows_of(&made), said_of(SHOWN)),
            (
                vec![
                    ("REEF".to_owned(), json!(null)),
                    ("ATOLL".to_owned(), json!(null)),
                    ("WHARF".to_owned(), json!("window:14")),
                    ("SKIFF".to_owned(), json!(null)),
                    ("BUOY".to_owned(), json!(null)),
                ],
                vec![
                    json!("window:2"),
                    json!(null),
                    json!(null),
                    json!(null),
                    json!(null)
                ]
            ),
            "one the node says is shown in another's window has no window of its own and \
             says its kitty's one window apart, neither of two, and none where it has a \
             viewer of its own; one told with an app id of its own, or whose pane only its \
             own record says, says none"
        );
        assert_eq!(
            said_of(UNTOLD),
            vec![json!(null); 5],
            "and none says it couldn't tell its own window, so each one's close is seen"
        );
    }

    #[test]
    fn only_one_whose_windows_cant_be_told_apart_says_so() {
        let shut = json!({"terminal": "kitty", "within": "unix:@kitty-8", "id": 3});
        let made = made(
            &[
                held(
                    "REEF",
                    &json!({"hosted": true, "session": "s-reef"}),
                    &json!(null),
                ),
                held("BUOY", &json!({}), &shut),
            ],
            &[
                window(6, 5, "pi-hosted.s-reef"),
                window(8, 5, "pi-hosted.s-reef"),
            ],
        );
        assert_eq!(
            windows_of(&made),
            vec![
                ("REEF".to_owned(), json!(null)),
                ("BUOY".to_owned(), json!(null)),
            ],
            "a hosted one with two viewers says neither, and one whose kitty draws none, none"
        );
        assert_eq!(
            (made[0].get(UNTOLD), made[1].get(UNTOLD)),
            (Some(&json!(true)), None),
            "the hosted one says it couldn't tell, so its window isn't taken as closed; one \
             with no window at all doesn't, so its close is seen"
        );
    }

    #[test]
    fn an_orchestrator_leads_its_own_orchestration_and_the_rest_are_under_none() {
        let terminal = |pid: u64| {
            let scope = format!("unix:@kitty-{pid}");
            json!({"driverId": "kitty", "scope": scope, "value": "1"})
        };
        let made = made(
            &[
                held(
                    "KELP",
                    &json!({"questInfo": {"title": "Kelp"},
                    "terminal": terminal(5)}),
                    &json!(null),
                ),
                held("BUOY", &json!({"terminal": terminal(6)}), &json!(null)),
            ],
            &[window(1, 5, ""), window(3, 6, "")],
        );
        assert_eq!(
            made.iter()
                .map(|one| (one["window"].clone(), one["orchestration"].clone()))
                .collect::<Vec<_>>(),
            vec![
                (
                    json!("window:1"),
                    json!({"address": "KELP", "title": "Kelp"})
                ),
                (json!("window:3"), json!(null)),
            ],
            "the one window each kitty draws, and only the orchestrator under itself"
        );
    }

    #[test]
    fn a_session_elsewhere_or_closed_has_no_record() {
        let kitty = json!({"terminal": "kitty", "within": "unix:@kitty-7", "id": 3});
        let mut far = held("FAR", &json!({}), &kitty);
        far["here"] = json!(false);
        let mut closed = held("QUAY", &json!({}), &kitty);
        closed["standing"] = json!("closed");
        let alone = held("HERMIT", &json!({}), &json!(null));
        assert!(
            made(&[far, closed, alone], &[window(1, 7, "")]).is_empty(),
            "only a session here, running or parked, with a pane or a window"
        );
    }
}
