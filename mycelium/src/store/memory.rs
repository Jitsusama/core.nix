//! A store held in memory, for tests: what the mesh's folders hold, with
//! the machine's processes stood in for by whether each session lives. It
//! keeps the folders' rules: a copy never goes over a session not its
//! machine's, but for one of this machine's that has ended, and one claim
//! per machine at a time.
//!
//! Long because it stands in for the whole of [`Store`], each rule the
//! folders keep kept here too, with the hooks tests use to fail or hold
//! a read, and split it would scatter one store's rules across files.

use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};

use serde_json::{Value, json};
use tokio::sync::mpsc;

use super::folders::{day_of, safe, sent_at, sent_since};
use super::{Change, Changes, Claim, Presence, Reading, Store};
use crate::facts::Machine;
use crate::link::tally::Tally;

/// A store in memory, shared by its clones as the folders are, with
/// what the folders keep in memory alone for the process that opened
/// them.
#[derive(Clone, Default)]
pub struct Memory(Arc<Mutex<Held>>, Opened);

/// What a store keeps only as it was opened, shared by its clones and
/// by no store opened apart over what it holds ([`Memory::apart`]).
#[derive(Clone, Default)]
struct Opened {
    /// Which far ends have each message a link lately spoke of.
    far: super::far::Noted,
    /// The machines whose claim it holds now.
    claimed: Arc<Mutex<BTreeSet<String>>>,
}

/// Whether a reading made away from the node's thread is made, or
/// fails outright, as one whose task is lost does.
#[derive(Default, Clone, Copy, PartialEq, Eq)]
enum Readings {
    #[default]
    Made,
    Lost,
}

#[derive(Default)]
struct Held {
    messages: BTreeMap<String, Value>,
    presences: BTreeMap<String, Presence>,
    /// The sessions the node holds a presence of, whatever is written
    /// over one since: kept for the node's leases alone, where the
    /// folders keep what it wrote of each and stand it in a reading
    /// too, and shared with a store opened apart, where the folders'
    /// is each opening's own.
    own: BTreeSet<String>,
    /// The processes that wrote a presence, live no more and haven't
    /// ended either ([`Memory::leave_writer_ending`]): by number, as
    /// the folders ask the machine of one, so whatever names that
    /// process is held while it ends, and what another wrote isn't.
    ending: BTreeSet<i64>,
    /// The presences of sessions elsewhere let go, the latest for each
    /// session and machine kept for good, since memory holds no times to
    /// let them go by.
    gone: Vec<Presence>,
    holdings: BTreeMap<String, Value>,
    claimed: BTreeSet<String>,
    /// How many times a machine's claim has been asked for.
    claims_tried: usize,
    /// How asking for a machine's claim fails, while it does, as a
    /// folder of claims the account can't read does.
    claims_fail: Option<io::ErrorKind>,
    /// How writing a machine's record fails, while it does, as a
    /// folder of claims the account can't write does.
    machines_fail: Option<io::ErrorKind>,
    /// How taking a machine's record away fails, while it does and
    /// a write of one works: a fault that passes between the two,
    /// which is all the folders store can meet of it, a write there
    /// being renamed in the folder a removal unlinks in.
    machine_removals_fail: Option<io::ErrorKind>,
    /// When a newer link last asked for each machine's claim.
    superseded: BTreeMap<String, i64>,
    /// When a newer link whose far end's name is its word alone last
    /// asked for each.
    superseded_unproved: BTreeMap<String, i64>,
    /// How many links whose far end's name is proved keep each
    /// machine's claim for such as they ask.
    kept_for_proved: BTreeMap<String, usize>,
    /// Whether reading when a claim was last asked for fails, as a mark
    /// the folders can't read does.
    asks_unread: bool,
    /// The machines whose ask mark reads whole but holds no mark, as a
    /// file the folders can't parse, until an ask writes over it.
    asks_garbled: BTreeSet<String>,
    /// Whether reading the carries told fails, as a file of them the
    /// folders can't read does: they then read as none told.
    told_unread: bool,
    /// The machines whose carries told fail to read by themselves, as
    /// one file of them the folders can't read does.
    told_unread_of: BTreeSet<String>,
    /// How many reads of one machine's carries told have failed.
    told_failed: usize,
    /// How many reads of one machine's carries told were made, failed
    /// or not.
    told_read: usize,
    /// How removing a machine's presence fails, while it does, as a
    /// folder the account can't write does.
    removes_fail: Option<io::ErrorKind>,
    /// How removing a machine's presence fails once the presence has
    /// gone, while it does ([`Memory::fail_removes_late`]).
    removes_fail_late: Option<io::ErrorKind>,
    /// How many removals of a machine's presence have failed, before
    /// anything moved or once the presence had gone.
    removes_failed: usize,
    linked: BTreeMap<String, i64>,
    /// Until when each machine was sent every line of this one's own.
    told_whole: BTreeMap<String, i64>,
    /// When a link with each machine was last let in.
    admitted: BTreeMap<String, i64>,
    /// When one was last let in on its hello's word alone.
    by_word: BTreeMap<String, i64>,
    /// Until when a link apart from this machine's node last stood,
    /// held as the folders hold it, for every store over them.
    apart_until: Option<i64>,
    /// The messages held back from each machine, kept for its next link.
    kept_back: BTreeMap<String, BTreeSet<String>>,
    /// Each worker's messages that waited as its link ended, kept for
    /// its next.
    waited: super::waited::Kept,
    /// What each worker's links left to be watched once they ended.
    watched: super::left::Watched,
    /// When each machine's links ended, every one kept.
    links_ended: BTreeMap<String, Vec<i64>>,
    /// Why each machine's last link was refused, until one was admitted.
    links_refused: BTreeMap<String, String>,
    /// The name the node is told the machine that keeps copies says.
    copies_named: Option<String>,
    /// The name the node is told that machine says where it dials
    /// this one.
    copies_dials_in: Option<String>,
    /// The machines each way in reached, by the names first said over
    /// it, the one said last coming last.
    named_over: BTreeMap<String, Vec<String>>,
    /// What each machine's last link sent, as it last kept it.
    tallies: BTreeMap<String, Tally>,
    machines: BTreeMap<String, Machine>,
    /// The machines a link last said it reached as a worker, by its
    /// admission or its puts, which alone make one, as over folders.
    workers: BTreeSet<String>,
    /// When the node said each machine left, until it made one of that
    /// name again, the earliest kept, as over folders.
    left: BTreeMap<String, jiff::Timestamp>,
    /// The carries each machine's node told of.
    carries: BTreeMap<String, Vec<Value>>,
    /// Processes said to have ended, whose sessions are ended whatever
    /// the test said of them.
    ended: BTreeSet<i64>,
    told: Vec<mpsc::UnboundedSender<Change>>,
    /// How many changes to presence have been told, as the folders count
    /// their generation: a change of the leases a session holds, told
    /// by the same word, is not counted ([`Held::tell_leases`]).
    presence_moved: u64,
    /// Whether each reading made away from the node's thread moves
    /// presence as it is made, as a session here parking while a link's
    /// reading lists the folder does.
    moves_as_read: bool,
    /// How many readings have been made away from the node's thread.
    readings_away: usize,
    /// Whether a reading made away from the node's thread is made.
    readings: Readings,
    /// The sessions whose presence can't be read for now, as a file a
    /// disk refuses for a while: a reading leaves each out and says it
    /// came up short.
    unread: BTreeSet<String>,
    /// The sessions whose presence file is given up unread: a reading
    /// leaves each out and stays whole, saying it left one out.
    given_up: BTreeSet<String>,
    /// The targets a message to any of which is refused for now, as
    /// a disk that refuses a write for a while does.
    untold: BTreeSet<String>,
    /// The messages filed straight to their day, never told of.
    filed: BTreeSet<String>,
    /// How many times a message has been read.
    messages_read: usize,
    /// How many times a message was asked to be put, kept or not.
    messages_put: usize,
    /// Whether reading a message waits, as a slow disk's open does, until
    /// the test lets it go on.
    gate: Option<Arc<Gate>>,
    /// Whether reading the presences waits, as a slow disk's open of their
    /// folder does, until the test lets it go on, and what each read tells
    /// as it begins.
    presences_gate: Option<(Arc<Gate>, std::sync::mpsc::Sender<()>)>,
    /// Whether reading the holdings waits, as a slow disk's open of the
    /// leases folder does, until the test lets it go on, and what each
    /// read tells as it begins.
    holdings_gate: Option<(Arc<Gate>, std::sync::mpsc::Sender<()>)>,
    /// What the next presence the node keeps as its own is refused as,
    /// as a folder its account may not write refuses one.
    own_refused: Option<io::ErrorKind>,
    /// Whether reading the machines waits, as a slow disk's open of their
    /// folder does, until the test lets it go on, and what each read
    /// tells as it begins.
    machines_gate: Option<(Arc<Gate>, std::sync::mpsc::Sender<()>)>,
}

