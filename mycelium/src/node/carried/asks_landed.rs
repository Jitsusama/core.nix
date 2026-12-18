//! The scratch a carry left on another machine, asked taken by this
//! node once the session that carry brought here says it was laid
//! whole.
//!
//! A carried session leaves its scratch on the machine it left, and
//! that machine is never told that what it sent was laid where the
//! session landed, so the scratch stays there until its hypha ends.
//! This machine knows: the harness writes the session's arrival
//! file here, which says `whole` once all it was sent is in place.
//! So at each minute's look this node reads that file of each
//! arrival it holds, and asks the node of the machine the session
//! left, over their link, to take the scratch
//! ([`crate::link::Asks::settle_landed`]), handing the file. It asks
//! by itself: no session and no client asks it. With the file it
//! hands what it counted laid of that scratch outside every fence,
//! where it counted any ([`super::counts_laid`]): the file is the
//! session's word, and the count is this node's.
//!
//! It asks only of an arrival its own book says the machine left
//! relayed here with the carry kept, as a carried session's regrow
//! is read ([`super::super::worker`]), so the machine asked is the
//! one this node itself heard the session came from. The file is a
//! session's words, so it goes only past the judge of what a carry
//! takes off a person's machines ([`Shared::carry_takes_nothing_unshown`]).
//!
//! What it keeps of having asked is in memory alone, and goes with
//! this run of the node: for each session, which writing of the
//! file it handed, over which link, how many asks it made and when
//! the next is due. An arrival is asked of once as its file turns
//! whole, again at each new writing of it, and once more as another
//! link reaches the machine left. An ask that took no scratch is
//! made again a minute on, then at twice the wait each time, an
//! hour at the most, and sixteen times in all; one refused because
//! that machine's node, its end or the link here is from before the
//! ask waits for another link alone.

use std::collections::HashMap;
use std::io::Read;
use std::path::Path;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use rustix::fs::{Mode, OFlags};
use serde_json::{Map, Value};
use tokio::time::Instant;

use super::super::Shared;
use crate::carry::shown;
use crate::link::starts::Asks;
use crate::store::Store;
use crate::wire::{Response, SettleLanded, Settled};

/// How long after an ask that took no scratch the next is made, the
/// first time: a harness's first run on a machine lists what it
/// would take and takes it at the next.
const ASKED_AGAIN_FIRST: Duration = Duration::from_secs(60);

/// The longest wait between two asks of one arrival, which the
/// doubled wait stops at.
const ASKED_AGAIN_AFTER: Duration = Duration::from_secs(60 * 60);

/// The most asks made of one writing of an arrival's file in one run
/// of the node: a scratch not taken by then stays until its hypha
/// ends.
const ASKS_MOST: u32 = 16;

/// The most characters of a refusal the log says.
const WHY_MOST: usize = 480;

/// What this node keeps, in memory alone, of the scratch it asked
/// taken for each arrival it holds.
#[derive(Default)]
pub(in crate::node) struct Landings {
    /// Each session's asking, by its id.
    asked: Mutex<HashMap<String, Asking>>,
    /// Whether a pass over the arrivals held runs now, so a look
    /// begins none beside it and one machine is asked one ask at a
    /// time.
    passing: Mutex<Passing>,
    /// What it counted laid for each arrival it holds.
    pub(super) counts: super::counts_laid::Counts,
}

/// Whether a pass over the arrivals held runs.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum Passing {
    /// None does.
    #[default]
    None,
    /// One does.
    One,
    /// One does, and a look came meanwhile, so another follows it:
    /// what that look would have found due is asked of yet.
    OneAndAnother,
}

/// What is kept of the asks made for one session.
struct Asking {
    /// Which writing of its arrival file was handed, by its hash.
    arrival: blake3::Hash,
    /// The link the last ask went over, by its number.
    link: u64,
    /// How many asks were made of that writing.
    asks: u32,
    /// What the next ask waits for.
    next: Next,
}

/// What the next ask of an arrival waits for.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Next {
    /// Nothing: the scratch was taken, or every ask is spent.
    Never,
    /// Another link to the machine left.
    AnotherLink,
    /// That time, or another link sooner.
    At(Instant),
}

