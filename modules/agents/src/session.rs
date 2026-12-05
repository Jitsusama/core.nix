//! A session as the node tells of it (mycelium's `session` kind): its
//! record read the way the launcher reads it, how it stands, whether
//! what it wants is truly Joel's, where it waits in the machine's queue,
//! and the order the sessions are listed in. Ported from the shell's
//! Sessions.qml, Waiting.js and Jobs.qml, whose cases these tests carry.

use std::collections::HashSet;

use serde_json::Value;

use crate::standing::{self, Stands};

/// One session's record, as the node holds it.
#[derive(Clone, Copy)]
pub struct Session<'a>(pub &'a Value);

/// How the node says a session stands this boot (`standing`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lives {
    Running,
    Parked,
    Closed,
    PassedOver,
}

impl<'a> Session<'a> {
    /// What the session's harness publishes of itself, or null.
    pub fn presence(self) -> Option<&'a Value> {
        self.0
            .get("presence")
            .filter(|presence| presence.is_object())
    }

    fn said(self, field: &str) -> Option<&'a str> {
        self.presence()?.get(field)?.as_str()
    }

    /// The address it goes by first, or none.
    pub fn address(self) -> &'a str {
        self.presence()
            .and_then(|presence| presence.get("addresses"))
            .and_then(|addresses| addresses.get(0))
            .and_then(Value::as_str)
            .unwrap_or("")
    }

    /// Whether it goes by `name`: one of its addresses, or the short id
    /// of the quest it has loaded, as the mesh reaches a quest's session by.
    pub fn goes_by(self, name: &str) -> bool {
        !name.is_empty()
            && (self
                .presence()
                .and_then(|presence| presence.get("addresses"))
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
                .any(|address| address == name)
                || short_id(self.quest()) == name)
    }

    /// The address of the session orchestrating it, or none. One standing
    /// at the top is under none, whoever orchestrates it, since what it's
    /// for is being found there.
    pub fn under(self) -> &'a str {
        if self.at_top().is_some() {
            return "";
        }
        self.said("orchestratedBy").unwrap_or("")
    }

    /// What it stands at Agents' top as, if its presence says it does
    /// (`standsAtTop`): a session Joel goes to by name, such as the void,
    /// as its name and the words beyond it typing finds it by.
    pub fn at_top(self) -> Option<(&'a str, Vec<&'a str>)> {
        let top = self.presence()?.get("standsAtTop")?;
        let name = top.get("name")?.as_str().filter(|name| !name.is_empty())?;
        let keywords = top
            .get("keywords")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .collect();
        Some((name, keywords))
    }

    /// What one standing at the top is for, in the one sentence its
    /// presence says it in (`standsAtTop.what`), or "" where it says none
    /// or doesn't stand there.
    pub fn stands_for(self) -> &'a str {
        self.at_top()
            .and_then(|_| self.presence()?.pointer("/standsAtTop/what")?.as_str())
            .map_or("", str::trim)
    }

    /// Pi's own id for it, by which its spend and jobs are kept.
    pub fn id(self) -> &'a str {
        self.said("session").unwrap_or("")
    }

    /// The quest it has loaded: its questInfo's id, else the older
    /// `quest` its presence names. Never one of its `owns`, which also
    /// names its folder, its repositories and its groups, so a session
    /// started in a folder called CORE01, or in another quest's scratch
    /// folder, would read as on that quest (85PKB2, 2026-12-01).
    pub fn quest(self) -> &'a str {
        self.presence()
            .and_then(|presence| {
                presence
                    .pointer("/questInfo/id")
                    .and_then(Value::as_str)
                    .or_else(|| presence.get("quest")?.as_str())
            })
            .unwrap_or("")
    }

    /// Its quest's whole title, or the name it stands at the top by, and
    /// its folder's name (Sessions.named):
    /// from its record's quest and folder, or, for a record from before
    /// the harness published them, from its window's label; its address
    /// where nothing names it.
    pub fn named(self) -> (String, String) {
        let label = labelled(self.said("title").unwrap_or(""));
        let title = self
            .at_top()
            .map(|(name, _)| name)
            .or_else(|| self.presence()?.pointer("/questInfo/title")?.as_str())
            .filter(|title| !title.is_empty())
            .map_or(label.0, str::to_owned);
        let folder = self.said("cwd").unwrap_or("").trim_end_matches('/');
        let folder = if folder.is_empty() {
            label.1
        } else {
            folder.rsplit('/').next().unwrap_or(folder).to_owned()
        };
        let title = if title.is_empty() {
            self.address().to_owned()
        } else {
            title
        };
        (title, folder)
    }

    /// How the node says it stands this boot.
    pub fn lives(self) -> Lives {
        match self.0.get("standing").and_then(Value::as_str) {
            Some("running") => Lives::Running,
            Some("parked") => Lives::Parked,
            Some("closed") => Lives::Closed,
            _ => Lives::PassedOver,
        }
    }

    /// Whether it runs on this machine.
    pub fn here(self) -> bool {
        self.0.get("here").and_then(Value::as_bool).unwrap_or(true)
    }

    /// The machine it runs on, as the node names it.
    pub fn machine(self) -> &'a str {
        self.0.get("machine").and_then(Value::as_str).unwrap_or("")
    }

    /// Whether its machine can be reached: the node says a session on a
    /// machine it lost is `unreachable` (mycelium's mesh.rs), its only word
    /// for it, as the shell reads it (PiSource.js).
    pub fn reachable(self) -> bool {
        self.0.get("state").and_then(Value::as_str) != Some("unreachable")
    }

    /// Whether Joel can act on its want from here, as the shell judges it
    /// (Waiting.js's reachable): its machine in reach, and it here, with a
    /// window, with words that join it from here, or with answers For You
    /// gives through the node.
    pub fn actionable(self) -> bool {
        let answers = self
            .presence()
            .and_then(|presence| presence.get("wants"))
            .is_some_and(|wants| !crate::wants::answers(wants).is_null());
        let window = self
            .0
            .get("window")
            .is_some_and(|window| !matches!(window, Value::Null | Value::Bool(false)));
        self.reachable() && (self.windowed() || window || answers)
    }

    /// Whether it has a window to go to: one here, as a held session's
    /// kitty window is, since a window opened without an app id is one
    /// only its kitty can say, which Sessions.qml asks; one elsewhere
    /// where the node says how to attach to it, which Go To opens here.
    pub fn windowed(self) -> bool {
        self.here()
            || self.0.get("attach").is_some_and(|attach| match attach {
                Value::Array(command) => !command.is_empty(),
                Value::String(command) => !command.is_empty(),
                Value::Null | Value::Bool(false) => false,
                _ => true,
            })
    }

    /// When the node last heard it change, in milliseconds.
    pub fn changed(self) -> u64 {
        self.0.get("changed").and_then(Value::as_u64).unwrap_or(0)
    }

    /// The app id its window opened with, which the windows daemon says of
    /// the window too: as the node was told it with the window, or for a
    /// hosted session its viewer's, `pi-hosted.<id>`, as Sessions.qml
    /// finds it. Empty for a window opened without one, which only its
    /// kitty can say, so Sessions alone finds it.
    pub fn opened(self) -> String {
        let told = self
            .0
            .get("window")
            .and_then(|window| window.get("app_id"))
            .and_then(Value::as_str)
            .filter(|app| !app.is_empty());
        if let Some(app) = told {
            return app.to_owned();
        }
        let hosted = self
            .presence()
            .and_then(|presence| presence.get("hosted"))
            .is_some_and(|hosted| !matches!(hosted, Value::Null | Value::Bool(false)));
        let id = self.said("session").unwrap_or("");
        let plain = !id.is_empty() && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-');
        if hosted && plain {
            format!("pi-hosted.{id}")
        } else {
            String::new()
        }
    }

    /// How it stands among the others, given who has something Joel can
    /// do now and the machine's queue: needing him only where it `asks`.
    pub fn stands(self, joel_can: &JoelCan, jobs: &[Value]) -> Stands {
        standing::state(
            self.presence(),
            self.asks(joel_can),
            in_line(jobs, self.id()).is_some(),
        )
    }

    /// Whether its want is Joel's to act on now: truly his (`asks_joel`),
    /// and one he can act on from here (`actionable`). One he can't stands
    /// as it would wanting nothing, since nothing he presses reaches it
    /// (Joel, 2026-12-02 18:53: "we can't have things waiting on me that i
    /// can't interact with"), so its row says, leads with, ranks and acts as
    /// that, and Home's summary and the networks' counts count it so, as
    /// the shell's For You and bell leave it out.
    pub fn asks(self, joel_can: &JoelCan) -> bool {
        self.actionable() && asks_joel(self.presence(), joel_can)
    }

    /// The kind of want it has, whoever the want is put to, such as
    /// "approval" or "question" ("want" where it names none); none where
    /// it wants nothing. The node counts any cell with a want as needing
    /// Joel, so a network's count reads this (networks.rs).
    #[must_use]
    pub fn wants(self) -> Option<&'a str> {
        let wants = self
            .presence()?
            .get("wants")
            .filter(|wants| is_set(wants))?;
        Some(wants.get("kind").and_then(Value::as_str).unwrap_or("want"))
    }

    /// How it would stand were its want not Joel's, as one he put off
    /// stands for its hour: parked, paused, in line, working or listening.
    #[must_use]
    pub fn stands_wanting_nothing(self, jobs: &[Value]) -> Stands {
        standing::state(self.presence(), false, in_line(jobs, self.id()).is_some())
    }

    /// How it stands as Joel looks for what waits on him: parked with its
    /// want his still open, it needs him, as For You lists it (wants.rs),
    /// so it wears his mark, counts, ranks and sorts first and is never
    /// folded away, though its acts stay a parked one's
    /// (`standing::acts`); else as it stands. One he can't act on from here
    /// stands as it would wanting nothing (`asks`).
    pub fn stands_to_joel(self, joel_can: &JoelCan, jobs: &[Value]) -> Stands {
        match self.stands(joel_can, jobs) {
            Stands::Parked if self.asks(joel_can) => Stands::Needs,
            stands => stands,
        }
    }
}