/// Shut while a test holds a store's reads, opened when it lets them go.
#[derive(Default)]
struct Gate {
    shut: Mutex<bool>,
    opened: Condvar,
}

impl Gate {
    /// Tells `begun` a read begins, then waits there until the gate is
    /// opened, if one is given: a gate taken from the store, so only the
    /// read waits, not the store.
    fn pass(gate: Option<(Arc<Self>, std::sync::mpsc::Sender<()>)>) {
        if let Some((gate, begun)) = gate {
            // A test no longer counting reads has let them go.
            let _ = begun.send(());
            let shut = gate.shut.lock().unwrap_or_else(PoisonError::into_inner);
            drop(
                gate.opened
                    .wait_while(shut, |shut| *shut)
                    .unwrap_or_else(PoisonError::into_inner),
            );
        }
    }
}

/// A store's reads of messages held, each waiting until this is dropped.
pub struct ReadsHeld(Arc<Gate>);

impl Drop for ReadsHeld {
    fn drop(&mut self) {
        *self.0.shut.lock().unwrap_or_else(PoisonError::into_inner) = false;
        self.0.opened.notify_all();
    }
}

/// A claim on a memory store, given up when dropped.
struct Claimed {
    store: Memory,
    machine: String,
}

impl Drop for Claimed {
    fn drop(&mut self) {
        let opened = &self.store.1.claimed;
        (opened.lock().unwrap_or_else(PoisonError::into_inner)).remove(&self.machine);
        self.store.held().claimed.remove(&self.machine);
    }
}

/// A proved link's hold on a machine's claim as it asks, given up when
/// dropped.
struct KeptForProved {
    store: Memory,
    machine: String,
}

impl Drop for KeptForProved {
    fn drop(&mut self) {
        let mut held = self.store.held();
        let left = held
            .kept_for_proved
            .get(&self.machine)
            .map_or(0, |kept| kept - 1);
        if left == 0 {
            held.kept_for_proved.remove(&self.machine);
        } else {
            held.kept_for_proved.insert(self.machine.clone(), left);
        }
    }
}

impl Memory {
    /// This store opened apart, as a link another machine dialled opens
    /// the mesh's folders in a process of its own, beside its machine's
    /// node: it holds what the folders hold, as a clone does, and
    /// nothing of what this one keeps in memory alone, the far ends its
    /// links noted and the claims it holds. One thing it doesn't show:
    /// the folders' node keeps a far session's stamp unwritten for up
    /// to five minutes, so a second store over them reads that `at`
    /// behind, where this one reads each as last said.
    #[must_use]
    pub fn apart(&self) -> Self {
        Self(Arc::clone(&self.0), Opened::default())
    }

    /// Starts a session of this machine's, living or ended.
    pub fn start_here(&self, session: &str, body: Value, lives: bool) {
        self.miss_start(session, body, lives);
        self.held().tell(&Change::Presence);
    }

    /// Stands `session` as `machine`'s, whatever holds it here, as a link
    /// running apart from the node writes another machine's presence
    /// over a session the node holds.
    pub fn start_elsewhere(&self, session: &str, machine: &str, body: Value) {
        let mut held = self.held();
        held.presences.insert(
            session.to_owned(),
            Presence {
                session: session.to_owned(),
                body: Arc::new(body),
                elsewhere: Some(machine.to_owned()),
                lives: true,
                unreachable_since: None,
            },
        );
        held.tell(&Change::Presence);
    }

    /// Has the next presence the node keeps as its own be refused as
    /// `kind`, as a folder its account may not write refuses one: that
    /// says nothing of whose the session is.
    pub fn refuse_own_presence(&self, kind: io::ErrorKind) {
        self.held().own_refused = Some(kind);
    }

    /// Says the process that wrote the presence kept of `session`,
    /// which doesn't live, hasn't ended either: one that exited and
    /// isn't reaped yet, or one this account may not signal, either
    /// of which the folders hold a park for. It is said of that
    /// process, by its number, until it ends
    /// ([`Memory::let_writer_end`]): of each presence that names it,
    /// and of none another process wrote.
    ///
    /// # Panics
    ///
    /// Where no presence of this machine's is kept of `session`, or
    /// it lives, or it names no process: a test that says this of
    /// such a one holds nothing, and would pass for no reason.
    pub fn leave_writer_ending(&self, session: &str) {
        let mut held = self.held();
        let writer = held.writer_gone(session);
        held.ending.insert(writer);
    }

    /// Says the process [`Memory::leave_writer_ending`] left ending has
    /// ended, as one reaped.
    ///
    /// # Panics
    ///
    /// As [`Memory::leave_writer_ending`] does.
    pub fn let_writer_end(&self, session: &str) {
        let mut held = self.held();
        let writer = held.writer_gone(session);
        held.ending.remove(&writer);
    }

    /// Leaves the store as a node started again finds it: it holds no
    /// presence of its own, and each it wrote stands as the word of a
    /// process that ended in this boot, as its file does in the
    /// folders, which name the boot each was written in. What
    /// another wrote over one it held stands as its writer left it.
    pub fn start_node_again(&self) {
        let mut held = self.held();
        // Which processes were said ended is each opening's own word
        // in the folders, so a node started again has heard of none.
        held.ended.clear();
        let was = std::mem::take(&mut held.own);
        let mine = i64::from(std::process::id());
        for session in was {
            let wrote = |one: &&mut Presence| {
                let writer = one.body.pointer("/owner/pid").and_then(Value::as_i64);
                one.elsewhere.is_none() && writer == Some(mine)
            };
            if let Some(presence) = held.presences.get_mut(&session).filter(wrote) {
                let mut body = (*presence.body).clone();
                body["owner"] = json!({"pid": 1, "bootId": super::folders::boot_id()});
                presence.body = Arc::new(body);
                presence.lives = false;
            }
        }
        held.tell(&Change::Presence);
    }