/// An arrival whose scratch left is due an ask.
struct Due {
    /// The session that arrived.
    session: String,
    /// The hypha it works on.
    quest: String,
    /// The machine it left.
    from: String,
    /// Its arrival file, read.
    arrival: Map<String, Value>,
    /// That file's hash, as it was read.
    hash: blake3::Hash,
    /// The link that reaches the machine left now.
    link: u64,
}

/// The task that makes the passes, which says none runs where it
/// goes before its last pass ended.
struct Passes {
    /// Whose passes it makes.
    of: Arc<Landings>,
    /// Whether its last pass ended, and said so itself.
    ended: bool,
}

impl Drop for Passes {
    fn drop(&mut self) {
        if !self.ended {
            *self.of.passing() = Passing::None;
        }
    }
}

impl Landings {
    /// Whether a pass runs, held to read and to change.
    fn passing(&self) -> std::sync::MutexGuard<'_, Passing> {
        self.passing.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Whether a look is to begin the passes: not while one runs,
    /// which is followed by another instead.
    fn begins(&self) -> bool {
        let mut passing = self.passing();
        let begins = *passing == Passing::None;
        *passing = if begins {
            Passing::One
        } else {
            Passing::OneAndAnother
        };
        begins
    }

    /// Whether another pass follows the one that just ended.
    fn follows(&self) -> bool {
        let mut passing = self.passing();
        let follows = *passing == Passing::OneAndAnother;
        *passing = if follows { Passing::One } else { Passing::None };
        follows
    }

    /// Whether the arrival of `session`, its file hashing to
    /// `arrival` and its machine left reached by `link`, is due an
    /// ask at `now`.
    fn due(&self, session: &str, arrival: blake3::Hash, link: u64, now: Instant) -> bool {
        let asked = self.asked.lock().unwrap_or_else(PoisonError::into_inner);
        let Some(asking) = asked.get(session) else {
            return true;
        };
        if asking.arrival != arrival {
            return true;
        }
        match asking.next {
            Next::Never => false,
            _ if asking.asks >= ASKS_MOST => false,
            _ if asking.link != link => true,
            Next::AnotherLink => false,
            Next::At(at) => at <= now,
        }
    }

    /// Keeps that `due` was asked, and what its next ask waits for:
    /// nothing where the asking `ended`, its scratch taken or its
    /// file one that may not be handed, another link where the
    /// refusal says something is `from_before` the ask, and else a
    /// wait doubled at each ask of that writing. Answers how many
    /// asks that writing has had, and whether another may follow.
    fn keep(&self, due: &Due, ended: bool, from_before: bool) -> (u32, bool) {
        let mut asked = self.asked.lock().unwrap_or_else(PoisonError::into_inner);
        let asks = match asked.get(&due.session) {
            Some(asking) if asking.arrival == due.hash => asking.asks + 1,
            _ => 1,
        };
        let next = if ended || asks >= ASKS_MOST {
            Next::Never
        } else if from_before {
            Next::AnotherLink
        } else {
            let doubled = ASKED_AGAIN_FIRST.saturating_mul(1 << (asks - 1).min(16));
            Next::At(Instant::now() + doubled.min(ASKED_AGAIN_AFTER))
        };
        let asking = Asking {
            arrival: due.hash,
            link: due.link,
            asks,
            next,
        };
        asked.insert(due.session.clone(), asking);
        (asks, next != Next::Never)
    }

    /// Lets go of what is kept of each session but `held`, those
    /// whose arrival this node holds now.
    fn keep_only(&self, held: &[&str]) {
        let mut asked = self.asked.lock().unwrap_or_else(PoisonError::into_inner);
        asked.retain(|session, _| held.contains(&session.as_str()));
        self.counts.keep_only(held);
    }
}

