//! A session as the node tells of it (mycelium's `session` kind): its
//! record read the way the launcher reads it, how it stands, where it
//! waits in the machine's queue, and the order the sessions are listed
//! in; whether what it wants is truly Joel's is joels.rs's. Ported from
//! the shell's Sessions.qml and Jobs.qml, whose cases these tests carry.

use std::borrow::Cow;

use serde_json::Value;

use crate::address::{entries, kept, listed};
use crate::joels::{JoelCan, asks_joel, only_shows};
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

    /// Every address it answers to: those its presence names that have
    /// an address's shape (address.rs), so the daemon's rows, cells and
    /// routes match, show and send to no other.
    pub fn addresses(self) -> impl Iterator<Item = &'a str> {
        let id = self.id();
        self.listing()
            .iter()
            .filter_map(move |entry| listed(id, entry))
    }

    /// The entries of its presence's `addresses`, where they're a list.
    fn listing(self) -> &'a [Value] {
        entries(
            self.id(),
            self.presence()
                .and_then(|presence| presence.get("addresses")),
        )
    }

    /// Its own address, the first its presence names, or none: none too
    /// where that first has no address's shape, since one it only lists
    /// after is a weaker claim (cells.rs) and may be another session's
    /// own, which it would then be keyed, shown and closed as. The first
    /// of the same list `addresses` reads, so it's always one of those.
    pub fn address(self) -> &'a str {
        self.listing()
            .first()
            .and_then(|entry| listed(self.id(), entry))
            .unwrap_or("")
    }

    /// Whether it goes by `name`: one of its addresses, or the short id
    /// of the quest it has loaded, as the mesh reaches a quest's session by.
    pub fn goes_by(self, name: &str) -> bool {
        !name.is_empty()
            && (self.addresses().any(|address| address == name) || short_id(self.quest()) == name)
    }

    /// The address of the session orchestrating it, or none. One standing
    /// at the top is under none, whoever orchestrates it, since what it's
    /// for is being found there.
    pub fn under(self) -> &'a str {
        if self.at_top().is_some() {
            return "";
        }
        self.led_by()
    }

    /// The address its presence says orchestrates it, wherever it
    /// stands, or none: none too where that has no address's shape, as
    /// it's the session's own word and is shown and matched as one. What
    /// stands there that's no string is said as a name out of the shape
    /// is, so a list isn't passed over as a field left out.
    pub fn led_by(self) -> &'a str {
        let named = self
            .presence()
            .and_then(|presence| presence.get("orchestratedBy"));
        kept(self.id(), "orchestratedBy", named).unwrap_or("")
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
        self.presence().map_or("", said_id)
    }

    /// The quest it has loaded: its questInfo's id, else the older
    /// `quest` its presence names. Never one of its `owns`, which also
    /// names its folder, its repositories and its groups, so a session
    /// started in a folder called CORE01, or in another quest's scratch
    /// folder, would read as on that quest (85PKB2, 2026-12-01).
    pub fn quest(self) -> &'a str {
        self.presence().map_or("", loaded)
    }

    /// Its quest's whole title as its presence says it, or none; that of
    /// one kept home, which its presence says by its id, as its README here
    /// heads it (`kept_titles`).
    pub fn quest_title(self) -> Cow<'a, str> {
        let said = self
            .presence()
            .and_then(|presence| presence.pointer("/questInfo/title")?.as_str())
            .unwrap_or("");
        crate::kept_titles::titled(said, self.quest())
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
            .map(|(name, _)| Cow::Borrowed(name))
            .or_else(|| Some(self.quest_title()))
            .filter(|title| !title.is_empty())
            .map_or(label.0, Cow::into_owned);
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

    /// The folder it runs in, whole, as its presence says it, with no
    /// slash at its end, or none said. The root alone keeps its slash.
    pub fn folder(self) -> &'a str {
        let said = self.said("cwd").unwrap_or("");
        let trimmed = said.trim_end_matches('/');
        if trimmed.is_empty() && said.starts_with('/') {
            return "/";
        }
        trimmed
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
    /// (Waiting.js's reachable and Rides.js's ridesOut): it here, with a window, with
    /// words that join it from here, or with answers For You gives through
    /// the node; and its machine in reach, or out of it for less than a
    /// redial takes (ride.rs's `rides`), when one joined before the mark
    /// counts as joined still, the node giving no words for a machine out
    /// of reach.
    pub fn actionable(self, joel_can: &JoelCan) -> bool {
        let answers = self
            .presence()
            .and_then(|presence| presence.get("wants"))
            .is_some_and(|wants| !crate::wants::answers(wants).is_null());
        let window = self
            .0
            .get("window")
            .is_some_and(|window| !matches!(window, Value::Null | Value::Bool(false)));
        let way_in = self.windowed() || window || answers;
        if self.reachable() {
            return way_in;
        }
        self.rides(joel_can.now(), joel_can.reached(self.address()))
            && (way_in || joel_can.joined(self.address()))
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
    /// the shell's For You and bell leave it out. Nor does one whose want
    /// only shows him something ask him (`joels::only_shows`). It is judged
    /// at the instant `joel_can` was given, so a want keeps its row's
    /// standing, rank and count through its machine's redial (`rides`).
    pub fn asks(self, joel_can: &JoelCan) -> bool {
        let shows = self
            .presence()
            .and_then(|presence| presence.get("wants"))
            .is_some_and(only_shows);
        self.actionable(joel_can) && !shows && asks_joel(self.presence(), joel_can)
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

/// Pi's own id for the session a presence is of, or none. The one
/// reading of it: a session's own (`Session::id`) and whose a to-do
/// said on another machine is (joels.rs) both ask here, so the rule
/// and the rows can't read a presence two ways.
pub(crate) fn said_id(presence: &Value) -> &str {
    presence
        .get("session")
        .and_then(Value::as_str)
        .unwrap_or("")
}

/// The quest a presence says it has loaded, or none: its questInfo's
/// id, else the older `quest`. The one reading of it, asked by a
/// session's own (`Session::quest`, which says why never its `owns`)
/// and by which quest kept elsewhere counts for it (joels.rs).
pub(crate) fn loaded(presence: &Value) -> &str {
    presence
        .pointer("/questInfo/id")
        .and_then(Value::as_str)
        .or_else(|| presence.get("quest")?.as_str())
        .unwrap_or("")
}

/// Whether a want is there at all, as JavaScript's truth reads it.
pub(crate) fn is_set(value: &Value) -> bool {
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
    let place = |job: &Value| job.get("place").and_then(Value::as_u64).unwrap_or(0);
    waiting(jobs, session).next().map(place)
}

/// The nearest place a session's waiting jobs say, however they are
/// listed, since that is the turn it comes to first: a waiting job that
/// says none, or says 0, waits all the same, and has no place in line
/// to put in to words.
pub fn place_in_line(jobs: &[Value], session: &str) -> Option<u64> {
    waiting(jobs, session)
        .filter_map(|job| job.get("place").and_then(Value::as_u64))
        .filter(|place| *place > 0)
        .min()
}

/// A session's jobs waiting their turn, by pi's id for the session.
fn waiting<'a>(jobs: &'a [Value], session: &'a str) -> impl Iterator<Item = &'a Value> {
    jobs.iter()
        .filter(move |job| {
            let owner = job.pointer("/owner/session").and_then(Value::as_str);
            !session.is_empty() && owner == Some(session)
        })
        .filter(|job| job.get("state").and_then(Value::as_str) == Some("waiting"))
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
    fn a_session_goes_by_no_address_out_of_its_shape() {
        let odd = ["AB\nCD", "\u{17f}KIFF", "", "A-B", "A B", "ABCDEFGHIJKLM"];
        let record = json!({"presence": {"addresses": [odd[0], odd[1], odd[2], 7, odd[3],
            odd[4], odd[5], "skiff7", "ABCDEFGHIJKL"]}});
        let session = Session(&record);
        assert_eq!(
            session.addresses().collect::<Vec<_>>(),
            ["skiff7", "ABCDEFGHIJKL"],
            "only letters and digits, twelve at most, as written"
        );
        assert_eq!(
            session.address(),
            "",
            "its own is its first, so one it only lists after isn't taken for it"
        );
        for name in odd {
            assert!(!session.goes_by(name), "it doesn't go by {name:?}");
        }
        let first = json!({"presence": {"addresses": ["skiff7", odd[0]],
            "orchestratedBy": odd[1]}});
        assert_eq!(
            (Session(&first).address(), Session(&first).under()),
            ("skiff7", ""),
            "a first of the shape is its own, and it's under no name out of it"
        );
        let listed = json!({"presence": {"addresses": ["skiff7"], "orchestratedBy": ["REEF"]}});
        assert_eq!(
            Session(&listed).under(),
            "",
            "nor under what's no string, a list of one address too"
        );
        // Its own is the first of the list it goes by, and of nothing
        // else that reads as a first: an object's key "0" is none.
        for named in [
            json!(["", "skiff7"]),
            json!([7, "skiff7"]),
            json!({"0": "skiff7"}),
            json!("skiff7"),
        ] {
            let record = json!({"presence": {"addresses": named}});
            assert_eq!(
                Session(&record).address(),
                "",
                "its own isn't skiff7 where {named} is what it names"
            );
        }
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
        let root = json!({"presence": {"addresses": ["P"], "cwd": "//"}});
        assert_eq!(
            (Session(&record).folder(), Session(&root).folder()),
            ("/src/reef", "/"),
            "its folder ends in no slash, but for the root's own"
        );
        let bare = json!({"presence": {"addresses": ["P"]}});
        assert_eq!(
            Session(&bare).folder(),
            "",
            "and one that says none has none"
        );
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
    fn a_want_from_a_machine_out_of_reach_needs_joel_nowhere() {
        // As the node sends them: a session on a machine it lost is said
        // `unreachable`, running or parked, whatever it holds.
        let parked = json!({"wants": {"kind": "approval"}, "state": "parked"});
        let near = json!({"presence": parked, "state": "ended"});
        let far = json!({"presence": parked, "state": "unreachable", "here": false,
            "attach": ["mycelium", "attach", "r"]});
        assert_eq!(
            Session(&near).stands_to_joel(&JoelCan::default(), &[]),
            Stands::Needs,
            "a parked yes in reach waits on Joel"
        );
        assert_eq!(
            Session(&far).stands_to_joel(&JoelCan::default(), &[]),
            Stands::Parked,
            "one out of reach stands as it would wanting nothing, words to join it or not"
        );
        // Running with words to join it, so only its reach keeps it off.
        let busy = json!({"wants": {"kind": "approval"}, "busy": true});
        let mut running = json!({"presence": busy, "state": "unreachable", "here": false,
            "attach": ["mycelium", "attach", "r"]});
        assert_eq!(
            Session(&running).stands_to_joel(&JoelCan::default(), &[]),
            Stands::Working,
            "one running out of reach stands as working"
        );
        running["state"] = json!("running");
        assert_eq!(
            Session(&running).stands_to_joel(&JoelCan::default(), &[]),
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
        let stands = |record: Value| Session(&record).stands_to_joel(&JoelCan::default(), &[]);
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
    fn a_place_in_line_is_the_nearest_a_waiting_job_says() {
        let mine = json!({"session": "s-1"});
        let job = |state: &str, place: u64| json!({"owner": mine, "state": state, "place": place});
        let jobs = [
            job("waiting", 0),
            job("waiting", 5),
            job("running", 1),
            job("waiting", 2),
        ];
        assert_eq!(
            place_in_line(&jobs, "s-1"),
            Some(2),
            "the nearest of those waiting that say a place, wherever it is listed"
        );
        assert_eq!(
            place_in_line(&jobs[..1], "s-1"),
            None,
            "a place of 0 is no place in line"
        );
    }

    #[test]
    fn a_session_waits_where_its_first_waiting_job_stands() {
        let jobs = [
            json!({"owner": {"session": "s-1"}, "state": "running", "place": 0}),
            json!({"owner": {"session": "s-1"}, "state": "waiting", "place": 3}),
            json!({"owner": {"session": "s-2"}, "state": "waiting", "place": 1}),
            json!({"owner": {"session": ""}, "state": "waiting", "place": 4}),
        ];
        assert_eq!(in_line(&jobs, "s-1"), Some(3));
        assert_eq!(in_line(&jobs, "s-3"), None);
        assert_eq!(
            (in_line(&jobs, ""), place_in_line(&jobs, "")),
            (None, None),
            "a session pi hasn't named waits for nothing, though a job names none either"
        );
        let record = json!({"presence": {"session": "s-1", "addresses": ["P"]}});
        assert_eq!(
            Session(&record).stands(&JoelCan::default(), &jobs),
            Stands::InLine
        );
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