    /// Starts or ends a session of this machine's as `start_here` does,
    /// without telling anyone, as one a watch missed.
    pub fn miss_start(&self, session: &str, body: Value, lives: bool) {
        self.held().presences.insert(
            session.to_owned(),
            Presence {
                session: session.to_owned(),
                body: Arc::new(body),
                elsewhere: None,
                lives,
                unreachable_since: None,
            },
        );
    }

    /// Has a session of this machine's hold leases, as `holding` says.
    pub fn hold_here(&self, session: &str, holding: Value) {
        let mut held = self.held();
        held.holdings.insert(session.to_owned(), holding);
        held.tell_leases();
    }

    /// Sends a message from this machine, as a session here would.
    pub fn send_here(&self, id: &str, body: Value) {
        let mut held = self.held();
        held.messages.insert(id.to_owned(), body);
        held.tell(&Change::Message(id.to_owned()));
    }

    /// Holds every read of a message, as a disk too busy to open a file
    /// would, until what this answers is dropped. Nothing else waits.
    #[must_use]
    pub fn hold_reads(&self) -> ReadsHeld {
        let gate = Arc::new(Gate {
            shut: Mutex::new(true),
            opened: Condvar::new(),
        });
        self.held().gate = Some(Arc::clone(&gate));
        ReadsHeld(gate)
    }

    /// Holds every read of the presences, as a disk too busy to open their
    /// folder would, until what this answers is dropped, telling `begun`
    /// as each read begins, held or not. Nothing else waits.
    #[must_use]
    pub fn hold_presences(&self, begun: std::sync::mpsc::Sender<()>) -> ReadsHeld {
        let gate = Arc::new(Gate {
            shut: Mutex::new(true),
            opened: Condvar::new(),
        });
        self.held().presences_gate = Some((Arc::clone(&gate), begun));
        ReadsHeld(gate)
    }

    /// Holds every read of the holdings, as a disk too busy to open the
    /// leases folder would, until what this answers is dropped, telling
    /// `begun` as each read begins, held or not. Nothing else waits.
    #[must_use]
    pub fn hold_holdings(&self, begun: std::sync::mpsc::Sender<()>) -> ReadsHeld {
        let gate = Arc::new(Gate {
            shut: Mutex::new(true),
            opened: Condvar::new(),
        });
        self.held().holdings_gate = Some((Arc::clone(&gate), begun));
        ReadsHeld(gate)
    }

    /// Has each reading made away from the node's thread `fail`
    /// outright from here on, as one whose task is lost does, or read
    /// again.
    pub fn fail_readings(&self, fail: bool) {
        self.held().readings = if fail { Readings::Lost } else { Readings::Made };
    }

    /// Has the presence of each of `sessions` refuse to be read from
    /// here on, as a file a disk refuses for a while does, every other
    /// presence still read: a reading that leaves one out says it came
    /// up short, as the folders' does. With none named, each reads
    /// again.
    pub fn refuse_presences(&self, sessions: &[&str]) {
        self.held().unread = sessions
            .iter()
            .map(|session| (*session).to_owned())
            .collect();
    }

    /// Has each message put that is to any of `targets`, as its `to`
    /// writes them (`@OAR001`), be refused from here on, as a disk
    /// that refuses a write for a while does, every other still
    /// kept. With none named, each is kept again.
    pub fn refuse_messages_to(&self, targets: &[&str]) {
        self.held().untold = targets.iter().map(|target| (*target).to_owned()).collect();
    }

    /// Has the presence of each of `sessions` read as none from here
    /// on, its file still there, as one that alone stayed unread for
    /// half a minute does: a reading that leaves one out is whole all
    /// the same and says it left one out. With none named, each reads
    /// again.
    pub fn give_up_presences(&self, sessions: &[&str]) {
        self.held().given_up = sessions
            .iter()
            .map(|session| (*session).to_owned())
            .collect();
    }

    /// Holds every read of the machines, as a disk too busy to open their
    /// folder would, until what this answers is dropped, telling `begun`
    /// as each read begins, held or not. Nothing else waits.
    #[must_use]
    pub fn hold_machines(&self, begun: std::sync::mpsc::Sender<()>) -> ReadsHeld {
        let gate = Arc::new(Gate {
            shut: Mutex::new(true),
            opened: Condvar::new(),
        });
        self.held().machines_gate = Some((Arc::clone(&gate), begun));
        ReadsHeld(gate)
    }

    /// Has each reading made away from the node's thread move presence
    /// as it is made, or not, as `moving` says.
    pub fn move_presence_as_read(&self, moving: bool) {
        self.held().moves_as_read = moving;
    }

    /// Has every read of when a claim was last asked for fail, or read
    /// again, as `failing` says.
    pub fn fail_ask_reads(&self, failing: bool) {
        self.held().asks_unread = failing;
    }

    /// Has `machine`'s ask mark read whole but hold no mark, as a file
    /// the folders can't parse does, until the next ask writes over it.
    pub fn garble_ask(&self, machine: &str) {
        self.held().asks_garbled.insert(machine.to_owned());
    }

    /// Takes `machine`'s ask mark away, as a hand removing its file would.
    pub fn remove_ask(&self, machine: &str) {
        let mut held = self.held();
        held.asks_garbled.remove(machine);
        held.superseded.remove(machine);
    }

    /// Writes an ask for `machine`'s claim marked `mark`, over whatever
    /// mark stood, as a link in a process of its own would, its clock
    /// gone back to it.
    pub fn ask_at(&self, machine: &str, mark: i64) {
        let mut held = self.held();
        held.asks_garbled.remove(machine);
        held.superseded.insert(machine.to_owned(), mark);
    }

    /// Has every read of the carries told fail, or read again, as
    /// `failing` says, telling of each machine's as their file's change
    /// would.
    pub fn fail_told_reads(&self, failing: bool) {
        let mut held = self.held();
        held.told_unread = failing;
        let machines: Vec<String> = held.carries.keys().cloned().collect();
        for machine in machines {
            held.tell(&Change::Carries(machine));
        }
    }

    /// Has every read of the carries `machine` told fail, or read
    /// again, as `failing` says, telling of them as their file's change
    /// would; what the other machines told reads as it did. It is a
    /// switch of its own: neither [`Self::fail_told_reads`] nor a put
    /// of that machine's carries has them read again.
    pub fn fail_told_reads_of(&self, machine: &str, failing: bool) {
        let mut held = self.held();
        if failing {
            held.told_unread_of.insert(machine.to_owned());
        } else {
            held.told_unread_of.remove(machine);
        }
        held.tell(&Change::Carries(machine.to_owned()));
    }

    /// Has every removal of a machine's presence fail, or work again,
    /// as `failing` says.
    pub fn fail_removes(&self, failing: bool) {
        self.held().removes_fail = failing.then_some(io::ErrorKind::PermissionDenied);
    }

    /// Has every removal of a machine's presence it carries fail once
    /// the presence has gone, or work again, as `failing` says: the
    /// presence is let go and told as moved, and the removal answers
    /// an error, as the folders do where the file is gone and the
    /// session's leases then can't be let go. A removal of a session
    /// it doesn't carry lets nothing go and fails in nothing.
    pub fn fail_removes_late(&self, failing: bool) {
        self.held().removes_fail_late = failing.then_some(io::ErrorKind::NotADirectory);
    }

    /// Tells this store `name` is what the machine that keeps copies
    /// says, or that there is none, as a store over folders is told
    /// as it is opened.
    pub fn tell_copies(&self, name: Option<&str>) {
        self.held().copies_named = name.map(str::to_owned);
    }

