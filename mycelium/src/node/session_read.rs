//! What the networks read of a session: its record made lean for
//! them ([`lean`]), whether they read the same of two
//! ([`reads_the_same`]), and what each lean one makes kept while
//! they do ([`Leans`]). A model of the cells and the networks is
//! made of every session a node holds, at each word of any one that
//! the networks read, and that word changes what they read of that
//! session alone. So a model is handed what the rest made the last
//! time, their cells among it, and only a session that moved is
//! read and made its cell anew.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};

use serde_json::{Map, Value};

use super::json_of;
use crate::group::Group;
use crate::networks::{self, OfSession};
use crate::record::{Doing, Mission, Session, State, Want};
use crate::wire::Maker;

/// `session`'s record as the networks read it, `standing` as it does on
/// the node running on `machine`: only the fields they read, as a client
/// listing sessions for them asks for, and its presence only what they
/// read of it, with whether it runs `here`, as the node's own session
/// records say. Made from the fields themselves rather than the record
/// whole, which at thousands of cells took most of the build.
pub(super) fn lean(session: &Session, machine: &str, standing: Option<&str>) -> Value {
    #[cfg(test)]
    super::LEANS_MADE.set(super::LEANS_MADE.get() + 1);
    let Read {
        id,
        address,
        machine: on,
        title,
        working_on,
        groups,
        state,
        step,
        quest,
        started_by,
        made_by,
        asked_by,
        joined,
        unjoined_since,
        orchestrated_by,
        wants,
        doing,
        mission,
        presence: Presence(presence),
    } = Read::of(session);
    let mut fields = Map::new();
    let mut put = |key: &str, value: Value| {
        if !value.is_null() {
            fields.insert(key.to_owned(), value);
        }
    };
    put("id", id.into());
    put("address", address.into());
    put("machine", on.into());
    put("title", title.into());
    put("working_on", working_on.into());
    put("groups", json_of(&groups));
    put("state", json_of(state));
    put("step", step.into());
    put("quest", quest.into());
    put("started_by", started_by.into());
    put("made_by", json_of(made_by));
    put("asked_by", json_of(asked_by));
    put("joined", joined.into());
    put("unjoined_since", unjoined_since.into());
    put("orchestrated_by", orchestrated_by.into());
    put("wants", json_of(wants));
    put("doing", json_of(doing));
    put("mission", json_of(mission));
    put("presence", networks::kept_presence(presence));
    put("standing", standing.into());
    put("here", (on == machine).into());
    Value::Object(fields)
}

/// Whether the networks read the same of `one` as of `other`: every
/// field [`lean`] gives them of a session. When it was heard and what
/// else its presence says are not among them, so a presence written
/// again that says the same to the networks is the same here.
pub(super) fn reads_the_same(one: &Session, other: &Session) -> bool {
    Read::of(one) == Read::of(other)
}

/// Whether the networks read the same of `one` as of `other` but for
/// the words only a session's own cell reads: its step, and its
/// presence's footer and what it has used ([`super::cell::said_again`]).
pub(super) fn reads_the_same_but_own(one: &Session, other: &Session) -> bool {
    let none = Arc::new(Value::Null);
    let but = |session| Read {
        step: None,
        presence: Presence(&none),
        ..Read::of(session)
    };
    let kept = |session: &Session| {
        let mut kept = networks::kept_presence(&session.presence);
        if let Some(kept) = kept.as_object_mut() {
            kept.retain(|word, _| word != "footer" && word != "usage");
        }
        kept
    };
    but(one) == but(other) && kept(one) == kept(other)
}

/// What the networks read of a session, but for how it stands and
/// whether it runs here, which the node judges. [`lean`] makes its
/// record of every field here and [`reads_the_same`] compares every
/// one, so neither reads a field the other doesn't.
#[derive(PartialEq)]
struct Read<'a> {
    /// Its id.
    id: &'a str,
    /// Its address.
    address: &'a str,
    /// The machine it runs on.
    machine: &'a str,
    /// Its window's title.
    title: Option<&'a str>,
    /// The line it tells its peers about its work.
    working_on: Option<&'a str>,
    /// The groups it hears.
    groups: &'a [Group],
    /// How it stands by its presence.
    state: &'a State,
    /// What it is doing now.
    step: Option<&'a str>,
    /// The quest it works on.
    quest: Option<&'a str>,
    /// The cell booked as starting it.
    started_by: Option<&'a str>,
    /// Who its start's asker said asked for its cell.
    made_by: &'a Option<Box<Maker>>,
    /// Who the node that counted its start found asking it.
    asked_by: &'a Option<Box<Maker>>,
    /// How many terminals its holder counts joined to it.
    joined: Option<u32>,
    /// Since when none is.
    unjoined_since: Option<&'a str>,
    /// The orchestrator it answers to.
    orchestrated_by: Option<&'a str>,
    /// What it waits on its person for.
    wants: &'a Option<Want>,
    /// What its plan does next.
    doing: &'a Option<Doing>,
    /// Why it exists and what ends it.
    mission: &'a Option<Box<Mission>>,
    /// Its presence, as the networks read it.
    presence: Presence<'a>,
}

