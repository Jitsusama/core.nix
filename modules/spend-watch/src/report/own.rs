//! What a session's day is made of, as figures: what the runs it
//! started cost, each kind and their sum, what is left as its own, and
//! what its last answer cost. `helpers` says the runs in words alone
//! ("councils $4.00"), which a reader can't take a session's own from
//! without working a figure out of words, and nothing said a turn's
//! cost by session.
//!
//! A run is its starter's once the harness records it, as its agents
//! end, and from then it is in its starter's today and in its runs
//! alike. One still going is in neither: its agents' spend stands
//! under their own ids meanwhile. So what is left as a session's own
//! is the sum of its pieces that are no run's, which no run not yet
//! recorded moves, and it is its today less its runs wherever its runs
//! are said.
//!
//! Unknown is never said as none nor as nought. Another machine's runs
//! are recorded on that machine alone and only its logs are brought,
//! so of its session no runs are said at all. A session the history
//! holds no answer of says no turn. And a session whose only log was
//! forgotten, its turns out of the hours until that log is read again
//! to its end, says its own as a floor.
//!
//! A piece says whether it is a run's (`Piece::run`), since its kind
//! can't: a session that is itself an agent, a swarm's, has its own
//! turns under `subagent:swarm`, which `helpers` words as a helper of
//! its own, where these figures say them as its own and no run.
//!
//! Known wrong: a run still going is in neither its starter's runs nor
//! its today, so both rise by the whole run at the pass after its
//! agents end, and the watch can't tell which session waits on one. A
//! session carried to another machine and gone on there keeps this
//! machine's name, so its runs are said and hold only those recorded
//! here. And a fork that waits on the log it was taken of is counted
//! for what it copied meanwhile, in its own as in its today.
//!
//! `contract/README.md` says each field to a reader, and
//! `contract/collection/sessions-today.json` holds what a pass writes
//! of five such sessions, which a case here holds it to.

use super::spans::Figure;
use super::tallies::its_session;
use crate::money::{dollars, maybe_about};
use crate::picture::Picture;
use crate::series::Piece;
use serde::Serialize;
use std::collections::{BTreeMap, HashMap};

/// What the runs a session started cost today, as far as the harness
/// has recorded them: their sum, and each kind's by its plural, as
/// `helpers` names it. Only kinds that spent are named, so a session
/// that started none says nought over no kinds.
#[derive(Debug, Clone, PartialEq, Default, Serialize)]
pub struct Runs {
    pub dollars: f64,
    pub estimated: bool,
    /// Empty under a cent.
    pub said: String,
    pub kinds: BTreeMap<String, Figure>,
}

/// What is left of a session's today as its own: its today less its
/// runs.
#[derive(Debug, Clone, PartialEq, Default, Serialize)]
pub struct Own {
    pub dollars: f64,
    pub estimated: bool,
    /// Whether only part of it is read, so it is this at the least: its
    /// session's turns are out of the hours until its forgotten log is
    /// read again to its end.
    pub floor: bool,
    /// Empty under a cent, and ending in `+` for a floor, as rent's
    /// figures do.
    pub said: String,
}

/// A session's last answer the history holds: its own log's last turn of
/// kind agent, no compaction and no side call.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Turn {
    /// When, as an RFC 3339 instant in UTC.
    pub at: String,
    /// What it cost at list, as its log priced it: no bill says a turn.
    pub list: f64,
    /// Empty under a cent.
    pub said: String,
}

/// The three figures of one session's day.
#[derive(Debug, Clone, PartialEq, Default)]
pub(super) struct Parts {
    /// None for a session of another machine, whose runs are read
    /// nowhere here.
    pub runs: Option<Runs>,
    pub own: Own,
    pub turn: Option<Turn>,
}

/// Each session's figures of today, by its whole id.
pub(super) fn parts_today(picture: &Picture) -> HashMap<&str, Parts> {
    let mut days: HashMap<&str, Day<'_>> = HashMap::new();
    for piece in picture.pieces_today() {
        let Some(session) = its_session(piece) else {
            continue;
        };
        let day = days.entry(session).or_default();
        day.far |= !piece.machine.is_empty();
        if piece.run {
            add(&mut day.runs, piece);
            add(day.kinds.entry(piece.kind.as_str()).or_default(), piece);
        } else {
            add(&mut day.own, piece);
        }
    }
    let mut said_of = HashMap::with_capacity(days.len());
    for (session, day) in days {
        let floor = picture.turns.short.contains(session);
        let (own, estimated) = day.own;
        let mut own_said = said(own, estimated);
        if floor && !own_said.is_empty() {
            own_said.push('+');
        }
        let parts = Parts {
            runs: (!day.far).then(|| day.runs()),
            own: Own {
                dollars: own,
                estimated,
                floor,
                said: own_said,
            },
            turn: picture.turns.last.get(session).map(|&(at, list)| Turn {
                at: crate::time::rfc3339(at),
                list,
                said: said(list, false),
            }),
        };
        said_of.insert(session, parts);
    }
    said_of
}

/// A sum of pieces, and whether any of it was estimated.
type Sum = (f64, bool);

/// What one session's pieces of today come to.
#[derive(Default)]
struct Day<'a> {
    /// Its pieces that are no run's.
    own: Sum,
    /// Its runs', in all and by the kind each piece says.
    runs: Sum,
    kinds: BTreeMap<&'a str, Sum>,
    /// Whether it ran on another machine.
    far: bool,
}

impl Day<'_> {
    /// Its runs as they are served: only the kinds that spent.
    fn runs(&self) -> Runs {
        let kinds = self.kinds.iter().filter(|(_, (spent, _))| *spent > 0.0);
        Runs {
            dollars: self.runs.0,
            estimated: self.runs.1,
            said: said(self.runs.0, self.runs.1),
            kinds: kinds
                .map(|(kind, spent)| (plural(kind), Figure::of(Some(spent))))
                .collect(),
        }
    }
}

/// `piece` added to `sum`, as every sum of pieces counts one.
fn add(sum: &mut Sum, piece: &Piece) {
    sum.0 += piece.dollars;
    sum.1 |= piece.source.estimated() && piece.dollars > 0.005;
}

/// An amount as the watch's figures say one: nothing under a cent.
fn said(amount: f64, estimated: bool) -> String {
    if amount < 0.005 {
        return String::new();
    }
    maybe_about(dollars(amount), estimated)
}

/// The plural a run's kind is named by, as `helpers` says it:
/// `councils` for a piece of kind `subagent:council`.
fn plural(kind: &str) -> String {
    format!("{}s", kind.strip_prefix("subagent:").unwrap_or(kind))
}
