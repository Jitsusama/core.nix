//! Whom a line Joel says from anywhere goes to, and sending it there
//! (1JQPPC's AI everywhere, 2026-11-11): one working on the quest he
//! names, else the session orchestrating that quest; and a line naming
//! none, as every Super+S line is, to the session standing at Agents'
//! top, the void, never the focused window's session. One door means one
//! model (Joel, 2026-11-13 04:33): the void routes a line about a window
//! itself, so the answer names the focused window's session beside it
//! (`in`), which the shell carries to the void as one of its Attached
//! rows. The shell asks before he sends, without words, to say who will
//! hear it, and again with them; the line goes as a talk does, through
//! the node's steer, so it reaches a session on any machine this one's
//! node links to. One this machine only hears of (wants/relayed.rs)
//! hears no line: the node passes on a pick alone and refuses every
//! other word, so a line that named it was typed and gone. Such a
//! session is passed over for whoever orchestrates its quest, and words
//! asked for it by its address are refused before the node is asked
//! ([`Routes::lives_on`]), in a line that says where they are said.

use std::collections::HashMap;
use std::path::Path;
use std::sync::{Arc, Mutex, PoisonError};

use serde_json::{Value, json};

use crate::acts;
use crate::address::{capitals, shaped};
use crate::session::{Lives, Session};
use crate::wants::relayed;
use crate::windows;

/// How far up its quest's parents a line looks for one to hear it, past
/// which a quest's family is taken to loop.
const DEPTH: usize = 8;

/// Who may hear a line, as the sources last said: held between changes,
/// so an ask is answered without waiting on the loop that makes rows.
#[derive(Clone, Default)]
pub struct Routes(Arc<Mutex<Map>>);

#[derive(Default)]
#[cfg_attr(test, derive(Debug, PartialEq))]
struct Map {
    /// The session each window is, by the windows daemon's key.
    windows: HashMap<String, String>,
    /// Every session running or parked on a machine that can be reached.
    sessions: Vec<Hears>,
    /// Every quest, by its id.
    quests: HashMap<String, Quest>,
    /// The machine each session this one only hears of lives on, by
    /// every address it goes by, in reach or out of it: no words go to
    /// one, whatever its reach.
    afar: HashMap<String, String>,
}

#[cfg_attr(test, derive(Debug, PartialEq))]
struct Hears {
    addresses: Vec<String>,
    quest: String,
    name: String,
    /// Whether it stands at Agents' top, as the void does.
    top: bool,
}

#[cfg_attr(test, derive(Debug, PartialEq))]
struct Quest {
    address: String,
    parent: String,
    orchestrator: String,
}

/// Whom a line goes to, and why: `quest`, `orchestrator` or `top`; or
/// the session in a window, `window`.
#[derive(Debug, PartialEq, Eq)]
pub struct Heard {
    pub to: String,
    pub name: String,
    pub why: &'static str,
}

/// The session each window is, by the windows daemon's key, from the
/// agent-window records `served`: the one whose own it is, and the one
/// the node says is shown in it, as a portal opened by hand shows a cell
/// (windows.rs's `SHOWN`), so a line said over the portal names the
/// session it shows: it named none, and the void heard the line with no
/// session beside it (Joel, 2026-12-09 21:02Z). windows.rs says a session
/// is shown only in a window that's no session's own and that no other is
/// shown in, and the same is held here, own windows first: a record of
/// this kind that reached those served by another hand would else take a
/// window a session owns, and a line typed over that session's window
/// would name another (HBZALA, 2026-12-09). A window that's a session's
/// own names that session whichever of its panes he's in, which isn't
/// known here, and one two say they're shown in names neither. One two
/// say is their own, as two held with no app id in one kitty's one window
/// do, names the one told last, as it did: no case here holds which.
fn in_windows<'a>(served: impl Iterator<Item = &'a Value>) -> HashMap<String, String> {
    let mut own: HashMap<String, String> = HashMap::new();
    let mut shown: HashMap<String, Option<String>> = HashMap::new();
    for record in served.filter(|record| record["kind"] == windows::KIND) {
        let Some(address) = record["address"].as_str() else {
            continue;
        };
        let said = |key: &str| record[key].as_str().filter(|window| !window.is_empty());
        if let Some(window) = said("window") {
            own.insert(window.to_owned(), address.to_owned());
        }
        if let Some(window) = said(windows::SHOWN) {
            shown
                .entry(window.to_owned())
                .and_modify(|one| *one = None)
                .or_insert_with(|| Some(address.to_owned()));
        }
    }
    for (window, address) in shown {
        if let Some(address) = address {
            own.entry(window).or_insert(address);
        }
    }
    own
}

