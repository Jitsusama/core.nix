//! What an end of a link tells of a session being stuck: the word its
//! machine's node says of it ([`crate::record::stuck`]), beside the
//! session's presence, so the other machine's record of the session
//! says it too.
//!
//! The word is read from the store's reading with the presences
//! ([`crate::store::stuck`]), which holds it by who said it: this
//! machine's node of a session of its own, and of a session living
//! elsewhere the machine whose presence of it is held. So an end says
//! its node's word beside each of its machine's sessions, and beside a
//! stub of a session it relays the word the machine it relays said,
//! never another's. It goes in a whole presence and in no patch, as
//! it comes, moves or is taken back though the presence stood still
//! ([`End::stuck_moved`]), when the session's pace allows: at once
//! where the link said nothing of the session for that long, as of
//! one stuck, and never twice inside it ([`paced::Going::Paced`]).
//! The end that hears it keeps it with every put of that presence
//! ([`crate::link::presence::told::patch::Heard::stuck_of`]).
//!
//! A node says its word into its own process's store, in memory alone,
//! so that it never outlives the node that judged. An end the other
//! machine dialled runs in a process of its own, whose store holds
//! none of it. Such an end watches its node's records of the sessions
//! over the node's socket, in the daemon interface, for `stuck` and
//! `here`, and says into its own store what the node says of each
//! session that runs here ([`mirrored`]): the store tells the link as
//! it does of any change, and the reading holds the word from then.
//! The first answer of a watch is all the node says now and takes the
//! place of all this end held. While no watch stands the end keeps no
//! word, since none may outlive its node, and says so once in the log
//! until one stands again. It mirrors no word of a session living
//! elsewhere: what its node heard of one stays in the node's process,
//! so such an end relays none.
//!
//! What such an end hears goes the other way too. The word its far
//! end says of a session is kept in the end's own store, which its
//! node reads nothing of, so the end says to its node all it holds
//! of its far machine's sessions ([`End::stuck_read`]), with how its
//! lines fared ([`crate::link::fared`]), and the node keeps that in
//! its own memory, for its records, for as long as the end keeps
//! saying it.
//!
//! The same connection asks the node's watch of what its judge lets
//! leave the machine, which is kept in the node's memory alone as
//! well, and each answer of that watch is said into the end's store
//! too ([`Mirror`]).

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde_json::{Value, json};
use tokio::io::{AsyncBufRead, AsyncBufReadExt as _, AsyncReadExt as _, AsyncWriteExt as _};
use tokio::net::UnixStream;

use crate::link::messages::sent::leaves::Mirror;
use crate::link::starts::{Asking, Starting};
use crate::link::{End, paced};
use crate::store::{Reading, Store};

/// The first wait before a node whose watch ended is asked again: long
/// enough that a node restarting isn't asked while it starts.
const FIRST_WAIT: Duration = Duration::from_secs(2);

/// The longest wait between asks of a node that keeps no watch, so one
/// started later is watched within a minute.
const LONGEST_WAIT: Duration = Duration::from_secs(60);

/// The longest line read from the node. A watch's first answer says
/// every session's record whole in one line, some kilobytes a session,
/// so a line past this is no answer of a node's, and the watch is let
/// go rather than held in memory.
const LONGEST_LINE: usize = 64 * 1024 * 1024;

/// The id the watch is asked under, which each of its answers bears.
const WATCH: u64 = 1;

/// The id the watch of what the node's judge lets leave is asked
/// under.
const LEAVES: u64 = 2;

impl<S: Store> End<S> {
    /// `said`, a session's presence as it would go now, with what goes
    /// beside its body that only a node says: what its holder counts
    /// joined and what this machine's node says of its return, each
    /// beside a hold alone, the holds on other machines that node's
    /// book names its cell as starting, and what `reading` holds the
    /// session stuck on, as the node that says its presence said it.
    pub(in crate::link) fn with_its_nodes_words(
        &self,
        session: &str,
        said: paced::Said,
        reading: &Reading,
    ) -> paced::Said {
        let held = said.held.as_deref();
        let joined = held.and_then(|held| self.joined.get(held)).cloned();
        // What its node says of its return goes only beside a hold.
        let returned = held.and_then(|_| self.returns.of(session)).cloned();
        let stuck = reading.stuck.get(session).cloned();
        // What its cell started elsewhere goes when it moves.
        let started_on = self.returns.started_on.of(&said.body);
        let said = said.started_on(started_on, self.sent.get(session));
        said.joined(joined).returned(returned).stuck(stuck)
    }

