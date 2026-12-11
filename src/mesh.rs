//! The harness mesh's records read as the node's: a message file as a
//! [`Message`], a presence as a [`Session`]. The mesh's own fields are
//! read as they are, so sessions keep writing them unchanged.

use std::ffi::OsStr;
use std::hash::{BuildHasher, RandomState};
use std::path::Path;

use serde::Deserialize;
use serde_json::{Value, json};

use crate::group::Group;
use crate::hold::Held;
use crate::record::{
    Doing, Event, Intent, Landing, Message, Returning, Session, State, Want, Window,
};
use crate::store::Presence;
use crate::wire::Draft;

/// The mesh's names for its machine-wide group. What is said there, such as
/// a hold before a reboot, means nothing on another machine.
const MACHINE_TARGETS: [&str; 3] = ["#machine", "#all", "#global"];

/// Whether a mesh message is its machine's alone: sent to the machine-wide
/// group, or answering a message that was, as `earlier` finds it, or said
/// by one of its receptors, whose signals stay on their machine as the
/// receptors' records do.
pub fn stays_here(body: &Value, earlier: impl Fn(&str) -> Option<Value>) -> bool {
    if body
        .get("from")
        .and_then(Value::as_str)
        .is_some_and(crate::stimuli::speaks_as_receptor)
    {
        return true;
    }
    to_machine(body)
        || body
            .get("re")
            .and_then(Value::as_str)
            .and_then(earlier)
            .is_some_and(|answered| to_machine(&answered))
}

/// Whether a mesh message is sent to the machine-wide group.
#[must_use]
pub fn to_machine(body: &Value) -> bool {
    body.get("to")
        .and_then(Value::as_array)
        .is_some_and(|to| to.iter().filter_map(Value::as_str).any(machine_wide))
}

/// What a mesh message says that steers the sessions of the machine it
/// reaches, if it says any: a hold or a pivot, which park or turn every
/// session it names, the end of a hold, which lets them go on, or
/// anything to the machine-wide group or answering what was, which every
/// session of the machine hears. A worker machine, shared with an account
/// of its own, may say none of these here, as `earlier` finds what a
/// message answers. Nor may it say a message of a shape the mesh doesn't
/// know ([`known_shape`]), which a reader of another version might take
/// for one of these where this one doesn't.
#[must_use]
pub fn steers(body: &Value, earlier: impl Fn(&str) -> Option<Value>) -> Option<&'static str> {
    if !known_shape(body) {
        return Some("a message of a shape the mesh doesn't know");
    }
    match body.get("intent").and_then(Value::as_str) {
        Some("hold") => return Some("a hold"),
        Some("pivot") => return Some("a pivot"),
        _ => {}
    }
    if body.get("endsHold").and_then(Value::as_bool) == Some(true) {
        return Some("the end of a hold");
    }
    stays_here(body, earlier).then_some("what is the whole machine's alone")
}

/// Whether a mesh message is of the shape the mesh writes, in each field
/// that says whom it reaches or what it asks of them: an intent, if any,
/// of the mesh's own words, exactly (none reads as news); `to`, if any, a
/// list of words; `endsHold`, if any, true or false; and `re` and
/// `supersedes`, if any, words.
fn known_shape(body: &Value) -> bool {
    let words = |field: &str| body.get(field).is_none_or(Value::is_string);
    body.get("intent")
        .is_none_or(|intent| Intent::deserialize(intent).is_ok())
        && body.get("to").is_none_or(|to| {
            to.as_array()
                .is_some_and(|to| to.iter().all(Value::is_string))
        })
        && body.get("endsHold").is_none_or(Value::is_boolean)
        && words("re")
        && words("supersedes")
}

/// The leases of `session`, a session of this machine's, that another
/// machine can weigh: its change leases and its hands', each a file named by
/// its repository and its path there, as `core.nix:flake.nix`, so a session
/// in another clone of it overlaps. A change named by an absolute path, as a
/// file outside any checkout or a whole checkout rewritten is, names this
/// machine's disk, and where a checkout lies here is no matter there, so
/// neither crosses. Holdings carried from another machine never go on.
pub fn carried_leases(holdings: &[Value], session: &str) -> Vec<Value> {
    holdings
        .iter()
        .filter(|holding| holding.get("machine").is_none())
        .filter(|holding| {
            holding
                .get("handOf")
                .or_else(|| holding.get("session"))
                .and_then(Value::as_str)
                == Some(session)
        })
        .filter_map(|holding| holding.get("leases").and_then(Value::as_array))
        .flatten()
        .filter(|lease| {
            lease.get("kind").and_then(Value::as_str) == Some("change")
                && lease
                    .get("subject")
                    .and_then(Value::as_str)
                    .is_some_and(|subject| !subject.is_empty() && !subject.starts_with('/'))
        })
        .map(|lease| {
            let mut lease = lease.clone();
            if let Some(fields) = lease.as_object_mut() {
                fields.remove("checkout");
            }
            lease
        })
        .collect()
}

/// The group a mesh target names: `@4UHC5Q` is the peer's own group
/// `peer.4uhc5q`, and `#quest/4uhc5q` is `quest.4uhc5q`.
pub fn group_for(target: &str) -> Option<Group> {
    target
        .starts_with(['@', '#'])
        .then(|| Group::said(target).ok())
        .flatten()
}

/// The mesh target a group is written as: the peer's own group
/// `peer.4uhc5q` is `@4UHC5Q`, and `quest.4uhc5q` is `#quest/4uhc5q`.
pub fn target_for(group: &Group) -> String {
    match group.as_str().strip_prefix("peer.") {
        Some(address) if !address.contains('.') => format!("@{}", address.to_uppercase()),
        _ => format!("#{}", group.as_str().replace('.', "/")),
    }
}

/// Whether `target`, as the mesh writes it, is its machine-wide group.
#[must_use]
pub fn machine_wide(target: &str) -> bool {
    MACHINE_TARGETS
        .iter()
        .any(|machine| machine.eq_ignore_ascii_case(target))
}

/// The kinds of group the mesh makes one of for every quest, repository,
/// orchestration and peer, each named alone: every session in any quest
/// is within `#quest`, so a message to it reaches the realm.
const WHOLE_KINDS: [&str; 4] = ["#quest", "#repo", "#orchestration", "#peer"];

/// Why a worker machine's session can't say to the group `target`, as
/// the mesh writes it, lower case, if it can't: a whole kind named
/// alone ([`WHOLE_KINDS`]), which every group of that kind is within,
/// so it reaches wider than the machine's does; or the receptors'
/// network and each source's under it, where a hearer weighs what is
/// said as a fact a receptor sensed. Any other group it says to as
/// every session does, on purpose (ruled on 4 December 2026): a root
/// quest's, which every quest under it is within, and a group of one
/// part such as `#harness` among them, since those are where its work
/// is talked of.
#[must_use]
pub fn beyond_a_worker(target: &str) -> Option<&'static str> {
    let outside = format!("#{}", crate::receptor::OUTSIDE);
    if WHOLE_KINDS.contains(&target) {
        Some("every group of its kind at once, which a worker can't say to: name one of them")
    } else if within(target, &outside) {
        Some("the receptors' network, where only a receptor of the machine speaks")
    } else {
        None
    }
}

/// The first group a worker's message saying `body` goes to that is
/// beyond a worker ([`beyond_a_worker`]), however it spelled it, and
/// why: what its own node refuses it as it is said, judged again by
/// the home end of its link, since a worker's node may be older than
/// the rule or not what it says it is.
#[must_use]
pub fn goes_beyond_a_worker(body: &Value) -> Option<(String, &'static str)> {
    let to = body.get("to").and_then(Value::as_array)?;
    to.iter().filter_map(Value::as_str).find_map(|target| {
        let written = target_for(&group_for(target)?);
        Some((written.clone(), beyond_a_worker(&written)?))
    })
}

/// The sender a message `id` names, as the mesh writes an id: its
/// time, its sender, its process and a count, with `-` between.
#[must_use]
pub fn sender_of(id: &str) -> Option<&str> {
    let (_, rest) = id.split_once('-')?;
    let (rest, _) = rest.rsplit_once('-')?;
    let (sender, _) = rest.rsplit_once('-')?;
    (!sender.is_empty()).then_some(sender)
}

/// Whether a worker's message saying `body` withdraws (`supersedes`)
/// a message its own sender didn't say, by the sender that message's
/// id names. A session hears every group it lists, so it knows the
/// ids of others' questions there, and what waits on an answer takes
/// a message for withdrawn on this field alone. It is held to the
/// name the message itself is from, which the home end of its link
/// holds to a session of the worker's that no session elsewhere
/// answers to; a name its presence merely lists proves less.
#[must_use]
pub fn withdraws_anothers(body: &Value) -> bool {
    let Some(withdrawn) = body.get("supersedes").and_then(Value::as_str) else {
        return false;
    };
    let from = body.get("from").and_then(Value::as_str);
    !from.is_some_and(|from| {
        sender_of(withdrawn).is_some_and(|sender| sender.eq_ignore_ascii_case(from))
    })
}

/// How many bytes a worker's message's `omni` may take, as a node
/// writes it: four times the largest record its harness says today, a
/// question to the person whole at one to two kilobytes, so what a
/// harness adds to a message is a few kilobytes on every link and in
/// every watch that carries it.
const OMNI_AT_MOST: usize = 8 * 1024;

/// How many objects and lists deep a worker's message's `omni` may
/// nest, itself counted: twice what a question's record nests today. A
/// line is read only so deep, 128 as a node reads one, and a message
/// is said in lines that wrap it deeper than the one a worker sends it
/// in, as a list of messages does. So without this a session could say
/// one its node kept and no such line could then be read with.
const OMNI_DEEPEST: usize = 8;

/// What a worker's message says as its `omni`, where it says one a
/// worker may: an object a node writes in [`OMNI_AT_MOST`] bytes or
/// fewer, that nests no deeper than [`OMNI_DEEPEST`]; none where it
/// says none, or says it as null. It is the harness's own, as a
/// question to the person carries its record and each later state of
/// it, and a node reads nothing in it: a name there that the mesh
/// reads at a message's top, as `intent`, `re` or `endsHold`, steers,
/// answers and ends nothing, and who said it is the message's sender,
/// whatever it names. So its reader is the harness alone, which takes
/// it as its sender's word.
///
/// # Errors
///
/// Anything but an object, and one past either bound, saying the
/// bound and nothing it held, which is a session's to write. Its own
/// node refuses the message so as it is said, rather than send it
/// short of what its text counts on, and the home end of its link
/// judges it again, since a worker's node may be older than the rule
/// or not what it says it is.
pub fn omni(said: Option<&Value>) -> Result<Option<&Value>, String> {
    match said {
        None | Some(Value::Null) => Ok(None),
        Some(object @ Value::Object(_)) => {
            let deep = depth(object);
            if deep > OMNI_DEEPEST {
                return Err(format!(
                    "its omni nests {deep} deep, and a worker says one at most \
                     {OMNI_DEEPEST} deep"
                ));
            }
            let bytes = written_in(object);
            if bytes > OMNI_AT_MOST {
                return Err(format!(
                    "its omni is {bytes} bytes as the node writes it, and a worker says \
                     one of at most {OMNI_AT_MOST}"
                ));
            }
            Ok(Some(object))
        }
        Some(_) => Err("its omni isn't an object".to_owned()),
    }
}

/// How many bytes a node writes `value` in, counted without writing it
/// anywhere: the home end of a worker's link counts what another
/// machine sent, of any size a line may be, and one too large is the
/// one not to copy. It is counted to its end all the same, since the
/// refusal says the count.
fn written_in(value: &Value) -> usize {
    struct Count(usize);
    impl std::io::Write for Count {
        fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
            self.0 = self.0.saturating_add(bytes.len());
            Ok(bytes.len())
        }

        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }
    let mut count = Count(0);
    // A value read from a line is written whole, and one that
    // weren't is past any bound.
    match serde_json::to_writer(&mut count, value) {
        Ok(()) => count.0,
        Err(_) => usize::MAX,
    }
}

/// How many objects and lists deep `value` nests, itself counted where
/// it is one. It was read from a line, so it nests no deeper than a
/// line is read.
fn depth(value: &Value) -> usize {
    match value {
        Value::Object(within) => 1 + within.values().map(depth).max().unwrap_or(0),
        Value::Array(within) => 1 + within.iter().map(depth).max().unwrap_or(0),
        _ => 0,
    }
}