/// A window's label, "π - ", its quest's name and " - " its folder, split
/// at the last " - ", since a quest's name may hold one and a folder's
/// name hyphens.
fn labelled(title: &str) -> (String, String) {
    let rest = title.strip_prefix("\u{3c0} - ").unwrap_or(title);
    match rest.rfind(" - ") {
        Some(last) => (
            rest[..last].trim().to_owned(),
            rest[last + 3..].trim().to_owned(),
        ),
        None => (rest.trim().to_owned(), String::new()),
    }
}

/// A quest's short id, the address its session goes by: the last part of
/// a `QEST-20261023-Y2YBTS`, or the id itself where the hypha was minted
/// bare, as every one is from 9 Dec 2026 (85PKB2).
fn short_id(quest: &str) -> &str {
    quest.rsplit('-').next().unwrap_or(quest)
}

/// Who has something Joel can do now, by every name a session's presence
/// might give them: a quest, or a session's own address (Waiting.standing).
#[derive(Debug, Default)]
pub struct JoelCan(pub HashSet<String>);

impl JoelCan {
    pub fn contains(&self, name: &str) -> bool {
        self.0.contains(name)
    }

    /// Who has something Joel can do now, from the to-do daemon's
    /// records (modules/to-do), which judge each to-do `now`, `later` or
    /// `done`: each one now names its quest, the address the harness
    /// keeps its file by (the quest's id's last part), and its owner's.
    pub fn from_to_dos<'a>(records: impl IntoIterator<Item = &'a Value>) -> Self {
        let mut names = HashSet::new();
        for record in records {
            if record.get("state").and_then(Value::as_str) != Some("now") {
                continue;
            }
            let said = |field| record.pointer(field).and_then(Value::as_str);
            if let Some(quest) = said("/item/quest").filter(|quest| !quest.is_empty()) {
                names.insert(quest.to_owned());
                names.insert(quest.rsplit('-').next().unwrap_or(quest).to_uppercase());
            }
            if let Some(owner) = said("/item/owner/address") {
                names.insert(owner.to_owned());
            }
        }
        Self(names)
    }
}

