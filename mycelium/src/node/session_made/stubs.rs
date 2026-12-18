//! The rows a node lists of the stubs it was told
//! ([`crate::link::stubs`]): a session of a machine this node links
//! only through another's node asks its person, or shows them a
//! look, and the desks of this machine read the sessions this node
//! lists, so one held here as a stub alone was on none of them.
//!
//! A stub is no session to anything that judges
//! ([`crate::mesh::session`] reads it as none, since it says no
//! `at`): nothing here holds it, joins it, carries it, counts it as
//! at work or ends it, and that stands. A row is what the lists are
//! given beside the sessions judged, of a stub that says a want or
//! a look and of no other: a session of the machine the stub names,
//! under the first of its names that is an address or else its id,
//! standing as the stub says, with its title, the want read as any
//! presence's is where it offers an answer to pick ([`picked`]),
//! and the stub's own words as its presence, so a
//! reader of a session's looks finds the stub's. Where the stub
//! says what joins its session, the row says that hold and the
//! words that open it from here ([`super::opened`]). It says
//! nothing else, each other word a session's row may say left
//! unsaid.
//!
//! Its time is the want's own `since`, when its session began to
//! ask, or where it asks nothing the newest time a look of it says:
//! never when the stub came, which would move the ask each time its
//! stub was told again. One that says neither as an instant makes no
//! row. Nor does one a link didn't tell, or one naming this machine:
//! a session here would write neither of itself, and a node that
//! lends machines names only those.

use std::sync::Arc;

use serde::Deserialize;
use serde_json::Value;

use super::super::{KeptSession, KeptSessions, millis_read};
use super::opened;
use crate::link::stubs::RELAYED_FROM;
use crate::record::{Session, State, Want};
use crate::store::Presence;

/// Whether this node gives its desks anything of a stub: its row
/// in a listing, word to the watches that one came or went, and
/// the row a pick is passed on for. Off in the node as built, and
/// on in its own cases. A row is to reach the person only beside
/// a desk that gives its choices back and a node that keeps the
/// row listed once its ask is answered, and neither is on main
/// yet: the head that brings the last of them takes this out, and
/// what that switches on is what the cases here hold.
const LISTED: bool = cfg!(test);

/// The word a stub says what its session asks its person in.
const WANTS: &str = "wants";

/// The word a stub lists the looks its session shows its person in.
const LOOKS: &str = "looks";

/// Whether `body` is a stub that says a want or a look, read no
/// further: all a pass over every presence asks of most.
fn bears(body: &Value) -> bool {
    body.get(RELAYED_FROM).is_some() && (body.get(WANTS).is_some() || body.get(LOOKS).is_some())
}

/// The newest time a look `body` lists says, of those that are
/// instants.
fn looked(body: &Value) -> Option<&str> {
    let looks = body.get(LOOKS)?.as_array()?;
    let said = looks.iter().filter_map(|look| look.get("at")?.as_str());
    let newest = said
        .filter_map(|at| Some((millis_read(at)?, at)))
        .max_by_key(|(millis, _)| *millis);
    newest.map(|(_, at)| at)
}

/// Whether `want` offers its person an answer to pick: the one
/// answer this node passes on to a session it holds as a stub,
/// through the node that told it. What they would say in their own
/// words stays on the machine they type it on, so an ask that
/// offers nothing to pick is one nothing here answers, and its row
/// says none.
fn picked(want: &Want) -> bool {
    (want.ask.as_ref()).is_some_and(|ask| !ask.choices.is_empty())
}

/// What says the words that open a session from a terminal here:
/// given the machine whose node told its stub, and the machine
/// and the hold the stub names ([`opened::words`]).
pub(super) type Opens<'node> = &'node dyn Fn(&str, (&str, &str)) -> Option<Vec<String>>;