impl Routes {
    /// Holds who may hear a line now: the sessions, the node's quests and
    /// the agent-window records served. Of a session it reads whether it
    /// runs or is parked, whether it is in reach, and its addresses,
    /// quest and name: nothing of how it does (weighed.rs's `DOING`), so
    /// the loop holds them again only once more than that moved.
    pub fn hold<'a>(
        &self,
        sessions: impl Iterator<Item = Session<'a>>,
        quests: impl Iterator<Item = &'a Value>,
        served: impl Iterator<Item = &'a Value>,
    ) {
        let text = |value: &Value| value.as_str().unwrap_or("").to_owned();
        let living: Vec<Session<'a>> = sessions
            .filter(|one| matches!(one.lives(), Lives::Running | Lives::Parked))
            .collect();
        let afar = living
            .iter()
            .filter_map(|one| Some((one, relayed::on(one.presence())?)))
            .flat_map(|(one, on)| one.addresses().map(move |own| (capitals(own), on.clone())))
            .collect();
        let map = Map {
            windows: in_windows(served),
            afar,
            sessions: living
                .into_iter()
                .filter(|one| one.reachable() && !one.address().is_empty())
                .map(|one| Hears {
                    addresses: one.addresses().map(capitals).collect(),
                    quest: one.quest().to_owned(),
                    name: one.named().0,
                    top: one.at_top().is_some(),
                })
                // A line goes to an address, so one whose presence names
                // none can't hear it.
                .filter(|one| !one.addresses.is_empty())
                .collect(),
            quests: quests
                .filter_map(|quest| {
                    let id = quest["id"].as_str()?.to_owned();
                    let quest = Quest {
                        address: capitals(&text(&quest["address"])),
                        parent: text(&quest["parent"]),
                        orchestrator: capitals(&text(&quest["orchestrator"])),
                    };
                    Some((id, quest))
                })
                .collect(),
        };
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) = map;
    }

    /// Whom a line naming `quest` goes to, and one naming none.
    pub fn heard(&self, quest: &str) -> Option<Heard> {
        let map = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        if quest.trim().is_empty() {
            map.at_top()
        } else {
            map.on_quest(quest)
        }
    }

    /// The session reached at `address`, running or parked, as Joel's
    /// words on what it landed go to it first (feedback.rs).
    pub fn by_address(&self, address: &str) -> Option<Heard> {
        let map = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        map.by_address(address, "session")
    }

    /// The session in `window`, named by its key or niri's id for it.
    pub fn in_window(&self, window: &Value) -> Option<Heard> {
        let map = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let key = match window {
            Value::Number(id) => format!("window:{id}"),
            Value::String(key) if key.starts_with("window:") => key.clone(),
            Value::String(id) if !id.is_empty() => format!("window:{id}"),
            _ => return None,
        };
        map.by_address(map.windows.get(&key)?, "window")
    }

    /// The machine the session at `address` lives on, where this one
    /// only hears of it, so no words of the person's go to it from
    /// here: none for any other session, and for an address nobody
    /// running or parked goes by.
    pub fn lives_on(&self, address: &str) -> Option<String> {
        let map = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let address = Some(address).filter(|one| shaped(one)).map(capitals)?;
        map.afar.get(&address).cloned()
    }
}

impl Map {
    fn by_address(&self, address: &str, why: &'static str) -> Option<Heard> {
        // What's asked for is a session's own word too, as the shell reads
        // a presence itself, so one out of an address's shape reaches none.
        let address = Some(address)
            .filter(|address| shaped(address))
            .map(capitals)?;
        let one = self.going_by(&address)?;
        Some(Heard {
            to: one.addresses[0].clone(),
            name: one.name.clone(),
            why,
        })
    }