impl<'a> Read<'a> {
    /// What the networks read of `session`.
    fn of(session: &'a Session) -> Self {
        Self {
            id: &session.id,
            address: &session.address,
            machine: &session.machine,
            title: session.title.as_deref(),
            working_on: session.working_on.as_deref(),
            groups: &session.groups,
            state: &session.state,
            step: session.step.as_deref(),
            quest: session.quest.as_deref(),
            started_by: session.started_by.as_deref(),
            made_by: &session.made_by,
            asked_by: &session.asked_by,
            joined: session.joined,
            unjoined_since: session.unjoined_since.as_deref(),
            orchestrated_by: session.orchestrated_by.as_deref(),
            wants: &session.wants,
            doing: &session.doing,
            mission: &session.mission,
            presence: Presence(&session.presence),
        }
    }
}

/// A session's presence, the same as another where the networks read
/// the same of both ([`networks::kept_presence`]).
struct Presence<'a>(&'a Arc<Value>);

impl PartialEq for Presence<'_> {
    fn eq(&self, other: &Self) -> bool {
        // The very presence says the same, with none of it read.
        Arc::ptr_eq(self.0, other.0)
            || networks::kept_presence(self.0) == networks::kept_presence(other.0)
    }
}

/// What each session the last model was made of makes for the
/// networks ([`OfSession`]), by its id, kept for the next: a node
/// holds each session shared, and one that says nothing new is the
/// very one it held, so what was made of it stands with none of it
/// read again. One is kept for each session the node holds, and
/// those of sessions no longer among them are let go at each ask.
#[derive(Default)]
pub(super) struct Leans(Mutex<Kept>);

/// What the sessions made, kept, and how many times it was asked
/// for.
#[derive(Default)]
struct Kept {
    /// How many times they were asked for.
    asks: u64,
    /// Each by its session's id.
    each: HashMap<String, Lean>,
}

/// What one session made for the networks.
struct Lean {
    /// The session it was read of, as the node held it then.
    of: Arc<Session>,
    /// How it stood then.
    standing: Option<&'static str>,
    /// What its lean record made: its cell, and what else the
    /// networks take of it.
    made: Arc<OfSession>,
    /// The ask it was last handed at.
    asked: u64,
}

impl Leans {
    /// What each of `sessions` makes for the networks in turn, each
    /// standing as `standing` says of it in the same turn, on the
    /// node running on `machine` ([`lean`]): the very one made
    /// before of a session that stands as it did and is the very
    /// one held then, or one the networks read the same of
    /// ([`reads_the_same`]), and one read and made now of any
    /// other.
    pub(super) fn of(
        &self,
        sessions: &[Arc<Session>],
        standing: &[Option<&'static str>],
        machine: &str,
    ) -> Vec<Arc<OfSession>> {
        let mut kept = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        kept.asks += 1;
        let Kept { asks, each } = &mut *kept;
        let read = (sessions.iter().zip(standing))
            .map(|(session, standing)| {
                if let Some(was) = each.get_mut(&session.id)
                    && was.standing == *standing
                    && (Arc::ptr_eq(&was.of, session) || reads_the_same(&was.of, session))
                {
                    was.of = Arc::clone(session);
                    was.asked = *asks;
                    return Arc::clone(&was.made);
                }
                let made = Arc::new(OfSession::of(&lean(session, machine, *standing)));
                let now = Lean {
                    of: Arc::clone(session),
                    standing: *standing,
                    made: Arc::clone(&made),
                    asked: *asks,
                };
                each.insert(session.id.clone(), now);
                made
            })
            .collect();
        each.retain(|_, was| was.asked == *asks);
        read
    }
}
