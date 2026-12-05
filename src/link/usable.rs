//! Whether the far end of a link can use a message, judged by where the
//! peers it names live: a link sends a message only where an addressee
//! or a member of a group it is sent to lives, where it answers a message
//! from there, or where its addressing can't be judged. Over a link not a
//! worker's a message is held back only when every peer it names is known
//! to live elsewhere, so one for a peer no presence names goes there, as
//! it did before.
//!
//! A worker keeps only its own sessions' messages and passes none on, so
//! over a link to one a group is judged, and a message for a peer no
//! presence names, by its address, is held back until a session the
//! worker sends says it is reached by that address: one its presence
//! is judged by, the first 64 it lists that are spelled as an address,
//! its own address where it lists it at all, or its own id. What the
//! session said counts ([`Reached`]),
//! whatever this end kept of it, since a worker's presence may be kept
//! without a name another session holds, held back to be judged, or not
//! taken at all, and its session hears its address on its machine all
//! the same. One for a group no presence names still goes, since a
//! session may hear a group its presence doesn't name. A peer's own
//! group, or one under it, is the exception: no session of a worker's
//! may list one, so none is ever named there, and a message for one
//! is judged as one for that peer's address is. Sent to every
//! worker, a message for such a peer was of use to none: each time a
//! peer ended, or its presence was gone for a moment, every room was
//! sent its last hour of messages. Presences cross a single
//! link, so any other far end may pass a message on to members this end
//! never heard of, as a node does for the machines linked only to it; a
//! message for a group always goes there. An address is judged over
//! every link, since a peer known at all is known on a direct link.

use std::collections::HashSet;

use serde_json::Value;

use crate::forage;
use crate::mesh::within;
use crate::store::Presence;

/// The addresses and groups of some machine's sessions, as presences name
/// them: addresses upper case and groups as the mesh reads them
/// ([`group_written`]), as targets are matched.
#[derive(Debug, Default)]
struct Members {
    addresses: HashSet<String>,
    groups: HashSet<String>,
}

/// The addresses a session a link's far end sent says messages reach it
/// by: those its presence is judged by, its own id, and the address it
/// always has where it lists it, upper case, as it said them, before
/// this end judged what it keeps of that presence.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Reached(HashSet<String>);

impl Reached {
    /// What `session`, whose presence says `body`, says it is reached
    /// by: its own id, and the addresses its presence is judged by
    /// ([`forage::addresses`]), those spelled as an address and the
    /// first 64 of them. A link holds this for each of a
    /// worker's sessions for as long as it lives, and a presence lists
    /// as many names as its frame holds, so read whole a worker could
    /// park a frame's worth for each; and a name past those judged is
    /// named in no refusal and kept in no presence, so it counts for
    /// nothing here either, and routing reads the one list judging
    /// does. The address it always has ([`super::sessions_own`]) is
    /// listed last, after each quest it was on, so where its presence
    /// lists it at all it is counted by itself rather than lost to the
    /// 64; one that doesn't list it isn't reached by it.
    #[must_use]
    pub fn said(session: &str, body: &Value) -> Self {
        let all = body.get("addresses").unwrap_or(&Value::Null);
        let listed = forage::addresses(all);
        let own = super::sessions_own(session);
        let lists_own = all.as_array().is_some_and(|all| {
            (all.iter().filter_map(Value::as_str)).any(|one| one.eq_ignore_ascii_case(&own))
        });
        Self(
            std::iter::once(session)
                .chain(lists_own.then_some(own.as_str()))
                .chain(listed.iter().map(String::as_str))
                .map(str::to_ascii_uppercase)
                .collect(),
        )
    }
}

impl Members {
    /// Adds the addresses and groups `body`, a presence's, names. An
    /// address's case is folded as ASCII alone, as names are compared
    /// everywhere else, so no spelling folds by Unicode into another
    /// session's address.
    fn add(&mut self, body: &Value) {
        let names = |field: &str| {
            body.get(field)
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
                .collect::<Vec<_>>()
        };
        self.addresses
            .extend(names("addresses").into_iter().map(str::to_ascii_uppercase));
        self.groups
            .extend(names("groups").into_iter().map(group_written));
    }

    /// Whether `target`, a message's, names one of these.
    fn named(&self, target: &Target) -> bool {
        match target {
            Target::Address(address) => self.addresses.contains(address),
            Target::Group(group) => self.groups.iter().any(|member| within(member, group)),
        }
    }
}