    /// The session going by `address`: the one whose own it is, its
    /// first, before any that only lists it, since a listed name is a
    /// weaker claim (cells.rs) and a session writes its own presence: one
    /// listing another's own would else be sent that one's words wherever
    /// it came earlier among the sessions.
    fn going_by(&self, address: &str) -> Option<&Hears> {
        let lists = |one: &&Hears| one.addresses.iter().any(|own| own == address);
        self.sessions
            .iter()
            .find(|one| one.addresses[0] == address)
            .or_else(|| self.sessions.iter().find(lists))
    }

    /// Whether `one` hears a line: any but a session this machine only
    /// hears of, which the node passes no words on to.
    fn hears(&self, one: &Hears) -> bool {
        !self.afar.contains_key(&one.addresses[0])
    }

    /// The session standing at Agents' top, the void.
    fn at_top(&self) -> Option<Heard> {
        let one = self
            .sessions
            .iter()
            .find(|one| one.top && self.hears(one))?;
        Some(Heard {
            to: one.addresses[0].clone(),
            name: one.name.clone(),
            why: "top",
        })
    }

    /// A session working on a quest, named by its id or address, or else
    /// the session orchestrating it, or those above.
    fn on_quest(&self, named: &str) -> Option<Heard> {
        let named = named.trim();
        let mut id = self
            .quests
            .iter()
            .find(|(id, quest)| id.eq_ignore_ascii_case(named) || quest.address == capitals(named))
            .map_or_else(|| named.to_owned(), |(id, _)| id.clone());
        // A quest the node doesn't list is named by its address, which is
        // the address of the session working on it.
        let working = |id: &str| {
            let address = self
                .quests
                .get(id)
                .map_or_else(|| capitals(named), |quest| quest.address.clone());
            let one = self
                .sessions
                .iter()
                .filter(|one| self.hears(one))
                .find(|one| one.quest == id || one.addresses[0] == address)
                .or_else(|| self.going_by(&address).filter(|one| self.hears(one)))?;
            Some(Heard {
                to: one.addresses[0].clone(),
                name: one.name.clone(),
                why: "quest",
            })
        };
        if let Some(heard) = working(&id) {
            return Some(heard);
        }
        for _ in 0..DEPTH {
            let quest = self.quests.get(&id)?;
            let leads = self
                .by_address(&quest.orchestrator, "orchestrator")
                .filter(|heard| !self.afar.contains_key(&heard.to));
            if let Some(heard) = leads {
                return Some(heard);
            }
            id.clone_from(&quest.parent);
        }
        None
    }
}

/// The answer to a `tell`: whom its line goes to, and, given words, what
/// the node said of sending them; or an error saying nobody hears it.
pub fn answer(said: &Value, routes: &Routes, node: Option<&Path>, now_ms: u128) -> Value {
    let quest = said["quest"].as_str().unwrap_or("");
    let Some(heard) = routes.heard(quest) else {
        return json!({"error": {"code": "unheard",
            "message": "no session is on that hypha, nor at Agents' top"}});
    };
    let mut answer = json!({"to": heard.to, "name": heard.name, "why": heard.why});
    if let Some(within) = routes.in_window(&said["window"]) {
        answer["in"] = json!({"to": within.to, "name": within.name});
    }
    let words = said["words"].as_str().unwrap_or("");
    if words.trim().is_empty() {
        return answer;
    }
    let talk = json!({"ask": "talk", "address": heard.to, "text": words});
    let sent = match (acts::steer_of(&talk, now_ms), node) {
        (Some(steer), Some(node)) => acts::done(steer, node),
        _ => json!({"error": {"code": "unsteered", "message": "no node to send it through"}}),
    };
    answer["sent"] = sent;
    answer
}

#[cfg(test)]
mod tests {
    use super::*;

    fn session(addresses: &[&str], quest: &str, standing: &str) -> Value {
        json!({"standing": standing, "presence": {"addresses": addresses, "quest": quest,
            "questInfo": {"title": format!("{} Quest", addresses[0])}}})
    }