    /// Tells this store `name` is what the machine that keeps copies
    /// says where it dials this one, or that there is none, as a
    /// store over folders is told as it is opened.
    pub fn tell_copies_dial_in(&self, name: Option<&str>) {
        self.held().copies_dials_in = name.map(str::to_owned);
    }

    /// Has every write of a machine's record fail, or work again, as
    /// `failing` says.
    pub fn fail_machines(&self, failing: bool) {
        self.held().machines_fail = failing.then_some(io::ErrorKind::PermissionDenied);
    }

    /// Has every taking away of a machine's record fail, or work
    /// again, as `failing` says, while a write of one works.
    pub fn fail_machine_removals(&self, failing: bool) {
        self.held().machine_removals_fail = failing.then_some(io::ErrorKind::PermissionDenied);
    }

    /// Has every ask for a machine's claim fail, or work again, as
    /// `failing` says.
    pub fn fail_claims(&self, failing: bool) {
        self.held().claims_fail = failing.then_some(io::ErrorKind::PermissionDenied);
    }

    /// How many times a machine's claim has been asked for, given or
    /// not: what reads the store while a link stands asks for it at
    /// each look.
    pub fn claims_tried(&self) -> usize {
        self.held().claims_tried
    }

    /// How many removals of a machine's presence have failed.
    pub fn removes_failed(&self) -> usize {
        self.held().removes_failed
    }

    /// Has the carries told read again with no change told, as a failure
    /// that passed, leaving their file as it was.
    pub fn mend_told_reads_unseen(&self) {
        self.held().told_unread = false;
    }

    /// How many reads of one machine's carries told have failed.
    pub fn told_reads_failed(&self) -> usize {
        self.held().told_failed
    }

    /// How many reads of one machine's carries told were made, failed
    /// or not.
    pub fn told_reads_made(&self) -> usize {
        self.held().told_read
    }

    /// How many readings have been made away from the node's thread, as
    /// a link judging a worker's unkept words makes them.
    pub fn readings_away(&self) -> usize {
        self.held().readings_away
    }

    /// How many times a message has been read, as each is a file opened
    /// where the store is folders.
    pub fn messages_read(&self) -> usize {
        self.held().messages_read
    }

    /// How many times a message was asked to be put, whether or not
    /// it was kept: a put of one held is a look and a write apart
    /// where the store is folders, so that it was never asked is the
    /// only proof nothing could be laid.
    pub fn messages_put(&self) -> usize {
        self.held().messages_put
    }

    /// The messages filed straight to their day
    /// ([`Store::file_message`]), in the order of their ids.
    pub fn filed(&self) -> Vec<String> {
        self.held().filed.iter().cloned().collect()
    }

    /// Holds `body` as message `id` without telling anyone, as one a watch
    /// missed.
    pub fn miss(&self, id: &str, body: Value) {
        self.held().messages.insert(id.to_owned(), body);
    }

    /// Marks `session`, which `machine` carried here, out of reach as
    /// [`Store::mark_unreachable`] does, without telling anyone, as a
    /// mark a watch missed.
    pub fn miss_unreachable(&self, session: &str, machine: &str, since: i64, seen: Option<i64>) {
        // Read against no clock: a watch that missed a mark says
        // nothing of when.
        (self.held()).unreachable(session, machine, since, seen, i64::MAX);
    }

    /// Says a watch may have missed something, as one that overflowed
    /// does.
    pub fn overflow(&self) {
        self.held().tell(&Change::Rescan);
    }

    /// Takes `machine`'s record away, as a session may take its file
    /// away over the folders store, keeping its worker mark, which only
    /// the store's own put moves.
    pub fn take_away_machine(&self, machine: &str) {
        let mut held = self.held();
        held.machines.remove(machine);
        held.tell(&Change::Machine(machine.to_owned()));
    }

