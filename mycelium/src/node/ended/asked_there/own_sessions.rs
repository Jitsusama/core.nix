//! A machine's own sessions, asked of this node at its own socket
//! ([`crate::wire::Request::SessionsOn`]) by whatever would move
//! sessions off that machine: a node is told another machine's
//! sessions cut to what routing reads, so whether one may be moved
//! is whole on its own machine alone.
//!
//! Named its own machine, the node says its own, each cut to who it
//! is, how it stands, kinds and instants ([`cut`]): a word of a
//! session's it holds to a kind's shape or leaves out, and what a
//! presence says where a reader judges, in a shape none takes, it
//! says as `unread`, never as nothing said. Named another, it asks
//! that machine as it asks how sessions stand there
//! ([`super`]): once, over the link that reaches it now, dialling
//! none, one ask out to a machine at a time. What comes back is
//! passed on whole or not at all, each word held to the shape a node
//! says it in, under the name the machine was asked by, and nothing
//! this node does goes by it. Every refusal opens with the machine's
//! name, and an unread machine is one whose sessions stay.

use serde_json::Value;

use super::super::super::Shared;
use super::super::super::stood::plain;
use super::{AGAIN, ONCE_LINKED};
use crate::link::stands::sessions_here;
use crate::link::starts::Unsent;
use crate::record::Session;
use crate::store::Store;
use crate::wire::sessions_on::{
    CarrySaid, CarryStands, OrUnread, PresenceOn, ToDo, Wanting, Wants, instant, worded,
};
use crate::wire::{OwnSessions, Reply, Response, SessionOn, SessionsOn};

/// The way a refusal that passes on the own words of `named` ends
/// on, short so that those words fit before it.
fn or_there(named: &str) -> String {
    format!("ask again, or ask on {named} itself")
}

/// How many characters a refusal stays under.
const UNDER: usize = 240;

/// What marks words cut to fit.
const CUT: &str = " (cut short)";

/// That `named` answered nothing of its own sessions, `why` as it or
/// its link said it, and `way`, what to do: `why` cut so the whole
/// stays under [`UNDER`] characters where the name is one a machine
/// goes by.
fn nothing_of(named: &str, why: &str, way: &str) -> String {
    let opens = format!("{named} answered nothing of its own sessions: ");
    let most = (UNDER - 1).saturating_sub(opens.chars().count() + way.chars().count() + 2);
    let why = plain(why);
    if why.chars().count() <= most {
        return format!("{opens}{why}; {way}");
    }
    let kept: String = (why.chars()).take(most.saturating_sub(CUT.len())).collect();
    format!("{opens}{kept}{CUT}; {way}")
}

/// `said` where it is a word a node says here, and nothing else.
fn word(said: Option<&Value>) -> Option<String> {
    said?
        .as_str()
        .filter(|said| worded(said))
        .map(str::to_owned)
}

/// The instant `said` names, and nothing where it names none.
fn time(said: Option<&Value>) -> Option<String> {
    instant(said?.as_str()?)
}

/// What `said`, a presence's own word under a key, says there:
/// nothing where it says nothing, what `read` makes of it, and
/// `unread` where it says something `read` makes nothing of.
fn read_or_unread<T>(
    said: Option<&Value>,
    read: impl FnOnce(&Value) -> Option<T>,
) -> Option<OrUnread<T>> {
    let said = said.filter(|said| !said.is_null())?;
    Some(read(said).map_or(OrUnread::UNREAD, OrUnread::As))
}

/// What a presence lists as standing, each entry by its kind and
/// whether it stands to the person: nothing of a list past
/// [`SessionsOn::WANTING_MOST`] or one holding what is no object,
/// since what was left out may stand to them.
fn wanting(said: &Value) -> Option<Vec<Wanting>> {
    let listed = said.as_array()?;
    if listed.len() > SessionsOn::WANTING_MOST {
        return None;
    }
    let one = |entry: &Value| {
        let entry = entry.as_object()?;
        Some(Wanting {
            kind: word(entry.get("kind")),
            for_person: entry.get("forPerson") == Some(&Value::Bool(true)),
        })
    };
    listed.iter().map(one).collect()
}