/// The quest groups, which reach every peer of a quest and of the quests
/// under it, each named down its parent chain.
const QUEST_GROUPS: &str = "#quest/";

/// Whether a session in `member` hears what is sent to `group`, each as
/// the mesh writes a group, lower case: the group itself, one under it,
/// or, for a quest, one that names that quest anywhere down its chain,
/// since a quest may be named by its own id.
#[must_use]
pub fn within(member: &str, group: &str) -> bool {
    if member == group
        || member
            .strip_prefix(group)
            .is_some_and(|under| under.starts_with('/'))
    {
        return true;
    }
    match (
        member.strip_prefix(QUEST_GROUPS),
        group.strip_prefix(QUEST_GROUPS),
    ) {
        (Some(chain), Some(quest)) => {
            let quest = quest.rsplit('/').next().unwrap_or(quest);
            chain.split('/').any(|one| one == quest)
        }
        _ => false,
    }
}

/// A draft written as a mesh message, sent now by process `pid`: its id,
/// and its file's contents. The id is the mesh's own shape, the time first
/// so ids sort as they were sent, and a random tail keeps two apart. Its
/// time is said in UTC to the millisecond, the one form a node holds.
pub fn written(draft: &Draft, pid: u32) -> (String, Value) {
    let now = jiff::Timestamp::now();
    // Each `RandomState` is seeded afresh, so its hash of nothing is a
    // random number without a dependency to draw one.
    let tail = RandomState::new().hash_one(()) & 0xffff_ffff;
    let id = format!("{}-{}-{pid}-{tail:08x}", now.as_millisecond(), draft.from);
    let mut body = json!({
        "v": 1,
        "id": id,
        "at": format!("{now:.3}"),
        "from": draft.from,
        "to": draft.groups.iter().map(target_for).collect::<Vec<_>>(),
        "text": draft.text,
        "pid": pid,
    });
    if let Some(intent) = draft.intent {
        body["intent"] = json!(intent);
    }
    if let Some(re) = &draft.re {
        body["re"] = json!(re);
    }
    if draft.proposes {
        body["proposes"] = json!(true);
    }
    (id, body)
}

/// The message a mesh message's file holds, if it goes to any group.
pub fn message(body: &Value) -> Option<Message> {
    let sent = Sent::deserialize(body).ok()?;
    let groups: Vec<Group> = sent.to.iter().filter_map(|to| group_for(to)).collect();
    if groups.is_empty() {
        return None;
    }
    // Only an answer ends a hold, as the harness reads it.
    let ends_hold = sent.ends_hold && sent.re.is_some();
    let mut rest = body.as_object().cloned().unwrap_or_default();
    for read in READ {
        rest.remove(*read);
    }
    Some(Message {
        id: sent.id,
        at: sent.at,
        from: sent.from,
        groups,
        intent: sent.intent,
        text: sent.text,
        re: sent.re,
        supersedes: sent.supersedes,
        from_realm: sent.from_realm,
        for_realm: sent.for_realm,
        ends_hold,
        pid: sent.pid,
        hosted: sent.hosted.unwrap_or(false),
        invite: sent.invite,
        rest,
    })
}

/// The fields of a message's file that [`Message`] reads into its own,
/// or names otherwise (`groups`), so none is said twice when it is
/// written whole.
const READ: &[&str] = &[
    "v",
    "id",
    "at",
    "from",
    "to",
    "groups",
    "intent",
    "text",
    "re",
    "supersedes",
    "fromRealm",
    "forRealm",
    "endsHold",
    "pid",
    "hosted",
    "invite",
];

/// The mesh file of a message that crossed from `from_realm` by a flow,
/// written by process `pid`: its text alone, under the id it was sent
/// with, marked with the realm it came from.
pub fn crossed(message: &Message, from_realm: &str, pid: u32) -> Value {
    let mut body = json!({
        "v": 1,
        "id": message.id,
        "at": message.at,
        "from": message.from,
        "to": message.groups.iter().map(target_for).collect::<Vec<_>>(),
        "text": message.text,
        "pid": pid,
        "fromRealm": from_realm,
    });
    if let Some(intent) = message.intent {
        body["intent"] = json!(intent);
    }
    if let Some(re) = &message.re {
        body["re"] = json!(re);
    }
    body
}

/// The session a presence describes, on `here` unless it runs elsewhere.
/// What a link writes into one it carried, the hold, the starter and
/// the holder's count ([`HELD_AS`], [`STARTED_BY_AS`], [`JOINED_AS`]),
/// is read only of one that names another machine than `here`.
/// One that names `here` itself is no machine's word, whoever wrote
/// it: it is listed by its id, its address and what else is read of
/// it into a field of its own, with no host, no conversation and an
/// empty `presence`, so no reader of a session's `presence` reads a
/// word of its body. The store's own reading of that body is not
/// this listing's, and what reads it there reads it still.
/// A name it lists is in doubt, neither free nor answered. This
/// listing shows its id and the first address it lists, where its
/// body reads as a session's. Its id and each address it is judged
/// by (`forage::judged_by`: 64 at most, the first it lists, its own
/// and of the rest those said last) are held against a worker's
/// taking, whether its body reads so or not: `Present::be` in
/// `src/node/worker/mod.rs` refuses a worker's presence that says
/// one, as that presence is said. And it vouches for no session
/// answering to it: `others` in `src/node/worker/unsaid.rs` passes
/// it over where the orchestrator a seat names is weighed as
/// answered.
/// One parked reads as ended, its process gone, wherever it is parked:
/// another machine's link keeps it standing for its address, and a
/// parked one here lives no more.
/// Another machine's that lists no address goes by its id: a home node
/// keeps a worker's session without each name another session holds,
/// and one left with none is still a session there, to be seen. An id
/// as the mesh writes one is no address a steer takes, so no secret is
/// asked for such a session and from fenced ground only the person
/// reopens it; every other reader takes it as a named session of its
/// machine. One of this machine's own that lists none
/// is still none: its harness gives each an address, and a carry of
/// its quest would stop at one it can't steer.
/// A session's address is the first name it lists that is one,
/// letters and digits alone ([`crate::forage::is_address`]): a name
/// that is none is a source's, or made to read as one, and no session
/// goes by it. One that lists names and none an address goes by its
/// id on either machine, so a name passed over ends no living
/// session, and a carry of its quest stops at it as at any it can't
/// steer. An id is the presence's own word too, and the store holds
/// one to a file's name, which an `@` is part of: one that reads as
/// a source's name ([`crate::networks::woven::fed_by`]), as no id
/// the mesh writes does, is no name to go by, and a session left
/// with that alone is none.
pub fn session(presence: &Presence, here: &str) -> Option<Session> {
    let said = Said::deserialize(&*presence.body).ok()?;
    let state = match (presence.lives, said.busy, said.state.as_deref()) {
        _ if presence.unreachable_since.is_some() => State::Unreachable,
        (false, _, _) | (_, _, Some("parked")) => State::Ended,
        (true, true, _) | (true, _, Some("busy")) => State::Busy,
        (true, _, _) => State::Idle,
    };
    let by_id = (presence.elsewhere.is_some() || !said.addresses.is_empty())
        .then(|| said.session.clone())
        .filter(|id| !crate::networks::woven::fed_by(id));
    let named = (said.addresses.into_iter()).find(|name| crate::forage::is_address(name));
    let address = named.or(by_id)?;
    // A link carries what another machine says of its sessions, so
    // what the body of a presence that names this machine says in a
    // link's words is no machine's word of it: read as one a link
    // wrote, a session could name another's holder as its own. Only
    // another machine's is read for them, and one that names this
    // machine is given none: its body's are passed over here, and
    // this machine's holders hold no presence that names a machine
    // ([`held_by`], [`joined_by`]).
    let far = (presence.elsewhere.as_ref()).filter(|machine| machine.as_str() != here);
    // Whether what the presence says of itself is its machine's
    // word of it: this machine's own, or another's as its link
    // carried it. One that names this machine is neither, whoever
    // wrote it: no link's far end goes by this machine's name, and
    // none of this machine's sessions writes a machine into its own.
    let its_machines = presence.elsewhere.is_none() || far.is_some();
    // So such a one says no host and no conversation: saying a
    // background host, it stood to a look easing this machine as a
    // session off the person's screen.
    let hosted = |word: &str| {
        its_machines
            .then(|| said.hosted[word].as_str().map(str::to_owned))
            .flatten()
    };
    let (host, conversation) = (hosted("host"), hosted("conversation"));
    // What a link last carried is the count now only while the session
    // lives within reach: of one ended, or on a machine out of reach, it
    // is not known, and the way that dropped is what closes a window.
    let there = far
        .filter(|_| presence.lives && presence.unreachable_since.is_none())
        .and_then(|_| joined_as(&presence.body));
    Some(Session {
        id: said.session,
        address,
        machine: presence
            .elsewhere
            .clone()
            .unwrap_or_else(|| here.to_owned()),
        title: said.title,
        working_on: said.works_on,
        groups: said
            .groups
            .iter()
            .filter_map(|group| group_for(group))
            .collect(),
        state,
        step: said.step,
        since: said.since,
        orchestrated_by: said.orchestrated_by,
        quest: said
            .quest
            .or_else(|| said.owns.into_iter().find(|owned| owned.starts_with(QUEST))),
        wants: said.wants,
        landings: landings(&said.landings),
        doing: doing(&said.doing),
        events: events(&said.events),
        window: said
            .terminal
            .filter(|_| presence.elsewhere.is_none())
            .map(|terminal| Window {
                terminal: terminal.driver_id,
                id: terminal.value,
                within: terminal.scope,
                app_id: None,
                joined_at: None,
            }),
        // A presence that names no machine is held as this machine's
        // holders say, read where they run; a link writes the id one
        // keeps a session elsewhere by into its presence; one that
        // names this machine has neither.
        held: far
            .and_then(|_| presence.body.get(HELD_AS)?.as_str())
            .map(str::to_owned),
        // The starter of a presence that names no machine is read from
        // the node's book, by its hold; a link writes the starter
        // another machine's book names into its presence; one that
        // names this machine, held by none, has neither.
        started_by: far
            .and_then(|_| presence.body.get(STARTED_BY_AS)?.as_str())
            .map(str::to_owned),
        owner: None,
        starter_quest: None,
        made_by: None,
        asked_by: None,
        // This machine's node says a session's return, and the holds
        // it stood in before, from the lines it keeps; a link writes
        // what another machine's node says of both into its presence;
        // one that names this machine has neither.
        returning: far.and_then(|_| returning_as(&presence.body)),
        held_before: far
            .map(|_| held_before_as(&presence.body))
            .unwrap_or_default(),
        // This machine's holders count the terminals joined to what
        // they hold; a link writes what another machine's holder
        // counts into its presence, beside the held id and only with
        // one; one that names this machine, held by none, is counted
        // by none.
        joined: there.as_ref().map(|there| there.0),
        unjoined_since: there.and_then(|there| there.1),
        attach: None,
        host,
        conversation,
        twice: Vec::new(),
        at: said.at,
        // Nor is its body handed on: it is listed with an empty
        // presence, so each reader of a session's reads every word
        // of it as unsaid. Saying its window long out of focus, it
        // stood to the same look as off the person's screen by that
        // word. Empty rather than left out, so a record never lacks
        // the field a reader of it has always found.
        presence: if its_machines {
            presence.body.clone()
        } else {
            json!({}).into()
        },
    })
}

/// The field of a presence carried from another machine that a link writes
/// the session's held id into, as that machine's holder keeps it.
pub const HELD_AS: &str = "heldAs";

/// The field of a presence carried from another machine that a link writes
/// the session's starter into, as that machine's node's book of starts
/// names it.
pub const STARTED_BY_AS: &str = "startedByAs";

/// The field of a presence carried from another machine that the link
/// which sends it writes what the session's holder counts into: how many
/// terminals are `joined` to it now and, while none is, the
/// `unjoined_since` it says.
pub const JOINED_AS: &str = "joinedAs";

/// The field of a presence carried from another machine that a link
/// writes the holds its session stood in before into, newest first,
/// as that machine's node keeps them.
pub const HELD_BEFORE_AS: &str = "heldBeforeAs";