/// The arrival file of `session` in the scratch of `quest` under
/// `scratch`, as the harness writes it, where it is one to hand: a
/// plain file reached through no link, of no more than an ask hands
/// ([`SettleLanded::ARRIVAL_MOST`]), that reads as an object saying
/// `whole`. With it, the hash of what was read. Each folder on the
/// way is opened from the one before and never through a link, so a
/// session, which writes its own scratch, points this at no other
/// file the node's account reads.
fn whole_arrival(
    scratch: &Path,
    quest: &str,
    session: &str,
) -> Option<(Map<String, Value>, blake3::Hash)> {
    let plain = |name: &str| Path::new(name).file_name() == Some(name.as_ref());
    if !plain(quest) || !plain(session) {
        return None;
    }
    let folder = OFlags::RDONLY | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC;
    let mut within = rustix::fs::open(scratch, folder - OFlags::NOFOLLOW, Mode::empty()).ok()?;
    for name in [quest, "handover", "outbox"] {
        within = rustix::fs::openat(&within, name, folder, Mode::empty()).ok()?;
    }
    let file = OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::CLOEXEC;
    let named = format!("{session}.arrival.json");
    let opened = rustix::fs::openat(&within, named, file, Mode::empty()).ok()?;
    let opened = std::fs::File::from(opened);
    if !opened.metadata().ok()?.is_file() {
        return None;
    }
    let most = u64::try_from(SettleLanded::ARRIVAL_MOST).ok()?;
    let mut read = Vec::new();
    opened.take(most + 1).read_to_end(&mut read).ok()?;
    if read.len() > SettleLanded::ARRIVAL_MOST {
        return None;
    }
    let Ok(Value::Object(arrival)) = serde_json::from_slice(&read) else {
        return None;
    };
    let whole = arrival.get("whole") == Some(&Value::Bool(true));
    (whole && SettleLanded::arrival_within(&arrival)).then(|| (arrival, blake3::hash(&read)))
}

/// `why` as the log says it: no control character as itself, cut to
/// [`WHY_MOST`] characters.
fn said(why: &str) -> String {
    shown(why).chars().take(WHY_MOST).collect()
}

impl<S: Store> Shared<S> {
    /// What a minute's look does of carries and of the sessions a
    /// boot ended: it settles each carry that is due
    /// ([`Self::settle_due`]), begins again a few of the sessions
    /// the boot before this one ended ([`Self::begin_kept_again`]),
    /// and asks taken the scratch each arrival held here left
    /// ([`Self::ask_scratch_left`]). Only this look begins any,
    /// never the settling a moved session brings
    /// ([`Self::settle_moved`]), so the number begun a look is a
    /// number a minute.
    pub(in crate::node) fn settle_carries(&self) {
        self.settle_due();
        self.begin_kept_again();
        self.ask_scratch_left();
    }

    /// Begins a pass over the arrivals this node holds, asking the
    /// machine each session left to take the scratch its carry left
    /// there, where its arrival file says it was laid whole and an
    /// ask is due. It begins none while one runs, which another
    /// then follows, and none outside the node's own loop, and
    /// waits on nothing: the asks are made apart, one at a time, in
    /// the order of their sessions' ids.
    fn ask_scratch_left(&self) {
        let Ok(apart) = tokio::runtime::Handle::try_current() else {
            return;
        };
        if !self.landings.begins() {
            return;
        }
        let mut passes = Passes {
            of: Arc::clone(&self.landings),
            ended: false,
        };
        let shared = self.clone();
        apart.spawn(async move {
            while !passes.ended {
                let reads = shared.clone();
                let due = tokio::task::spawn_blocking(move || reads.scratch_left_due());
                for due in due.await.unwrap_or_default() {
                    shared.ask_scratch_taken(due).await;
                }
                passes.ended = !passes.of.follows();
            }
        });
    }

    /// Each arrival this node holds whose scratch left is due an
    /// ask: its hold's command is a session's arrival from another
    /// machine, this node's book says that machine relayed it here
    /// with the carry kept, a link reaches that machine now, and the
    /// session's arrival file reads whole ([`whole_arrival`]).
    fn scratch_left_due(&self) -> Vec<Due> {
        let Some(scratch) = self.scratch.as_deref() else {
            return Vec::new();
        };
        let reached: HashMap<String, u64> = self.asks.reached_by().into_iter().collect();
        let now = Instant::now();
        let holds = crate::hold::kept::held(&self.held);
        let mut arrivals: Vec<_> = (holds.iter())
            .filter_map(|held| Some((held, crate::carry::arrives(&held.command)?)))
            .filter(|(_, arrives)| *arrives.from != self.machine)
            .collect();
        arrivals.sort_unstable_by_key(|(_, arrives)| arrives.session);
        let sessions: Vec<&str> = arrivals.iter().map(|(_, one)| one.session).collect();
        self.landings.keep_only(&sessions);
        let mut due = Vec::new();
        for (held, arrives) in arrivals {
            let Some(link) = reached.get(arrives.from).copied() else {
                continue;
            };
            let relayed = (self.starts.started(&held.id, &self.machine)).is_some_and(|line| {
                line.relayed_from.as_deref() == Some(arrives.from) && line.arrival.said()
            });
            if !relayed {
                continue;
            }
            let Some((arrival, hash)) = whole_arrival(scratch, arrives.quest, arrives.session)
            else {
                continue;
            };
            if self.landings.due(arrives.session, hash, link, now) {
                due.push(Due {
                    session: arrives.session.to_owned(),
                    quest: arrives.quest.to_owned(),
                    from: arrives.from.to_owned(),
                    arrival,
                    hash,
                    link,
                });
            }
        }
        due
    }