/// The to-dos a presence lists, each by its quest, its name and how
/// it will be known done: nothing of a list past
/// [`SessionsOn::WANTING_MOST`], of one holding what is no object, or
/// of one that says any of the three in what is no word a node says
/// here, since whoever judges keeps a session by them.
fn to_dos(said: &Value) -> Option<Vec<ToDo>> {
    let listed = said.as_array()?;
    if listed.len() > SessionsOn::WANTING_MOST {
        return None;
    }
    let one = |entry: &Value| {
        let entry = entry.as_object()?;
        let said = |key: &str| match entry.get(key) {
            None | Some(Value::Null) => Some(None),
            said => word(said).map(Some),
        };
        Some(ToDo {
            quest: said("quest")?,
            id: said("id")?,
            done: said("done")?,
        })
    };
    listed.iter().map(one).collect()
}

/// The one thing a presence says its session wants, by its kind
/// and since when: nothing of what is no object. A `false` there is
/// read as none said, as whoever judges by it reads one.
fn wants(said: &Value) -> Option<Wants> {
    let said = said.as_object()?;
    Some(Wants {
        kind: word(said.get("kind")),
        since: time(said.get("since")),
    })
}

/// What a presence says of a carry asked of its session, where it
/// says one whole: the machine, one of the three ways it stands and
/// its two instants, and never why it refused.
fn carry(said: &Value) -> Option<CarrySaid> {
    let state = match said.get("state")?.as_str()? {
        "waiting" => CarryStands::Waiting,
        "carrying" => CarryStands::Carrying,
        "refused" => CarryStands::Refused,
        _ => return None,
    };
    Some(CarrySaid {
        to: word(said.get("to"))?,
        at: time(said.get("at"))?,
        state,
        since: time(said.get("since"))?,
    })
}

/// What `presence`, a session's as its harness wrote it, says that
/// bears on moving it.
fn presence_on(presence: &serde_json::Map<String, Value>) -> PresenceOn {
    let addresses = (presence.get("addresses").and_then(Value::as_array))
        .into_iter()
        .flatten()
        .filter_map(|address| word(Some(address)))
        .take(SessionsOn::ADDRESSES_MOST)
        .collect();
    PresenceOn {
        addresses,
        state: word(presence.get("state")),
        busy: presence.get("busy").and_then(Value::as_bool),
        driven: presence.get("driven").and_then(Value::as_bool),
        ended: time(presence.get("ended")),
        spoken_at: read_or_unread(presence.get("spoken_at"), |said| time(Some(said))),
        wanting: read_or_unread(presence.get("wanting"), wanting),
        wants: read_or_unread(
            (presence.get("wants")).filter(|said| **said != Value::Bool(false)),
            wants,
        ),
        to_dos: read_or_unread(presence.get("toDos"), to_dos),
        carry: presence.get("carry").and_then(carry),
    }
}

/// `session`, one of this machine's as its list says it, as this
/// node says it to another machine's.
fn cut(session: &Session) -> SessionOn {
    SessionOn {
        id: session.id.clone(),
        address: session.address.clone(),
        machine: session.machine.clone(),
        quest: session.quest.clone(),
        state: session.state,
        window: session.window.is_some(),
        wants: (session.wants.as_ref()).map(|wants| Wants {
            kind: Some(wants.kind.clone()).filter(|kind| worded(kind)),
            since: instant(&wants.since),
        }),
        presence: session.presence.as_object().map(presence_on),
    }
}