/// The field of a presence carried from another machine that a link
/// writes what that machine's node says of its session's return
/// after a boot into, without that node's own sentence.
pub const RETURNING_AS: &str = "returningAs";

/// The most holds a row says its session stood in before, and the
/// most bytes of why its return stands as it does, as a session's
/// own machine's node bounds both.
const BEFORE_MOST: usize = 8;
const WHY_MOST: usize = 160;

/// The holds `body`, a presence carried from another machine, says
/// its session stood in before the one it stands in, newest first:
/// none where the link named no hold for it, [`BEFORE_MOST`] at the
/// most, each shaped as a hold's id, the hold it stands in never
/// among them. What it gives: a window that kept an old hold's id
/// finds the session on its row, and knowing an old id grants
/// nothing.
fn held_before_as(body: &Value) -> Vec<String> {
    let Some(held) = body.get(HELD_AS).and_then(Value::as_str) else {
        return Vec::new();
    };
    let said = body.get(HELD_BEFORE_AS).and_then(Value::as_array);
    (said.into_iter().flatten())
        .filter_map(Value::as_str)
        .filter(|id| crate::hold::is_an_id(id) && *id != held)
        .take(BEFORE_MOST)
        .map(str::to_owned)
        .collect()
}

/// What `body`, a presence carried from another machine, says that
/// machine's node says of its session's return after a boot: none
/// where it reads as none, or the hold the boot ended it in is
/// shaped as no hold's id. The hold that resumes it is left out
/// where it is shaped as none, why is one line cut to
/// [`WHY_MOST`] bytes, and the node's own sentence is never read:
/// it is for a hand on that machine. Nor is who begins it, why or
/// the fence it ran in: those are for one that begins sessions on
/// that machine, and a presence another machine wrote is believed
/// of none. To be drawn and never weighed.
fn returning_as(body: &Value) -> Option<Box<Returning>> {
    let said = Returning::deserialize(body.get(RETURNING_AS)?).ok()?;
    if !crate::hold::is_an_id(&said.was) {
        return None;
    }
    let why = said.why.map(|why| {
        let line: String = why.chars().filter(|letter| !letter.is_control()).collect();
        let most = WHY_MOST.min(line.len());
        let end = (0..=most).rev().find(|at| line.is_char_boundary(*at));
        line[..end.unwrap_or_default()].to_owned()
    });
    Some(Box::new(Returning {
        hold: said.hold.filter(|id| crate::hold::is_an_id(id)),
        why,
        said: None,
        begins: None,
        cause: None,
        ran: None,
        ..said
    }))
}

/// What `body`, a presence carried from another machine, says its
/// session's holder counts: how many terminals are joined to it and,
/// while none is, since when. None where the link named no holder for
/// it, where the count is no whole number a holder could count, and of
/// a node from before the count, each read as not known. A time that is
/// none is left out, the count kept.
fn joined_as(body: &Value) -> Option<(u32, Option<String>)> {
    body.get(HELD_AS)?.as_str()?;
    let said = body.get(JOINED_AS)?;
    let joined = u32::try_from(said.get("joined")?.as_u64()?).ok()?;
    let since = said
        .get("unjoined_since")
        .filter(|_| joined == 0)
        .and_then(Value::as_str)
        .and_then(|since| since.parse::<jiff::Timestamp>().ok())
        .map(|since| since.to_string());
    Some((joined, since))
}

/// What is held here that holds this machine's session: the holder whose
/// program is the session's own process, as a session started with
/// `mycelium hold -- pi` is. A hosted session's process is its host's,
/// which many share, so the host's holder is none of theirs: attaching
/// would join the host's terminal, not the session.
///
/// A parked session's process has gone, and its holder's pid is 0 till
/// it wakes, so it's known by the wake file its holder gave it
/// (`hold::wake`), which the presence names as `wake`: its holder still
/// keeps the session's window, which the launcher keeps the place of
/// before it moves the session. A presence that says parked still names
/// the process of the pi that parked, a number another holder's program
/// may have been given since, so one that names a wake file is its
/// wake file's holder's alone, and nobody's where that one isn't held
/// here. Only one that names none is its process's holder's, and only
/// while the store counts that process living, as while its pi is yet
/// to go: once it has gone, whatever has its number is another's. The
/// store counts it gone from when its pi hangs up from the node, which
/// is before it ends, by as long as its end takes, so such a park is
/// nobody's that much early. That strands none: its holder, once it
/// records its program gone, never held it by number. Where the store
/// holds no such end, as once a later end found the number free or a
/// node started again, and the presence names no start for its process
/// or the machine tells none of one, as a Mac, a process of this
/// account that took the number reads as the writer still, and so does
/// this.
pub fn held_by<'a>(presence: &Presence, held: &'a [Held]) -> Option<&'a Held> {
    if presence.elsewhere.is_some() || presence.body.get("hosted").is_some_and(Value::is_object) {
        return None;
    }
    let pid = presence
        .body
        .get("owner")
        .and_then(|owner| owner.get("pid"))
        .and_then(Value::as_u64);
    let woken_by = presence
        .body
        .get("wake")
        .and_then(Value::as_str)
        .and_then(|wake| Path::new(wake).file_stem())
        .and_then(OsStr::to_str);
    let by_process = || {
        held.iter()
            .find(|one| one.pid != 0 && pid == Some(u64::from(one.pid)))
    };
    let by_wake = || held.iter().find(|one| woken_by == Some(one.id.as_str()));
    let parked = presence.body.get("state").and_then(Value::as_str) == Some("parked");
    match (parked, woken_by) {
        (true, Some(_)) => by_wake(),
        (true, None) if !presence.lives => None,
        _ => by_process().or_else(by_wake),
    }
}

/// What is held here that joins this machine's hosted session to a window:
/// the holder whose command names the session after `--session`, by its
/// id or its host's id for it, as `mycelium attach --host` does and as the
/// harness's join does once a pi has handed its window to a pi host. The
/// window stays where Joel had it, and this is how the session is known to
/// be in it. A join that fell back to plain pi names a log, not the id, so
/// it joins nothing: that pi is a session of its own.
pub fn joined_by<'a>(presence: &Presence, held: &'a [Held]) -> Option<&'a Held> {
    if presence.elsewhere.is_some() {
        return None;
    }
    let hosted = presence
        .body
        .get("hosted")
        .filter(|hosted| hosted.is_object())?;
    let conversation = hosted.get("conversation").and_then(Value::as_str);
    let names = |id: &str| id == presence.session || Some(id) == conversation;
    held.iter().find(|one| {
        one.command
            .windows(2)
            .any(|words| words[0] == "--session" && names(&words[1]))
    })
}

/// The words a window runs to view a hosted session, as its presence says
/// them: the harness's join, which attaches through the host while it
/// holds the conversation and carries on as plain pi on its log once the
/// host releases it, so a release keeps the window. None when it says no
/// words, or any that aren't, as an older harness's presence doesn't.
#[must_use]
pub fn viewed_by(presence: &Value) -> Option<Vec<String>> {
    let words = presence.get("hosted")?.get("view")?.as_array()?;
    let view: Option<Vec<String>> = words
        .iter()
        .map(|word| word.as_str().map(str::to_owned))
        .collect();
    view.filter(|view| !view.is_empty())
}

/// How a quest's id begins, which an older presence names among what it
/// owns, before presences said their quest.
const QUEST: &str = "QEST-";

#[derive(Deserialize)]
struct Sent {
    id: String,
    at: String,
    from: String,
    to: Vec<String>,
    intent: Option<Intent>,
    text: String,
    re: Option<String>,
    supersedes: Option<String>,
    #[serde(rename = "fromRealm")]
    from_realm: Option<String>,
    #[serde(rename = "forRealm")]
    for_realm: Option<String>,
    #[serde(default, rename = "endsHold")]
    ends_hold: bool,
    // Read leniently, so a file whose sender says these oddly still reads.
    #[serde(default, deserialize_with = "lenient")]
    pid: Option<u32>,
    #[serde(default, deserialize_with = "lenient")]
    hosted: Option<bool>,
    #[serde(default, deserialize_with = "lenient")]
    invite: Option<String>,
}