    fn held(&self) -> MutexGuard<'_, Held> {
        // A test that panicked holding the lock has failed already.
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl Held {
    fn tell(&mut self, change: &Change) {
        if matches!(change, Change::Presence | Change::Rescan) {
            self.presence_moved += 1;
        }
        self.say(change);
    }

    /// Tells that the leases a session holds changed, by the word a
    /// change of presence is told by, and leaves the count of
    /// presence where it was, as the folders' store does: it counts
    /// a change of leases apart.
    fn tell_leases(&mut self) {
        self.say(&Change::Presence);
    }

    /// Says `change` to whoever still listens for this store's.
    fn say(&mut self, change: &Change) {
        self.told
            .retain(|sender| sender.send(change.clone()).is_ok());
    }

    /// Marks `session`, which `machine` carried here, out of reach
    /// since `since`, as seen at `seen`, by the caller's clock `at`,
    /// telling nobody, and says whether a mark was written.
    fn unreachable(
        &mut self,
        session: &str,
        machine: &str,
        since: i64,
        seen: Option<i64>,
        at: i64,
    ) -> bool {
        if self.carries(session, machine)
            && let Some(presence) = self.presences.get_mut(session)
            && let Some(mut fields) = presence.body.as_object().cloned()
            // As the folders judge and mark it, in the presence too,
            // where easing reads how long a lane has been out of
            // reach; a mark kept as it stands writes nothing.
            && super::marks_out_of_reach(&mut fields, since, seen, at)
        {
            presence.unreachable_since = fields.get("unreachableSince").and_then(Value::as_i64);
            presence.body = Arc::new(Value::Object(fields));
            return true;
        }
        false
    }

    /// Marks `machine` a worker or not, telling nobody, and says whether
    /// the mark moved.
    fn mark(&mut self, machine: &str, worker: bool) -> bool {
        if worker {
            self.workers.insert(machine.to_owned())
        } else {
            self.workers.remove(machine)
        }
    }

    fn holds_for(&self, session: &str, machine: &str) -> bool {
        self.holdings
            .get(session)
            .and_then(|holding| holding.get("machine"))
            .and_then(Value::as_str)
            == Some(machine)
    }

    fn carries(&self, session: &str, machine: &str) -> bool {
        self.presences
            .get(session)
            .is_some_and(|presence| presence.elsewhere.as_deref() == Some(machine))
    }

    /// When `machine`'s claim was last asked for, unless its reads fail.
    fn last_asked(&self, machine: &str) -> io::Result<Option<i64>> {
        if self.asks_unread {
            return Err(io::Error::other(format!(
                "when {machine}'s claim was last asked for can't be read"
            )));
        }
        if self.asks_garbled.contains(machine) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!("{machine}'s ask holds no mark"),
            ));
        }
        Ok(self.superseded.get(machine).copied())
    }

    /// Whether `session` is this machine's and has ended here, as the
    /// folders judge it, so another machine may speak for it.
    fn ended_here(&self, session: &str) -> bool {
        self.presences.get(session).is_some_and(|presence| {
            let owner = presence.body.pointer("/owner/pid").and_then(Value::as_i64);
            presence.elsewhere.is_none()
                && (!presence.lives || owner.is_some_and(|pid| self.ended.contains(&pid)))
        })
    }

    /// Whether `session` is parked here this boot, for its holder to start
    /// again, as the folders judge it: a park naming no boot, or on a
    /// machine that names none, is taken as this boot's.
    fn parked_here(&self, session: &str) -> bool {
        self.presences.get(session).is_some_and(|presence| {
            let began = presence
                .body
                .pointer("/owner/bootId")
                .and_then(Value::as_str);
            presence.elsewhere.is_none()
                && presence.body.get("state").and_then(Value::as_str) == Some("parked")
                && match (super::folders::boot_id(), began) {
                    (Some(boot), Some(began)) => boot == began,
                    _ => true,
                }
        })
    }

    /// Whether the parked presence kept of `session` gives way to
    /// `said`, the node's own presence of it, as the folders judge
    /// it: one of this machine's that says parked and names a writer
    /// that runs no more, whatever was said of its connection, naming
    /// the wake `said` names, where the node holds no presence of its
    /// own of the session. Nothing kept here is another machine's and
    /// not living, or stands by a verdict kept, so those two clauses
    /// are held by the folders' tests alone. A writer that doesn't
    /// live has ended, unless a test says it is still ending
    /// ([`Memory::leave_writer_ending`]), and one that names no
    /// process has none to ask of. What it answers is why the
    /// park stands, as the folders say it, or nothing where it gives
    /// way.
    fn stands_against_wake(&self, session: &str, said: &Value) -> Option<&'static str> {
        let wake = |body: &Value| {
            let wake = body.get("wake").and_then(Value::as_str);
            wake.filter(|wake| !wake.is_empty()).map(str::to_owned)
        };
        let presence = self.presences.get(session)?;
        let parked = presence.body.get("state").and_then(Value::as_str) == Some("parked");
        let writer = presence.body.pointer("/owner/pid");
        if presence.elsewhere.is_some() || !parked || writer.is_none() {
            return Some("");
        }
        let Some(its) = wake(&presence.body) else {
            return Some(super::PARK_NAMES_NO_WAKE);
        };
        match wake(said) {
            None => return Some(super::PARK_NAMES_A_WAKE_SAID_BELOW_NONE),
            Some(said) if said != its => return Some(super::PARK_NAMES_ANOTHER_WAKE),
            Some(_) => {}
        }
        if writer.and_then(Value::as_i64).is_some_and(|pid| pid <= 0) {
            return Some(super::PARK_NAMES_NO_PROCESS);
        }
        let ending = writer.and_then(Value::as_i64);
        if presence.lives || ending.is_some_and(|pid| self.ending.contains(&pid)) {
            return Some(super::PARKS_WRITER_NOT_ENDED);
        }
        self.own
            .contains(session)
            .then_some(super::PARK_OVER_A_HELD_PRESENCE)
    }

    /// Whether what is kept of `session` stands for one, as the folders
    /// judge a file: another machine's, or this machine's living and
    /// not said ended, parked in this boot, or woken.
    fn stands(&self, session: &str) -> bool {
        !self.owner_unread(session)
            && ((self.presences.contains_key(session) && !self.ended_here(session))
                || self.parked_here(session)
                || self.woken_here(session))
    }

    /// Whether what is kept of `session` here names an owner the
    /// folders couldn't read: one with no process number, or one that
    /// is no number a process has. A file of such facts is no presence
    /// to the folders, so nothing of it stands, whatever it says.
    fn owner_unread(&self, session: &str) -> bool {
        self.presences.get(session).is_some_and(|presence| {
            let owner = presence.body.get("owner").filter(|owner| !owner.is_null());
            presence.elsewhere.is_none()
                && owner.is_some_and(|owner| {
                    let pid = owner.get("pid").and_then(Value::as_i64);
                    pid.is_none_or(|pid| i32::try_from(pid).is_err())
                })
        })
    }

    /// The number of the process that wrote the presence kept of
    /// `session`, one of this machine's that doesn't live.
    fn writer_gone(&self, session: &str) -> i64 {
        let kept = self.presences.get(session);
        let kept = kept.expect("a presence is kept of the session");
        assert!(
            !kept.lives && kept.elsewhere.is_none(),
            "{session} is this machine's, and doesn't live"
        );
        let writer = kept.body.pointer("/owner/pid").and_then(Value::as_i64);
        writer.expect("its writer has a number")
    }

    /// Whether `session` is one a pi host here woke whose pi hasn't named
    /// itself yet, as the folders judge it ([`super::folders::woken`]).
    fn woken_here(&self, session: &str) -> bool {
        self.presences.get(session).is_some_and(|presence| {
            presence.elsewhere.is_none()
                && super::folders::woken(
                    &presence.body,
                    super::folders::boot_id().as_deref(),
                    super::folders::boot_began(),
                )
        })
    }
}

impl Store for Memory {
    fn message_ids(&self, since: i64) -> Vec<String> {
        // Every message here is put through this store, so each ask
        // names all it holds. The folders keep one listing between
        // asks while their watch stands, which names what they write
        // and what the watch tells of as soon, and a file no watch
        // told of up to half a minute late: nothing lies here that
        // this store wasn't told of, so it has no such wait.
        self.held()
            .messages
            .keys()
            .filter(|id| {
                id.split('-')
                    .next()
                    .and_then(|at| at.parse::<i64>().ok())
                    .is_some_and(|at| at >= since)
            })
            .cloned()
            .collect()
    }

    fn message(&self, id: &str) -> Option<Value> {
        // Waited on with the store let go, so only reads wait.
        let gate = self.held().gate.clone();
        if let Some(gate) = gate {
            let shut = gate.shut.lock().unwrap_or_else(PoisonError::into_inner);
            drop(
                gate.opened
                    .wait_while(shut, |shut| *shut)
                    .unwrap_or_else(PoisonError::into_inner),
            );
        }
        let mut held = self.held();
        held.messages_read += 1;
        held.messages.get(id).cloned()
    }

    fn put_message(&self, id: &str, body: &Value) -> io::Result<bool> {
        safe(id)?;
        let mut held = self.held();
        held.messages_put += 1;
        if held.messages.contains_key(id) {
            return Ok(false);
        }
        let to = body["to"].as_array().into_iter().flatten();
        if (to.filter_map(Value::as_str)).any(|to| held.untold.contains(to)) {
            return Err(io::Error::other(format!(
                "the message {id:?} is to a target a test has refused"
            )));
        }
        // As the folders keep one: no message says a session.
        let mut body = body.clone();
        body.as_object_mut().map(|fields| fields.remove("session"));
        held.messages.insert(id.to_owned(), body);
        held.tell(&Change::Message(id.to_owned()));
        Ok(true)
    }