/// A group `said` in a presence or as a message's target, as it is
/// matched: lower case, with `/` between its parts. The mesh reads
/// `.` and `/` alike there and writes a group in lower case as
/// Unicode lower-cases it, which is no case folding
/// ([`crate::mesh::group_for`]), and a worker's socket keeps the
/// groups a session lists as the mesh writes them, so one spelled
/// either way is the same group here as it is there. Unlike an
/// address, a group is no session's alone: listing one is how a
/// session joins it, so a spelling that folds into it takes nothing
/// a plain one wouldn't.
///
/// It is one rule for every word, a group to the mesh or not, and a
/// peer's own spelled as a group among them, which over a link not a
/// worker's is matched as any group is and never by the address it
/// names; a worker's link judges it by that address
/// ([`Target::peers_own`]). So two words that
/// matched by their letters in lower case, as every group once was
/// matched, still do: alike, one under the other, or a quest down
/// another's chain ([`within`]). The quest groups a worker's stub is
/// cut by are read so too ([`super::interest`]).
///
/// Each `.` is made a `/` before the case is lowered, and the order
/// holds the two spellings alike: Unicode lower-cases a capital
/// sigma by what follows it, and reads past a `.` to the next
/// letter but not past a `/`, so lowered first the one word spelled
/// both ways would come out as two.
pub(super) fn group_written(said: &str) -> String {
    said.replace('.', "/").to_lowercase()
}

/// What a message is sent to, where it can be judged.
#[derive(Debug)]
enum Target {
    /// A peer, by its address, upper case.
    Address(String),
    /// A group, as it is matched ([`group_written`]).
    Group(String),
}

impl Target {
    /// The target `to` names, or none where it can't be judged.
    fn of(to: &Value) -> Option<Self> {
        let to = to.as_str()?;
        if to.len() <= 1 {
            return None;
        }
        if let Some(address) = to.strip_prefix('@') {
            Some(Self::Address(address.to_ascii_uppercase()))
        } else if to.starts_with('#') {
            Some(Self::Group(group_written(to)))
        } else {
            None
        }
    }

    /// The address of the peer whose own group this is, or is under,
    /// upper case, which a link to a worker judges it by. A worker's
    /// session may list no such group, at its own node's socket or as
    /// this end keeps its presence, so none is ever named there; left
    /// a group it was known nowhere and went to every worker at once,
    /// as a message for a peer no presence names did. The mesh sends
    /// a peer what is sent to its own group, so it goes only where a
    /// session of the worker's is that peer. The group of every peer,
    /// named alone, is no one peer's and has none.
    fn peers_own(&self) -> Option<String> {
        let Self::Group(group) = self else {
            return None;
        };
        let under = group.strip_prefix("#peer/")?;
        let (peer, _) = under.split_once('/').unwrap_or((under, ""));
        (!peer.is_empty()).then(|| peer.to_ascii_uppercase())
    }
}

/// The most peers and groups a link keeps of a message it holds back
/// ([`Aim::of`]).
const MOST_AIMED: usize = 64;

/// The most bytes of names a link keeps of a message it holds back.
const MOST_AIMED_BYTES: usize = 4096;

/// What a message is judged by: what it is sent to and what it
/// answers. A link keeps this of each message it holds back, so
/// judging it again, as a presence at the other end moves or a minute
/// passes, reads no file: read from the store each time, a node
/// linked to 32 rooms made 340,000 reads a second on 5 December to
/// send 50 messages in a minute. The store keeps a message as it
/// first came, so what one names never moves under what is kept.
#[derive(Debug)]
pub struct Aim {
    /// Each it is sent to, none for one that can't be judged; none
    /// where it lists none at all.
    to: Option<Vec<Option<Target>>>,
    /// What it answers.
    answers: Answers,
}

/// The message a message answers, as far as it is known.
#[derive(Debug)]
enum Answers {
    /// It answers none.
    Nothing,
    /// It answers the message of this id, which the store has yet to
    /// hold: it is looked for again at each judging, as it may come.
    Unfound(String),
    /// It answers one from this peer, upper case, or one that names
    /// no sender.
    From(Option<String>),
}

