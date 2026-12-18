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
//!
//! A row that was listed stays listed, wanting nothing, for as long
//! as its stub is told and lives ([`Listed`]): a desk that keeps an
//! ask it read of a row tells an ask its session asks no more, as
//! one the person answered in the session's own window, from one
//! whose session is told of no more, only where the listing names
//! the session still. Such a row keeps the time it last said. The
//! node holds which rows it listed in its memory alone, so one that
//! restarts lists again only the stubs that say a want or a look.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};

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

/// The stubs this node listed a row of that are told still, each
/// with the time its row last said: what keeps a row listed once
/// its stub says no want and no look. Made anew at each judgement
/// ([`moved`]), of the stubs that judgement read alone, so it is
/// bounded as they are.
#[derive(Debug, Default)]
pub(in crate::node) struct Listed(Mutex<HashMap<String, String>>);

impl Listed {
    fn kept(&self) -> std::sync::MutexGuard<'_, HashMap<String, String>> {
        // Each change is whole under the lock, whatever a thread
        // that held it did after.
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// The row of `presence` on the node of the machine `here`, where
/// it is a stub a link told that says a want or a look, opened by
/// the words `opens` says where it says what joins its session; or,
/// where it says neither as an instant, a row wanting nothing that
/// says the time `stayed`, where one is given: the time its row
/// last said.
fn row(presence: &Presence, here: &str, opens: Opens<'_>, stayed: Option<&str>) -> Option<Session> {
    let teller = presence.elsewhere.as_deref()?;
    let body = &*presence.body;
    let said = |word: &str| body.get(word).and_then(Value::as_str);
    let machine = said(RELAYED_FROM).filter(|on| *on != here)?;
    let wants = (body.get(WANTS))
        .and_then(|want| Want::deserialize(want).ok())
        .filter(|want| millis_read(&want.since).is_some() && picked(want));
    let at = match &wants {
        Some(want) => want.since.clone(),
        None => looked(body).or(stayed)?.to_owned(),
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

/// The time the row of the stub `body`, kept as the session `id`,
/// last said, where `listed` holds one and the stub `lives`: what
/// its row stays listed by.
fn stayed<'kept>(
    listed: &'kept HashMap<String, String>,
    (id, body): (&str, &Value),
    lives: bool,
) -> Option<&'kept str> {
    let told = lives && body.get(RELAYED_FROM).is_some();
    listed.get(id).filter(|_| told).map(String::as_str)
}

/// The rows of the stubs `last`, the last judgement, read, on the
/// node of the machine `here`, in the order of their ids: what it
/// kept of each presence is all a row is made of, so none is read
/// again for them, with the words `opens` says open each. A stub
/// `listed` holds, which says no want and no look now, is listed
/// still, wanting nothing.
pub(in crate::node) fn rows(
    last: &KeptSessions,
    here: &str,
    opens: Opens<'_>,
    listed: &Listed,
) -> Vec<Arc<Session>> {
    if !LISTED {
        return Vec::new();
    }
    let listed = listed.kept();
    let mut rows: Vec<_> = (last.by_presence.iter())
        .filter_map(|(id, kept)| {
            let stayed = stayed(&listed, (id, &kept.body), kept.lives);
            let shown = stayed.is_some() || bears(&kept.body);
            shown.then(|| row(&presence_of(id, kept), here, opens, stayed))?
        })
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
        let row = row(&presence_of(id, kept), here, &|_, _| None, None)?;
        Some((kept.elsewhere.clone()?, row))
    });
    told.find(|(_, row)| row.address.eq_ignore_ascii_case(address))
}

/// Whether the stubs a row is listed of among `presences`, on the
/// node of the machine `here`, are other than those `listed` holds,
/// or stand otherwise than `last`, the judgement before, read
/// them: what tells the watches of the sessions that a row came,
/// went or moved, where no session judged did. A body its store
/// shares anew though it says what it said, as one read from its
/// file again is, stands as it stood. And `listed` is made anew of
/// them: each stub that makes a row now, and each it held that is
/// told and lives still, with the time its row says.
pub(in crate::node) fn moved(
    presences: &[Presence],
    last: &KeptSessions,
    here: &str,
    listed: &Listed,
) -> bool {
    if !LISTED {
        return false;
    }
    let stands = |one: &Presence| {
        last.by_presence.get(&one.session).is_some_and(|kept| {
            (kept.lives, kept.unreachable_since) == (one.lives, one.unreachable_since)
                && kept.elsewhere == one.elsewhere
                && (Arc::ptr_eq(&kept.body, &one.body) || kept.body == one.body)
        })
    };
    let mut was = listed.kept();
    let mut now = HashMap::new();
    let mut moved = false;
    for one in presences {
        let stayed = stayed(&was, (&one.session, &one.body), one.lives);
        if stayed.is_none() && !bears(&one.body) {
            continue;
        }
        let Some(row) = row(one, here, &|_, _| None, stayed) else {
            continue;
        };
        let said = was.get(&one.session).map(String::as_str);
        moved |= said != Some(row.at.as_str()) || !stands(one);
        now.insert(one.session.clone(), row.at);
    }
    moved |= now.len() != was.len();
    *was = now;
    moved
}
