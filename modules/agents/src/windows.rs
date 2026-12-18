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
//! A running session the node says is shown in a pane with no app id told
//! with it, as a portal Joel opened by hand shows a hosted cell, says that
//! kitty's one window apart, as `shown`, whether or not it has a window of
//! its own: said nowhere, `tell` named nobody for the portal's window, and
//! a line said over it went to the void with no session beside it (Joel,
//! 2026-12-09 21:02Z). By the node's seat's reading of its source, run
//! by nobody here (KP0L6A, 2026-12-09), the node takes a join's window
//! off as the join ends, so one shown no longer says none. It's said only
//! of a window that's no session's own and that no other is shown in, so
//! it's true as served; `tell` holds the same of what it reads, and the
//! shell's talk line keeps a rule of its own for a window the daemon
//! names nobody for (TalkOver.js). For a hosted session
//! it's no `window`: the portal stays a window of Joel's in Windows' fold
//! and Programs' count, and no place is kept for the session by it.
//!
//! Not every cell a portal shows is said so. A held session with no app id
//! takes the one window its kitty draws as its own, by the rule above. A
//! portal the launcher opens passes its window's app id to each join inside
//! it, by the same reading of the node, so the cell it shows would take
//! that window as its own too; TalkOver.js reads that cell as never opened
//! with the window's app id, and no row here holds either. And a cell on
//! another machine has no window in the node's word, so none is said.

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

/// The key a record says by which window, not its own, it's shown in,
/// which tell.rs reads.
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

/// Whether the node says the pane a session is shown in and no app id
/// with it: a window opened by hand that it was joined in since, as a
/// portal's is. Only by the node's word of the pane, which goes as that
/// join ends: the terminal its own record says may be one long closed.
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

/// What's found of one session among the windows niri lists.
struct Found<'a, 'w> {
    one: Session<'a>,
    kitty: Option<(String, String)>,
    opened: String,
    window: Option<&'w str>,
    /// Whether it has several windows it couldn't tell apart.
    untold: bool,
    /// The window the node's word says it's shown in, before the others
    /// are asked whose it is.
    shown: Option<&'w str>,
}