impl Aim {
    /// What `body`, a message, is judged by, however much it names.
    fn whole(body: &Value) -> Self {
        let to = body.get("to").and_then(Value::as_array);
        let answers = body.get("re").and_then(Value::as_str);
        Self {
            to: to.map(|to| to.iter().map(Target::of).collect()),
            answers: answers.map_or(Answers::Nothing, |id| Answers::Unfound(id.to_owned())),
        }
    }

    /// What `body`, a message, is judged by, for a link to keep while
    /// it holds the message back; none for one that names over
    /// [`MOST_AIMED`] or over [`MOST_AIMED_BYTES`] of names, which is
    /// read from the store at each judging instead, so what a link
    /// keeps of each held back is bounded whatever a message lists.
    #[must_use]
    pub fn of(body: &Value) -> Option<Self> {
        let to = body.get("to").and_then(Value::as_array);
        let listed = to.map_or(0, Vec::len);
        let named = |name: &Value| name.as_str().map_or(0, str::len);
        let bytes =
            to.into_iter().flatten().map(named).sum::<usize>() + body.get("re").map_or(0, named);
        (listed <= MOST_AIMED && bytes <= MOST_AIMED_BYTES).then(|| Self::whole(body))
    }
}

/// How long a presence out of reach still counts where it was, in
/// milliseconds: a node starting again marks every far machine out of
/// reach from the moment its links dropped, and they come back over
/// seconds, so one link's catch-up judged with the rest still down took
/// every peer on them as known nowhere. On 3 December that sent about
/// 7 MB of messages held back for other machines to each of 28 rooms
/// in the three minutes after a restart. A machine down longer than this
/// is gone as before, and a message for its peers goes where it may be
/// carried on.
pub const UNREACHED_STILL_COUNTS: i64 = 10 * 60 * 1000;

/// Where the sessions a link's far end and every machine known live.
#[derive(Debug, Default)]
pub struct Lives {
    /// Whether the far end is a worker, which passes no message on, so
    /// a group can be judged by its members there.
    worker: bool,
    /// Those whose presences the link's far end sent.
    there: Members,
    /// Those of every presence this machine holds, its own included.
    anywhere: Members,
    /// The addresses the sessions the far end sent over this link say
    /// they are reached by ([`Reached`]), where the link told of them
    /// ([`Lives::hearing`]).
    said: HashSet<String>,
}

impl Lives {
    /// Where the sessions of `presences` live, those `there` sent standing
    /// for the link's far end, a `worker` or not, at `now`. A presence from
    /// a machine no link has reached for [`UNREACHED_STILL_COUNTS`] counts
    /// nowhere, since it says only where its peer was, so a message for
    /// that peer goes as though no presence named it and a far end that
    /// can carry it on gets it, which a worker can't. One out of reach for
    /// less counts where it was, as its machine is likely only linking
    /// again.
    #[must_use]
    pub fn of(presences: &[Presence], there: &str, worker: bool, now: i64) -> Self {
        let mut lives = Self {
            worker,
            ..Self::default()
        };
        for presence in presences {
            let gone = presence
                .unreachable_since
                .is_some_and(|since| now.saturating_sub(since) >= UNREACHED_STILL_COUNTS);
            if gone {
                continue;
            }
            if presence.elsewhere.as_deref() == Some(there) {
                lives.there.add(&presence.body);
            }
            lives.anywhere.add(&presence.body);
        }
        lives
    }