/// The kind of want a secret ask is, as the harness says it and mycelium's
/// node reads it. A miss here falls to the kinds that are Joel's, so a check
/// holds this line, the shell's and the node core locks to one spelling
/// (checks.nix).
const SECRET_ASK: &str = "secret-ask";

/// Whether a session's want is truly on Joel (Waiting.asksJoel). A yes it
/// waits for, or a run stuck without him, only his keys answer. An action
/// stands only while its quest, or the session itself, has something he
/// can do now (`joel_can`), since a presence mirrors every item it keeps,
/// ready or not. A question from a session another orchestrates is put
/// to its orchestrator, who brings Joel what's his. A secret a session
/// asks for is never his as a want: the ask itself is put to him where his
/// yes releases it, a session here's as one of For You's things to do
/// (modules/secret-asks' Asks.qml) and one on another machine's by a node
/// given a command for it (mycelium's `--secret-asks-with`, which this
/// tree passes to no node yet), so its want beside that would ask him
/// twice, with no answer here that releases anything. Where neither is
/// set up the ask is shown nowhere on this machine, and the session's
/// drawer alone says what it waits for. The harness keeps that
/// kind out of the one want a presence leads with, so a session asking for
/// a secret still leads with what else it asks him; were one to lead with
/// it, the rest would wait unseen behind it until the secret is settled.
pub fn asks_joel(presence: Option<&Value>, joel_can: &JoelCan) -> bool {
    let Some(presence) = presence else {
        return false;
    };
    let Some(wants) = presence.get("wants").filter(|wants| is_set(wants)) else {
        return false;
    };
    let names = |field| {
        presence
            .get(field)
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
    };
    match wants.get("kind").and_then(Value::as_str) {
        Some("action") => names("owns")
            .chain(names("addresses"))
            .any(|name| joel_can.contains(name)),
        Some("question") => {
            let orchestrator = presence
                .get("orchestratedBy")
                .and_then(Value::as_str)
                .unwrap_or("");
            orchestrator.is_empty() || names("addresses").any(|address| address == orchestrator)
        }
        Some(SECRET_ASK) => false,
        _ => true,
    }
}