    /// Each session this link has said whose word in `reading`, what
    /// its node says it is stuck on, is not the one last said with it:
    /// one come, moved or taken back. Such a session is due though
    /// its presence stood still, as one stuck does, to go when its
    /// pace allows, whole, since no patch bears the word.
    pub(in crate::link) fn stuck_moved(&self, reading: &Reading) -> Vec<String> {
        let moved = (self.sent.iter())
            .filter(|(session, sent)| sent.stuck.as_ref() != reading.stuck.get(*session));
        moved.map(|(session, _)| session.clone()).collect()
    }

    /// What `reading` holds of sessions stuck, read for both ways it
    /// goes: each session due by [`Self::stuck_moved`], once an end
    /// that runs apart from its node has what that node is to hear
    /// of the other machine's ([`Self::hears_stuck`]).
    pub(in crate::link) fn stuck_read(&mut self, reading: &Reading) -> Vec<String> {
        self.hears_stuck(reading);
        self.stuck_moved(reading)
    }

    /// Has an end that runs apart from its node say to it what
    /// `reading` holds each of the other machine's sessions stuck
    /// on, as that machine said it: of each whose presence that
    /// machine says and that isn't read out of reach. A reading
    /// that came up short says nothing of the sessions it leaves
    /// out, so what was last read stands.
    fn hears_stuck(&mut self, reading: &Reading) {
        let Some(fared) = self.fared.as_mut().filter(|_| reading.whole) else {
            return;
        };
        let theirs = (reading.presences.iter()).filter(|presence| {
            presence.elsewhere.as_deref() == Some(self.other.as_str())
                && presence.unreachable_since.is_none()
        });
        let said = theirs.filter_map(|presence| {
            let stuck = reading.stuck.get(&presence.session)?;
            Some((presence.session.clone(), Value::clone(stuck)))
        });
        fared.hears(said.collect());
    }
}

/// The watch [`mirrored`] keeps, which stops when this is dropped.
pub(in crate::link) struct Mirrored(tokio::task::JoinHandle<()>);

impl Drop for Mirrored {
    fn drop(&mut self) {
        self.0.abort();
    }
}

/// Keeps in `store` what this machine's node says its own sessions are
/// stuck on, for the end of a link the other machine dialled, whose
/// node gave it `starting`: that end runs apart from the node, whose
/// word is in the node's own memory. None for any other end, which
/// reads the node's word from the store they share.
pub(in crate::link) fn mirrored<S: Store>(
    starting: Option<&Starting>,
    store: &S,
) -> Option<Mirrored> {
    let starting = starting.filter(|given| matches!(given.asking, Some(Asking::Dialled)))?;
    let (node, store) = (starting.node.clone(), store.clone());
    Some(Mirrored(tokio::spawn(mirror(node, store))))
}

/// Watches the node on `node` for as long as the end runs, saying into
/// `store` what it says its sessions are stuck on, and taking all of
/// it back each time a watch ends. A node that keeps no watch is asked
/// again after a wait that doubles to the longest.
async fn mirror<S: Store>(node: PathBuf, store: S) {
    let (mut wait, mut unread) = (FIRST_WAIT, false);
    let mut leaves = Mirror::default();
    loop {
        let mut heard = Heard::default();
        let answered = watch(&node, &store, (&mut heard, &mut leaves), &mut unread).await;
        leaves.forget(&store);
        // No word is kept past the node that said it.
        heard.forget(&store);
        if !std::mem::replace(&mut unread, true) {
            said!(
                "mycelium: the node at {} keeps no watch of its sessions for this link, which \
                 runs apart from it, so the link tells no session stuck until one stands again; \
                 said once until then",
                node.display()
            );
        }
        wait = if answered {
            FIRST_WAIT
        } else {
            (wait * 2).min(LONGEST_WAIT)
        };
        tokio::time::sleep(wait).await;
    }
}

