//! Stubs: how a home node, one that is nobody's worker, lets the sessions
//! of a worker and of a machine that isn't one find each other. Each link
//! carries only its own machine's sessions, so a session on a laptop never
//! heard of one on a room the node lent, and its harness refused to write
//! to it. A home node says to each link a stub of each session living
//! through another link of the other kind: a worker's to a peer, a peer's
//! to a worker. Never a worker's to another worker, which link to each
//! other themselves, and never a stub again, so a stub is one hop.
//!
//! A stub says only who the session is, built field by field, so nothing
//! added to a presence later crosses unasked: its id, the addresses this
//! node judged and kept that no other living session goes by, the machine
//! it lives on as `relayedFrom`, its state, when it was last heard, and its
//! title shown as a log line shows it. It is in no group, holds no lease
//! and is held by no holder, so no group send and no hold's count reaches
//! it. It gives no name the right to speak through the link it went over:
//! what is said to it still crosses this node, which judges each word as
//! ever.

use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

use serde_json::{Map, Value, json};

use crate::store::Presence;

/// The field naming the machine a stub's session lives on, which only a
/// home node writes.
pub const RELAYED_FROM: &str = "relayedFrom";

/// The most stubs of one machine's sessions a link is told, since a room
/// can hold many lanes.
pub const MOST_FROM: usize = 64;

/// The most stubs a link is told in all.
pub const MOST: usize = 256;

/// The most characters of a title a stub carries.
const TITLE_MOST: usize = 120;

/// What a link is told of the sessions living through the others.
#[derive(Debug, Default, PartialEq)]
pub struct Told {
    /// Each stub, by its session's id.
    pub stubs: BTreeMap<String, Arc<Value>>,
    /// Each session left unsaid, by its id, with why.
    pub unsaid: BTreeMap<String, String>,
}

/// What `there`, a link to a `worker` or not, is told of `presences`:
/// a stub of each session living through a link of the other kind, as
/// `is_worker` says of the machine it lives on, but none of `there`'s own,
/// none out of reach, and none that is a stub already.
///
/// An address another living session goes by, on any machine, this one's
/// own and `there`'s included, is left off its stub, so a stub never
/// stands for a name another holds where it lands. A session left with
/// no address is left unsaid, as is any past [`MOST_FROM`] of its machine
/// or [`MOST`] in all, in the order of their ids.
pub fn told(
    presences: &[Presence],
    there: &str,
    worker: bool,
    is_worker: impl Fn(&str) -> bool,
) -> Told {
    let held = held_by(presences);
    let mut sorted: Vec<&Presence> = presences.iter().collect();
    sorted.sort_by(|one, other| one.session.cmp(&other.session));
    let mut told = Told::default();
    let mut from: HashMap<&str, usize> = HashMap::new();
    for presence in sorted {
        let Some(machine) = presence.elsewhere.as_deref() else {
            continue;
        };
        if machine == there
            || !living(presence)
            || presence.body.get(RELAYED_FROM).is_some()
            || is_worker(machine) == worker
        {
            continue;
        }
        let Some(stub) = stub_of(presence, machine, &held) else {
            told.unsaid.insert(
                presence.session.clone(),
                format!(
                    "every address {} goes by on {machine} another living session goes by too",
                    presence.session
                ),
            );
            continue;
        };
        let count = from.entry(machine).or_default();
        if *count >= MOST_FROM || told.stubs.len() >= MOST {
            told.unsaid.insert(
                presence.session.clone(),
                format!("{machine} already has {MOST_FROM} told, or {MOST} are told in all"),
            );
            continue;
        }
        *count += 1;
        told.stubs.insert(presence.session.clone(), Arc::new(stub));
    }
    told
}

/// Whether `presence` lives and a link carries it now.
fn living(presence: &Presence) -> bool {
    presence.lives && presence.unreachable_since.is_none()
}