/// Whether a want is there at all, as JavaScript's truth reads it.
fn is_set(value: &Value) -> bool {
    match value {
        Value::Null => false,
        Value::Bool(set) => *set,
        Value::String(said) => !said.is_empty(),
        Value::Number(number) => number.as_f64().is_some_and(|n| n != 0.0),
        Value::Array(_) | Value::Object(_) => true,
    }
}

/// Where a session's first job waiting its turn stands in the machine's
/// queue (Jobs.of), by pi's id for the session.
pub fn in_line(jobs: &[Value], session: &str) -> Option<u64> {
    if session.is_empty() {
        return None;
    }
    jobs.iter()
        .filter(|job| job.pointer("/owner/session").and_then(Value::as_str) == Some(session))
        .find(|job| job.get("state").and_then(Value::as_str) == Some("waiting"))
        .map(|job| job.get("place").and_then(Value::as_u64).unwrap_or(0))
}

/// A place in a line as it's said: 1 as "1st", 12 as "12th", 22 as "22nd".
pub fn ordinal(place: u64) -> String {
    let tens = place % 100;
    let suffix = if (11..=13).contains(&tens) {
        "th"
    } else {
        match place % 10 {
            1 => "st",
            2 => "nd",
            3 => "rd",
            _ => "th",
        }
    };
    format!("{place}{suffix}")
}

