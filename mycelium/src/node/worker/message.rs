//! A worker's message, written again by the node before it is kept:
//! only the fields the mesh reads, each judged, so a session says
//! nothing beyond its reach and nothing as another, and beside them
//! the one object its harness carries for itself, bounded and unread.
//!
//! A session says its message on the connection that holds its
//! presence, which its own program keeps. A command that session runs
//! is another process and has no such connection, so it asks on one of
//! its own ([`Holdings::said_from_a_hold`]). Which session it says as is the
//! kernel's word and never the asker's: the hold its process runs in,
//! as an end or a park of that hold finds it, and the session a living
//! connection presents in that hold. So a process says nothing its
//! hold's session may not, and nothing under another's name.

use serde_json::{Value, json};
use tokio::net::unix::OwnedWriteHalf;

use super::super::{Shared, write};
use super::holding::{GROUP_SHOWN, Holding};
use super::{Holdings, Reply, SENT_WITHIN, Said, own, unlike};
use crate::listed::{LONGEST_GROUP, MOST_GROUPS, group_said};
use crate::mesh;
use crate::store::Store;
use crate::store::leaves::FROM_PROVED;
use crate::unlike::Kind;
// The one reading of an id's shape, which the store's tidy shares: a
// message is kept only where a tidy will later move it and let it go.
pub(super) use crate::store::folders::id_parts;

/// What a session is told of a message that says it bears something
/// its node doesn't know ([`mesh::bears`]).
const UNKNOWN_BORNE: &str = "its `bears` says a word this node's build doesn't know, and no link \
                             carries a message so: say it without `bears`, or once this machine's \
                             node is of a later build";

/// Why a worker's message isn't kept: what its session is told, and
/// which difference from a machine made for the person the refusal is
/// counted as, where it is one and no fault of the message's own shape
/// ([`Kind`]).
#[derive(Debug)]
pub(super) struct Unsaid {
    pub(super) why: String,
    pub(super) unlike: Option<Kind>,
}

impl Unsaid {
    /// A refusal a session on a machine made for the person wouldn't
    /// meet, counted as `kind`.
    const fn unlike(kind: Kind, why: String) -> Self {
        Self {
            why,
            unlike: Some(kind),
        }
    }
}

impl From<String> for Unsaid {
    fn from(why: String) -> Self {
        Self { why, unlike: None }
    }
}

impl From<&str> for Unsaid {
    fn from(why: &str) -> Self {
        why.to_owned().into()
    }
}

impl Holdings {
    /// What each living connection holds whose process last
    /// presented in the hold `wake` names: one that stands past its
    /// connection's close answers for nobody.
    fn presenting_in(&self, wake: &str) -> Vec<Holding> {
        (self.lock().connections.values())
            .filter(|one| !one.stands && one.wake.as_deref() == Some(wake))
            .filter_map(|one| one.holding.clone())
            .collect()
    }

    /// Keeps `message` as the session present in the hold the process
    /// `client` runs in, while it is still the one that connected
    /// ([`own::asker_hold`]). Where more than one session presents in
    /// that hold, as a session's own helper does beside it, the line
    /// is judged as the one its `from` names, and as the first where
    /// it names none of them, which refuses it in the judge's own
    /// words.
    ///
    /// # Errors
    ///
    /// Where the process runs in no hold here or in more than one, or
    /// can't be told from one that took its number; where no living
    /// connection presents a session in that hold; and whatever
    /// refuses that session's own message ([`kept`]).
    pub(super) fn said_from_a_hold<S: Store>(
        &self,
        shared: &Shared<S>,
        client: (i32, Option<u64>),
        message: &Value,
    ) -> Reply {
        let hold = own::asker_hold(&shared.held, client, &shared.processes)?;
        let wake = crate::hold::wake(&shared.held, &hold);
        let present = wake.to_str().map(|wake| self.presenting_in(wake));
        let present = present.unwrap_or_default();
        let from = message.get("from").and_then(Value::as_str);
        let named = |one: &&Holding| {
            let answers = |from: &str| one.names.iter().any(|name| name.eq_ignore_ascii_case(from));
            from.is_some_and(answers)
        };
        let holding = present.iter().find(named).or(present.first());
        // Which of several sessions in one hold asks is only what
        // the line names, so none of them is proved its sender.
        let alone = present.len() == 1;
        let holding = holding.ok_or_else(|| {
            format!(
                "{} holds no session present in {hold}, so a line from a process in it is \
                 nobody's: say it once that hold's session is present",
                shared.machine
            )
        })?;
        kept(shared, holding, (client.0, alone), message)
    }