/// The row of `presence` on the node of the machine `here`, where
/// it is a stub a link told that says a want or a look, opened by
/// the words `opens` says where it says what joins its session.
fn row(presence: &Presence, here: &str, opens: Opens<'_>) -> Option<Session> {
    let teller = presence.elsewhere.as_deref()?;
    let body = &*presence.body;
    let said = |word: &str| body.get(word).and_then(Value::as_str);
    let machine = said(RELAYED_FROM).filter(|on| *on != here)?;
    let wants = (body.get(WANTS))
        .and_then(|want| Want::deserialize(want).ok())
        .filter(|want| millis_read(&want.since).is_some() && picked(want));
    let at = match &wants {
        Some(want) => want.since.clone(),
        None => looked(body)?.to_owned(),
    };
    let names = body.get("addresses").and_then(Value::as_array);
    let mut names = names.into_iter().flatten().filter_map(Value::as_str);
    let id = presence.session.as_str();
    let by_id = (!crate::networks::woven::fed_by(id)).then_some(id);
    let address = names.find(|name| crate::forage::is_address(name));
    let state = match said("state") {
        _ if presence.unreachable_since.is_some() => State::Unreachable,
        _ if !presence.lives => State::Ended,
        Some("parked") => State::Ended,
        Some("busy") => State::Busy,
        _ => State::Idle,
    };
    let held = opened::held(body);
    Some(Session {
        id: id.to_owned(),
        address: address.or(by_id)?.to_owned(),
        machine: machine.to_owned(),
        title: said("title").map(str::to_owned),
        working_on: None,
        groups: Vec::new(),
        state,
        step: None,
        since: None,
        orchestrated_by: None,
        quest: None,
        wants,
        landings: Vec::new(),
        doing: None,
        mission: None,
        events: Vec::new(),
        window: None,
        held: held.map(str::to_owned),
        joined: None,
        unjoined_since: None,
        uses: None,
        started_by: None,
        owner: None,
        starter_quest: None,
        made_by: None,
        asked_by: None,
        returning: None,
        held_before: Vec::new(),
        attach: held.and_then(|held| opens(teller, (machine, held))),
        host: None,
        conversation: None,
        twice: Vec::new(),
        at,
        presence: Arc::clone(&presence.body),
    })
}

/// The presence `kept` was made of, kept as the session `id`.
fn presence_of(id: &str, kept: &KeptSession) -> Presence {
    Presence {
        session: id.to_owned(),
        body: Arc::clone(&kept.body),
        elsewhere: kept.elsewhere.clone(),
        lives: kept.lives,
        unreachable_since: kept.unreachable_since,
    }
}

/// The rows of the stubs `last`, the last judgement, read, on the
/// node of the machine `here`, in the order of their ids: what it
/// kept of each presence is all a row is made of, so none is read
/// again for them, with the words `opens` says open each.
pub(in crate::node) fn rows(
    last: &KeptSessions,
    here: &str,
    opens: Opens<'_>,
) -> Vec<Arc<Session>> {
    if !LISTED {
        return Vec::new();
    }
    let stubs = (last.by_presence.iter()).filter(|(_, kept)| bears(&kept.body));
    let mut rows: Vec<_> = stubs
        .filter_map(|(id, kept)| row(&presence_of(id, kept), here, opens))
        .map(Arc::new)
        .collect();
    rows.sort_unstable_by(|one, other| one.id.cmp(&other.id));
    rows
}

/// The row that goes by `address` among the stubs `last` read, on
/// the node of the machine `here`, with the machine whose node
/// told its stub: the one a pick made of that row is passed on
/// through ([`super::passed`]). It says no words that open it.
pub(super) fn told(last: &KeptSessions, here: &str, address: &str) -> Option<(String, Session)> {
    if !LISTED {
        return None;
    }
    let stubs = (last.by_presence.iter()).filter(|(_, kept)| bears(&kept.body));
    let mut told = stubs.filter_map(|(id, kept)| {
        let row = row(&presence_of(id, kept), here, &|_, _| None)?;
        Some((kept.elsewhere.clone()?, row))
    });
    told.find(|(_, row)| row.address.eq_ignore_ascii_case(address))
}

/// Whether the stubs that say a want or a look among `presences`
/// are other than those `last`, the judgement before, read, or
/// stand otherwise: what tells the watches of the sessions that a
/// row came, went or moved, where no session judged did.
/// A body its store shares anew though it says what it said, as
/// one read from its file again is, stands as it stood.
pub(in crate::node) fn moved(presences: &[Presence], last: &KeptSessions) -> bool {
    if !LISTED {
        return false;
    }
    let stands = |one: &&Presence| {
        last.by_presence.get(&one.session).is_some_and(|kept| {
            (kept.lives, kept.unreachable_since) == (one.lives, one.unreachable_since)
                && kept.elsewhere == one.elsewhere
                && (Arc::ptr_eq(&kept.body, &one.body) || kept.body == one.body)
        })
    };
    let now = presences.iter().filter(|one| bears(&one.body));
    let (now, stood) = (now.clone().count(), now.filter(stands).count());
    let was = (last.by_presence.values()).filter(|kept| bears(&kept.body));
    now != stood || now != was.count()
}