/// How many living sessions go by each address, upper case, as
/// addresses are matched.
fn held_by(presences: &[Presence]) -> HashMap<String, usize> {
    let mut held = HashMap::new();
    for presence in presences.iter().filter(|presence| living(presence)) {
        for address in addresses(&presence.body) {
            *held.entry(address).or_default() += 1;
        }
    }
    held
}

/// The addresses `body` names, in an address's shape alone, upper case,
/// each once.
fn addresses(body: &Value) -> Vec<String> {
    let mut named: Vec<String> = body
        .get("addresses")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .filter(|address| crate::forage::is_address(address))
        .map(str::to_ascii_uppercase)
        .collect();
    named.sort();
    named.dedup();
    named
}

/// The stub of `presence`, living on `machine`, with only the addresses
/// no other living session goes by, as `held` counts them; none where
/// that leaves none.
fn stub_of(presence: &Presence, machine: &str, held: &HashMap<String, usize>) -> Option<Value> {
    let own: Vec<String> = addresses(&presence.body)
        .into_iter()
        .filter(|address| held.get(address).copied().unwrap_or_default() <= 1)
        .collect();
    if own.is_empty() {
        return None;
    }
    let mut stub = Map::new();
    stub.insert("session".to_owned(), json!(presence.session));
    stub.insert("addresses".to_owned(), json!(own));
    stub.insert(RELAYED_FROM.to_owned(), json!(machine));
    let body = &presence.body;
    if let Some(state) = body.get("state").and_then(Value::as_str) {
        stub.insert("state".to_owned(), json!(shown(state)));
    }
    if let Some(at) = body.get("at").filter(|at| at.is_number()) {
        stub.insert("at".to_owned(), at.clone());
    }
    if let Some(title) = body.get("title").and_then(Value::as_str) {
        stub.insert("title".to_owned(), json!(shown(title)));
    }
    Some(Value::Object(stub))
}