    /// Asks the machine `due`'s session left to take the scratch its
    /// carry left there, handing its arrival file, and keeps what
    /// came of the ask. The file goes only where a carry of that
    /// session to that machine would take nothing unshown off a
    /// person's machines; where it would, nothing is asked and the
    /// log says so once a writing of the file. The log says each
    /// ask's end, and never the file. What this node counted laid
    /// of that scratch goes with the ask, where it counted any
    /// ([`Self::counted_laid`]).
    async fn ask_scratch_taken(&self, due: Due) {
        let (session, from) = (&due.session, &due.from);
        let named = format!(
            "the scratch {}'s carry left on {}",
            session.escape_debug(),
            from.escape_debug()
        );
        if !self.carry_takes_nothing_unshown(session, from) {
            self.landings.keep(&due, true, false);
            said!(
                "{named} is asked taken of no one: its arrival file may not leave this \
                 machine, so that scratch stays until its hypha ends"
            );
            return;
        }
        let counted = (self.counted_laid((&due.quest, session, from), due.hash)).await;
        let asked = (self.asks).settle_landed(from, session, due.arrival.clone(), counted);
        let (taken, why) = match asked.await {
            Ok(Ok(Response::Settled(settled))) if settled.said_within() => {
                (settled.scratch_taken(), Self::kept_of(&settled))
            }
            Ok(Ok(_)) => (false, "it answered what is no settling's answer".to_owned()),
            Ok(Err(why)) => (false, said(&why)),
            Err(unsent) if unsent.sent => {
                (false, format!("no answer was heard: {}", said(&unsent.why)))
            }
            Err(unsent) => (false, format!("nothing was asked: {}", said(&unsent.why))),
        };
        let (asks, again) = (self.landings).keep(&due, taken, Asks::landed_from_before(&why));
        if taken {
            said!("{named} is taken, at ask {asks}: {why}");
        } else if again {
            said!("{named} isn't taken, at ask {asks} of {ASKS_MOST} at the most: {why}");
        } else {
            said!(
                "{named} isn't taken at ask {asks}, the last this node makes of it, so it \
                 stays until its hypha ends: {why}"
            );
        }
    }

    /// What `settled` says of a scratch left, for the log: how many
    /// entries it let go and their bytes, and how many it kept, with
    /// why the first of those stays, where any does.
    fn kept_of(settled: &Settled) -> String {
        use crate::wire::ScratchDid;
        let rows = &settled.scratch_left;
        let gone = |row: &&crate::wire::SettledScratch| row.did == ScratchDid::LetGo;
        let bytes: u64 = rows.iter().filter(gone).filter_map(|row| row.bytes).sum();
        let let_go = rows.iter().filter(gone).count();
        let first = rows.iter().find(|row| row.did != ScratchDid::LetGo);
        let kept = match first {
            Some(row) => format!(
                "; the first kept: {}",
                said(row.why.as_deref().unwrap_or("it said not why"))
            ),
            None if rows.is_empty() => "; it named no entry of that scratch".to_owned(),
            None => String::new(),
        };
        let entries = match let_go {
            1 => "1 entry".to_owned(),
            many => format!("{many} entries"),
        };
        let stays = match rows.len() - let_go {
            0 => "none".to_owned(),
            some => some.to_string(),
        };
        format!("{entries} let go holding {bytes} bytes, {stays} kept{kept}")
    }
}
