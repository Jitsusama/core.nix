//! The node's own look at the fences its sessions show, and what it
//! keeps of each session between looks.
//!
//! The node looks as its sessions' presences move, and on a machine
//! of many sessions some presence moves all the time. A look proved
//! every session's owner by the name of each file that process
//! holds open, and walked the processes below each owner for the
//! agent fence's bubblewrap: sixteen sessions on one machine, three
//! times in two seconds, most of which had said nothing since the
//! look before. Two things a look finds stand until something says
//! otherwise, and are kept ([`Looked`]):
//!
//! - That a process holds a session's log open. Pi holds its log
//!   for as long as it owns the session, so a process proved to is
//!   not asked again what it holds while its claim names it. Every
//!   look still asks the kernel whether that process stands as it
//!   started and its host whether it lists the session, so what is
//!   kept of a process is never read of a later one.
//! - The fence a session at rest shows. A bubblewrap runs below a
//!   session while a command of its own runs, and a session that
//!   says it rests, in a state a pi writes while it is in no run,
//!   and has said nothing since it was looked at has had nothing
//!   asked of it. It is answered as it was looked at, in the look's
//!   answer still, since one left out is told nothing of. The
//!   first look after any word of its presence moved looks at it
//!   anew, as does every look at a session that doesn't say it
//!   rests, and one whose last look couldn't tell.
//!
//! What a look at a session at rest can then miss is a command its
//! pi starts while its presence says it rests and stays as it was,
//! until that presence next moves. What the node keeps of a session's
//! fence is the strictest it was ever seen in, which no later look
//! lowers.
//!
//! Only the node's own look keeps any of this. An ask proves what
//! it judges by a look of its own ([`super::proved`],
//! [`super::shown_fence`]), and reads nothing kept here.

use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::Path;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Instant;

use serde_json::Value;

use super::{Began, Beside, Claim, Processes, Tree, holds_log, proved_by, told_fence};
use crate::declared::Kind;

/// What each session says now, by the id its presence names.
type Said<'a> = HashMap<&'a str, &'a Arc<Value>>;

/// A process proved to hold a session's log: its id, when it
/// started, and the session.
type Holder = (i32, u64, String);

/// What the node's own look keeps between looks.
#[derive(Debug, Default)]
pub struct Looked(Mutex<Kept>);

#[derive(Debug, Default)]
struct Kept {
    /// Each session the last look told a fence of: what its presence
    /// said then, and the fence.
    sessions: HashMap<String, (Arc<Value>, Kind)>,
    /// Each process proved to hold a session's log open.
    holders: HashSet<Holder>,
}

impl Looked {
    fn kept(&self) -> MutexGuard<'_, Kept> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The fence `session` was last looked at in, where that look
    /// stands: its presence says it rests, and says what it said
    /// then, word for word.
    fn rests(&self, session: &str, said: &Said<'_>) -> Option<Kind> {
        let says = said.get(session)?;
        let kept = self.kept();
        let (was, shown) = kept.sessions.get(session)?;
        let unmoved = Arc::ptr_eq(was, says) || was == *says;
        (unmoved && says_it_rests(says)).then_some(*shown)
    }

    /// Keeps what one look found: the sessions `rested` as they were
    /// kept, each of `looked` as it was looked at, and the `holders`
    /// proved; and lets go what no claim of `claims` names.
    fn keep(&self, claims: &[Claim], said: &Said<'_>, found: Found) {
        let mut kept = self.kept();
        (kept.sessions).retain(|session, _| found.rested.contains(session));
        for (session, shown) in found.looked {
            if let Some(says) = said.get(session.as_str()) {
                kept.sessions.insert(session, (Arc::clone(says), shown));
            }
        }
        kept.holders.extend(found.holders);
        kept.holders.retain(|(pid, ticks, session)| {
            let names = |claim: &Claim| {
                claim.pid == Some(*pid)
                    && claim.start_ticks == Some(*ticks)
                    && claim.session == *session
            };
            claims.iter().any(names)
        });
    }
}

/// What one look found that is kept for the next.
#[derive(Default)]
struct Found {
    /// The sessions answered as they were kept.
    rested: HashSet<String>,
    /// Each session looked at that a fence was told of.
    looked: Vec<(String, Kind)>,
    /// Each process newly proved to hold a session's log.
    holders: Vec<Holder>,
}

/// The states a pi writes into its presence while it is in no run:
/// `listening` between runs, `waiting` between runs with something
/// standing for its person, and `paused` once its person or a cell
/// paused it. These are a presence's words. `idle` is none of them:
/// it is what this node calls a session made of such a presence
/// ([`crate::record::State::Idle`]), and no pi writes it.
const RESTS: [&str; 3] = ["listening", "waiting", "paused"];