    /// Answers on `writing` a connection whose first ask is a line
    /// said from a hold, for the process `client`
    /// ([`Self::said_from_a_hold`]).
    pub(super) async fn say<S: Store>(
        &self,
        shared: &Shared<S>,
        client: (i32, Option<u64>),
        message: &Value,
        mut writing: OwnedWriteHalf,
    ) {
        // A client that hung up already hears nothing either way.
        let said = self.said_from_a_hold(shared, client, message);
        let _ = write(&mut writing, &said).await;
    }
}

/// Keeps `message`, sent as the session `holding` by the process
/// `pid`, as the node writes it again ([`rebuilt`]), when a worker
/// may say it: one said already is never written over, and one that
/// steers as no worker's may ([`mesh::steers_here`]) is refused. A
/// refusal a session on a machine made for the
/// person wouldn't meet is counted as that, by the first address the
/// session's connection took.
///
/// Where the process is `proved` to be that session, the line is
/// kept saying so ([`FROM_PROVED`]), which this node keeps in its
/// memory before the line is kept: it is on the connection that
/// holds the session's presence, or in a hold where no other
/// session presents. What the session said under the key itself
/// went as the line was written again.
pub(super) fn kept<S: Store>(
    shared: &Shared<S>,
    holding: &Holding,
    (pid, proved): (i32, bool),
    message: &Value,
) -> Reply {
    let unlike = |kind| unlike::counted(shared, kind, holding.first.as_deref());
    let now = jiff::Timestamp::now().as_millisecond();
    let (id, mut body) = rebuilt(message, holding, pid, now).map_err(|unsaid| {
        if let Some(kind) = unsaid.unlike {
            unlike(kind);
        }
        unsaid.why
    })?;
    if proved {
        body[FROM_PROVED] = json!(true);
        shared.store.marks().prove(&id, &body);
    }
    let store = &shared.store;
    if store.message(&id).is_some() {
        return Err(format!(
            "{id} is said already, and a worker can't write over it"
        ));
    }
    if let Some(steers) = mesh::steers_here(&body, |earlier| store.message(earlier)) {
        // What the machine's group says is heard on a watch, and
        // an answer naming it stays the machine's, so it is told
        // the one way left to answer: asked of the message it
        // answers, never read from the refusal's words.
        let machines = (body.get("re").and_then(Value::as_str))
            .and_then(|answered| store.message(answered))
            .is_some_and(|answered| mesh::to_machine(&answered));
        let answered = if machines {
            "; what the whole machine hears is answered by a message of its own, by \
             address, naming none it answers"
        } else {
            ""
        };
        unlike(Kind::Steer);
        return Err(format!(
            "{id} is {steers}, which a worker can't say{answered}"
        ));
    }
    match store.put_message(&id, &body) {
        Ok(true) => Ok(Said::Sent(body)),
        Ok(false) => Err(format!(
            "{id} is said already, and a worker can't write over it"
        )),
        Err(error) => Err(format!("the store refused {id}: {error}")),
    }
}