    fn file_message(&self, id: &str, body: &Value) -> io::Result<bool> {
        safe(id)?;
        if sent_at(id).and_then(day_of).is_none() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!("the message {id:?} says no day to file it under"),
            ));
        }
        let mut held = self.held();
        if held.messages.contains_key(id) {
            return Ok(false);
        }
        // As the folders keep one: no message says a session. And
        // none is told of it.
        let mut body = body.clone();
        body.as_object_mut().map(|fields| fields.remove("session"));
        held.messages.insert(id.to_owned(), body);
        held.filed.insert(id.to_owned());
        Ok(true)
    }

    fn presence_moved(&self) -> u64 {
        self.held().presence_moved
    }

    fn reading_away(&self) -> Arc<Reading> {
        let readings = self.held().readings;
        assert!(
            readings == Readings::Made,
            "a reading fails outright, as it was asked to"
        );
        let reading = self.reading();
        let mut held = self.held();
        held.readings_away += 1;
        if held.moves_as_read {
            held.presence_moved += 1;
        }
        reading
    }

    fn reading(&self) -> Arc<Reading> {
        let gate = self.held().presences_gate.clone();
        Gate::pass(gate);
        // Read afresh each time, as the folders read while no watch stands,
        // so a fake's reading is never one older than its last change.
        let held = self.held();
        let unread = |session: &String| held.unread.contains(session);
        let given_up = |session: &String| held.given_up.contains(session);
        let read = |session: &String| !unread(session) && !given_up(session);
        let whole = !held.presences.keys().any(unread);
        let left_out = held.presences.keys().any(given_up);
        let presences = held
            .presences
            .iter()
            .filter(|(session, _)| read(session))
            .map(|(_, presence)| presence.clone())
            .map(|mut presence| {
                let owner = presence.body.pointer("/owner/pid").and_then(Value::as_i64);
                if presence.elsewhere.is_none()
                    && owner.is_some_and(|pid| held.ended.contains(&pid))
                {
                    presence.lives = false;
                }
                presence
            })
            .collect();
        let reading = if whole {
            Reading::new(presences)
        } else {
            Reading::short(presences)
        };
        Arc::new(Reading {
            left_out,
            ..reading
        })
    }

    fn ended(&self, pid: i32) {
        let mut held = self.held();
        held.ended.insert(pid.into());
        held.tell(&Change::Presence);
    }

    fn present(&self, pid: i32) {
        let mut held = self.held();
        if held.ended.remove(&pid.into()) {
            held.tell(&Change::Presence);
        }
    }

    fn claim(&self, machine: &str) -> io::Result<Option<Claim>> {
        let mut held = self.held();
        held.claims_tried += 1;
        if let Some(kind) = held.claims_fail {
            return Err(io::Error::new(kind, "the claim can't be asked for"));
        }
        if !held.claimed.insert(machine.to_owned()) {
            return Ok(None);
        }
        drop(held);
        let opened = &self.1.claimed;
        (opened.lock().unwrap_or_else(PoisonError::into_inner)).insert(machine.to_owned());
        Ok(Some(Box::new(Claimed {
            store: self.clone(),
            machine: machine.to_owned(),
        })))
    }

    fn claimed_here(&self) -> BTreeSet<String> {
        let claimed = self.1.claimed.lock();
        claimed.unwrap_or_else(PoisonError::into_inner).clone()
    }

    fn supersede(&self, machine: &str) -> io::Result<()> {
        let now = jiff::Timestamp::now().as_millisecond();
        let mut held = self.held();
        // As over folders, an ask writes its own mark over one that
        // holds none.
        let last = match held.last_asked(machine) {
            Err(error) if error.kind() == io::ErrorKind::InvalidData => None,
            read => read?,
        };
        let at = last.map_or(now, |last| now.max(last + 1));
        held.asks_garbled.remove(machine);
        held.superseded.insert(machine.to_owned(), at);
        Ok(())
    }

    fn superseded(&self, machine: &str) -> io::Result<Option<i64>> {
        self.held().last_asked(machine)
    }

    fn supersede_unproved(&self, machine: &str) -> io::Result<()> {
        let now = jiff::Timestamp::now().as_millisecond();
        let mut held = self.held();
        let last = held.superseded_unproved.get(machine).copied();
        let at = last.map_or(now, |last| now.max(last + 1));
        held.superseded_unproved.insert(machine.to_owned(), at);
        Ok(())
    }

    fn superseded_unproved(&self, machine: &str) -> io::Result<Option<i64>> {
        Ok(self.held().superseded_unproved.get(machine).copied())
    }

    fn keep_for_proved(&self, machine: &str) -> io::Result<Option<Claim>> {
        *(self.held().kept_for_proved)
            .entry(machine.to_owned())
            .or_default() += 1;
        Ok(Some(Box::new(KeptForProved {
            store: self.clone(),
            machine: machine.to_owned(),
        })))
    }

    fn kept_for_proved(&self, machine: &str) -> io::Result<bool> {
        Ok(self.held().kept_for_proved.contains_key(machine))
    }

    fn linked_until(&self, machine: &str) -> Option<i64> {
        self.held().linked.get(machine).copied()
    }

    fn mark_linked(&self, machine: &str, at: i64) -> io::Result<()> {
        self.held().linked.insert(machine.to_owned(), at);
        Ok(())
    }

    fn told_whole_until(&self, machine: &str) -> Option<i64> {
        self.held().told_whole.get(machine).copied()
    }

    fn mark_told_whole(&self, machine: &str, at: i64) -> io::Result<()> {
        self.held().told_whole.insert(machine.to_owned(), at);
        Ok(())
    }

    fn admitted_at(&self, machine: &str) -> Option<i64> {
        self.held().admitted.get(machine).copied()
    }

    fn held_back(&self, machine: &str, since: i64) -> BTreeSet<String> {
        let mut held = self.held();
        let ids = held.kept_back.entry(machine.to_owned()).or_default();
        ids.retain(|id| sent_since(id, since));
        ids.clone()
    }

    fn keep_held_back(&self, machine: &str, ids: &BTreeSet<String>, since: i64) -> io::Result<()> {
        let kept = ids.iter().filter(|id| sent_since(id, since)).cloned();
        self.held()
            .kept_back
            .insert(machine.to_owned(), kept.collect());
        Ok(())
    }

    fn keep_waited(&self, machine: &str, waited: Vec<super::Waited>) {
        self.held().waited.keep(machine, waited);
    }

    fn take_waited(
        &self,
        machine: &str,
        at_least: Option<std::time::Duration>,
    ) -> Vec<super::Waited> {
        self.held().waited.take(machine, at_least)
    }

    fn note_far_has(&self, machine: &str, id: &str, sent: bool) {
        self.1.far.note(machine, id, sent);
    }

    fn far_has(&self, id: &str) -> Option<super::FarEnds> {
        self.1.far.has(id)
    }

    fn hand_left(&self, machine: &str, leavings: super::Leavings) -> bool {
        self.held().watched.hand(machine, leavings)
    }

    fn left_to_watch(&self, machine: &str, holds: bool) -> Option<super::Leavings> {
        self.held().watched.take(machine, holds)
    }

    fn mark_admitted(&self, machine: &str, at: i64) -> io::Result<()> {
        self.held().admitted.insert(machine.to_owned(), at);
        Ok(())
    }

    fn let_in_by_word_at(&self, machine: &str) -> Option<i64> {
        self.held().by_word.get(machine).copied()
    }

    fn mark_let_in_by_word(&self, machine: &str, at: i64) -> io::Result<()> {
        self.held().by_word.insert(machine.to_owned(), at);
        Ok(())
    }

    fn apart_until(&self) -> Option<i64> {
        self.held().apart_until
    }

    fn mark_apart(&self, at: i64) -> io::Result<()> {
        self.held().apart_until = Some(at);
        Ok(())
    }

    fn mark_ended(&self, machine: &str, at: i64) -> io::Result<()> {
        self.held()
            .links_ended
            .entry(machine.to_owned())
            .or_default()
            .push(at);
        Ok(())
    }

    fn endings(&self, machine: &str, since: i64) -> usize {
        self.held()
            .links_ended
            .get(machine)
            .map_or(0, |ended| ended.iter().filter(|at| **at >= since).count())
    }

    fn refuse_link(&self, machine: &str, why: &str) -> io::Result<()> {
        self.held()
            .links_refused
            .insert(machine.to_owned(), why.to_owned());
        Ok(())
    }

    fn link_refused(&self, machine: &str) -> Option<String> {
        self.held().links_refused.get(machine).cloned()
    }

    fn link_admitted(&self, machine: &str) -> io::Result<()> {
        self.held().links_refused.remove(machine);
        Ok(())
    }

    fn copies_named(&self) -> Option<String> {
        self.held().copies_named.clone()
    }

    fn copies_dials_in(&self) -> Option<String> {
        self.held().copies_dials_in.clone()
    }

    fn reached_over(&self, way: &str) -> io::Result<Vec<String>> {
        Ok(self.held().named_over.get(way).cloned().unwrap_or_default())
    }

    fn keep_named_over(&self, way: &str, machine: &str) -> io::Result<()> {
        let machine = safe(machine)?;
        let mut held = self.held();
        let kept = held.named_over.remove(way).unwrap_or_default();
        held.named_over
            .insert(way.to_owned(), super::said_last(kept, machine));
        drop(held);
        Ok(())
    }

    fn forget_named_over(&self, way: &str, machine: &str) -> io::Result<()> {
        let mut held = self.held();
        if let Some(kept) = held.named_over.get_mut(way) {
            kept.retain(|name| name != machine);
            if kept.is_empty() {
                held.named_over.remove(way);
            }
        }
        drop(held);
        Ok(())
    }

    fn way_keeps(&self, machine: &str) -> bool {
        self.held()
            .named_over
            .values()
            .any(|kept| kept.iter().any(|kept| kept == machine))
    }

    fn put_tally(&self, machine: &str, tally: &Tally) -> io::Result<()> {
        self.held()
            .tallies
            .insert(machine.to_owned(), tally.clone());
        Ok(())
    }

    fn tally(&self, machine: &str) -> Option<Tally> {
        self.held().tallies.get(machine).cloned()
    }

    fn put_presence(&self, session: &str, machine: &str, body: &Value) -> io::Result<()> {
        let mut held = self.held();
        if body.get("session").and_then(Value::as_str) != Some(session) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "the presence names another session",
            ));
        }
        // As the folders settle a stub and its machine's own word.
        let (stubbed, whose) =
            held.presences
                .get(session)
                .map_or((super::Stubbed::Apart, None), |presence| {
                    let whose = presence.elsewhere.clone();
                    let stubbed =
                        super::Stubbed::of(whose.as_deref(), &presence.body, machine, body);
                    (stubbed, whose)
                });
        if stubbed == super::Stubbed::Replaces {
            // What the stub's teller held with it goes with it.
            if whose.is_some_and(|teller| held.holds_for(session, &teller)) {
                held.holdings.remove(session);
            }
        } else if held.presences.contains_key(session)
            && !held.carries(session, machine)
            && (!held.ended_here(session) || held.parked_here(session) || held.woken_here(session))
        {
            if let (super::Stubbed::Waits, Some(whose)) = (stubbed, &whose) {
                return Err(super::behind(session, machine, whose));
            }
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "not that machine's session",
            ));
        }
        // As the folders do: only the session's own machine can judge its
        // process, and a link carrying it has reached that machine.
        let mut body = body.clone();
        if let Some(fields) = body.as_object_mut() {
            fields.remove("owner");
            fields.remove("unreachableSince");
            fields.remove("unreachableSeen");
            fields.remove("unreachableSeenFor");
        }
        held.presences.insert(
            session.to_owned(),
            Presence {
                session: session.to_owned(),
                body: Arc::new(body),
                elsewhere: Some(machine.to_owned()),
                lives: true,
                unreachable_since: None,
            },
        );
        held.tell(&Change::Presence);
        Ok(())
    }

    fn keep_presence(&self, _session: &str, _machine: &str) -> io::Result<()> {
        // Memory holds no times, so there is nothing to say again.
        Ok(())
    }

    fn mark_unreachable(
        &self,
        session: &str,
        machine: &str,
        since: i64,
        seen: Option<i64>,
        at: i64,
    ) -> io::Result<()> {
        let mut held = self.held();
        if held.unreachable(session, machine, since, seen, at) {
            held.tell(&Change::Presence);
        }
        Ok(())
    }

    fn put_away_unreachable(&self, session: &str, machine: &str, at: i64) -> io::Result<()> {
        let mut held = self.held();
        if held.carries(session, machine)
            && let Some(presence) = held.presences.get_mut(session)
            && let Some(fields) = Arc::make_mut(&mut presence.body).as_object_mut()
            && let Some(seen) = fields
                .remove("unreachableSeen")
                .and_then(|seen| seen.as_i64())
        {
            // As the folders put it away: what this run saw joins what
            // earlier runs saw, read as no less than nothing.
            let earlier = fields
                .get("unreachableSeenFor")
                .and_then(Value::as_i64)
                .unwrap_or(0)
                .max(0);
            let all = earlier.saturating_add(at.saturating_sub(seen).max(0));
            fields.insert("unreachableSeenFor".to_owned(), Value::from(all));
            held.tell(&Change::Presence);
        }
        Ok(())
    }

    fn put_own_presence(&self, session: &str, body: &Value) -> io::Result<()> {
        let mut held = self.held();
        if body.get("session").and_then(Value::as_str) != Some(session) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "the presence names another session",
            ));
        }
        let mine = i64::from(std::process::id());
        // As the folders judge it: another machine's session, or one of
        // this machine's another process holds, living, parked or woken.
        if let Some(was) = held.presences.get(session)
            && (was.elsewhere.is_some()
                || was.body.pointer("/owner/pid").and_then(Value::as_i64) != Some(mine))
            && held.stands(session)
            && let Some(why) = held.stands_against_wake(session, body)
        {
            // The node's hold of it ends with this, as the folders' does.
            held.own.remove(session);
            let why = if why.is_empty() {
                String::new()
            } else {
                format!("; {why}")
            };
            return Err(super::refused_as_anothers(format!(
                "a session another process or machine holds{why}"
            )));
        }
        if let Some(kind) = held.own_refused.take() {
            return Err(io::Error::new(kind, "the presence can't be written"));
        }
        // As the folders refuse one whose facts don't read, which only
        // its state can make of what a worker says.
        if body
            .get("state")
            .is_some_and(|state| !state.is_string() && !state.is_null())
        {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "the presence doesn't read",
            ));
        }
        let mut body = body.clone();
        if let Some(fields) = body.as_object_mut() {
            fields.remove("machine");
            for kept in ["unreachableSince", "unreachableSeen", "unreachableSeenFor"] {
                fields.remove(kept);
            }
            fields.insert("owner".to_owned(), json!({"pid": mine}));
        }
        held.presences.insert(
            session.to_owned(),
            Presence {
                session: session.to_owned(),
                body: Arc::new(body),
                elsewhere: None,
                lives: true,
                unreachable_since: None,
            },
        );
        held.own.insert(session.to_owned());
        held.tell(&Change::Presence);
        Ok(())
    }

    fn remove_own_presence(&self, session: &str) -> io::Result<()> {
        let mut held = self.held();
        held.own.remove(session);
        let mine = i64::from(std::process::id());
        let owned = held.presences.get(session).is_some_and(|was| {
            was.elsewhere.is_none()
                && was.body.pointer("/owner/pid").and_then(Value::as_i64) == Some(mine)
        });
        if owned {
            held.presences.remove(session);
            held.tell(&Change::Presence);
        }
        Ok(())
    }

    fn remove_presence(&self, session: &str, machine: &str) -> io::Result<()> {
        let mut held = self.held();
        if let Some(kind) = held.removes_fail {
            held.removes_failed += 1;
            return Err(io::Error::new(kind, "the presence can't be removed"));
        }
        if held.carries(session, machine) {
            if let Some(presence) = held.presences.remove(session) {
                // The latest of each session a machine ran, as Folders
                // keeps it.
                held.gone.retain(|one| {
                    one.session != session || one.elsewhere.as_deref() != Some(machine)
                });
                held.gone.push(Presence {
                    lives: false,
                    unreachable_since: None,
                    ..presence
                });
            }
            let late = held.removes_fail_late;
            if late.is_none() && held.holds_for(session, machine) {
                held.holdings.remove(session);
            }
            held.tell(&Change::Presence);
            if let Some(kind) = late {
                held.removes_failed += 1;
                return Err(io::Error::new(kind, "its leases can't be let go"));
            }
        }
        Ok(())
    }

    fn gone(&self) -> Vec<Presence> {
        self.held().gone.clone()
    }

    fn holdings(&self) -> Vec<Value> {
        let gate = self.held().holdings_gate.clone();
        Gate::pass(gate);
        self.held().holdings.values().cloned().collect()
    }

    fn put_leases(&self, session: &str, machine: &str, leases: &[Value]) -> io::Result<()> {
        let mut held = self.held();
        let own = held
            .holdings
            .get(session)
            .is_some_and(|holding| holding.get("machine").is_none());
        if held.holdings.contains_key(session)
            && !held.holds_for(session, machine)
            && !(own && held.carries(session, machine))
        {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "not that machine's holding",
            ));
        }
        if leases.is_empty() {
            // Letting go of a holding that was never there is told
            // to no one, as the folders' store moves nothing for it.
            if held.holdings.remove(session).is_none() {
                return Ok(());
            }
        } else {
            let holding =
                serde_json::json!({"session": session, "leases": leases, "machine": machine});
            // Nor is one heard again as it stands, which the folders'
            // store writes nothing for.
            if held.holdings.get(session) == Some(&holding) {
                return Ok(());
            }
            held.holdings.insert(session.to_owned(), holding);
        }
        held.tell_leases();
        Ok(())
    }

    fn put_own_leases(&self, session: &str, leases: &[Value]) -> io::Result<()> {
        let mut held = self.held();
        let mine = i64::from(std::process::id());
        // As the folders judge it: one the store can't read says
        // nothing of whose the session is.
        if held.own.contains(session) && held.unread.contains(session) {
            let refused = io::Error::from(io::ErrorKind::PermissionDenied);
            return Err(super::presence_unread(session, &refused));
        }
        // The node holds the session, and what is kept over its
        // presence is its own, or nothing that reads, or another's
        // that stands for no session.
        let owned = held.own.contains(session)
            && held.presences.get(session).is_none_or(|was| {
                if was.body.pointer("/owner/pid").and_then(Value::as_i64) == Some(mine) {
                    was.elsewhere.is_none()
                } else {
                    !held.stands(session)
                }
            });
        if !owned {
            return Err(super::not_the_nodes(session));
        }
        let standing = held.holdings.get(session);
        if leases.is_empty() {
            if standing.is_some_and(|standing| super::own_holding(session, standing)) {
                held.holdings.remove(session);
                held.tell_leases();
            }
            return Ok(());
        }
        if let Some(anothers) =
            standing.and_then(|standing| super::anothers_holding(session, standing))
        {
            return Err(anothers);
        }
        held.holdings.insert(
            session.to_owned(),
            serde_json::json!({"session": session, "leases": leases}),
        );
        held.tell_leases();
        Ok(())
    }

    fn let_go_own_leases(&self, session: &str, wrote: &[Value]) -> io::Result<()> {
        let mut held = self.held();
        let stands = held.holdings.get(session).is_some_and(|standing| {
            super::own_holding(session, standing)
                && standing.get("leases").and_then(Value::as_array) == Some(&wrote.to_vec())
        });
        if stands {
            held.holdings.remove(session);
            held.tell_leases();
        }
        Ok(())
    }

    fn machines(&self) -> Vec<Machine> {
        let gate = self.held().machines_gate.clone();
        Gate::pass(gate);
        let held = self.held();
        held.machines
            .values()
            .map(|machine| {
                let mut machine = Machine {
                    worker: held.workers.contains(&machine.name),
                    ..machine.clone()
                };
                let left = held.left.get(&machine.name).copied();
                super::held_left(&mut machine, left);
                machine
            })
            .collect()
    }

    fn put_machine(&self, machine: &Machine) -> io::Result<()> {
        let mut held = self.held();
        if let Some(kind) = held.machines_fail {
            return Err(kind.into());
        }
        // As the folders store does, the put tells its change once, the
        // mark and the record both moved, so no watch it wakes reads the
        // one without the other.
        held.mark(&machine.name, machine.worker);
        held.machines.insert(machine.name.clone(), machine.clone());
        held.tell(&Change::Machine(machine.name.clone()));
        Ok(())
    }

    fn remove_machine(&self, machine: &str) -> io::Result<bool> {
        let mut held = self.held();
        // As the folders store does: a record not there is none that
        // went, whatever fails; the record alone goes, the marks
        // stand, and it is told only where one went.
        if !held.machines.contains_key(machine) {
            return Ok(false);
        }
        if let Some(kind) = held.machines_fail.or(held.machine_removals_fail) {
            return Err(kind.into());
        }
        held.machines.remove(machine);
        held.tell(&Change::Machine(machine.to_owned()));
        Ok(true)
    }

    fn mark_worker(&self, machine: &str, worker: bool) {
        let mut held = self.held();
        // As the folders store does: a worker admitted whose far end says
        // nothing of itself changes only here, so a mark that moves is told.
        if held.mark(machine, worker) {
            held.tell(&Change::Machine(machine.to_owned()));
        }
    }

    fn is_worker(&self, machine: &str) -> bool {
        self.held().workers.contains(machine)
    }

    fn mark_left(&self, machine: &str, at: jiff::Timestamp) {
        let mut held = self.held();
        // As the folders store does: the earliest stands, and a new one is
        // told.
        if held.left.get(machine).is_none_or(|kept| at < *kept) {
            held.left.insert(machine.to_owned(), at);
            held.tell(&Change::Machine(machine.to_owned()));
        }
    }

    fn forget_left(&self, machine: &str) {
        let mut held = self.held();
        if held.left.remove(machine).is_some() {
            held.tell(&Change::Machine(machine.to_owned()));
        }
    }

    fn left_at(&self, machine: &str) -> Option<jiff::Timestamp> {
        self.held().left.get(machine).copied()
    }

    fn told_carries(&self) -> BTreeMap<String, Vec<Value>> {
        let held = self.held();
        if held.told_unread {
            return BTreeMap::new();
        }
        let mut told = held.carries.clone();
        told.retain(|machine, _| !held.told_unread_of.contains(machine));
        told
    }

    fn told_carries_of(&self, machine: &str) -> io::Result<Vec<Value>> {
        let mut held = self.held();
        held.told_read += 1;
        if held.told_unread || held.told_unread_of.contains(machine) {
            held.told_failed += 1;
            return Err(io::Error::other(format!(
                "the carries {machine} told can't be read"
            )));
        }
        Ok(held.carries.get(machine).cloned().unwrap_or_default())
    }

    fn put_told_carries(&self, machine: &str, told: &[Value]) -> io::Result<()> {
        let mut held = self.held();
        if told.is_empty() {
            held.carries.remove(machine);
        } else {
            held.carries.insert(machine.to_owned(), told.to_vec());
        }
        held.tell(&Change::Carries(machine.to_owned()));
        Ok(())
    }

    fn changes(&self) -> io::Result<Changes> {
        let (sender, changes) = mpsc::unbounded_channel();
        self.held().told.push(sender);
        Ok(Changes {
            changes,
            keep: Box::new(()),
            beat: super::Beat::default(),
        })
    }
}