/// Watches the sessions' records of the node on `node` until it hangs
/// up, refuses the watch or sends a line past the longest, saying into
/// `store` at each answer what `heard` then holds, and answers whether
/// the node gave the watch its first answer. `unread` says the log was
/// told no watch stood, and is told here that one stands again.
async fn watch<S: Store>(
    node: &Path,
    store: &S,
    (heard, leaves): (&mut Heard, &mut Mirror),
    unread: &mut bool,
) -> bool {
    let Ok(stream) = UnixStream::connect(node).await else {
        return false;
    };
    let (reading, mut writing) = stream.into_split();
    let asks = [
        json!({"id": 0, "ask": "hello"}),
        json!({"id": WATCH, "ask": "watch", "kind": "session", "when": ["stuck", "here"]}),
        Mirror::ask(LEAVES),
    ];
    for ask in asks {
        let line = format!("{ask}\n");
        if writing.write_all(line.as_bytes()).await.is_err() {
            return false;
        }
    }
    let (mut reading, mut answered) = (tokio::io::BufReader::new(reading), false);
    while let Some(line) = next_line(&mut reading).await {
        let Ok(line) = serde_json::from_slice::<Value>(&line) else {
            continue;
        };
        let id = line.get("id").and_then(Value::as_u64);
        if id == Some(LEAVES) {
            leaves.take(&line, store);
        }
        if id != Some(WATCH) {
            continue;
        }
        if line.get("error").is_some() {
            break;
        }
        if heard.take(&line) && !std::mem::replace(&mut answered, true) && *unread {
            *unread = false;
            said!(
                "mycelium: the node at {} keeps a watch of its sessions for this link again, \
                 so the link tells each it says is stuck",
                node.display()
            );
        }
        heard.say(store);
    }
    answered
}

/// The next line `reading` holds, without its end, or none once it
/// ends, fails, or sends a line past the longest, which ends the
/// reading too.
async fn next_line(reading: &mut (impl AsyncBufRead + Unpin)) -> Option<Vec<u8>> {
    let mut line = Vec::new();
    let limit = u64::try_from(LONGEST_LINE + 1).unwrap_or(u64::MAX);
    let read = reading.take(limit).read_until(b'\n', &mut line).await;
    // A line cut short by the end, as one past the longest is, ends it.
    (read.is_ok() && line.pop() == Some(b'\n')).then_some(line)
}

/// What a watch has heard of its node's sessions, and what of it the
/// end has said into its own store.
#[derive(Debug, Default)]
struct Heard {
    /// The sessions the node says run on its machine.
    here: HashSet<String>,
    /// What the node's record of each session says it is stuck on,
    /// whole, wherever the session runs.
    stuck: HashMap<String, Value>,
    /// What the end has said into its store, by session.
    said: HashMap<String, Value>,
}

impl Heard {
    /// Takes in one answer of the watch, and says whether it was a
    /// first answer: the records whole, which take the place of all
    /// heard before, or those changed, each with the fields that
    /// moved, a dropped one as null, and the keys gone.
    fn take(&mut self, line: &Value) -> bool {
        let listed = |field: &str| line.get(field).and_then(Value::as_array);
        let whole = listed("records");
        if whole.is_some() {
            self.here.clear();
            self.stuck.clear();
        }
        let id = |key: &Value| Some(key.as_str()?.strip_prefix("session:")?.to_owned());
        for record in whole.into_iter().chain(listed("changed")).flatten() {
            let Some(session) = record.get("key").and_then(id) else {
                continue;
            };
            match record.get("stuck") {
                None => {}
                Some(Value::Null) => drop(self.stuck.remove(&session)),
                Some(stuck) => drop(self.stuck.insert(session.clone(), stuck.clone())),
            }
            match record.get("here") {
                None => {}
                Some(Value::Bool(true)) => drop(self.here.insert(session)),
                Some(_) => drop(self.here.remove(&session)),
            }
        }
        for session in listed("gone").into_iter().flatten().filter_map(id) {
            self.here.remove(&session);
            self.stuck.remove(&session);
        }
        whole.is_some()
    }

    /// Says into `store` what the node says each session that runs
    /// here is stuck on, where that is not what this end said last:
    /// each word come or moved, and none of each taken back, or of a
    /// session that runs here no more.
    fn say(&mut self, store: &impl Store) {
        let here = |(session, _): &(&String, &Value)| self.here.contains(*session);
        let now: HashMap<String, Value> = (self.stuck.iter())
            .filter(here)
            .map(|(session, stuck)| (session.clone(), stuck.clone()))
            .collect();
        for session in self
            .said
            .keys()
            .filter(|session| !now.contains_key(*session))
        {
            store.say_stuck(session, None);
        }
        for (session, stuck) in &now {
            if self.said.get(session) != Some(stuck) {
                store.say_stuck(session, Some(stuck));
            }
        }
        self.said = now;
    }

    /// Takes back from `store` every word this end said into it, and
    /// forgets all the watch heard.
    fn forget(&mut self, store: &impl Store) {
        for session in self.said.keys() {
            store.say_stuck(session, None);
        }
        *self = Self::default();
    }
}