    fn routes(sessions: &[Value], quests: &[Value], served: &[Value]) -> Routes {
        let routes = Routes::default();
        routes.hold(sessions.iter().map(Session), quests.iter(), served.iter());
        routes
    }

    fn the_void() -> Value {
        json!({"standing": "running", "presence": {"addresses": ["VOID"],
            "standsAtTop": {"name": "The Void"}}})
    }

    fn heard(to: &str, why: &'static str) -> Heard {
        Heard {
            to: to.to_owned(),
            name: format!("{to} Quest"),
            why,
        }
    }

    // The loop holds the routes again only after a making that more
    // than how sessions do called for, or that moved a window's record
    // (main.rs): held at each, they took a tenth of what the makings
    // did at rest (journal, 2026-12-17).
    #[test]
    fn how_a_session_does_moves_no_route() {
        let sessions = || {
            let mut skiff = session(&["SKIFF"], "QEST-1", "running");
            skiff["state"] = json!("idle");
            [the_void(), skiff, session(&["DORY"], "", "parked")]
        };
        let held = |sessions: &[Value]| {
            let routes = routes(sessions, &[], &[]);
            let mut map = routes.0.lock().unwrap_or_else(PoisonError::into_inner);
            std::mem::take(&mut *map)
        };
        let saying = |at: usize, field: &str, value: &Value| {
            let mut said = sessions();
            match field.strip_prefix("presence.") {
                Some(under) => said[at]["presence"][under] = value.clone(),
                None => said[at][field] = value.clone(),
            }
            said
        };
        let as_held = held(&sessions());
        let values = ["ended", "parked", "paused", "busy", "tide"].map(Value::from);
        let others = [json!(true), json!({"now": 9}), Value::Null];
        let mut moved = Vec::new();
        for (field, at) in crate::weighed::DOING
            .iter()
            .flat_map(|field| [0, 1, 2].map(|at| (*field, at)))
        {
            for value in values.iter().chain(&others) {
                if held(&saying(at, field, value)) != as_held {
                    moved.push((field, at, value.clone()));
                }
            }
        }
        let away = held(&saying(1, "state", &json!("unreachable")));
        assert_eq!(
            (moved, away.sessions.len(), as_held.sessions.len()),
            (Vec::new(), 2, 3),
            "no field of how a session does, said each way of the void, one on a \
             quest and one parked, moves whom a line reaches; one out of reach, \
             which the weighing names apart (turns.rs), does"
        );
    }

    #[test]
    fn a_line_naming_no_quest_goes_to_the_void_never_the_focused_windows_session() {
        let unvoided = routes(
            &[
                session(&["SKIFF"], "QEST-1-SKIFF", "running"),
                json!({"standing": "running", "presence": {"addresses": [],
                    "standsAtTop": {"name": "Nameless"}}}),
            ],
            &[],
            &[],
        );
        let routes = routes(
            &[
                session(&["SKIFF"], "QEST-1-SKIFF", "running"),
                the_void(),
                session(&["BUOY"], "QEST-1-BUOY", "parked"),
            ],
            &[],
            &[json!({"kind": "agent-window", "address": "SKIFF", "window": "window:17"})],
        );
        let void = Some(Heard {
            to: "VOID".to_owned(),
            name: "The Void".to_owned(),
            why: "top",
        });
        assert_eq!(
            answer(&json!({"ask": "tell", "window": 17}), &routes, None, 7),
            json!({"to": "VOID", "name": "The Void", "why": "top",
                "in": {"to": "SKIFF", "name": "SKIFF Quest"}}),
            "the void hears it, never the focused window's session, which it names as `in`"
        );
        assert_eq!(
            answer(
                &json!({"ask": "tell", "window": "window:18"}),
                &routes,
                None,
                7
            ),
            json!({"to": "VOID", "name": "The Void", "why": "top"}),
            "a window that's no session's names none"
        );
        assert_eq!(routes.heard(""), void, "nothing named, the void");
        assert_eq!(
            routes.heard("buoy"),
            Some(heard("BUOY", "quest")),
            "a quest named by its address goes to the session on it"
        );
        assert_eq!(
            unvoided.heard(""),
            None,
            "with no void to hear it, nobody, never a panic on one with no address"
        );
    }