/// A field read as `T`, or none where it says something else, so an odd
/// field costs only itself, never its message.
fn lenient<'de, D, T>(deserializer: D) -> Result<Option<T>, D::Error>
where
    D: serde::Deserializer<'de>,
    T: serde::de::DeserializeOwned,
{
    let value = Value::deserialize(deserializer)?;
    Ok(serde_json::from_value(value).ok())
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Said {
    session: String,
    #[serde(default)]
    addresses: Vec<String>,
    #[serde(default)]
    groups: Vec<String>,
    works_on: Option<String>,
    #[serde(default)]
    busy: bool,
    state: Option<String>,
    since: Option<String>,
    step: Option<String>,
    title: Option<String>,
    orchestrated_by: Option<String>,
    quest: Option<String>,
    #[serde(default)]
    owns: Vec<String>,
    wants: Option<Want>,
    // Read one by one, so a landing it can't read costs only itself.
    #[serde(default)]
    landings: Value,
    // Read by hand, so a plan's line it can't read costs only itself.
    #[serde(default)]
    doing: Value,
    // Read one by one, so an event it can't read costs only itself.
    #[serde(default)]
    events: Value,
    terminal: Option<Terminal>,
    // The pi host it runs in among others, and its conversation there,
    // read field by field, so a part it can't read costs only that part.
    #[serde(default)]
    hosted: Value,
    at: String,
}

/// The landings a presence says, leaving out any it can't read.
fn landings(said: &Value) -> Vec<Landing> {
    said.as_array()
        .into_iter()
        .flatten()
        .filter_map(|landing| Landing::deserialize(landing).ok())
        .collect()
}

/// The most characters a line of a session's plan or event may hold.
const LINE_MOST: usize = 120;

/// The most events a session is heard saying.
const EVENTS_MOST: usize = 20;

/// What a presence says its plan does next, or nothing when it says
/// nothing or something it can't read: a line past `LINE_MOST`, an empty
/// plan or an instant that isn't one is not a plan's line.
fn doing(said: &Value) -> Option<Doing> {
    let doing = Doing::deserialize(said).ok()?;
    let short = |line: &str| line.chars().count() <= LINE_MOST;
    let readable = !doing.plan.is_empty()
        && !doing.next.is_empty()
        && short(&doing.next)
        && doing.chose.as_deref().is_none_or(short)
        && is_instant(&doing.at);
    readable.then_some(doing)
}

/// The newest events a presence says, as it says them newest first,
/// leaving out any it can't read and cutting a title past `LINE_MOST`.
/// Cut or not, a title's end is then cleaned as a need's is, so it ends
/// on no space and nothing left holding nothing, as a share's title
/// does; only its end, so a title keeps whatever else it said.
fn events(said: &Value) -> Vec<Event> {
    said.as_array()
        .into_iter()
        .flatten()
        .filter_map(|event| Event::deserialize(event).ok())
        .filter(|event| !event.place.is_empty() && is_instant(&event.at))
        .map(|mut event| {
            let kept = event
                .title
                .char_indices()
                .nth(LINE_MOST)
                .map_or(event.title.len(), |(cut, _)| cut);
            let ended = crate::forage::cut_ended(&event.title[..kept], char::is_whitespace);
            event.title.truncate(ended.len());
            // A cut keeps what was read, so a long title held for as long
            // as its session would still cost its whole length without this.
            event.title.shrink_to_fit();
            event
        })
        .take(EVENTS_MOST)
        .collect()
}

/// Whether a presence's time is an RFC 3339 instant.
fn is_instant(time: &str) -> bool {
    time.parse::<jiff::Timestamp>().is_ok()
}

/// A session's window, as the harness's terminal driver names it.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Terminal {
    driver_id: String,
    value: String,
    scope: Option<String>,
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::record::EventKind;

    #[test]
    fn a_message_of_a_shape_the_mesh_doesnt_know_steers() {
        let nothing = |_: &str| None;
        let fyi = json!({"intent": "fyi", "to": ["@KESTREL"], "re": "a", "text": "hi"});
        assert_eq!(steers(&fyi, nothing), None, "a plain fyi steers nothing");
        assert_eq!(
            steers(&json!({"to": ["@KESTREL"], "text": "hi"}), nothing),
            None,
            "nor does one of no intent, which reads as news"
        );
        let changed = |field: &str, value: Value| {
            let mut body = fyi.clone();
            body[field] = value;
            body
        };
        for (body, shape) in [
            (
                changed("intent", json!("Hold")),
                "an intent in another case",
            ),
            (
                changed("intent", json!("answer")),
                "an intent the mesh doesn't know",
            ),
            (
                changed("intent", json!(["hold"])),
                "an intent that isn't a word",
            ),
            (changed("to", json!("#machine")), "a `to` that isn't a list"),
            (
                changed("to", json!(["@KESTREL", 1])),
                "a `to` of more than words",
            ),
            (
                changed("endsHold", json!("true")),
                "an `endsHold` that isn't true or false",
            ),
            (changed("re", json!(["a"])), "a `re` that isn't a word"),
            (
                changed("supersedes", json!(7)),
                "a `supersedes` that isn't a word",
            ),
        ] {
            assert_eq!(
                steers(&body, nothing),
                Some("a message of a shape the mesh doesn't know"),
                "{shape}"
            );
        }
    }

    #[test]
    fn only_changes_to_a_repositorys_files_go_to_other_machines() {
        let change = |subject: &str| {
            json!({"kind": "change", "subject": subject, "since": "s", "until": "u",
                   "checkout": "/home/jitsusama/src/core.nix"})
        };
        let holdings = [
            json!({"session": "01a1", "leases": [
                change("core.nix:flake.nix"),
                change("/home/jitsusama/notes.md"),
                change("/home/jitsusama/src/core.nix"),
                {"kind": "heavy", "subject": "build", "since": "s", "until": "u"},
            ]}),
            json!({"session": "01a1-hand", "handOf": "01a1",
                   "leases": [change("mycelium:src/mesh.rs")]}),
            json!({"session": "01b2", "leases": [change("core.nix:README.md")]}),
            json!({"session": "01a1", "machine": "kestrel",
                   "leases": [change("core.nix:carried.nix")]}),
        ];
        let subjects: Vec<Value> = carried_leases(&holdings, "01a1")
            .iter()
            .map(|lease| lease["subject"].clone())
            .collect();
        assert_eq!(
            subjects,
            [json!("core.nix:flake.nix"), json!("mycelium:src/mesh.rs")],
            "its changes and its hand's to a repository's files, not another session's, \
             one carried here, an absolute path or heavy work"
        );
        assert!(
            carried_leases(&holdings, "01a1")
                .iter()
                .all(|lease| lease.get("checkout").is_none()),
            "and where the checkout lies here stays here"
        );
    }

    #[test]
    fn targets_name_groups() {
        let named = |target| group_for(target).map(String::from);
        assert_eq!(named("@4UHC5Q").as_deref(), Some("peer.4uhc5q"));
        assert_eq!(
            named("#quest/wcjqsg/2cvw1s").as_deref(),
            Some("quest.wcjqsg.2cvw1s")
        );
        assert_eq!(named("#machine").as_deref(), Some("machine"));
        assert_eq!(
            named("#repo/agentic-harness-pi").as_deref(),
            Some("repo.agentic-harness-pi")
        );
        assert_eq!(named("orchestrator"), None);
    }

    #[test]
    fn what_is_said_to_the_machine_stays_on_it_with_its_answers() {
        let hold = json!({"id": "1-16V6F4-1-0", "to": ["#all"], "intent": "hold"});
        let earlier = |id: &str| (id == "1-16V6F4-1-0").then(|| hold.clone());
        assert!(stays_here(&hold, earlier), "a hold to #all stays");
        assert!(
            stays_here(&json!({"to": ["@WCJQSG", "#machine"]}), earlier),
            "so does one to #machine"
        );
        let answer = json!({"to": ["@16V6F4"], "re": "1-16V6F4-1-0"});
        assert!(
            stays_here(&answer, earlier),
            "an answer to the hold stays with it"
        );
        let other = json!({"to": ["@16V6F4"], "re": "2-WCJQSG-1-0"});
        assert!(
            !stays_here(&other, earlier),
            "an answer to anything else crosses"
        );
        assert!(
            !stays_here(&json!({"to": ["#quest/4uhc5q"]}), earlier),
            "a quest's group crosses"
        );
    }

    #[test]
    fn a_receptors_signal_stays_on_its_machine() {
        let nothing = |_: &str| None;
        assert!(
            stays_here(
                &json!({"from": "github@skiff", "to": ["#outside/github"]}),
                nothing
            ),
            "a receptor's signal crossed a link"
        );
        assert!(
            !stays_here(
                &json!({"from": "mycelium@skiff", "to": ["#outside/github"]}),
                nothing
            ),
            "a name with @ that no receptor holds stayed as if it were one"
        );
    }

    #[test]
    fn groups_are_written_back_as_targets() {
        for target in ["@4UHC5Q", "#quest/wcjqsg/2cvw1s", "#machine"] {
            let group = group_for(target).expect("the test names a valid target");
            assert_eq!(target_for(&group), target);
        }
    }

    #[test]
    fn a_draft_is_written_as_the_mesh_writes_a_message() {
        let draft = Draft {
            from: "joel".to_owned(),
            groups: vec![group_for("@4UHC5Q").expect("a valid target")],
            intent: Some(Intent::Question),
            text: "how far along?".to_owned(),
            re: None,
            realm: None,
            proposes: false,
        };
        let (id, body) = written(&draft, 42);
        assert!(id.contains("-joel-42-"), "the id is the mesh's shape: {id}");
        let read = message(&body).expect("what is written reads back");
        assert_eq!(
            (read.id, read.text, read.intent),
            (id, draft.text, draft.intent)
        );
        assert_eq!(body["to"], json!(["@4UHC5Q"]));
    }

    #[test]
    fn a_proposal_is_written_as_the_unanswered_index_reads_one() {
        let proposal = Draft {
            from: "WCJQSG".to_owned(),
            groups: vec![group_for("@KESTRL").expect("a valid target")],
            intent: Some(Intent::Fyi),
            text: "he says yes".to_owned(),
            re: Some("1793046604647-KESTRL-7-1".to_owned()),
            realm: None,
            proposes: true,
        };
        let (_, body) = written(&proposal, 42);
        let read = message(&body).expect("what is written reads back");
        assert_eq!(read.re.as_deref(), Some("1793046604647-KESTRL-7-1"));
        assert_eq!(
            read.rest.get("proposes"),
            Some(&json!(true)),
            "the index reads it where a file the harness writes keeps it"
        );
        let answer = Draft {
            proposes: false,
            ..proposal
        };
        let (_, plain) = written(&answer, 42);
        assert!(
            plain.get("proposes").is_none(),
            "an answer proposes nothing: {plain}"
        );
    }

    #[test]
    fn a_mesh_message_reads_as_a_message() {
        let body = json!({
            "v": 1, "id": "1793046604647-0FX11G-875563-952d5879", "at": "2026-10-26T20:30:04.647Z",
            "from": "0FX11G", "to": ["@WCJQSG", "#machine"], "intent": "fyi", "text": "switched", "pid": 875_563,
        });
        let message = message(&body).expect("a mesh message reads");
        assert_eq!(
            message.groups.iter().map(Group::as_str).collect::<Vec<_>>(),
            ["peer.wcjqsg", "machine"]
        );
        assert_eq!(message.intent, Some(Intent::Fyi));
        assert_eq!(message.pid, Some(875_563), "the process that wrote it");
        assert!(!message.hosted, "a whole process's own");
        assert_eq!(message.invite, None);
    }

    #[test]
    fn a_message_keeps_the_fields_it_doesnt_read() {
        let body = json!({
            "v": 1, "id": "1793046604647-16V6F4-7-1", "at": "2026-11-24T17:00:00.000Z",
            "from": "16V6F4", "to": ["#machine"], "intent": "hold", "text": "switching",
            "starts": "2026-11-24T17:15:00.000Z", "ends": "2026-11-24T18:10:00.000Z",
            "pid": "7", "groups": ["#other"],
        });
        let hold = message(&body).expect("a hold reads");

        let said = serde_json::to_value(&hold).expect("a message is said");
        assert_eq!(
            (&said["starts"], &said["ends"]),
            (
                &json!("2026-11-24T17:15:00.000Z"),
                &json!("2026-11-24T18:10:00.000Z")
            ),
            "a watch says them as the file did"
        );
        assert_eq!(said["groups"], json!(["machine"]), "its own groups, once");
        assert!(
            said.get("pid").is_none(),
            "a field it reads, read badly, is gone"
        );
        let back: Message = serde_json::from_value(said).expect("what it says reads back");
        assert_eq!(back, hold, "and is the same message");
    }

    #[test]
    fn a_message_keeps_who_sent_it_and_what_it_invites_to() {
        let body = json!({
            "v": 1, "id": "1793046604647-OSPHT4-101-1", "at": "2026-11-21T18:00:00.000Z",
            "from": "OSPHT4", "to": ["@WCJQSG"], "intent": "question", "text": "join?",
            "pid": 101, "hosted": true, "invite": "#harness",
        });
        let hosted = message(&body).expect("a hosted message reads");
        assert_eq!(hosted.pid, Some(101));
        assert!(hosted.hosted, "a hosted conversation's, not its process's");
        assert_eq!(hosted.invite.as_deref(), Some("#harness"));
        let said = serde_json::to_value(&hosted).expect("a message is said");
        assert_eq!(
            (&said["pid"], &said["hosted"], &said["invite"]),
            (&json!(101), &json!(true), &json!("#harness")),
            "a watch says them as the file did"
        );
        let odd = json!({
            "v": 1, "id": "1793046604647-OSPHT4-101-2", "at": "2026-11-21T18:00:00.000Z",
            "from": "OSPHT4", "to": ["@WCJQSG"], "text": "odd",
            "pid": "101", "hosted": {"key": "work-background"}, "invite": 3,
        });
        let oddly = message(&odd).expect("odd fields cost only themselves");
        assert_eq!((oddly.pid, oddly.hosted, oddly.invite), (None, false, None));
        let plain = message(&json!({
            "v": 1, "id": "x", "at": "2026-11-21T18:00:00.000Z",
            "from": "OSPHT4", "to": ["@WCJQSG"], "text": "plain",
        }))
        .expect("a plain message reads");
        let plain = serde_json::to_value(plain).expect("a message is said");
        assert!(
            ["pid", "hosted", "invite"]
                .iter()
                .all(|field| plain.get(field).is_none()),
            "none said where the file named none: {plain}"
        );
        let event = serde_json::to_value(crate::wire::Event::Message {
            message: Box::new(hosted),
        })
        .expect("an event is said");
        assert_eq!(
            event["Message"]["message"], said,
            "a boxed message is said as a bare one"
        );
    }

    #[test]
    fn a_nodes_finding_is_written_as_the_mesh_reads_it() {
        let draft = Draft {
            from: "mycelium@skiff".to_owned(),
            groups: vec![Group::new("quest.wcjqsg.4uhc5q").expect("a group")],
            intent: Some(Intent::Finding),
            text: "kept beside".to_owned(),
            re: None,
            realm: None,
            proposes: false,
        };
        let (id, body) = written(&draft, 4242);
        crate::store::folders::safe(&id).expect("its id is a name the store keeps");
        assert!(
            id.contains("-mycelium@skiff-4242-"),
            "its id names its sender and the node's pid: {id}"
        );
        assert_eq!(
            body["to"],
            json!(["#quest/wcjqsg/4uhc5q"]),
            "it goes to the quest's whole group"
        );
        assert_eq!(body["intent"], json!("finding"));
    }

    #[test]
    fn a_presence_that_lists_no_address_reads_as_a_session_by_its_id() {
        // Proves another machine's presence that lists no address still
        // reads as a session, by its id: a home node keeps a worker's
        // session without each name another session holds, and one
        // left with none was listed nowhere. On 4 December a room's
        // seat signed as a name a session at home went by; home kept
        // it by its id without the name, took none of its 66 messages,
        // and showed no session there to whoever looked for why. One
        // that lists a name is still read by the first it lists, and
        // one of this machine's own that lists none is still none.
        let id = "019a1d04-d581-7000-8000-0000000001a1";
        let kept = |addresses: Option<&[&str]>, elsewhere: Option<&str>| {
            let mut body = json!({
                "session": id, "groups": ["#quest/4uhc5q"],
                "state": "idle", "at": "2026-12-04T08:50:00Z",
            });
            if let Some(addresses) = addresses {
                body["addresses"] = json!(addresses);
            }
            Presence {
                session: id.to_owned(),
                body: body.into(),
                elsewhere: elsewhere.map(str::to_owned),
                lives: true,
                unreachable_since: None,
            }
        };
        let read = |presence: &Presence| {
            session(presence, "skiff")
                .map(|session| (session.address, session.machine, session.state))
        };
        let by_id = Some((id.to_owned(), "kestrel".to_owned(), State::Idle));

        let unnamed = read(&kept(Some(&[]), Some("kestrel")));
        let unsaid = read(&kept(None, Some("kestrel")));
        let named = read(&kept(Some(&["4UHC5Q", "7DD51C6F"]), Some("kestrel")));
        let here = read(&kept(Some(&[]), None));

        assert_eq!(unnamed, by_id, "one kept without a name isn't listed");
        assert_eq!(unsaid, by_id, "nor is one that says no list of them");
        assert_eq!(
            named.map(|(address, ..)| address).as_deref(),
            Some("4UHC5Q"),
            "one that lists a name reads by its first"
        );
        assert_eq!(here, None, "one of this machine's own is still none");
    }

    // A session's address was the first name its presence says, held
    // to no shape, so one that said a receptor's name first wrote that
    // name into its own cell's record and, where it arrived by a
    // carry, into a network's (our round on #1928, 000057 F1, F10,
    // F12, F14).
    #[test]
    fn a_presence_reads_as_a_session_by_the_first_name_that_is_an_address() {
        let id = "019a1d04-d581-7000-8000-0000000001a1";
        let kept = |addresses: &[&str], elsewhere: Option<&str>| Presence {
            session: id.to_owned(),
            body: json!({
                "session": id, "addresses": addresses, "groups": ["#quest/4uhc5q"],
                "state": "idle", "at": "2026-12-04T08:50:00Z",
            })
            .into(),
            elsewhere: elsewhere.map(str::to_owned),
            lives: true,
            unreachable_since: None,
        };
        let read = |presence: &Presence| session(presence, "skiff").map(|session| session.address);
        assert_eq!(
            read(&kept(&["slack@skiff", "4UHC5Q"], None)).as_deref(),
            Some("4UHC5Q"),
            "a name that is no address is passed over for the first that is one"
        );
        for machine in [None, Some("kestrel")] {
            assert_eq!(
                read(&kept(&["slack@skiff", "receptor:slack", "MAÏL"], machine)).as_deref(),
                Some(id),
                "one with no name that is one goes by its id, so it is still a session"
            );
        }
    }

    // A session with no name that is an address goes by its id, which
    // is its presence's own word, held by the store to a file's name
    // and so to an `@` too (HBZALA's row on #1934; our round 000058
    // F4, F17): one that said a source's name as its id went by it.
    #[test]
    fn a_session_goes_by_no_id_that_reads_as_a_sources_name() {
        let kept = |addresses: &[&str], elsewhere: Option<&str>| Presence {
            session: "slack@skiff".to_owned(),
            body: json!({
                "session": "slack@skiff", "addresses": addresses, "groups": [],
                "state": "idle", "at": "2026-12-09T03:00:00Z",
            })
            .into(),
            elsewhere: elsewhere.map(str::to_owned),
            lives: true,
            unreachable_since: None,
        };
        let read = |presence: &Presence| session(presence, "skiff").map(|session| session.address);
        for machine in [None, Some("kestrel")] {
            assert_eq!(
                read(&kept(&["no address"], machine)),
                None,
                "an id no mesh writes names no session, on {machine:?}"
            );
            assert_eq!(
                read(&kept(&["4UHC5Q"], machine)).as_deref(),
                Some("4UHC5Q"),
                "and one that lists an address goes by that, on {machine:?}"
            );
        }
        assert_eq!(
            read(&kept(&[], Some("kestrel"))),
            None,
            "nor does one elsewhere that lists no name"
        );
    }

    #[test]
    fn a_presence_reads_as_a_session_where_it_runs() {
        let presence = |lives, elsewhere: Option<&str>| Presence {
            session: "01a1".to_owned(),
            body: json!({
                "session": "01a1", "addresses": ["4UHC5Q", "7DD51C6F"], "groups": ["#quest/4uhc5q"],
                "busy": true, "state": "busy", "at": "2026-10-26T20:31:17.392Z",
                "made_by": {"cell": "0WN001"},
            })
            .into(),
            elsewhere: elsewhere.map(str::to_owned),
            lives,
            unreachable_since: None,
        };
        let here = session(&presence(true, None), "skiff").expect("a presence reads");
        assert_eq!(
            (here.address.as_str(), here.machine.as_str(), here.state),
            ("4UHC5Q", "skiff", State::Busy)
        );
        let record = serde_json::to_value(&here).expect("a record is said");
        assert_eq!(
            record.get("made_by"),
            None,
            "a presence naming who asked for its cell is its own word, which no record takes"
        );
        let there = session(&presence(true, Some("kestrel")), "skiff").expect("a presence reads");
        assert_eq!(there.machine, "kestrel");
        let ended = session(&presence(false, None), "skiff").expect("a presence reads");
        assert_eq!(ended.state, State::Ended);
        let out_of_reach = Presence {
            unreachable_since: Some(1_793_046_604_647),
            ..presence(true, Some("kestrel"))
        };
        assert_eq!(
            session(&out_of_reach, "skiff")
                .expect("a presence reads")
                .state,
            State::Unreachable,
            "a session whose machine is out of reach reads as unreachable"
        );
        let parked = Presence {
            body: json!({
                "session": "01a1", "addresses": ["4UHC5Q"], "state": "parked",
                "at": "2026-10-26T20:31:17.392Z",
            })
            .into(),
            ..presence(true, Some("kestrel"))
        };
        assert_eq!(
            session(&parked, "skiff").expect("a presence reads").state,
            State::Ended,
            "a session parked on another machine, which its link keeps, reads as one parked here"
        );
    }

    #[test]
    fn a_starter_a_link_wrote_is_read_only_for_a_session_elsewhere() {
        let presence = |elsewhere: Option<&str>| Presence {
            session: "01a1".to_owned(),
            body: json!({
                "session": "01a1", "addresses": ["4UHC5Q"], "at": "2026-11-22T06:00:00Z",
                STARTED_BY_AS: "OAR001",
            })
            .into(),
            elsewhere: elsewhere.map(str::to_owned),
            lives: true,
            unreachable_since: None,
        };
        let started_by = |elsewhere| {
            session(&presence(elsewhere), "skiff")
                .expect("a presence reads")
                .started_by
        };
        assert_eq!(started_by(Some("kestrel")).as_deref(), Some("OAR001"));
        assert_eq!(
            started_by(None),
            None,
            "a session here says its own, which its node's book names"
        );
    }

    #[test]
    fn a_session_says_its_quest_and_wants_and_here_its_window() {
        let presence = |body: Value, elsewhere: Option<&str>| Presence {
            session: "01a1".to_owned(),
            body: body.into(),
            elsewhere: elsewhere.map(str::to_owned),
            lives: true,
            unreachable_since: None,
        };
        let said = json!({
            "session": "01a1", "addresses": ["4UHC5Q"], "at": "2026-10-28T21:50:00Z",
            "quest": "QEST-20261013-4UHC5Q", "owns": ["QEST-20261007-WCJQSG", "mycelium"],
            "wants": {"kind": "question", "since": "2026-10-28T21:49:00Z", "said": "which?"},
            "terminal": {"driverId": "kitty", "kind": "kitty-window", "hostId": "skiff",
                "value": "13", "scope": "unix:@kitty-6753"},
        });
        let here = session(&presence(said.clone(), None), "skiff").expect("a presence reads");
        assert_eq!(
            here.quest.as_deref(),
            Some("QEST-20261013-4UHC5Q"),
            "the quest it says it works on, over one it owns"
        );
        assert_eq!(
            here.wants.map(|wants| wants.kind).as_deref(),
            Some("question")
        );
        assert_eq!(
            here.window,
            Some(Window {
                terminal: "kitty".to_owned(),
                id: "13".to_owned(),
                within: Some("unix:@kitty-6753".to_owned()),
                app_id: None,
                joined_at: None,
            }),
            "a session here says the window it runs in"
        );
        assert_eq!(
            here.presence["owns"],
            json!(["QEST-20261007-WCJQSG", "mycelium"]),
            "its presence goes along whole, for a reader that shows more of it"
        );
        let there = session(&presence(said, Some("kestrel")), "skiff").expect("a presence reads");
        assert_eq!(
            there.window, None,
            "a window on another machine can't be gone to from this one"
        );
        let older = json!({
            "session": "01a1", "addresses": ["4UHC5Q"], "at": "2026-10-28T21:50:00Z",
            "owns": ["mycelium", "QEST-20261013-4UHC5Q"],
        });
        assert_eq!(
            session(&presence(older, None), "skiff")
                .expect("a presence reads")
                .quest
                .as_deref(),
            Some("QEST-20261013-4UHC5Q"),
            "an older presence's quest is the one it owns"
        );
    }

    #[test]
    fn a_session_says_what_it_landed_leaving_out_what_cant_be_read() {
        let presence = |landings: Value| Presence {
            session: "01a1".to_owned(),
            body: json!({
                "session": "01a1", "addresses": ["4UHC5Q"], "at": "2026-11-01T14:00:00Z",
                "landings": landings,
            })
            .into(),
            elsewhere: Some("kestrel".to_owned()),
            lives: true,
            unreachable_since: None,
        };
        let landed = json!({"at": "2026-11-01T13:58:00Z", "ref": "mycelium#82",
            "what": "Sessions say what they landed", "person": "less to read"});
        let read = session(
            &presence(
                json!([landed, {"ref": "no time or line"}, {"at": "2026-11-01T12:00:00Z",
                "ref": "PLAN-20261026-IZH11J#3", "what": "an item done"}]),
            ),
            "skiff",
        )
        .expect("a presence reads");
        assert_eq!(
            read.landings
                .iter()
                .map(|landing| landing.reference.as_str())
                .collect::<Vec<_>>(),
            ["mycelium#82", "PLAN-20261026-IZH11J#3"],
            "each landing it can read, in the order said, and none it can't"
        );
        assert_eq!(
            read.landings[0].person.as_deref(),
            Some("less to read"),
            "a landing says what it means to the person"
        );
        let unread = session(&presence(json!("not a list")), "skiff");
        assert!(
            unread.is_some_and(|session| session.landings.is_empty()),
            "landings it can't read never cost the session itself"
        );
    }

    // Joel, 9 December 2026: sessions of his on other machines lost
    // their windows and nothing here said which. The link that sends a
    // held session's presence writes what its holder counts beside the
    // held id, and the session made of it says so.
    #[test]
    fn a_session_held_elsewhere_says_what_its_holder_counts_joined() {
        let presence = |more: Value| {
            let mut body = json!({"session": "01a1", "addresses": ["KESTRL"],
                "at": "2026-12-09T04:00:00Z"});
            let fields = body.as_object_mut().expect("an object");
            fields.extend(more.as_object().expect("an object").clone());
            Presence {
                session: "01a1".to_owned(),
                body: body.into(),
                elsewhere: Some("kestrel".to_owned()),
                lives: true,
                unreachable_since: None,
            }
        };
        let says = |more: Value| {
            let read = session(&presence(more), "skiff").expect("a presence reads");
            let said = serde_json::to_value(read).expect("a record");
            (
                said.get("joined").cloned(),
                said.get("unjoined_since").cloned(),
            )
        };
        let since = "2026-12-09T03:30:00Z";
        assert_eq!(
            says(json!({"heldAs": "5e551011",
                "joinedAs": {"joined": 0, "unjoined_since": since}})),
            (Some(json!(0)), Some(json!(since))),
            "nobody joined, and since when"
        );
        assert_eq!(
            says(json!({"heldAs": "5e551011",
                "joinedAs": {"joined": 2, "unjoined_since": since}})),
            (Some(json!(2)), None),
            "a time is said only while none is joined"
        );
        assert_eq!(
            says(json!({"heldAs": "5e551011",
                "joinedAs": {"joined": 0, "unjoined_since": "a while"}})),
            (Some(json!(0)), None),
            "a time that is none is left out, the count kept"
        );
        for unknown in [
            json!({"heldAs": "5e551011"}),
            json!({"joinedAs": {"joined": 0, "unjoined_since": since}}),
            json!({"heldAs": "5e551011", "joinedAs": {"joined": -1}}),
            json!({"heldAs": "5e551011", "joinedAs": {"joined": "none"}}),
            json!({"heldAs": "5e551011", "joinedAs": 0}),
        ] {
            assert_eq!(says(unknown.clone()), (None, None), "not known: {unknown}");
        }
        let counted = json!({"heldAs": "5e551011", "joinedAs": {"joined": 1}});
        for (gone, why) in [
            (
                Presence {
                    unreachable_since: Some(1_796_789_000_000),
                    ..presence(counted.clone())
                },
                "a machine out of reach",
            ),
            (
                Presence {
                    lives: false,
                    ..presence(counted.clone())
                },
                "a session that ended",
            ),
        ] {
            let said = serde_json::to_value(session(&gone, "skiff")).expect("a record");
            assert_eq!(
                (said.get("joined"), said.get("unjoined_since")),
                (None, None),
                "the last count heard of {why} is not the count now, so is not known"
            );
        }
        let own = Presence {
            elsewhere: None,
            ..presence(json!({"heldAs": "5e551011", "joinedAs": {"joined": 0}}))
        };
        let own = serde_json::to_value(session(&own, "skiff")).expect("a record");
        assert_eq!(
            own.get("joined"),
            None,
            "its own machine's holders are read where they run, never from a presence"
        );
    }

    // A presence another machine wrote may say who begins its
    // session again, why and in what fence it ran: a link's end
    // from before those were cut may have kept them, and a writer
    // of this machine's presence folder can lay any. The row made
    // of it says none of the three, so nothing here begins a far
    // session by a far word.
    #[test]
    fn a_session_elsewhere_says_no_word_of_who_begins_it_again() {
        let returning = json!({"state": "waits", "was": "57fceab9", "why": "it waits its turn",
            "begins": "hand", "cause": "begins-none", "ran": "none"});
        let body = json!({"session": "01a1", "addresses": ["KESTRL"],
            "at": "2026-12-11T04:00:00Z", "returningAs": returning});
        let presence = Presence {
            session: "01a1".to_owned(),
            body: body.into(),
            elsewhere: Some("kestrel".to_owned()),
            lives: true,
            unreachable_since: None,
        };
        let read = session(&presence, "skiff").expect("a presence reads");
        let said = serde_json::to_value(read).expect("a record");
        assert_eq!(
            said["returning"],
            json!({"state": "waits", "was": "57fceab9", "why": "it waits its turn"}),
            "how its return stands and why, and no word of who begins it"
        );
    }

    // Joel, 10 December 2026: «from the portal I could not load the
    // buffers with them at all». A window keeps the id of the hold
    // its session stood in, and after a boot only that session's own
    // machine could say which hold that had become. A link writes
    // the holds a session stood in before, and what its machine's
    // node says of its return, into its presence, and the session
    // made of another machine's presence says both.
    #[test]
    fn a_session_elsewhere_says_the_holds_it_stood_in_before_and_its_return() {
        let presence = |more: Value| {
            let mut body = json!({"session": "01a1", "addresses": ["KESTRL"],
                "at": "2026-12-11T04:00:00Z"});
            let fields = body.as_object_mut().expect("an object");
            fields.extend(more.as_object().expect("an object").clone());
            Presence {
                session: "01a1".to_owned(),
                body: body.into(),
                elsewhere: Some("kestrel".to_owned()),
                lives: true,
                unreachable_since: None,
            }
        };
        let says = |presence: &Presence| {
            let read = session(presence, "skiff").expect("a presence reads");
            let said = serde_json::to_value(read).expect("a record");
            (
                said.get("held_before").cloned(),
                said.get("returning").cloned(),
            )
        };
        let asked = json!({"state": "asked", "was": "57fceab9", "hold": "70a191a8",
            "why": "its start was asked"});
        let mut carried = asked.clone();
        carried["said"] = json!("the node's own sentence, for a hand there");
        let whole = json!({"heldAs": "70a191a8", "heldBeforeAs": ["57fceab9", "5e551011"],
            "returningAs": carried});
        assert_eq!(
            says(&presence(whole.clone())),
            (Some(json!(["57fceab9", "5e551011"])), Some(asked.clone())),
            "as its link wrote them, the node's own sentence left where it was said"
        );
        let ended = Presence {
            lives: false,
            ..presence(whole.clone())
        };
        assert_eq!(
            says(&ended).1,
            Some(asked),
            "one that ended says its return all the same"
        );

        let many: Vec<String> = (0..12).map(|n| format!("01d{n:02}")).collect();
        let mut said = vec![json!("70a191a8"), json!("../etc"), json!(7)];
        said.extend(many.iter().map(|id| json!(id)));
        let bounded = presence(json!({"heldAs": "70a191a8", "heldBeforeAs": said}));
        assert_eq!(
            says(&bounded).0,
            Some(json!(many[..8])),
            "eight at most, each shaped as a hold's id, the hold it stands in never among them"
        );

        let waits = json!({"state": "waits", "was": "57fceab9", "why": "it waits its turn"});
        let unheld = presence(json!({"heldBeforeAs": ["57fceab9"], "returningAs": waits}));
        assert_eq!(
            says(&unheld),
            (None, Some(waits)),
            "one in no hold says none before, and its return all the same"
        );
        let misshapen = json!({"state": "asked", "was": "57fceab9", "hold": "a/b"});
        assert_eq!(
            says(&presence(json!({"returningAs": misshapen}))).1,
            Some(json!({"state": "asked", "was": "57fceab9"})),
            "a hold that is shaped as none is left out"
        );
        for unread in [
            json!({"returningAs": {"state": "asked", "was": "../etc"}}),
            json!({"returningAs": {"state": "soon", "was": "57fceab9"}}),
            json!({"returningAs": "asked"}),
            json!({"heldAs": "70a191a8", "heldBeforeAs": "57fceab9"}),
        ] {
            assert_eq!(says(&presence(unread.clone())), (None, None), "{unread}");
        }

        for (machine, why) in [
            (None, "its own"),
            (Some("skiff"), "one naming this machine"),
        ] {
            let own = Presence {
                elsewhere: machine.map(str::to_owned),
                ..presence(whole.clone())
            };
            assert_eq!(
                says(&own),
                (None, None),
                "{why} says neither by its body: this machine's node says them itself"
            );
        }
    }

    // Our council on the look's read of a holder's count (000248, 10
    // December 2026): a presence file that names this machine as its
    // `machine` was read as one a link carried, so the hold, the
    // count and the starter its own body said were taken as another
    // machine's word of it. A session could name another session's
    // parked holder as its own that way. A link carries only what
    // another machine says, so those words of the body of one that
    // names this machine are no machine's, and are read as nothing.
    #[test]
    fn a_presence_naming_this_machine_says_no_hold_count_or_starter_of_its_own() {
        let named = |machine: &str| {
            let body = json!({
                "session": "01a1", "addresses": ["KESTRL"], "at": "2026-12-10T04:00:00Z",
                "machine": machine, "heldAs": "5e551011", "startedByAs": "HARBOR",
                "joinedAs": {"joined": 0},
            });
            let read = Presence {
                session: "01a1".to_owned(),
                body: body.into(),
                elsewhere: Some(machine.to_owned()),
                lives: true,
                unreachable_since: None,
            };
            let said = session(&read, "skiff").expect("a presence reads");
            (said.machine, said.held, said.started_by, said.joined)
        };
        assert_eq!(
            named("kestrel"),
            (
                "kestrel".to_owned(),
                Some("5e551011".to_owned()),
                Some("HARBOR".to_owned()),
                Some(0)
            ),
            "another machine's, as a link wrote it"
        );
        assert_eq!(
            named("skiff"),
            ("skiff".to_owned(), None, None, None),
            "one that names its reader says none of the three"
        );
    }

    // Our council on the node's pin of that reading (000255, 10
    // December 2026): the host and the conversation a presence says
    // it runs in were still read off its body whatever machine it
    // named, so a look at home chose one that named home, claimed a
    // fence and said a background host. Of one that names its
    // reader they are a link's words too, no machine's, and are
    // read as nothing.
    #[test]
    fn a_presence_naming_this_machine_says_no_host_or_conversation() {
        let named = |machine: Option<&str>| {
            let body = json!({
                "session": "01a1", "addresses": ["KESTRL"], "at": "2026-12-10T04:00:00Z",
                "hosted": {"host": "lantern-background", "conversation": "c-01a1"},
            });
            let read = Presence {
                session: "01a1".to_owned(),
                body: body.into(),
                elsewhere: machine.map(str::to_owned),
                lives: true,
                unreachable_since: None,
            };
            let said = session(&read, "skiff").expect("a presence reads");
            (said.host, said.conversation)
        };
        let hosted = (
            Some("lantern-background".to_owned()),
            Some("c-01a1".to_owned()),
        );
        assert_eq!(named(None), hosted, "this machine's own, as it says");
        assert_eq!(
            named(Some("kestrel")),
            hosted,
            "another machine's, as a link wrote it"
        );
        assert_eq!(
            named(Some("skiff")),
            (None, None),
            "one that names its reader says neither"
        );
    }

    // A reading of the host's mend (our security reader's, 10 December
    // 2026): the body of a presence that names its reader was still
    // handed whole to every reader of a session's presence, so what it
    // said of its screen, its fence or its wake was read as a
    // machine's word of it. It is listed with an empty presence, by
    // what the listing reads into fields of its own, and our council on
    // that (000259, the same day) asked for the rest held here: the
    // fields that stay, the record as it is written, one out of reach,
    // and the wake a parked one names.
    #[test]
    fn a_presence_naming_this_machine_is_listed_with_an_empty_presence() {
        let body = json!({
            "session": "01a1", "addresses": ["KESTRL", "OSPREY"],
            "at": "2026-12-10T04:00:00Z", "title": "Lay the keel", "step": "caulking",
            "worksOn": "the keel", "quest": "QEST-20261115-HARBOR",
            "orchestratedBy": "HARBOR",
            "terminal": {"driverId": "kitty", "value": "7", "scope": "1"},
            "screen": {"focused": false, "since": "2026-12-09T04:00:00Z"},
            "driven": false, "fence": "strict", "wake": "/run/holds/5e551011.wake",
        });
        let read = |out: Option<i64>| Presence {
            session: "01a1".to_owned(),
            body: body.clone().into(),
            elsewhere: Some("skiff".to_owned()),
            lives: true,
            unreachable_since: out,
        };
        let here = session(&read(None), "skiff").expect("a presence reads");
        assert_eq!(
            *here.presence,
            json!({}),
            "one that names its reader, no word of it"
        );
        assert_eq!(
            (here.id.as_str(), here.address.as_str(), here.state),
            ("01a1", "KESTRL", State::Idle),
            "and it is listed still, by its id, its address and how it says it stands"
        );
        assert_eq!(
            (
                here.title.as_deref(),
                here.step.as_deref(),
                here.working_on.as_deref(),
                here.quest.as_deref(),
                here.orchestrated_by.as_deref(),
                here.window.is_some(),
            ),
            (
                Some("Lay the keel"),
                Some("caulking"),
                Some("the keel"),
                Some("QEST-20261115-HARBOR"),
                Some("HARBOR"),
                false,
            ),
            "what is read into a field of its own stays, but for a window"
        );
        assert!(
            !here.goes_by("OSPREY"),
            "and it goes by its address alone, its other names unread"
        );
        let written = serde_json::to_value(&here).expect("a record");
        assert_eq!(
            written["presence"],
            json!({}),
            "the record as it is written keeps the field, empty"
        );
        let away = session(&read(Some(1_765_339_200_000)), "skiff").expect("a presence reads");
        assert_eq!(
            (away.state, &*away.presence),
            (State::Unreachable, &json!({})),
            "one marked out of reach is listed so, with as little"
        );
    }

    // The wake that reading named: on main a steer to the address of a
    // presence naming its reader, saying it is parked and naming the
    // wake of another session's live hold, was answered by that file.
    #[test]
    fn a_parked_presence_naming_this_machine_names_no_wake() {
        let held = Path::new("/run/skiff/work.sock.held");
        let wake = crate::hold::wake(held, "5e551011");
        let read = Presence {
            session: "01a1".to_owned(),
            body: json!({
                "session": "01a1", "addresses": ["KESTRL"], "at": "2026-12-10T04:00:00Z",
                "state": "parked", "wake": wake,
            })
            .into(),
            elsewhere: Some("skiff".to_owned()),
            lives: true,
            unreachable_since: None,
        };
        let here = session(&read, "skiff").expect("a presence reads");
        assert_eq!(here.state, State::Ended, "parked, it reads as ended");
        assert_eq!(
            crate::steer::wake_among(&here, None, held, |_, _| Some(true)),
            None,
            "and the hold it names, live, is woken by no word of it"
        );
    }

    // What that mend must not take: this machine's own presence, which
    // names no machine, and another machine's, as its link wrote it,
    // are listed with their body whole.
    #[test]
    fn a_presence_naming_no_machine_or_another_is_listed_with_its_body_whole() {
        let body = json!({
            "session": "01a1", "addresses": ["KESTRL"], "at": "2026-12-10T04:00:00Z",
            "screen": {"focused": false, "since": "2026-12-09T04:00:00Z"},
            "driven": false, "fence": "strict", "wake": "/run/holds/5e551011.wake",
        });
        for machine in [None, Some("kestrel")] {
            let read = Presence {
                session: "01a1".to_owned(),
                body: body.clone().into(),
                elsewhere: machine.map(str::to_owned),
                lives: true,
                unreachable_since: None,
            };
            let listed = session(&read, "skiff").expect("a presence reads");
            assert_eq!(
                *listed.presence, body,
                "this machine's own and another's, as its link wrote it: {machine:?}"
            );
        }
    }

    #[test]
    fn a_session_says_what_it_does_next_leaving_it_out_when_it_cant_be_read() {
        let presence = |doing: Value| Presence {
            session: "01a1".to_owned(),
            body: json!({
                "session": "01a1", "addresses": ["KESTRL"], "at": "2026-11-15T15:30:00Z",
                "doing": doing,
            })
            .into(),
            elsewhere: Some("skiff".to_owned()),
            lives: true,
            unreachable_since: None,
        };
        let doing = |said: Value| session(&presence(said), "kestrel").and_then(|it| it.doing);
        let said = json!({"plan": "PLAN-20261115-8CYRTK", "item": 9,
            "next": "Pass the doing through", "chose": "Leave out what can't be read",
            "at": "2026-11-15T15:29:00Z"});
        assert_eq!(
            doing(said.clone()),
            Some(Doing {
                plan: "PLAN-20261115-8CYRTK".to_owned(),
                item: Some(9),
                next: "Pass the doing through".to_owned(),
                chose: Some("Leave out what can't be read".to_owned()),
                at: "2026-11-15T15:29:00Z".to_owned(),
            }),
            "a session elsewhere says what its plan does next and what it chose"
        );
        assert_eq!(
            doing(json!({"plan": "PLAN-20261115-8CYRTK", "next": "Begin",
                "at": "2026-11-15T15:29:00Z"}))
            .map(|doing| (doing.item, doing.chose)),
            Some((None, None)),
            "its item and its choice may go unsaid"
        );
        let long = "a".repeat(121);
        let unread = [
            json!("not an object"),
            json!({"plan": "PLAN-20261115-8CYRTK", "at": "2026-11-15T15:29:00Z"}),
            json!({"plan": "PLAN-20261115-8CYRTK", "item": "nine", "next": "Begin",
                "at": "2026-11-15T15:29:00Z"}),
            json!({"plan": "PLAN-20261115-8CYRTK", "next": long,
                "at": "2026-11-15T15:29:00Z"}),
            json!({"plan": "PLAN-20261115-8CYRTK", "next": "Begin", "chose": long,
                "at": "2026-11-15T15:29:00Z"}),
            json!({"plan": "", "next": "Begin", "at": "2026-11-15T15:29:00Z"}),
            json!({"plan": "PLAN-20261115-8CYRTK", "next": "Begin"}),
        ];
        for said in unread {
            let read = session(&presence(said.clone()), "kestrel");
            assert!(
                read.as_ref().is_some_and(|it| it.doing.is_none()),
                "{said} is left out, and never costs the session: {read:?}"
            );
        }
        assert!(
            session(
                &Presence {
                    body: json!({"session": "01a1", "addresses": ["KESTRL"],
                        "at": "2026-11-15T15:30:00Z"})
                    .into(),
                    ..presence(Value::Null)
                },
                "kestrel"
            )
            .is_some_and(|it| it.doing.is_none()),
            "a session saying nothing of it does nothing said"
        );
        let serialized =
            serde_json::to_value(session(&presence(said), "kestrel").expect("a presence reads"))
                .expect("a session serializes");
        assert_eq!(
            serialized["doing"]["next"],
            json!("Pass the doing through"),
            "a session's record says it: {serialized}"
        );
    }

    /// A presence of a session elsewhere saying `events`.
    fn saying_events(events: &Value) -> Presence {
        Presence {
            session: "01a1".to_owned(),
            body: json!({
                "session": "01a1", "addresses": ["KESTRL"], "at": "2026-11-15T15:30:00Z",
                "events": events,
            })
            .into(),
            elsewhere: Some("skiff".to_owned()),
            lives: true,
            unreachable_since: None,
        }
    }

    /// The `n`th newest event of `kind`, titled by its number.
    fn event_said(n: usize, kind: &str) -> Value {
        json!({"at": format!("2026-11-15T15:{:02}:00Z", 59 - n), "kind": kind,
            "where": "github:Jitsusama/mycelium", "title": format!("event {n}")})
    }

    #[test]
    fn a_session_says_its_latest_events_leaving_out_what_cant_be_read() {
        let mut said: Vec<Value> = (0..25)
            .map(|n| event_said(n, ["commit", "push", "pr", "merge", "stage"][n % 5]))
            .collect();
        said.insert(
            1,
            json!({"at": "2026-11-15T15:58:30Z", "kind": "lunch",
            "where": "QEST-20261115-IAHL3O", "title": "not a kind there is"}),
        );
        said.insert(2, json!({"kind": "push", "where": "x", "title": "no time"}));
        let read = session(&saying_events(&json!(said)), "kestrel").expect("a presence reads");
        assert_eq!(
            read.events
                .iter()
                .map(|event| event.at.as_str())
                .collect::<Vec<_>>(),
            (0..20)
                .map(|n| format!("2026-11-15T15:{:02}:00Z", 59 - n))
                .collect::<Vec<_>>(),
            "its newest 20 it can read, newest first, and none it can't"
        );
        assert_eq!(
            (
                read.events[0].kind,
                read.events[0].place.as_str(),
                read.events[0].title.as_str()
            ),
            (EventKind::Commit, "github:Jitsusama/mycelium", "event 0"),
            "each says what happened, where, and its title"
        );
        let serialized = serde_json::to_value(&read).expect("a session serializes");
        assert_eq!(
            serialized["events"][0],
            event_said(0, "commit"),
            "a session's record says them as its presence did: {serialized}"
        );
        assert!(
            session(&saying_events(&json!("not a list")), "kestrel")
                .is_some_and(|session| session.events.is_empty()),
            "events it can't read never cost the session itself"
        );
    }

    #[test]
    fn a_session_ends_each_event_title_cut_or_not_and_only_at_its_end() {
        let titles = [
            "é".repeat(130),
            format!("{} \u{17D2}\u{1780}", "\u{1780}".repeat(118)),
            " Tide\nturns \u{200D}\u{17D2}".to_owned(),
            "\u{1780}".repeat(LINE_MOST),
            " \u{17D2}".to_owned(),
        ];
        let said: Vec<Value> = titles
            .iter()
            .enumerate()
            .map(|(n, title)| {
                let mut event = event_said(n, "commit");
                event["title"] = json!(title);
                event
            })
            .collect();
        let read = session(&saying_events(&json!(said)), "kestrel").expect("a presence reads");
        let read: Vec<&str> = read
            .events
            .iter()
            .map(|event| event.title.as_str())
            .collect();
        let cases = [
            ("é".repeat(120), "a long title is cut at 120 characters"),
            (
                "\u{1780}".repeat(118),
                "a cut title ends on no coeng, nor the space it leaves last",
            ),
            (
                " Tide\nturns".to_owned(),
                "an uncut title ends on no joiner or lone coeng, nor its space, \
                 and keeps its start and its inner break",
            ),
            (
                "\u{1780}".repeat(LINE_MOST),
                "a title of 120 characters is kept whole",
            ),
            (
                String::new(),
                "a title that ends as nothing reads as empty, its event kept",
            ),
        ];
        assert_eq!(read.len(), cases.len(), "every event is kept: {read:?}");
        for (title, (expected, what)) in read.iter().zip(&cases) {
            assert_eq!(*title, expected.as_str(), "{what}");
        }
    }

    #[test]
    fn a_session_here_says_what_holds_it() {
        let presence = |pid: u32, elsewhere: Option<&str>| Presence {
            session: "01a1".to_owned(),
            body: json!({"session": "01a1", "owner": {"pid": pid}}).into(),
            elsewhere: elsewhere.map(str::to_owned),
            lives: true,
            unreachable_since: None,
        };
        let held = |id: &str, pid| Held {
            id: id.to_owned(),
            command: vec!["pi".to_owned()],
            folder: "/home/jitsusama".into(),
            holder: 1,
            pid,
            parked: false,
            since: "2026-10-28T23:00:00Z".to_owned(),
            joined: None,
            unjoined_since: None,
            windows: Vec::new(),
        };
        let here = [held("5b992038", 4242), held("0d1e2f3a", 77)];
        assert_eq!(
            held_by(&presence(4242, None), &here).map(|one| one.id.as_str()),
            Some("5b992038"),
            "the holder whose program is the session's process"
        );
        assert_eq!(
            held_by(&presence(4243, None), &here),
            None,
            "a session no holder runs isn't held"
        );
        assert_eq!(
            held_by(&presence(4242, Some("kestrel")), &here),
            None,
            "a process elsewhere is never one held here"
        );
        let hosted = Presence {
            body: json!({
                "session": "01a1", "owner": {"pid": 4242},
                "hosted": {"host": "lantern", "conversation": "c-01a1"},
            })
            .into(),
            ..presence(4242, None)
        };
        assert_eq!(
            held_by(&hosted, &here),
            None,
            "a hosted session's process is its host's, whose holder is none of its own"
        );
        let parked = Held {
            parked: true,
            joined: None,
            unjoined_since: None,
            windows: vec![Window {
                terminal: "kitty".to_owned(),
                id: "4".to_owned(),
                within: None,
                app_id: Some("pi-spawned.9".to_owned()),
                joined_at: None,
            }],
            ..held("685a586d", 0)
        };
        let napping = Presence {
            body: json!({
                "session": "01a1", "owner": {"pid": 4244},
                "wake": "/run/user/1000/mycelium/work.held/685a586d.wake",
            })
            .into(),
            ..presence(4244, None)
        };
        let here = [held("5b992038", 4242), parked];
        assert_eq!(
            held_by(&napping, &here).map(|one| one.id.as_str()),
            Some("685a586d"),
            "a parked session is held by the holder its wake file names"
        );
        assert_eq!(
            held_by(&presence(0, None), &here),
            None,
            "a parked holder's pid of 0 holds no session that names none"
        );
    }

    // This change's council (8 December): a parked presence still names the
    // process of the pi that parked, a number another holder's program
    // may have been given since. The holder whose program has it was
    // taken first, so the node woke and recorded that holder for a carry
    // of a session it never held, and the session's own was never woken.
    #[test]
    fn a_parked_session_is_held_by_its_wake_files_holder_whoever_has_its_number() {
        let held = |id: &str, pid, parked| Held {
            id: id.to_owned(),
            command: vec!["pi".to_owned()],
            folder: "/home/jitsusama".into(),
            holder: 1,
            pid,
            parked,
            since: "2026-10-28T23:00:00Z".to_owned(),
            joined: None,
            unjoined_since: None,
            windows: Vec::new(),
        };
        let presence = |state: &str| Presence {
            session: "01a1".to_owned(),
            body: json!({
                "session": "01a1", "state": state, "owner": {"pid": 4242},
                "wake": "/run/user/1000/mycelium/work.held/685a586d.wake",
            })
            .into(),
            elsewhere: None,
            lives: true,
            unreachable_since: None,
        };
        let here = [held("5b992038", 4242, false), held("685a586d", 0, true)];
        assert_eq!(
            held_by(&presence("parked"), &here).map(|one| one.id.as_str()),
            Some("685a586d"),
            "parked, it is its wake file's holder's, though another's program has its number"
        );
        // #1708's council and VTE40Q (8 December): its own holder ended,
        // the presence left over, it was still his whose program has its
        // number, so its session stood in a stranger's window.
        assert_eq!(
            held_by(&presence("parked"), &here[..1]).map(|one| one.id.as_str()),
            None,
            "where its wake file's holder isn't held here it is nobody's, and never his \
             whose program has its number"
        );
        assert_eq!(
            held_by(&presence("listening"), &here).map(|one| one.id.as_str()),
            Some("5b992038"),
            "one that runs is its process's holder's, as before"
        );
    }

    // A presence that says parked and names no wake file, as one whose
    // pi is yet to go may, has only its process to be known by.
    #[test]
    fn a_parked_session_naming_no_wake_file_is_its_processs_holders() {
        let presence = Presence {
            session: "01a1".to_owned(),
            body: json!({"session": "01a1", "state": "parked", "owner": {"pid": 4242}}).into(),
            elsewhere: None,
            lives: true,
            unreachable_since: None,
        };
        let here = [Held {
            id: "5b992038".to_owned(),
            command: vec!["pi".to_owned()],
            folder: "/home/jitsusama".into(),
            holder: 1,
            pid: 4242,
            parked: false,
            since: "2026-10-28T23:00:00Z".to_owned(),
            joined: None,
            unjoined_since: None,
            windows: Vec::new(),
        }];
        assert_eq!(
            held_by(&presence, &here).map(|one| one.id.as_str()),
            Some("5b992038"),
            "it is the holder's whose program its process is"
        );
    }

    /// A presence that says parked and names its process alone, with
    /// what it says of its wake file where it says anything, and one
    /// holder here whose program has that process's number.
    fn parked_by_number(wake: Option<Value>, lives: bool) -> (Presence, [Held; 1]) {
        let mut body = json!({"session": "01a1", "state": "parked", "owner": {"pid": 4242}});
        if let Some(wake) = wake {
            body["wake"] = wake;
        }
        let presence = Presence {
            session: "01a1".to_owned(),
            body: body.into(),
            elsewhere: None,
            lives,
            unreachable_since: None,
        };
        let here = [Held {
            id: "5b992038".to_owned(),
            command: vec!["pi".to_owned()],
            folder: "/home/jitsusama".into(),
            holder: 1,
            pid: 4242,
            parked: false,
            since: "2026-10-28T23:00:00Z".to_owned(),
            joined: None,
            unjoined_since: None,
            windows: Vec::new(),
        }];
        (presence, here)
    }

    // Our council on the change before (8 December): the same presence
    // once its pi has gone, its number given since to another holder's
    // program, was that holder's still, so it was in that one's window
    // and a steer woke that one. Its process lives no more, so it is
    // no process's holder's.
    #[test]
    fn a_parked_session_naming_no_wake_file_is_no_ones_once_its_process_has_gone() {
        let (presence, here) = parked_by_number(None, false);
        assert_eq!(
            held_by(&presence, &here).map(|one| one.id.as_str()),
            None,
            "the program that has its number now is another's"
        );
    }

    // Pinned with it: a wake that names no file, as an empty or a null
    // one, is read as naming none, so while its pi is yet to go such a
    // park is its process's holder's and not nobody's.
    #[test]
    fn a_parked_session_whose_wake_names_no_file_is_read_as_naming_none() {
        for wake in [json!(""), Value::Null] {
            let (presence, here) = parked_by_number(Some(wake.clone()), true);
            assert_eq!(
                held_by(&presence, &here).map(|one| one.id.as_str()),
                Some("5b992038"),
                "a wake of {wake} names no holder, so its process does"
            );
        }
    }

    // Our council on the change before (8 December): two changes to
    // the arm for a park whose process has gone passed every test. A
    // park that names a wake file is its file's holder's whether or
    // not its pi has gone, as every settled park is.
    #[test]
    fn a_parked_session_whose_process_has_gone_is_its_wake_files_holders_still() {
        let wake = json!("/run/user/1000/mycelium/personal.held/5b992038.wake");
        let (presence, here) = parked_by_number(Some(wake), false);
        assert_eq!(
            held_by(&presence, &here).map(|one| one.id.as_str()),
            Some("5b992038"),
            "its wake file names its holder, whatever became of its process"
        );
    }

    // Our council on that pin (8 December): its one holder was both
    // the wake file's and the number's, so it passed with the first
    // arm kept to a living process, which gives a settled park to
    // whoever's program has its number. Here they are two holders.
    #[test]
    fn a_parked_session_whose_process_has_gone_is_its_wake_files_holders_alone() {
        let (mut presence, [numbered]) = parked_by_number(
            Some(json!("/run/user/1000/mycelium/personal.held/685a586d.wake")),
            false,
        );
        let woken = Held {
            id: "685a586d".to_owned(),
            pid: 0,
            parked: true,
            ..numbered.clone()
        };
        let here = [numbered, woken];
        assert_eq!(
            held_by(&presence, &here).map(|one| one.id.as_str()),
            Some("685a586d"),
            "its wake file's holder, though another's program has its number now"
        );
        assert_eq!(
            held_by(&presence, &here[..1]).map(|one| one.id.as_str()),
            None,
            "and nobody's where that holder isn't held here"
        );
        let mut body = (*presence.body).clone();
        body["wake"] = json!("");
        presence.body = body.into();
        assert_eq!(
            held_by(&presence, &here).map(|one| one.id.as_str()),
            None,
            "one naming no file, its process gone, is neither's"
        );
    }

    // And the arm is a park's alone. A session that ended without
    // parking is read as ended, and no steer wakes it by this hold: one
    // is woken only by a park marker of this boot whose holder's own
    // record says parked. Its holder's record names its process until
    // the holder sees it go, so it stays in that holder's window, and a
    // start carried here that died is told by it from one never seen.
    // The same reading shows a pi that died unparked, its number since
    // given to another holder's program, in that holder's window.
    #[test]
    fn a_session_that_ended_without_parking_is_its_processs_holders_still() {
        let (mut presence, here) = parked_by_number(None, false);
        let mut body = (*presence.body).clone();
        body["state"] = json!("listening");
        presence.body = body.into();
        assert_eq!(
            held_by(&presence, &here).map(|one| one.id.as_str()),
            Some("5b992038"),
            "one that isn't parked is known by its process, gone or not"
        );
    }

    #[test]
    fn a_hosted_session_is_in_the_window_whose_holder_joins_it() {
        let hosted = |elsewhere: Option<&str>| Presence {
            session: "01a1".to_owned(),
            body: json!({
                "session": "01a1", "owner": {"pid": 4242},
                "hosted": {"host": "work-attended", "conversation": "c-01a1"},
            })
            .into(),
            elsewhere: elsewhere.map(str::to_owned),
            lives: true,
            unreachable_since: None,
        };
        let held = |id: &str, command: &[&str]| Held {
            id: id.to_owned(),
            command: command.iter().map(|word| (*word).to_owned()).collect(),
            folder: "/home/jitsusama".into(),
            holder: 1,
            pid: 77,
            parked: false,
            since: "2026-11-11T02:00:00Z".to_owned(),
            joined: None,
            unjoined_since: None,
            windows: Vec::new(),
        };
        let attach = [
            "mycelium",
            "--realm",
            "work",
            "attach",
            "--host",
            "work-attended",
        ];
        let by_conversation = [&attach[..], &["--session", "c-01a1"]].concat();
        let by_id = [&attach[..], &["--session", "01a1"]].concat();
        let fell_back = ["pi", "--session", "/home/jitsusama/.pi/01a1.jsonl"];
        let other = [&attach[..], &["--session", "c-0e50"]].concat();
        assert_eq!(
            joined_by(
                &hosted(None),
                &[held("5b99", &other), held("0d1e", &by_conversation)]
            )
            .map(|one| one.id.as_str()),
            Some("0d1e"),
            "the holder whose command joins its conversation"
        );
        assert_eq!(
            joined_by(&hosted(None), &[held("0d1e", &by_id)]).map(|one| one.id.as_str()),
            Some("0d1e"),
            "or names the session by its own id"
        );
        assert_eq!(
            joined_by(
                &hosted(None),
                &[held("0d1e", &fell_back), held("5b99", &other)]
            ),
            None,
            "a join fallen back to plain pi, or one of another session, joins it to nothing"
        );
        assert_eq!(
            joined_by(&hosted(Some("kestrel")), &[held("0d1e", &by_conversation)]),
            None,
            "a session elsewhere is never in a window here"
        );
        let plain = Presence {
            body: json!({"session": "01a1", "owner": {"pid": 77}}).into(),
            ..hosted(None)
        };
        assert_eq!(
            joined_by(&plain, &[held("0d1e", &by_id)]),
            None,
            "a session of its own is held by its process, never joined"
        );
    }

    #[test]
    fn a_hosted_session_is_viewed_by_the_words_its_presence_says() {
        let view = [
            "node",
            "host-join.ts",
            "--view",
            "--session",
            "01a1",
            "--",
            "pi",
        ];
        assert_eq!(
            viewed_by(&json!({"hosted": {"host": "work-attended", "view": view}})),
            Some(view.map(str::to_owned).to_vec()),
            "the join its presence names"
        );
        for said in [
            json!({"hosted": {"host": "work-attended"}}),
            json!({"hosted": {"host": "work-attended", "view": []}}),
            json!({"hosted": {"host": "work-attended", "view": ["node", 7]}}),
            json!({"hosted": {"host": "work-attended", "view": "node host-join.ts"}}),
            json!({"session": "01a1"}),
        ] {
            assert_eq!(viewed_by(&said), None, "no words of {said}");
        }
    }

    #[test]
    fn a_hosted_session_says_its_host_and_conversation() {
        let presence = |hosted: Value| Presence {
            session: "01a1".to_owned(),
            body: json!({
                "session": "01a1", "addresses": ["4UHC5Q"], "state": "idle",
                "owner": {"pid": 4242}, "hosted": hosted, "at": "2026-11-09T19:00:00Z",
            })
            .into(),
            elsewhere: None,
            lives: true,
            unreachable_since: None,
        };
        let hosted = session(
            &presence(json!({"host": "lantern", "conversation": "c-01a1"})),
            "skiff",
        )
        .expect("a hosted presence reads");
        assert_eq!(
            (
                hosted.host.as_deref(),
                hosted.conversation.as_deref(),
                hosted.held.as_deref(),
                hosted.state,
            ),
            (Some("lantern"), Some("c-01a1"), None, State::Idle),
            "it lives while its host does, held by nothing of its own"
        );
        let unread = session(&presence(json!({"host": 7})), "skiff")
            .expect("a presence with a hosted part it can't read still reads");
        assert_eq!(
            (unread.host, unread.conversation),
            (None, None),
            "what it can't read of its host it leaves out"
        );
        let own = session(&presence(Value::Null), "skiff").expect("a presence reads");
        assert_eq!(
            (own.host, own.conversation),
            (None, None),
            "a session in a process of its own has no host"
        );
    }

    // A message is written and read again at each link and each
    // store it crosses, and what a harness adds to one is held to a
    // count of the bytes it is written in (round 000026, S13). A
    // number read back a step from the one written is written anew
    // at another length, so the two ends of a link could count the
    // same message differently, and a reader would find a number the
    // sender never said.
    #[test]
    fn a_number_reads_back_as_it_was_written() {
        let mut state = 0x9E37_79B9_7F4A_7C15_u64;
        let mut off = Vec::new();
        for _ in 0..200_000 {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            let number = f64::from_bits(state);
            if !number.is_finite() {
                continue;
            }
            let written = serde_json::to_string(&number).expect("a number is written");
            let read: Value = serde_json::from_str(&written).expect("and read");
            if read.as_f64().map(f64::to_bits) != Some(number.to_bits()) {
                off.push(written);
            }
        }
        assert!(
            off.is_empty(),
            "{} numbers read back as another, the first {:?}",
            off.len(),
            off.iter().take(3).collect::<Vec<_>>()
        );
    }
}