/// What Joel calls the session going by `name`, as Agents names it: its
/// quest's title, else its own name; none where no session goes by it.
pub fn called(sessions: &[Session<'_>], name: &str) -> Option<String> {
    sessions
        .iter()
        .find(|one| one.goes_by(name))
        .map(|one| one.named().0)
}

/// The sessions listed in Sessions' order: those running, this machine's
/// first, the one whose window was used last first (`used`, by address),
/// then those elsewhere, the one that changed last first; then those
/// parked, as the node holds them. Closed ones and those passed over
/// aren't listed, as Recent reads the closed.
pub fn in_order<'a>(
    sessions: impl IntoIterator<Item = Session<'a>>,
    used: &dyn Fn(&str) -> u64,
) -> Vec<Session<'a>> {
    let (mut running, parked): (Vec<_>, Vec<_>) = sessions
        .into_iter()
        .filter(|session| matches!(session.lives(), Lives::Running | Lives::Parked))
        .partition(|session| session.lives() == Lives::Running);
    running.sort_by(|a, b| {
        b.here().cmp(&a.here()).then_with(|| {
            if a.here() {
                used(b.address()).cmp(&used(a.address()))
            } else {
                b.changed().cmp(&a.changed())
            }
        })
    });
    running.extend(parked);
    running
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn can(names: &[&str]) -> JoelCan {
        JoelCan(names.iter().map(|name| (*name).to_owned()).collect())
    }

    #[test]
    fn a_session_goes_by_its_addresses_and_its_quests_short_id() {
        let record = json!({"presence": {"addresses": ["P", "Q"],
            "owns": ["reef", "CORE01", "QEST-20261025-OTHERS"],
            "quest": "QEST-20261106-LAMPLT"}});
        let session = Session(&record);
        for name in ["P", "Q", "LAMPLT"] {
            assert!(session.goes_by(name), "it goes by {name}");
        }
        for name in ["", "reef", "20261106", "O", "CORE01", "OTHERS"] {
            assert!(!session.goes_by(name), "it doesn't go by {name:?}");
        }
        let bare = json!({"presence": {"addresses": ["P"], "quest": "F0BKO3"}});
        assert!(
            Session(&bare).goes_by("F0BKO3"),
            "it goes by a quest minted bare"
        );
        let none = json!({"presence": {"addresses": ["P"]}});
        assert!(!Session(&none).goes_by(""), "no quest names nothing");
    }

    #[test]
    fn a_record_says_its_address_quest_and_orchestrator() {
        let record = json!({"presence": {"addresses": ["P", "Q"], "orchestratedBy": "O",
            "owns": ["8IDU4E", "QEST-20261025-OTHERS"], "session": "s-1",
            "questInfo": {"id": "QEST-20261106-AAAAAA"}, "quest": "QEST-20261001-OLDOLD"}});
        let session = Session(&record);
        assert_eq!(session.address(), "P");
        assert_eq!(session.under(), "O");
        assert_eq!(
            session.quest(),
            "QEST-20261106-AAAAAA",
            "its questInfo's, before an older quest and anything it owns"
        );
        let older = json!({"presence": {"owns": ["QEST-20261025-OTHERS"], "quest": "F0BKO3"}});
        assert_eq!(Session(&older).quest(), "F0BKO3", "its quest, minted bare");
        let owning = json!({"presence": {"owns": ["QEST-20261025-OTHERS"]}});
        assert_eq!(Session(&owning).quest(), "", "what it owns names no quest");
        assert_eq!(session.id(), "s-1");
        assert_eq!(
            Session(&json!({})).address(),
            "",
            "no presence names nothing"
        );
    }

    #[test]
    fn one_here_or_one_elsewhere_to_attach_to_has_a_window_to_go_to() {
        assert!(Session(&json!({"here": true})).windowed(), "one here");
        let attach = json!({"here": false, "attach": ["mycelium", "attach", "P"]});
        assert!(Session(&attach).windowed(), "one elsewhere to attach to");
        let unattached = json!({"here": false, "attach": []});
        assert!(
            !Session(&unattached).windowed(),
            "one elsewhere with no way in"
        );
        assert!(
            !Session(&json!({"here": false})).windowed(),
            "one elsewhere the node says nothing of"
        );
    }

    #[test]
    fn a_session_is_named_by_its_quest_and_folder() {
        let record = json!({"presence": {"addresses": ["P"], "cwd": "/src/reef/",
            "questInfo": {"title": "Kelp Water"}, "title": "\u{3c0} - old - x"}});
        assert_eq!(
            Session(&record).named(),
            ("Kelp Water".into(), "reef".into())
        );
        let old =
            json!({"presence": {"addresses": ["P"], "title": "\u{3c0} - Kelp - Water - reef-a"}});
        assert_eq!(
            Session(&old).named(),
            ("Kelp - Water".into(), "reef-a".into()),
            "from its label, split at the last dash"
        );
        let bare = json!({"presence": {"addresses": ["P"]}});
        assert_eq!(
            Session(&bare).named(),
            ("P".into(), String::new()),
            "else its address"
        );
    }

    #[test]
    fn the_node_says_how_each_lives() {
        let lives = |standing: Value| Session(&json!({"standing": standing})).lives();
        assert_eq!(lives(json!("running")), Lives::Running);
        assert_eq!(lives(json!("parked")), Lives::Parked);
        assert_eq!(lives(json!("closed")), Lives::Closed);
        assert_eq!(lives(Value::Null), Lives::PassedOver);
    }

    #[test]
    fn an_action_is_joels_only_while_he_can_do_it_now() {
        let presence = json!({"wants": {"kind": "action"}, "owns": ["QEST-A"], "addresses": ["P"]});
        assert!(
            asks_joel(Some(&presence), &can(&["QEST-A"])),
            "its quest has his item"
        );
        assert!(
            asks_joel(Some(&presence), &can(&["P"])),
            "the session itself has"
        );
        assert!(
            !asks_joel(Some(&presence), &can(&["QEST-B"])),
            "another's isn't his"
        );
    }

    #[test]
    fn joel_can_act_for_each_to_do_now_by_its_quest_and_owner() {
        let records = [
            json!({"state": "now", "item": {"quest": "QEST-20261106-reef01"}}),
            json!({"state": "now", "item": {"quest": "slack", "owner": {"address": "P"}}}),
            json!({"state": "later", "item": {"quest": "QEST-B"}}),
            json!({"kind": "look", "state": "waiting"}),
        ];
        let can = JoelCan::from_to_dos(&records);
        for name in ["QEST-20261106-reef01", "REEF01", "slack", "SLACK", "P"] {
            assert!(can.contains(name), "{name} has something now");
        }
        assert!(!can.contains("QEST-B"), "one for later isn't now");
    }

    #[test]
    fn a_question_is_joels_only_from_one_none_orchestrates() {
        let asked = |orchestrator: Value| {
            let presence = json!({"wants": {"kind": "question"}, "addresses": ["P"],
                "orchestratedBy": orchestrator});
            asks_joel(Some(&presence), &can(&[]))
        };
        assert!(asked(Value::Null), "an orchestrator's own");
        assert!(asked(json!("P")), "one orchestrating itself");
        assert!(!asked(json!("O")), "put to its orchestrator");
    }

    #[test]
    fn a_yes_or_a_stuck_run_is_always_joels_and_no_want_never() {
        let yes = json!({"wants": {"kind": "approval"}, "orchestratedBy": "O"});
        assert!(asks_joel(Some(&yes), &can(&[])), "a yes is always Joel's");
        let stuck = json!({"wants": {"kind": "blocked"}, "orchestratedBy": "O"});
        assert!(asks_joel(Some(&stuck), &can(&[])), "as is a run stuck");
        assert!(
            !asks_joel(Some(&json!({"wants": null})), &can(&[])),
            "no want asks nothing"
        );
        assert!(!asks_joel(None, &can(&["P"])), "no record asks nothing");
    }

    #[test]
    fn a_secret_asked_for_is_never_joels_here_whoever_asks_it() {
        // The want as mycelium's node reads it (src/node/secret_asks.rs).
        let wants = json!({"kind": "secret-ask", "id": "secret-ask@2026-12-04T21:00:00Z",
            "since": "2026-12-04T21:00:00Z", "said": "a secret for gh",
            "asked": r#"{"kind":"secret-ask","item":"op://v/i/f","argv":["gh"]}"#});
        let own = json!({"wants": wants, "addresses": ["P"], "owns": ["QEST-A"]});
        assert!(
            !asks_joel(Some(&own), &can(&["P", "QEST-A"])),
            "an orchestrator's own, with something he can do now, still isn't asked here"
        );
        let led = json!({"wants": wants, "addresses": ["P"], "orchestratedBy": "O"});
        assert!(
            !asks_joel(Some(&led), &can(&[])),
            "nor is one another leads"
        );
        let unknown = json!({"wants": {"kind": "secret_ask"}, "addresses": ["P"]});
        assert!(
            asks_joel(Some(&unknown), &can(&[])),
            "a kind named nowhere here, this one misspelt, is still his"
        );
    }

    #[test]
    fn a_want_from_a_machine_out_of_reach_needs_joel_nowhere() {
        // As the node sends them: a session on a machine it lost is said
        // `unreachable`, running or parked, whatever it holds.
        let parked = json!({"wants": {"kind": "approval"}, "state": "parked"});
        let near = json!({"presence": parked, "state": "ended"});
        let far = json!({"presence": parked, "state": "unreachable", "here": false,
            "attach": ["mycelium", "attach", "r"]});
        assert_eq!(
            Session(&near).stands_to_joel(&can(&[]), &[]),
            Stands::Needs,
            "a parked yes in reach waits on Joel"
        );
        assert_eq!(
            Session(&far).stands_to_joel(&can(&[]), &[]),
            Stands::Parked,
            "one out of reach stands as it would wanting nothing, words to join it or not"
        );
        // Running with words to join it, so only its reach keeps it off.
        let busy = json!({"wants": {"kind": "approval"}, "busy": true});
        let mut running = json!({"presence": busy, "state": "unreachable", "here": false,
            "attach": ["mycelium", "attach", "r"]});
        assert_eq!(
            Session(&running).stands_to_joel(&can(&[]), &[]),
            Stands::Working,
            "one running out of reach stands as working"
        );
        running["state"] = json!("running");
        assert_eq!(
            Session(&running).stands_to_joel(&can(&[]), &[]),
            Stands::Needs,
            "the same in reach waits on Joel"
        );
    }

    #[test]
    fn a_want_elsewhere_is_joels_where_he_can_join_it_or_answer_it() {
        let since = "2026-12-03T12:00:00.000Z";
        let asks = json!({"wants": {"kind": "approval", "since": since}});
        let answers = json!({"wants": {"kind": "approval", "since": since,
            "ask": {"choices": [{"value": "yes"}]}}});
        let stands = |record: Value| Session(&record).stands_to_joel(&can(&[]), &[]);
        let elsewhere = |presence: &Value| {
            json!({"presence": presence, "state": "idle",
            "here": false})
        };
        assert_eq!(
            stands(elsewhere(&asks)),
            Stands::Listening,
            "no way in, no answers"
        );
        assert_eq!(
            stands(elsewhere(&answers)),
            Stands::Needs,
            "answers For You gives"
        );
        let mut joined = elsewhere(&asks);
        joined["attach"] = json!("mycelium attach r");
        assert_eq!(
            stands(joined),
            Stands::Needs,
            "words that join it from here"
        );
        let mut windowed = elsewhere(&asks);
        windowed["window"] = json!({"id": 4});
        assert_eq!(stands(windowed), Stands::Needs, "a window here");
        assert_eq!(
            stands(json!({"presence": asks, "state": "idle"})),
            Stands::Needs,
            "one here"
        );
    }

    #[test]
    fn a_session_waits_where_its_first_waiting_job_stands() {
        let jobs = [
            json!({"owner": {"session": "s-1"}, "state": "running", "place": 0}),
            json!({"owner": {"session": "s-1"}, "state": "waiting", "place": 3}),
            json!({"owner": {"session": "s-2"}, "state": "waiting", "place": 1}),
        ];
        assert_eq!(in_line(&jobs, "s-1"), Some(3));
        assert_eq!(in_line(&jobs, "s-3"), None);
        assert_eq!(
            in_line(&jobs, ""),
            None,
            "a session pi hasn't named waits for nothing"
        );
        let record = json!({"presence": {"session": "s-1", "addresses": ["P"]}});
        assert_eq!(Session(&record).stands(&can(&[]), &jobs), Stands::InLine);
    }

    #[test]
    fn places_are_said_as_ordinals() {
        let said: Vec<_> = [1, 2, 3, 4, 11, 12, 13, 21, 22, 111, 112]
            .map(ordinal)
            .into();
        assert_eq!(
            said.join(" "),
            "1st 2nd 3rd 4th 11th 12th 13th 21st 22nd 111th 112th"
        );
    }

    #[test]
    fn sessions_are_listed_here_first_then_by_change_then_parked() {
        let records = [
            json!({"presence": {"addresses": ["A"]}, "standing": "parked"}),
            json!({"presence": {"addresses": ["B"]}, "standing": "running", "here": false,
                "changed": 5}),
            json!({"presence": {"addresses": ["O"]}, "standing": "running", "here": true}),
            json!({"presence": {"addresses": ["P"]}, "standing": "running", "here": false,
                "changed": 9}),
            json!({"presence": {"addresses": ["Q"]}, "standing": "running", "here": true}),
            json!({"presence": {"addresses": ["X"]}, "standing": "closed"}),
        ];
        let used = |address: &str| u64::from(address == "Q");
        let order: Vec<_> = in_order(records.iter().map(Session), &used)
            .iter()
            .map(|session| session.address())
            .collect();
        assert_eq!(order, ["Q", "O", "P", "B", "A"]);
    }

    #[test]
    fn a_window_is_known_by_the_app_id_it_opened_with_or_its_viewers() {
        let told = json!({"window": {"app_id": "pi-session.4"},
            "presence": {"session": "s-1", "hosted": true}});
        let hosted = json!({"presence": {"session": "s-1", "hosted": true}});
        let odd = json!({"presence": {"session": "s 1", "hosted": true}});
        let held = json!({"window": {"app_id": ""}, "presence": {"session": "s-1"}});
        assert_eq!(
            Session(&told).opened(),
            "pi-session.4",
            "the app id told wins"
        );
        assert_eq!(
            Session(&hosted).opened(),
            "pi-hosted.s-1",
            "else its viewer's"
        );
        assert_eq!(Session(&odd).opened(), "", "never an id no app id can hold");
        assert_eq!(
            Session(&held).opened(),
            "",
            "and none for one opened without"
        );
    }
}