    #[test]
    fn a_line_said_over_a_window_a_session_is_shown_in_names_that_session() {
        // As a portal opened by hand shows a cell: BUOY has no window of its own
        // and one it's shown in; SKIFF has its own and is shown in another. And
        // two records windows.rs never makes, as put there by another hand: REEF
        // shown in SKIFF's own window, ATOLL and WEIR both shown in one.
        let routes = routes(
            &[
                session(&["SKIFF"], "QEST-1-SKIFF", "running"),
                the_void(),
                session(&["BUOY"], "QEST-1-BUOY", "running"),
                session(&["REEF"], "QEST-1-REEF", "running"),
                session(&["ATOLL"], "QEST-1-ATOLL", "running"),
                session(&["WEIR"], "QEST-1-WEIR", "running"),
            ],
            &[],
            &[
                json!({"kind": "agent-window", "address": "REEF", "shown": "window:17"}),
                json!({"kind": "agent-window", "address": "SKIFF", "window": "window:17",
                    "shown": "window:21"}),
                json!({"kind": "agent-window", "address": "BUOY", "window": null,
                    "shown": "window:19"}),
                json!({"kind": "agent-window", "address": "ATOLL", "shown": "window:25"}),
                json!({"kind": "agent-window", "address": "WEIR", "shown": "window:25"}),
            ],
        );
        let within = |window: u64| {
            let told = answer(&json!({"ask": "tell", "window": window}), &routes, None, 7);
            (told["to"].clone(), told["in"]["to"].clone())
        };
        assert_eq!(
            [within(19), within(17), within(21), within(23), within(25)],
            [
                (json!("VOID"), json!("BUOY")),
                (json!("VOID"), json!("SKIFF")),
                (json!("VOID"), json!("SKIFF")),
                (json!("VOID"), json!(null)),
                (json!("VOID"), json!(null)),
            ],
            "the void hears each line, and beside it is named the session shown in the window \
             with none of its own; the one whose own the window is, though another says \
             it's shown there; that one again in the window it's shown in too; and nobody \
             for a window no record says, or one two say they're shown in"
        );
    }

    #[test]
    fn a_quest_with_nobody_on_it_goes_to_whoever_orchestrates_it() {
        let quests = [
            json!({"id": "QEST-1-REEF", "address": "REEF", "parent": "QEST-1-HARBOUR",
                "orchestrator": "QUAY"}),
            json!({"id": "QEST-1-KELP", "address": "KELP", "parent": "QEST-1-REEF",
                "orchestrator": "REEF"}),
            json!({"id": "QEST-1-HARBOUR", "address": "HARBOUR", "orchestrator": "HARBOUR"}),
        ];
        let sessions = [
            session(&["P9R1KI", "HARBOUR"], "QEST-1-HARBOUR", "running"),
            session(&["ANCHOR"], "QEST-1-ANCHOR", "closed"),
        ];
        let routes = routes(&sessions, &quests, &[]);
        assert_eq!(
            routes.heard("QEST-1-KELP"),
            Some(Heard {
                to: "P9R1KI".to_owned(),
                name: "P9R1KI Quest".to_owned(),
                why: "orchestrator"
            }),
            "past an orchestrator not running, the one above it, by any address it goes by"
        );
        assert_eq!(
            routes.heard("QEST-1-ANCHOR"),
            None,
            "a closed session hears nothing"
        );
        assert_eq!(routes.heard(""), None, "nothing named and no void, nobody");
    }

    #[test]
    fn a_quest_worked_on_a_machine_out_of_reach_goes_to_whoever_orchestrates_it() {
        let quests = [json!({"id": "QEST-1-REEF", "address": "REEF",
            "orchestrator": "QUAY"})];
        let mut lost = session(&["REEF"], "QEST-1-REEF", "running");
        lost["state"] = json!("unreachable");
        let sessions = [lost, session(&["QUAY"], "QEST-1-QUAY", "running")];
        assert_eq!(
            routes(&sessions, &quests, &[])
                .heard("QEST-1-REEF")
                .map(|heard| heard.to),
            Some("QUAY".to_owned()),
            "a line its machine can't take goes where it's heard"
        );
        assert_eq!(
            routes(&sessions, &quests, &[]).by_address("REEF"),
            None,
            "nor is it reached by its address"
        );
    }