impl<S: Store> Shared<S> {
    /// This machine's own sessions, as it says them to another
    /// machine's node.
    ///
    /// # Errors
    ///
    /// In words that open with this machine's name, where it holds
    /// more than one answer says, or one whose id, address or quest
    /// is no word a node says here: an answer that left one out
    /// would read as a machine with one session fewer.
    fn own_sessions(&self) -> Reply {
        let here = plain(&self.machine);
        let listed = self.sessions_listed();
        let own: Vec<SessionOn> = (listed.iter())
            .filter(|one| one.machine == self.machine)
            .map(cut)
            .collect();
        if own.len() > SessionsOn::MOST {
            return Err(format!(
                "{here} holds {} sessions, and an answer of a machine's own sessions says {} \
                 at most, so none is said; ask again once it holds fewer",
                own.len(),
                SessionsOn::MOST
            ));
        }
        if !own.iter().all(SessionOn::shaped) {
            return Err(format!(
                "{here} holds a session whose id, address or hypha a node can't say as a \
                 word, so none of its sessions is said; `mycelium sessions` on {here} says \
                 each"
            ));
        }
        Ok(Response::SessionsOn(OwnSessions::Said(own)))
    }

    /// The sessions of the machine `on` names, as that machine's
    /// own node says them: this machine's as this node says them
    /// ([`Self::own_sessions`]), and another's as the machine a link
    /// here reaches under that name answers, each said as that
    /// machine's under the name it was asked by.
    ///
    /// Where that machine's node, its end of the link or its link
    /// here is from before the ask, the answer says so in the
    /// list's place ([`OwnSessions::OLDER`]): it was asked nothing,
    /// and whoever asked tells that from a refusal by the answer's
    /// shape.
    ///
    /// # Errors
    ///
    /// In words that open with the machine's name, where an ask of
    /// its sessions is out to it already, no link reaches it now,
    /// or it answered nothing that can be passed on.
    pub(in crate::node) async fn sessions_on(&self, on: &SessionsOn) -> Reply {
        let SessionsOn { machine } = on;
        if *machine == self.machine {
            return self.own_sessions();
        }
        let named = plain(machine);
        let Some(_out) = self.lost.there.out.to(machine) else {
            return Err(format!(
                "{named} is already asked of its sessions by this node, and one ask is out \
                 to a machine at a time; ask again once that one is answered"
            ));
        };
        // Said before the link is looked for, so no rest is taken of
        // the machine between that look and the ask, which would
        // then dial it.
        let at_rest = self.asks.at_rest();
        let _asked = at_rest.asked_of(machine);
        if at_rest.rests(machine) || !self.asks.reached().contains(machine) {
            return Err(format!(
                "{named} is reached by no link here now and none is dialled for this, so its \
                 sessions are unread and an emptying leaves it as it is; {ONCE_LINKED}"
            ));
        }
        match self.asks.sessions(machine).await {
            Ok(Ok(Response::SessionsOn(OwnSessions::Said(mut said)))) => {
                for one in &mut said {
                    one.machine.clone_from(machine);
                }
                if said.len() <= SessionsOn::MOST && said.iter().all(SessionOn::shaped) {
                    Ok(Response::SessionsOn(OwnSessions::Said(said)))
                } else {
                    Err(format!(
                        "{named} answered of its own sessions in words shaped as no node says \
                         them, so nothing of what it said is passed on; {AGAIN}"
                    ))
                }
            }
            // A build from before the ask, there or of this
            // machine's link: that node said nothing of a session.
            Ok(Ok(Response::SessionsOn(older @ OwnSessions::Unasked(_)))) => {
                Ok(Response::SessionsOn(older))
            }
            Ok(Ok(_)) => Err(format!(
                "{named} answered an ask of its own sessions with an answer to something \
                 else, so nothing of it is passed on; {AGAIN}"
            )),
            Ok(Err(why))
                if sessions_here::of_an_older_node(&why)
                    || sessions_here::by_an_older_link(machine, &why) =>
            {
                Ok(Response::SessionsOn(OwnSessions::OLDER))
            }
            Ok(Err(why)) => Err(nothing_of(&named, &why, &or_there(&named))),
            Err(Unsent { why, .. }) => Err(nothing_of(&named, &why, ONCE_LINKED)),
        }
    }
}