/// Whether the presence `says` its session rests: a state of
/// [`RESTS`], and not in the middle of a run, which `busy` says of
/// one paused there. One that says no state, or one this look
/// doesn't know, is not taken to: it is looked at anew at every
/// look, which costs a walk below it and misses nothing.
fn says_it_rests(says: &Value) -> bool {
    let state = says.get("state").and_then(Value::as_str);
    let busy = says.get("busy").and_then(Value::as_bool);
    state.is_some_and(|state| RESTS.contains(&state)) && busy != Some(true)
}

/// The fence each session of `standing` shows it runs in, each presence
/// by the id it is filed under and what it says, as [`super::shown_fence`]
/// tells it, for every session whose owner is proved and holds no other,
/// read below each owner alone. None where who owns
/// what can't be told. A bubblewrap below a pi host whose record names
/// another session isn't weighed here: what this look finds is kept as
/// the strictest each session was seen in, for good, and a sibling's
/// bubblewrap outliving its session, or running before it is proved,
/// would keep a session read fenced that isn't. A carry's own look
/// weighs it ([`super::shown_fence`]). Below a host whose record names this
/// session alone it is weighed, since no sibling can explain it, so a
/// record forged for a pi that hosts nothing is kept fenced.
///
/// This is the node's own look, made as its sessions' presences move,
/// many times a minute. What the look before found is kept in `began`
/// ([`Looked`]), so a process proved to hold its session's log is not
/// asked again what it holds, and a session at rest that says what it
/// said is answered as it was looked at. Each environment is read once
/// for each process, processes are looked through only below each owner
/// ([`Tree::of`]), and the line above an owner is read once for all
/// the sessions it holds. Below a pi host that holds several sessions
/// a pi is held to the loosest of them that could have started it,
/// never a sibling's strictest, for the same cause
/// ([`Beside::held_below`]); and a mark that can't be read leaves a
/// session out rather than strict, as does a look below it that
/// couldn't tell where no fence shows otherwise.
pub fn shown_since<'a>(
    standing: impl IntoIterator<Item = (&'a str, &'a Arc<Value>)>,
    processes: &Processes,
    hosts: &Path,
    logs: &Path,
    began: &Began,
) -> BTreeMap<String, Kind> {
    let (mut claims, mut said) = (Vec::new(), Said::new());
    for (filed, says) in standing {
        let Some(claim) = Claim::of(filed, says) else {
            continue;
        };
        if let Some(session) = says.get("session").and_then(Value::as_str) {
            said.insert(session, says);
        }
        claims.push(claim);
    }
    look(&claims, processes, hosts, logs, began, Some(&said))
}

/// The fence each session of `claims` shows, as [`shown_since`] tells
/// it of a look that keeps nothing of a session between looks and
/// looks at every one: what the tests of one look's reading ask.
#[cfg(test)]
pub fn shown_fences(
    claims: &[Claim],
    processes: &Processes,
    hosts: &Path,
    logs: &Path,
    began: &Began,
) -> BTreeMap<String, Kind> {
    look(claims, processes, hosts, logs, began, None)
}

/// One look, as [`shown_since`] tells it; where `said` is given, as
/// the node's own gives it, one that reads and keeps what `began`
/// holds of the look before.
fn look(
    claims: &[Claim],
    processes: &Processes,
    hosts: &Path,
    logs: &Path,
    began: &Began,
    said: Option<&Said<'_>>,
) -> BTreeMap<String, Kind> {
    began.keep_only(claims, Instant::now());
    let Processes::Folder(procs) = processes.kernel() else {
        return BTreeMap::new();
    };
    let looked = &began.2;
    let mut found = Found::default();
    let proved_before = said.map(|_| looked.kept().holders.clone());
    let holds = |procs: &Path, pid: i32, logs: &Path, claim: &Claim| {
        let holder = (claim.start_ticks).map(|ticks| (pid, ticks, claim.session.clone()));
        let before = proved_before.as_ref().zip(holder.as_ref());
        if before.is_some_and(|(proved, holder)| proved.contains(holder)) {
            return true;
        }
        let holds = holds_log(procs, pid, logs, &claim.session);
        found.holders.extend(holder.filter(|_| holds));
        holds
    };
    let Ok(owners) = proved_by(claims, processes, hosts, logs, holds) else {
        return BTreeMap::new();
    };
    let tree = Tree::of(procs);
    let beside = Beside {
        tree: &tree,
        owners: &owners,
        claims,
        weighs_bubblewrap: false,
        began,
        lines: RefCell::default(),
    };
    let mut shown = BTreeMap::new();
    for (session, pid) in &owners {
        let fence = match said.and_then(|said| looked.rests(session, said)) {
            Some(kept) => {
                found.rested.insert(session.clone());
                kept
            }
            None => match told_fence(procs, hosts, &beside, session, *pid) {
                Ok(told) => {
                    found.looked.push((session.clone(), told));
                    told
                }
                Err(_) => continue,
            },
        };
        shown.insert(session.clone(), fence);
    }
    if let Some(said) = said {
        looked.keep(claims, said, found);
    }
    shown
}