    /// A line naming the quest of a session this machine only hears of
    /// goes to whoever orchestrates it, never to that session, which
    /// the node hands no words: it went there, and was typed and gone.
    /// The session is named where a window shows it, and its machine is
    /// said by each address it goes by, in reach or out of it.
    #[test]
    fn a_session_only_heard_of_hears_no_line_and_says_where_it_lives() {
        let quests = [json!({"id": "QEST-1-REEF", "address": "REEF",
            "orchestrator": "QUAY"})];
        let mut far = session(&["REEF", "SHOAL"], "QEST-1-REEF", "running");
        let linked = [far.clone(), session(&["QUAY"], "QEST-1-QUAY", "running")];
        far["presence"]["relayedFrom"] = json!("kestrel");
        let served = [json!({"kind": windows::KIND, "address": "REEF", "window": "window:7"})];
        let sessions = [far.clone(), session(&["QUAY"], "QEST-1-QUAY", "running")];
        let held = routes(&sessions, &quests, &served);
        let to = |routes: &Routes, quest: &str| routes.heard(quest).map(|heard| heard.to);
        assert_eq!(
            (
                to(&routes(&linked, &quests, &[]), "QEST-1-REEF"),
                to(&held, "QEST-1-REEF"),
                to(&held, "REEF"),
                to(&routes(&sessions[..1], &quests, &[]), "QEST-1-REEF"),
            ),
            (
                Some("REEF".to_owned()),
                Some("QUAY".to_owned()),
                Some("QUAY".to_owned()),
                None
            ),
            "one the node links to hears its quest's line; one only heard of is passed \
             over for its orchestrator, by its quest and by its address, and with \
             nobody above it nobody hears"
        );
        assert_eq!(
            held.in_window(&json!(7)).map(|heard| heard.to),
            Some("REEF".to_owned()),
            "a line said over its window still names it, as words go to the void"
        );
        far["state"] = json!("unreachable");
        let lost = routes(&[far, the_void()], &[], &[]);
        assert_eq!(
            (
                held.lives_on("reef"),
                held.lives_on("SHOAL"),
                lost.lives_on("REEF"),
                held.lives_on("QUAY"),
                held.lives_on("not an address"),
            ),
            (
                Some("kestrel".to_owned()),
                Some("kestrel".to_owned()),
                Some("kestrel".to_owned()),
                None,
                None
            ),
            "its machine is said by each address it goes by, out of reach too, and \
             none for a session of a machine linked from here"
        );
        let mut top = the_void();
        top["presence"]["relayedFrom"] = json!("kestrel");
        assert_eq!(
            routes(&[top], &[], &[]).heard(""),
            None,
            "one at the top that is only heard of hears no line naming no quest"
        );
    }

    #[test]
    fn a_tell_says_who_hears_it_and_sends_only_words() {
        let routes = routes(&[session(&["SKIFF"], "QEST-1-SKIFF", "running")], &[], &[]);
        assert_eq!(
            answer(
                &json!({"ask": "tell", "quest": "QEST-1-SKIFF"}),
                &routes,
                None,
                7
            ),
            json!({"to": "SKIFF", "name": "SKIFF Quest", "why": "quest"}),
            "without words it only says who would hear them"
        );
        assert_eq!(
            answer(
                &json!({"ask": "tell", "quest": "QEST-1-SKIFF", "words": "how goes it?"}),
                &routes,
                None,
                7
            )["sent"]["error"]["code"],
            "unsteered",
            "with no node, words aren't sent"
        );
        assert_eq!(
            answer(
                &json!({"ask": "tell", "quest": "QEST-1-BUOY", "words": "hi"}),
                &routes,
                None,
                7
            )["error"]["code"],
            "unheard",
            "nobody to hear it says so"
        );
    }