/// `message`, as a worker's session `holding` sent it at `now` (in
/// milliseconds), written again by the node with only the fields the mesh
/// reads, each judged: its id of the mesh's shape, naming its sender and
/// stamped within a minute of the node's clock at its time to the
/// millisecond; its sender one of the session's names; each it goes to a
/// peer by address or a group, the machine's only for a hold or the end
/// of one; no intent but news, a question, a finding or a hold, and so
/// no pivot; and what it withdraws one of its own.
/// Its `omni` is kept beside them where it is one a worker may say
/// ([`mesh::omni_said`]), and one that isn't refuses the message rather
/// than send it short of what its text counts on, in words that end
/// by saying what isn't refused so and, by what refused it, what the
/// session does or whom it tells. A `program` refuses it too: only
/// a node writes that, on a line it says under its own name, and a
/// line kept without it would read as one no program said. What it
/// says it bears is kept where it is the one word known
/// ([`mesh::bears`]), and refuses the message where it is any other,
/// which no link would carry. Anything
/// else in it is let go. Its process is `pid`, the
/// connection's as this machine's kernel names it, not the one its id
/// gives: a fenced session runs in a process namespace of its own, where
/// every one is 1, and the harness hands a peer only what a process
/// other than its own wrote, so lanes on rooms dropped each other's words
/// as their own (2 December, room to room).
pub(super) fn rebuilt(
    message: &Value,
    holding: &Holding,
    pid: i32,
    now: i64,
) -> Result<(String, Value), Unsaid> {
    let words = |field: &str| -> Result<Option<&str>, String> {
        match message.get(field) {
            None | Some(Value::Null) => Ok(None),
            Some(Value::String(said)) => Ok(Some(said)),
            Some(_) => Err(format!("its {field} isn't words")),
        }
    };
    let id = words("id")?.ok_or("a message has an id")?;
    let (millis, named, _) =
        id_parts(id).ok_or_else(|| format!("{id} isn't of the mesh's shape"))?;
    if (now - millis).abs() > SENT_WITHIN {
        return Err(format!("{id} was stamped more than a minute from the node's clock").into());
    }
    let at = words("at")?.ok_or("a message says when it was sent")?;
    let stamped = at
        .parse::<jiff::Timestamp>()
        .map_err(|error| format!("its time {at:?}: {error}"))?;
    if stamped.as_millisecond() != millis {
        return Err(format!("its time {at} isn't its id's").into());
    }
    let from = words("from")?.ok_or("a message names its sender")?;
    if from != named {
        return Err(format!("{id} names {named} as its sender, not {from}").into());
    }
    if !holding
        .names
        .iter()
        .any(|name| name.eq_ignore_ascii_case(from))
    {
        return Err(format!("{from} isn't a name of {}, present here", holding.session).into());
    }
    if message.get("program").is_some_and(|said| !said.is_null()) {
        let why = "a worker's line names no program, which only a node writes, for a process \
                   that is no session; say it with no program";
        return Err(Unsaid::unlike(Kind::SayProgram, why.to_owned()));
    }
    let ends = message.get("endsHold").and_then(Value::as_bool) == Some(true);
    let holds = ends || message.get("intent").and_then(Value::as_str) == Some("hold");
    let to = targets(message.get("to"), holds)?;
    let text = words("text")?.ok_or("a message says something")?;
    let mut body = json!({
        "v": 1, "id": id, "at": at, "from": from, "to": to, "text": text, "pid": pid,
    });
    match words("intent")? {
        None => {}
        Some(intent @ ("fyi" | "question" | "finding" | "hold")) => body["intent"] = json!(intent),
        Some(intent) => {
            let why = format!("a worker can't say a {intent}");
            return Err(Unsaid::unlike(Kind::SayIntent, why));
        }
    }
    if ends {
        body["endsHold"] = json!(true);
    }
    if let Some(answered) = words("re")? {
        body["re"] = json!(answered);
    }
    if let Some(withdrawn) = words("supersedes")? {
        // Held to the name this message is from, not to any name the
        // presence lists, which a session writes as it likes
        // ([`mesh::withdraws_anothers`]).
        body["supersedes"] = json!(withdrawn);
        if mesh::withdraws_anothers(&body) {
            let shown: String = withdrawn.chars().take(GROUP_SHOWN).collect();
            return Err(format!(
                "a worker withdraws only what it said under the same name, and {shown:?} \
                 isn't from {from}"
            )
            .into());
        }
    }
    if message.get("hosted").and_then(Value::as_bool) == Some(true) {
        body["hosted"] = json!(true);
    }
    if let Some(invite) = words("invite")? {
        invited(invite)?;
        body["invite"] = json!(invite);
    }
    if let Some(omni) = mesh::omni_said(message.get("omni"))? {
        body["omni"] = omni.clone();
    }
    match mesh::bears(message.get(mesh::BEARS)) {
        mesh::Bears::Nothing => {}
        mesh::Bears::TypedLine => body[mesh::BEARS] = json!(mesh::TYPED_LINE),
        mesh::Bears::Unknown => return Err(UNKNOWN_BORNE.into()),
    }
    Ok((id.to_owned(), body))
}