/// What's found of `one`, or none for one with no kitty and no window,
/// unless it has several it can't tell apart, as a hosted one with two
/// viewers does. Each kitty's pid is found once a making (`pids`), as one
/// written in a file is read from it.
fn found<'a, 'w>(
    one: Session<'a>,
    windows: &[Window<'w>],
    pids: &mut HashMap<String, Option<u64>>,
) -> Option<Found<'a, 'w>> {
    let kitty = kitty(one);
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
    if kitty.is_none() && window.is_none() && among.is_empty() {
        return None;
    }
    // The one window its kitty draws, where the node says it's shown in a
    // pane told with no app id. Only of one running: a parked one is joined
    // in no pane.
    let shown = (one.lives() == Lives::Running && in_anothers(one))
        .then(|| one_of(&drawn().collect::<Vec<_>>(), pid))
        .flatten();
    Some(Found {
        one,
        kitty,
        opened,
        window,
        untold: window.is_none() && !among.is_empty(),
        shown,
    })
}

/// Every session here's `agent-window` record, running or parked, one a
/// session with a kitty pane or a window to say. `orchestrating` holds
/// the addresses laid out as orchestrating others.
pub fn records<S: BuildHasher>(
    sessions: &[Session<'_>],
    windows: &Held,
    orchestrating: &HashSet<&str, S>,
) -> Vec<Value> {
    records_read(sessions, windows, orchestrating).0
}

/// Each kitty's process as its socket named it or its file beside it
/// was read (`kitty_pid`), by its socket.
pub type Kitties = HashMap<String, Option<u64>>;

/// [`records`], and each kitty's process as they read it: all they read
/// beyond what they're given, so what's kept from them can tell when
/// they'd read otherwise ([`kitties_stand`]).
pub fn records_read<S: BuildHasher>(
    sessions: &[Session<'_>],
    windows: &Held,
    orchestrating: &HashSet<&str, S>,
) -> (Vec<Value>, Kitties) {
    let windows = listed(windows);
    let titles: HashMap<&str, String> = sessions
        .iter()
        .map(|one| (one.address(), one.named().0))
        .collect();
    let mut pids: HashMap<String, Option<u64>> = HashMap::new();
    let found: Vec<Found> = sessions
        .iter()
        .filter(|one| one.here() && matches!(one.lives(), Lives::Running | Lives::Parked))
        .filter(|one| !one.address().is_empty())
        .filter_map(|one| found(*one, &windows, &mut pids))
        .collect();
    // A window that's a session's own, or that two say they're shown in, is
    // said as shown by none: which pane he's in isn't known here, and the
    // record's readers take `shown` as it's served.
    let own: HashSet<&str> = found.iter().filter_map(|each| each.window).collect();
    let mut said: HashMap<&str, usize> = HashMap::new();
    for window in found.iter().filter_map(|each| each.shown) {
        *said.entry(window).or_default() += 1;
    }
    let records = found
        .into_iter()
        .map(|each| {
            let address = each.one.address();
            let orchestration = over(each.one, &titles, orchestrating).map_or(
                Value::Null,
                |(address, title)| json!({"address": address, "title": title}),
            );
            let mut record = json!({
                "key": format!("{KIND}:{PLACE}:{address}"), "kind": KIND,
                "address": address,
                "kitty": each.kitty.map_or(Value::Null, |(within, id)| {
                    json!({"id": id, "within": within})
                }),
                "app_id": each.opened, "window": each.window, "title": titles[address],
                "orchestration": orchestration,
            });
            // One of several it couldn't tell apart says so, so its window
            // isn't taken as closed (arrangement.rs's unwindowed).
            if each.untold {
                record[UNTOLD] = json!(true);
            }
            let shown = each
                .shown
                .filter(|window| !own.contains(window) && said.get(window) == Some(&1));
            if let Some(shown) = shown {
                record[SHOWN] = json!(shown);
            }
            record
        })
        .collect();
    (records, pids)
}

/// Whether each kitty's process reads now as `read` holds it.
pub fn kitties_stand(read: &Kitties) -> bool {
    read.iter().all(|(socket, pid)| kitty_pid(socket) == *pid)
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
    fn one_shown_in_a_window_opened_by_hand_says_its_kittys_one_window_apart() {
        // As a portal opened by hand shows a cell: the node says the pane, and no
        // app id with it. Each such window is its kitty's, as niri names one.
        let pane = |pid: u64| json!({"terminal": "kitty", "within": format!("unix:@kitty-{pid}"), "id": 1});
        let hosted = |id: &str| json!({"hosted": true, "session": id});
        let spawned = json!({"terminal": "kitty", "within": "unix:@kitty-9", "id": 2,
            "app_id": "pi-spawned.2"});
        let said = json!({"hosted": true, "session": "s-buoy", "terminal":
            {"driverId": "kitty", "scope": "unix:@kitty-5", "value": "1"}});
        let sloops = json!({"terminal": "kitty", "within": "unix:@kitty-15", "id": 2,
            "app_id": "pi-spawned.7"});
        let mut kedge = held("KEDGE", &hosted("s-kedge"), &pane(11));
        kedge["standing"] = json!("parked");
        let mut ketch = held("KETCH", &hosted("s-ketch"), &pane(19));
        ketch["standing"] = json!("parked");
        let made = made(
            &[
                held("REEF", &hosted("s-reef"), &pane(7)),
                held("ATOLL", &hosted("s-atoll"), &pane(3)),
                held("WHARF", &hosted("s-wharf"), &pane(4)),
                held("SKIFF", &json!({}), &spawned),
                held("BUOY", &said, &json!(null)),
                kedge,
                held("JETTY", &hosted("s-jetty"), &pane(13)),
                held("WEIR", &hosted("s-weir"), &pane(13)),
                held("QUAY", &hosted("s-quay"), &pane(15)),
                held("SLOOP", &json!({}), &sloops),
                held("DORY", &json!({}), &pane(17)),
                ketch,
                held("YAWL", &hosted("s-yawl"), &pane(19)),
            ],
            &[
                window(2, 7, "kitty"),
                window(4, 9, "pi-spawned.1"),
                window(6, 5, "kitty"),
                window(8, 3, "kitty"),
                window(10, 3, "kitty"),
                window(12, 4, "kitty"),
                window(14, 1, "pi-hosted.s-wharf"),
                window(16, 11, "kitty"),
                window(18, 13, "kitty"),
                window(20, 15, "pi-spawned.7"),
                window(22, 17, "kitty"),
                window(24, 19, "kitty"),
            ],
        );
        let told: Vec<(&str, &Value, Value)> = made
            .iter()
            .map(|one| {
                (
                    one["address"].as_str().unwrap_or(""),
                    &one["window"],
                    one.get(SHOWN).cloned().unwrap_or(Value::Null),
                )
            })
            .collect();
        let none = json!(null);
        let own = (json!("window:14"), json!("window:20"), json!("window:22"));
        assert_eq!(
            told,
            vec![
                ("REEF", &none, json!("window:2")),
                ("ATOLL", &none, json!(null)),
                ("WHARF", &own.0, json!("window:12")),
                ("SKIFF", &none, json!(null)),
                ("BUOY", &none, json!(null)),
                ("KEDGE", &none, json!(null)),
                ("JETTY", &none, json!(null)),
                ("WEIR", &none, json!(null)),
                ("QUAY", &none, json!(null)),
                ("SLOOP", &own.1, json!(null)),
                ("DORY", &own.2, json!(null)),
                ("KETCH", &none, json!(null)),
                ("YAWL", &none, json!("window:24")),
            ],
            "each by its address, its own window, and the one it's shown in: a hosted one the \
             node says is in a pane of a window opened by hand says its kitty's one window \
             apart, with no window of its own (REEF) or beside its viewer (WHARF); none \
             where its kitty draws two (ATOLL), where it was told with an app id of its own \
             (SKIFF), where only its own record says the pane (BUOY), where it's parked \
             (KEDGE), where two say the one window (JETTY, WEIR), or where that window is \
             a session's own, another's told after it (QUAY in SLOOP's) or its own (DORY); \
             and a parked one in its pane counts for nothing against it (YAWL beside KETCH)"
        );
        assert_eq!(
            made.iter().filter(|one| one.get(UNTOLD).is_some()).count(),
            0,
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