/// `text` as a log line shows it, its controls escaped, cut to
/// [`TITLE_MOST`] characters.
fn shown(text: &str) -> String {
    let cut: String = text.chars().take(TITLE_MOST).collect();
    crate::declared::controls_escaped(&cut)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn presence(session: &str, elsewhere: Option<&str>, body: Value) -> Presence {
        Presence {
            session: session.to_owned(),
            body: Arc::new(body),
            elsewhere: elsewhere.map(str::to_owned),
            lives: true,
            unreachable_since: None,
        }
    }

    /// Kestrel and wren are workers; tern is a peer.
    fn workers(machine: &str) -> bool {
        matches!(machine, "kestrel" | "wren")
    }

    fn lane(session: &str, machine: &str, addresses: &[&str]) -> Presence {
        presence(
            session,
            Some(machine),
            json!({
                "session": session,
                "addresses": addresses,
                "groups": ["#quest/root/q1", "#machine"],
                "title": "a lane",
                "state": "idle",
                "at": 1,
                "prompt": "what it was asked",
                "cwd": "/world/trees/q1",
                "env": {"TOKEN": "x"},
            }),
        )
    }

    #[test]
    fn a_peer_hears_a_workers_sessions_and_a_worker_a_peers_never_anothers() {
        // Proves a link to a peer is told the sessions living on workers,
        // a link to a worker those living on peers, and neither its own,
        // this machine's own, nor another worker's.
        let presences = [
            lane("k1", "kestrel", &["K1K1K1"]),
            lane("w1", "wren", &["W1W1W1"]),
            lane("t1", "tern", &["T1T1T1"]),
            presence(
                "h1",
                None,
                json!({"session": "h1", "addresses": ["H1H1H1"]}),
            ),
        ];

        let to_tern = told(&presences, "tern", false, workers);
        let to_kestrel = told(&presences, "kestrel", true, workers);

        assert_eq!(
            to_tern.stubs.keys().collect::<Vec<_>>(),
            ["k1", "w1"],
            "a peer hears every worker's: {to_tern:?}"
        );
        assert_eq!(
            to_kestrel.stubs.keys().collect::<Vec<_>>(),
            ["t1"],
            "a worker hears the peer's alone: {to_kestrel:?}"
        );
    }

    #[test]
    fn a_stub_says_who_a_session_is_and_nothing_else() {
        // Proves a stub is built of its allowed fields alone: no group,
        // prompt, folder or environment, a title cut and its controls
        // escaped, and the machine it lives on as `relayedFrom`.
        let mut long = lane("k1", "kestrel", &["K1K1K1"]);
        let title = format!("line\u{1b}[2J{}", "x".repeat(200));
        Arc::make_mut(&mut long.body)["title"] = json!(title);

        let to_tern = told(&[long], "tern", false, workers);
        let stub = &to_tern.stubs["k1"];

        let mut fields: Vec<&String> = stub.as_object().map(|s| s.keys().collect()).unwrap();
        fields.sort();
        assert_eq!(
            fields,
            ["addresses", "at", RELAYED_FROM, "session", "state", "title"],
            "only who it is crosses: {stub}"
        );
        assert_eq!(stub[RELAYED_FROM], "kestrel");
        let shown = stub["title"].as_str().unwrap();
        assert!(
            !shown.contains('\u{1b}'),
            "its controls are escaped: {shown}"
        );
        assert!(shown.chars().count() < 140, "it is cut: {shown}");
    }

    #[test]
    fn a_stub_is_one_hop_and_only_of_a_session_a_link_carries_now() {
        // Proves a session already a stub is never told on, nor one ended
        // or out of reach, so a stub goes as its session or its link does.
        let mut stubbed = lane("k1", "kestrel", &["K1K1K1"]);
        Arc::make_mut(&mut stubbed.body)[RELAYED_FROM] = json!("osprey");
        let mut ended = lane("k2", "kestrel", &["K2K2K2"]);
        ended.lives = false;
        let mut unreached = lane("k3", "kestrel", &["K3K3K3"]);
        unreached.unreachable_since = Some(1);

        let to_tern = told(&[stubbed, ended, unreached], "tern", false, workers);

        assert!(to_tern.stubs.is_empty(), "none is told: {to_tern:?}");
    }

    #[test]
    fn a_stub_never_stands_for_a_name_another_living_session_goes_by() {
        // Proves an address a session of the link's own machine, this
        // machine, or any other goes by is left off a stub, and a stub
        // left with none is left unsaid, so the session there keeps it.
        let presences = [
            lane("k1", "kestrel", &["Q1Q1Q1", "K1K1K1"]),
            lane("k2", "kestrel", &["H1H1H1"]),
            lane("t1", "tern", &["Q1Q1Q1"]),
            presence(
                "h1",
                None,
                json!({"session": "h1", "addresses": ["h1h1h1"]}),
            ),
        ];

        let to_tern = told(&presences, "tern", false, workers);

        assert_eq!(to_tern.stubs["k1"]["addresses"], json!(["K1K1K1"]));
        assert!(!to_tern.stubs.contains_key("k2"), "{to_tern:?}");
        assert!(
            to_tern.unsaid.contains_key("k2"),
            "and said why: {to_tern:?}"
        );
    }

    #[test]
    fn a_link_is_told_no_more_than_its_caps() {
        // Proves no more than MOST_FROM of one machine's sessions are told
        // a link, the first by their ids, and the rest are said unsaid.
        let presences: Vec<Presence> = (0..MOST_FROM + 3)
            .map(|n| lane(&format!("k{n:03}"), "kestrel", &[&format!("K{n:03}")]))
            .chain([lane("w1", "wren", &["W1W1W1"])])
            .collect();

        let to_tern = told(&presences, "tern", false, workers);

        assert_eq!(
            to_tern.stubs.len(),
            MOST_FROM + 1,
            "kestrel's capped, wren's told"
        );
        assert!(to_tern.stubs.contains_key("k000") && to_tern.stubs.contains_key("w1"));
        assert_eq!(to_tern.unsaid.len(), 3, "{:?}", to_tern.unsaid.keys());
    }
}