    #[test]
    fn a_name_reaches_one_that_only_lists_it_until_its_owner_is_held() {
        // A successor lists the name of the session it took over from, so
        // a line by that name reaches it while no session owns the name.
        let lister = session(&["KELP", "REEF"], "QEST-1-KELP", "running");
        let owner = session(&["REEF"], "QEST-1-ELSE", "running");
        let to = |held: &[Value]| {
            let routes = routes(held, &[], &[]);
            (
                routes.by_address("reef").map(|heard| heard.to),
                routes.heard("reef").map(|heard| heard.to),
            )
        };
        assert_eq!(
            to(std::slice::from_ref(&lister)),
            (Some("KELP".to_owned()), Some("KELP".to_owned())),
            "with no owner held, the one listing it hears, by address or as a quest's name"
        );
        assert_eq!(
            to(&[lister, owner]),
            (Some("REEF".to_owned()), Some("REEF".to_owned())),
            "and its owner once held, though the lister came first and the node lists no \
             hypha by the name"
        );
    }

    #[test]
    fn a_line_is_answered_to_no_address_out_of_its_shape() {
        // A session writes its own presence, and `to` goes into the talk
        // line's sent row: a line break would split it, and the long s
        // capitalises to another session's S.
        let odd = |addresses: &[&str], quest: &str| {
            let mut one = session(addresses, quest, "running");
            one["presence"]["standsAtTop"] = json!({"name": "Odd"});
            one
        };
        let routes = routes(
            &[
                odd(&["BU\nOY", "Buoy"], "QEST-1-BUOY"),
                session(&["DORY", "\u{17f}KIFF"], "QEST-1-DORY", "running"),
                session(&["SKIFF"], "QEST-1-SKIFF", "running"),
                session(&["KELP", "SHOAL"], "QEST-1-KELP", "running"),
                session(&["SHOAL"], "QEST-1-SHOAL", "running"),
            ],
            &[
                json!({"id": "QEST-1-ODD", "address": "\u{17f}hoal",
                    "orchestrator": "\u{17f}hoal"}),
                json!({"id": "QEST-1-REEF", "address": "SHOAL"}),
                json!({"id": "QEST-1-SKIFF", "address": "SKIFF"}),
            ],
            &[],
        );
        assert_eq!(
            (
                routes.by_address("shoal").map(|heard| heard.to),
                routes.heard("QEST-1-REEF").map(|heard| heard.to),
                routes.heard("shoal").map(|heard| heard.to),
                routes.by_address("kelp").map(|heard| heard.to)
            ),
            (
                Some("SHOAL".to_owned()),
                Some("SHOAL".to_owned()),
                Some("SHOAL".to_owned()),
                Some("KELP".to_owned())
            ),
            "an address reaches the session whose own it is, by itself or as a quest's, past \
             one that came first and only lists it"
        );
        let routes = self::routes(
            &[
                odd(&["BU\nOY", "Buoy"], "QEST-1-BUOY"),
                session(&["DORY", "\u{17f}KIFF"], "QEST-1-DORY", "running"),
                session(&["SKIFF"], "QEST-1-SKIFF", "running"),
                session(&["SHOAL"], "QEST-1-SHOAL", "running"),
            ],
            &[
                json!({"id": "QEST-1-ODD", "address": "\u{17f}hoal",
                    "orchestrator": "\u{17f}hoal"}),
                json!({"id": "QEST-1-SKIFF", "address": "SKIFF"}),
            ],
            &[],
        );
        assert_eq!(
            routes.heard(""),
            None,
            "one whose own address has no shape hears nothing, though it stands at the top and \
             lists one that has"
        );
        let to = |asked: &str| routes.by_address(asked).map(|heard| heard.to);
        assert_eq!(
            (to("dory"), to("\u{17f}kiff"), to("buoy"), to("skiff")),
            (
                Some("DORY".to_owned()),
                None,
                None,
                Some("SKIFF".to_owned())
            ),
            "one is reached by its own, never by a long s read as SKIFF's S, nor by a name \
             listed after one refused, and SKIFF's own reaches SKIFF past one listing the long s"
        );
        assert_eq!(
            (routes.heard("QEST-1-ODD"), routes.heard("\u{17f}kiff")),
            (None, None),
            "nor does a quest whose record names a long s reach the session at the S, by its \
             address or its orchestrator, nor a line naming a quest by one"
        );
    }
}