/// The groups `to` names, each as the mesh writes it, when each is one
/// a worker may say to: a peer by address, or a group of the mesh's
/// that is neither one beyond a worker ([`mesh::beyond_a_worker`]),
/// the receptors' network, nor the machine's, unless the message
/// `holds`: a hold or the end of one is said there as at any machine,
/// and stays on this one. A lane works with cells of other quests, so
/// it says to their groups, and to a whole kind named alone, as any
/// session does. A group is written as the mesh writes it, lower case
/// with `/` between its parts, however the session spelled it, so the
/// file, the link and a watch agree on which it is, and is no longer
/// than [`LONGEST_GROUP`], as one a presence lists is, and so is a
/// peer's address. A message goes to at most [`MOST_GROUPS`], as a
/// presence lists at most, each once: every one is judged against
/// every member by each link and watch that carries it.
fn targets(to: Option<&Value>, holds: bool) -> Result<Vec<String>, Unsaid> {
    let to = to
        .and_then(Value::as_array)
        .filter(|to| !to.is_empty())
        .ok_or("a message goes to a list of groups")?;
    if to.len() > MOST_GROUPS {
        return Err(format!(
            "a worker says to at most {MOST_GROUPS} groups and peers at once, not {}",
            to.len()
        )
        .into());
    }
    let mut written: Vec<String> = Vec::with_capacity(to.len());
    for target in to {
        let target = one_target(target, holds)?;
        if !written.contains(&target) {
            written.push(target);
        }
    }
    Ok(written)
}

/// `target`, one a worker's message goes to, as the mesh writes it,
/// when a worker may say to it ([`targets`]).
fn one_target(target: &Value, holds: bool) -> Result<String, Unsaid> {
    let target = target.as_str().ok_or("each group it goes to is words")?;
    let peer = target.strip_prefix('@').is_some_and(|address| {
        !address.is_empty() && address.bytes().all(|byte| byte.is_ascii_alphanumeric())
    });
    if (peer || target.starts_with('#')) && target.len() > LONGEST_GROUP {
        let shown: String = target.chars().take(GROUP_SHOWN).collect();
        let what = if peer { "peer" } else { "group" };
        return Err(format!(
            "the {what} starting {shown:?} is {} bytes long, and a worker says to one of \
             at most {LONGEST_GROUP}",
            target.len()
        )
        .into());
    }
    if peer {
        return Ok(target.to_owned());
    }
    if let Some(group) = group_said(target) {
        return match mesh::beyond_a_worker(&group) {
            Some(why) => Err(Unsaid::unlike(
                Kind::SayToReceptors,
                format!("{target} is {why}"),
            )),
            None => Ok(group),
        };
    }
    if mesh::machine_wide(target) && holds {
        return Ok(target.to_ascii_lowercase());
    }
    if mesh::machine_wide(target) {
        let why = format!(
            "{target} is the whole machine's, where a worker says only a hold or the end of \
             one: answer what is said there, or say anything else, with a message of its \
             own, by address"
        );
        return Err(Unsaid::unlike(Kind::SayToMachine, why));
    }
    Err(format!("{target} is no group of the mesh's, nor a peer by address").into())
}

/// Refuses `invite`, the group a worker's message asks those it
/// names to join, where it is none a worker may say to, in the words
/// its `to` is refused in ([`one_target`]). A session gathers cells
/// of other quests around one piece of work, so it invites wherever
/// it says. A peer's address is no group to join, and an invite
/// nobody can join would mislead its sender, so it invites to the
/// machine's for no message. One refused as beyond a worker is the
/// difference its `to` would be.
fn invited(invite: &str) -> Result<(), Unsaid> {
    if invite.starts_with('@') {
        return Err(
            format!("a worker invites to a group, and {invite} is a peer's address").into(),
        );
    }
    one_target(&json!(invite), false).map(drop)
}