    /// Counts what each of `said`, the sessions the far end sent over
    /// this link, says it is reached by, so a worker is sent a message
    /// for a peer no presence names once a session of its own says it
    /// is reached by that address ([`Reached::said`]).
    #[must_use]
    pub fn hearing<'a>(mut self, said: impl IntoIterator<Item = &'a Reached>) -> Self {
        for Reached(addresses) in said {
            self.said.extend(addresses.iter().cloned());
        }
        self
    }

    /// Whether the far end can use `body`, a message: some peer it is
    /// sent to lives there, or it is sent to what can't be judged, or to
    /// a group known nowhere, or to a peer known nowhere that, where
    /// the far end is a worker, a session it sent says it is reached
    /// by, or, over a link not a worker's, to any group, or it answers
    /// a message, as `earlier` finds it, from a peer there. A worker
    /// is sent one for a peer's own group as it is one for that peer
    /// ([`Target::peers_own`]).
    #[must_use]
    pub fn use_for(&self, body: &Value, earlier: impl Fn(&str) -> Option<Value>) -> bool {
        self.aimed(&mut Aim::whole(body), earlier)
    }

    /// Whether the far end can use the message `aim` was kept of, as
    /// [`Self::use_for`] judges it whole: a message it answers that
    /// `earlier` finds is kept in `aim` once found, so it is looked
    /// for no more.
    #[must_use]
    pub fn aimed(&self, aim: &mut Aim, earlier: impl Fn(&str) -> Option<Value>) -> bool {
        let Some(to) = &aim.to else {
            return true;
        };
        if to.is_empty() {
            return true;
        }
        for target in to {
            let Some(target) = target else {
                return true;
            };
            if !self.worker && matches!(target, Target::Group(_)) {
                return true;
            }
            // Only a worker's link judges a group, so this is one: a
            // peer's own group goes as its address would, held back
            // until a session the worker sent says the address while
            // no presence names it.
            if let Some(peer) = target.peers_own() {
                let there = self.there.addresses.contains(&peer);
                let known = self.anywhere.addresses.contains(&peer);
                if there || (!known && self.said.contains(&peer)) {
                    return true;
                }
                continue;
            }
            // A worker passes nothing on, so a peer known nowhere is no
            // reason to send it there, unless a session it sent says it
            // is reached by that address. A group known nowhere still
            // goes, since a session may hear one its presence doesn't
            // name.
            let held = self.worker
                && matches!(target, Target::Address(address) if !self.said.contains(address));
            if self.there.named(target) || (!held && !self.anywhere.named(target)) {
                return true;
            }
        }
        if let Answers::Unfound(id) = &aim.answers
            && let Some(answered) = earlier(id)
        {
            let from = answered.get("from").and_then(Value::as_str);
            aim.answers = Answers::From(from.map(str::to_ascii_uppercase));
        }
        matches!(&aim.answers, Answers::From(Some(from)) if self.there.addresses.contains(from))
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use serde_json::json;

    use super::*;

    /// When each case judges, past every mark its presences carry.
    const NOW: i64 = 1_796_321_306_621;

    fn presence(session: &str, elsewhere: Option<&str>, body: Value) -> Presence {
        Presence {
            session: session.to_owned(),
            body: Arc::new(body),
            elsewhere: elsewhere.map(str::to_owned),
            lives: true,
            unreachable_since: None,
        }
    }

    /// Where kestrel's, osprey's and this machine's sessions live, as a
    /// link to kestrel, a `worker` or not, judges them.
    fn lives_as(worker: bool) -> Lives {
        Lives::of(
            &[
                presence(
                    "kestrel-1",
                    Some("kestrel"),
                    json!({"addresses": ["20KSI7"], "groups": ["#quest/root/4uhc5q"]}),
                ),
                presence(
                    "osprey-1",
                    Some("osprey"),
                    json!({"addresses": ["16V6F4"], "groups": ["#harness"]}),
                ),
                presence("here-1", None, json!({"addresses": ["7ARV2T"]})),
            ],
            "kestrel",
            worker,
            NOW,
        )
    }

    fn lives() -> Lives {
        lives_as(true)
    }

    #[test]
    fn a_message_goes_where_a_peer_it_names_lives_or_none_is_known() {
        // Proves a message is used where its addressee or a member of its
        // group lives, or, over a link not a worker's, where it names a
        // peer known nowhere, and not where every peer it names lives
        // elsewhere.
        let lives = lives();
        let passing = lives_as(false);
        let none = |_: &str| None;

        assert!(lives.use_for(&json!({"to": ["@20ksi7"]}), none));
        assert!(lives.use_for(&json!({"to": ["#quest/4uhc5q"]}), none));
        assert!(lives.use_for(&json!({"to": ["#quest/root"]}), none));
        assert!(passing.use_for(&json!({"to": ["@CIJMZQ"]}), none));
        assert!(passing.use_for(&json!({"to": ["@16V6F4", "@CIJMZQ"]}), none));
        assert!(!lives.use_for(&json!({"to": ["@16V6F4"]}), none));
        assert!(!lives.use_for(&json!({"to": ["@7ARV2T", "#harness"]}), none));
    }

    #[test]
    fn a_group_is_judged_only_over_a_link_to_a_worker() {
        // Proves a message for a group whose only known member lives on
        // osprey still goes to kestrel when kestrel is no worker, since it
        // may pass it on to members never heard of here, and is held back
        // from kestrel only as a worker; an address is judged either way.
        let unknown = |_: &str| None;
        let node = lives_as(false);
        let worker = lives_as(true);

        assert!(node.use_for(&json!({"to": ["#harness"]}), unknown));
        assert!(!worker.use_for(&json!({"to": ["#harness"]}), unknown));
        assert!(!node.use_for(&json!({"to": ["@16V6F4"]}), unknown));
    }

    #[test]
    fn a_worker_is_sent_no_message_for_a_peer_no_presence_names() {
        // Proves a message for a peer no presence names is held back from
        // a worker, which passes no message on, and still goes to a far
        // end that may. Sent to workers too, each peer that ended, or
        // whose presence was gone for a moment, had its last hour of
        // messages sent over every room's link: 146 to each room for one
        // peer in one minute on 5 December.
        let unknown = |_: &str| None;
        let node = lives_as(false);
        let worker = lives_as(true);

        assert!(node.use_for(&json!({"to": ["@CIJMZQ"]}), unknown));
        assert!(!worker.use_for(&json!({"to": ["@CIJMZQ"]}), unknown));
        assert!(!worker.use_for(&json!({"to": ["@16V6F4", "@CIJMZQ"]}), unknown));
        assert!(worker.use_for(&json!({"to": ["@20KSI7", "@CIJMZQ"]}), unknown));
        assert!(worker.use_for(&json!({"to": ["@CIJMZQ", "@20KSI7"]}), unknown));
        assert!(worker.use_for(&json!({"to": ["@CIJMZQ", "#nobody"]}), unknown));

        // A session the worker sent that says the address, as one its
        // presence lists or as its own id, is reached by it there,
        // whatever was kept of its presence; one known elsewhere isn't.
        let said = [
            Reached::said("lane-1", &json!({"addresses": ["cijmzq", "16V6F4"]})),
            Reached::said("lane-2", &json!({})),
        ];
        let heard = lives_as(true).hearing(&said);
        assert!(heard.use_for(&json!({"to": ["@CIJMZQ"]}), unknown));
        assert!(heard.use_for(&json!({"to": ["@lane-2"]}), unknown));
        assert!(!heard.use_for(&json!({"to": ["@LANE-3"]}), unknown));
        assert!(!heard.use_for(&json!({"to": ["@16V6F4"]}), unknown));
        let answers = |id: &str| (id == "asked").then(|| json!({"from": "20KSI7"}));
        assert!(worker.use_for(&json!({"to": ["@CIJMZQ"], "re": "asked"}), answers));
    }

    // The owner's ruling with #891's go: a worker's session may list
    // no peer's own group, so none was ever named over a worker's link
    // and a word sent to one, known nowhere as a group, went to every
    // worker there is, as a word to a peer no presence names did until
    // it was held back. It is that peer's address spelled another way.
    #[test]
    fn a_peers_own_group_goes_to_a_worker_only_where_its_address_would() {
        let none = |_: &str| None;
        let to = |target: &str| json!({"to": [target]});
        let worker = lives_as(true);

        // Where a session of the worker's is that peer, however the
        // group is spelled, and one under it too.
        for there in ["#peer/20ksi7", "#Peer.20KSI7", "#peer/20ksi7/notes"] {
            assert!(worker.use_for(&to(there), none), "{there}");
        }
        // Not where the peer lives elsewhere, nor where no presence
        // names it and no session of the worker's says it is that peer.
        for elsewhere in [
            "#peer/16v6f4",
            "#PEER.16V6F4",
            "#peer/16v6f4/notes",
            "#peer/cijmzq",
            "#peer.cijmzq.notes",
        ] {
            assert!(!worker.use_for(&to(elsewhere), none), "{elsewhere}");
        }
        // A session the worker sent that says the address is reached
        // by the group as it is by the address, whatever was kept of it.
        let names = json!({"addresses": ["cijmzq", "16V6F4"]});
        let said = [Reached::said("lane-1", &names)];
        let heard = lives_as(true).hearing(&said);
        assert!(heard.use_for(&to("#peer/cijmzq"), none));
        assert!(heard.use_for(&to("#peer/lane-1"), none), "its own id");
        assert!(!heard.use_for(&to("#peer/16v6f4"), none), "known elsewhere");
        // It answers a message from there, as a word to an address may.
        let answers = |id: &str| (id == "asked").then(|| json!({"from": "20KSI7"}));
        let answer = json!({"to": ["#peer/cijmzq"], "re": "asked"});
        assert!(worker.use_for(&answer, answers));
        // One held back leaves the rest it is sent to still judged.
        let both = |one: &str, other: &str| json!({"to": [one, other]});
        assert!(worker.use_for(&both("#peer/16v6f4", "@20KSI7"), none));
        assert!(worker.use_for(&both("#peer/cijmzq", "#nobody"), none));
        assert!(!worker.use_for(&both("#peer/16v6f4", "#harness"), none));

        // The group of every peer, named alone, is no one peer's: it
        // goes as a group known nowhere does. So does a word that names
        // no peer after it.
        for every in ["#peer", "#peer/", "#peer//notes"] {
            assert!(worker.use_for(&to(every), none), "{every}");
        }
        // Another link may pass it on, so there it goes as any group,
        // one of a peer known elsewhere too, whose address is held.
        assert!(lives_as(false).use_for(&to("#peer/cijmzq"), none));
        assert!(lives_as(false).use_for(&to("#peer/16v6f4"), none));
        assert!(!lives_as(false).use_for(&to("@16V6F4"), none));
    }

    #[test]
    fn what_a_session_says_it_is_reached_by_is_what_its_presence_is_judged_by() {
        // Proves a session's word counts for its own id, the address
        // it always has and the addresses its presence is judged by,
        // those spelled as an address and the first 64 of them, and
        // for nothing else it lists: a link holds what each of a
        // worker's sessions said for as long as it lives, a presence
        // may list as many names as a frame holds, and a name past
        // those judged was named in no refusal and kept in no
        // presence, yet took mail (our council, 5 December 2026). Its
        // own address is listed last, after each quest it was on, so
        // it counts however many come before it.
        let session = "20261205-0a1b2c3d4e5f";
        let mut many = vec!["not an address".to_owned()];
        many.extend((0..2000).map(|n| format!("addr{n:04}")));
        many.push("2c3d4e5f".to_owned());
        let Reached(counted) = Reached::said(session, &json!({"addresses": many}));
        assert!(
            counted.len() <= 66,
            "{} names are counted for one session",
            counted.len()
        );
        assert!(
            ["20261205-0A1B2C3D4E5F", "ADDR0000", "ADDR0063"]
                .iter()
                .all(|name| counted.contains(*name)),
            "its own id and the first 64 addresses it lists count"
        );
        assert!(
            counted.contains("2C3D4E5F"),
            "its own address counts, listed past the 64 as it is"
        );
        let Reached(unlisted) = Reached::said(session, &json!({"addresses": ["addr0000"]}));
        assert!(
            !unlisted.contains("2C3D4E5F"),
            "one that doesn't list its own address isn't reached by it"
        );
        assert!(
            !counted.contains("NOT AN ADDRESS"),
            "one no address is spelled as counts for nothing"
        );
        assert!(
            !counted.contains("ADDR0064") && !counted.contains("ADDR1999"),
            "one past the 64 counts for nothing"
        );
    }

    #[test]
    fn a_message_whose_addressing_cant_be_judged_goes() {
        // Proves a message with no targets, or one that isn't an address
        // or a group, is taken as usable anywhere.
        let lives = lives();
        let none = |_: &str| None;

        assert!(lives.use_for(&json!({"text": "no one named"}), none));
        assert!(lives.use_for(&json!({"to": []}), none));
        assert!(lives.use_for(&json!({"to": ["@16V6F4", "person"]}), none));
        assert!(lives.use_for(&json!({"to": [7]}), none));
        assert!(lives.use_for(&json!({"to": ["@"]}), none));
        assert!(lives.use_for(&json!({"to": ["#"]}), none));
    }

    #[test]
    fn an_answer_goes_where_what_it_answers_came_from() {
        // Proves a message answering one from a peer there is used there,
        // though it is sent to a peer elsewhere.
        let lives = lives();
        let earlier = |id: &str| (id == "asked").then(|| json!({"from": "20KSI7"}));

        assert!(lives.use_for(&json!({"to": ["@16V6F4"], "re": "asked"}), earlier));
        assert!(!lives.use_for(&json!({"to": ["@16V6F4"], "re": "other"}), earlier));
    }

    #[test]
    fn a_peer_whose_machine_no_link_reaches_lives_nowhere_known() {
        // Proves a message for a peer on a machine out of reach still goes
        // over a link that may carry it there, as though no presence named
        // the peer, while one reached is judged as ever; a worker, which
        // carries nothing on, is sent neither.
        let mut unreached = presence(
            "osprey-1",
            Some("osprey"),
            json!({"addresses": ["16V6F4"], "groups": ["#harness"]}),
        );
        unreached.unreachable_since = Some(1_793_046_604_647);
        let reached = presence("tern-1", Some("tern"), json!({"addresses": ["2AF2DH"]}));
        let known = [unreached, reached];
        let lives = Lives::of(&known, "kestrel", false, NOW);
        let worker = Lives::of(&known, "kestrel", true, NOW);
        let none = |_: &str| None;

        assert!(lives.use_for(&json!({"to": ["@16V6F4"]}), none));
        assert!(lives.use_for(&json!({"to": ["#harness"]}), none));
        assert!(!lives.use_for(&json!({"to": ["@2AF2DH"]}), none));
        assert!(!worker.use_for(&json!({"to": ["@16V6F4"]}), none));
        assert!(worker.use_for(&json!({"to": ["#harness"]}), none));
    }

    #[test]
    fn a_peer_whose_machine_is_linking_again_still_lives_where_it_was() {
        // Proves a peer on a machine out of reach for less than
        // UNREACHED_STILL_COUNTS, as every machine is just after a node
        // starts again, still counts on that machine, so what is held back
        // for it stays held back from kestrel; at the limit it is gone.
        let unreached = |since: i64| {
            let mut osprey = presence(
                "osprey-1",
                Some("osprey"),
                json!({"addresses": ["16V6F4"], "groups": ["#harness"]}),
            );
            osprey.unreachable_since = Some(since);
            osprey
        };
        let none = |_: &str| None;
        let just = Lives::of(&[unreached(NOW - 9_000)], "kestrel", false, NOW);
        assert!(!just.use_for(&json!({"to": ["@16V6F4"]}), none));
        let lent = Lives::of(&[unreached(NOW - 9_000)], "kestrel", true, NOW);
        assert!(!lent.use_for(&json!({"to": ["#harness"]}), none));

        let since = NOW - UNREACHED_STILL_COUNTS;
        let gone = Lives::of(&[unreached(since)], "kestrel", false, NOW);
        assert!(gone.use_for(&json!({"to": ["@16V6F4"]}), none));
    }

    #[test]
    fn a_spelling_that_folds_into_another_address_hears_nothing_of_it() {
        // Proves an address is folded as ASCII alone: kestrel spelling
        // osprey's address with a long s, which Unicode upper cases to S,
        // is sent none of osprey's words.
        let lives = Lives::of(
            &[
                presence(
                    "kestrel-1",
                    Some("kestrel"),
                    json!({"addresses": ["\u{17f}AK9FZ"]}),
                ),
                presence("osprey-1", Some("osprey"), json!({"addresses": ["SAK9FZ"]})),
            ],
            "kestrel",
            true,
            NOW,
        );

        assert!(!lives.use_for(&json!({"to": ["@SAK9FZ"]}), |_: &str| None));
    }

    /// Where kestrel's one session lists `kestrels` and osprey's
    /// `ospreys`, as kestrel's link, a worker's, judges.
    fn listing(kestrels: &str, ospreys: &str) -> Lives {
        Lives::of(
            &[
                presence("kestrel-1", Some("kestrel"), json!({"groups": [kestrels]})),
                presence("osprey-1", Some("osprey"), json!({"groups": [ospreys]})),
            ],
            "kestrel",
            true,
            NOW,
        )
    }

    // The owner's note on #819: a worker's socket keeps a group as
    // the mesh writes it, and the link matched one by its letters as
    // they were said, lower case. The mesh reads `.` and `/` alike
    // between a group's parts, so a session that listed a group one
    // way was held to live outside it when a message, or a member
    // elsewhere, spelled it the other, and heard none of it.
    #[test]
    fn a_group_is_matched_as_the_mesh_writes_it_however_it_is_spelled() {
        let none = |_: &str| None;
        let to = |group: &str| json!({"to": [group]});

        let dotted = listing("#Repo.Mycelium", "#repo/mycelium");
        assert!(dotted.use_for(&to("#repo/mycelium"), none), "a member");
        assert!(dotted.use_for(&to("#REPO.MYCELIUM"), none), "a member");
        assert!(dotted.use_for(&to("#repo"), none), "one above its group");
        let slashed = listing("#repo/mycelium", "#repo.mycelium");
        assert!(slashed.use_for(&to("#Repo.Mycelium"), none), "a member");

        // One only another machine's session lists is still held back,
        // however either spells it: the first by how a presence is
        // read, the second by how a target is too.
        let elsewhere = listing("#harness", "#Repo.Mycelium");
        assert!(!elsewhere.use_for(&to("#repo/mycelium"), none));
        assert!(
            !elsewhere.use_for(&to("#repo.mycelium"), none),
            "a target is read as a presence's group is"
        );
    }

    // Our round on #850 (F25 to F31): the rule first read a group
    // through the mesh and kept the letters of any word it read none
    // in, of a peer's own, and of one beyond ASCII. A word kept so and
    // one rewritten no longer met, so some that matched before
    // stopped; and the mesh and a worker's socket fold by Unicode,
    // which the link refused. It is one rule for every word. In each
    // row osprey lists what makes the group known, so a miss at
    // kestrel is held back and no row passes as known nowhere. Our
    // second round (F56, F57): a target read wrongly is known nowhere
    // and goes everywhere, so each odd spelling is sent to in a row
    // that must be held back; and nothing held the `.` being read
    // before the case is lowered.
    #[test]
    fn every_word_is_matched_by_the_one_rule_a_group_to_the_mesh_or_not() {
        let none = |_: &str| None;
        let to = |group: &str| json!({"to": [group]});
        // What kestrel lists, what osprey lists, what is sent to, and
        // whether kestrel's link uses it.
        let rows = [
            // No group to the mesh: by its letters, lower case.
            ("#Odd Word", "#odd word", "#odd word", true),
            ("#harness", "#Odd Word", "#odd word", false),
            ("#harness", "#odd word", "#ODD Word", false),
            // A group to the mesh, sent to in capitals and dotted.
            ("#harness", "#repo/mycelium", "#REPO.MYCELIUM", false),
            // Nor is its `.` told from its `/`.
            ("#Odd Word.x", "#odd word/x", "#odd word/x", true),
            // One under a group, itself no group to the mesh, is under
            // it still, as it was by its letters.
            ("#a.b/c d", "#a.b", "#a.b", true),
            ("#a.b/caf\u{e9}", "#a/b", "#A.B", true),
            // A peer's own spelled as a group is no session's to list
            // over a worker's link, so listing it there brings none of
            // it, and it is held back where its peer lists it elsewhere.
            ("#peer.abc", "#peer/abc", "#Peer/ABC", false),
            ("#harness", "#peer.abc", "#peer/abc", false),
            ("#peer.abc/x", "#peer/abc", "#peer.abc", false),
            // An address listed as a group is under no group.
            ("@a.b", "#peer/a/b", "#peer/a", false),
            // A quest named down another's chain, dotted.
            ("#Quest.root.4uhc5q", "#quest/4uhc5q", "#quest/4uhc5q", true),
            // Case folds as the mesh folds it, by Unicode: the Kelvin
            // sign is a `k` there, in a presence and in a target.
            ("#\u{212a}in", "#kin", "#kin", true),
            ("#harness", "#kin", "#\u{212a}in", false),
            ("#harness", "#\u{212a}in", "#kin", false),
            // A capital sigma is lowered by what follows it, a `.` read
            // past and a `/` not: the `.` is read first, so the word
            // spelled both ways is one.
            (
                "#\u{391}\u{3a3}.x",
                "#\u{391}\u{3a3}/x",
                "#\u{391}\u{3a3}/x",
                true,
            ),
        ];
        for (kestrels, ospreys, sent, used) in rows {
            let lives = listing(kestrels, ospreys);
            assert_eq!(
                lives.use_for(&to(sent), none),
                used,
                "kestrel lists {kestrels}, osprey {ospreys}, sent to {sent}"
            );
        }
    }
}
