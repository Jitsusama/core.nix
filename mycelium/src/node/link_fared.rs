//! The words this node lays on a machine's record of its own view
//! of that machine: whether it is this one (`here`); of this one,
//! whether its boot's first look is over ([`super::first_look`]);
//! and of every other, where the `machine` kind is served, how this
//! node's link with it fared (`link`).
//!
//! By what a machine says of itself, a reader of the machines can't
//! tell one whose link drops again and again, or was refused, from
//! one that is only quiet. So every other machine's record says
//! `link`: `dropped_last_day`, how many links with it dropped in
//! the last day, and `refused`, where this node keeps a refusal
//! under that machine's name and admitted no link under it since,
//! holding `at`, when the last such refusal was kept (an instant in
//! UTC to the second, as every time a record says is an instant in
//! words). A refusal is kept under a machine's name where a hello
//! that said the name was weighed and not admitted, and under the
//! name this node held the way to where the end it reached there
//! said another name or none. Not every hello turned away is kept:
//! one that says a machine's name over a way new to that name,
//! while another way keeps it, is refused with nothing kept, so no
//! `refused` is no word that none was turned away. As a rule a link
//! a newer one took the place of is no drop, nor is one that ended
//! with its machine handed over, nor one this node let rest. A
//! machine this node keeps no drop of says `dropped_last_day` 0,
//! and one it keeps no refusal of says no `refused`; so does one
//! whose file can't be read as the kind is served. Why it was
//! refused is not said here: those words are in part the refused
//! end's own, and a worker's session reads this kind;
//! `mycelium health` says them of a machine out of reach.
//!
//! It is this node's word of its own link, from what its own store
//! keeps, laid on the record the daemon interface holds and on no
//! fact a link carries: two nodes may say different numbers of one
//! machine, each right of what it keeps. Any end can say a name,
//! so a `refused` may stand on the record of a machine whose own
//! link stands, and is weighed beside its `state`; and a link let
//! in on its hello's word alone, under a machine's name, ends a
//! `refused` there and has each of its drops counted there. Each
//! refusal kept is kept over the last, so `at` says how lately one
//! was kept and not since when. No change of `link` tells a
//! watch of the machines by itself: a watch is sent it at the
//! machines' next telling, which this node's own measure makes each
//! minute if nothing else does sooner.
//!
//! It is laid where the kind is served ([`Shared::machines_served`])
//! and not on the machines the networks are made of, which read none
//! of it: a refusal kept again would make them anew for nothing.
//! What it costs: for each other machine, each time the kind is
//! served, the file of its endings is read (a day's at the most)
//! and the file of its refusal is opened, as a rule to find none;
//! one that stands is read and opened once more for its time. With
//! twenty machines beside this one, forty opens a serving. A
//! serving is each get or list of the kind and each build for the
//! kind's watches; a worker's read of this machine's cells is none,
//! taking this machine's record as the node holds it. The
//! watches on this node's own socket share one build, one a second
//! at the most while the machines change, made under the daemon
//! interface's lock on what it built, as every kind's is. A watch
//! through a worker's socket shares none: each builds for itself,
//! at each telling and each time its ask is said again. Each
//! machine's files are its own, so no one read answers for all of
//! them. None is read while the node's lock on what it holds is
//! taken.

use std::collections::BTreeMap;
use std::sync::Arc;

use serde_json::{Map, Value, json};

use super::Shared;
use super::machines_read::AsOf;
use crate::store::Store;

/// How far back a drop of a link is counted: a day, in
/// milliseconds.
const COUNTED: i64 = 24 * 60 * 60 * 1000;

#[cfg(test)]
thread_local! {
    /// How many times this thread read how a link fared, for the
    /// test that holds a read of this machine's cells to none.
    pub(super) static LINKS_FARED: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
}

impl<S: Store> Shared<S> {
    /// Lays on `fields`, the record the daemon interface holds of
    /// `machine`, what every reader of the machines is given of this
    /// node's own view: whether it is this one (`here`) and, of this
    /// one, whether its boot's first look is over (`first_look_over`,
    /// [`Self::first_look_over`]).
    pub(super) fn lays_own_word(&self, machine: &str, fields: &mut Map<String, Value>) {
        let here = machine == self.machine;
        fields.insert("here".to_owned(), here.into());
        if here {
            let over = self.first_look_over();
            fields.insert("first_look_over".to_owned(), over.into());
        }
    }

    /// The machines as the `machine` kind is served: each as the
    /// node holds it ([`Self::machine_records`]), and every one but
    /// this machine's with how this node's link with it fared laid
    /// on it (`link`, [`Self::link_fared`]). An asker that waited
    /// until `as_of` is served a copy of the reading the kinds built
    /// as of it share ([`Self::machines_as_of`]).
    pub(super) fn machines_served(&self, as_of: AsOf) -> BTreeMap<String, Value> {
        let read = self.machines_as_of(as_of);
        let mut machines = Arc::try_unwrap(read).unwrap_or_else(|shared| (*shared).clone());
        for record in machines.values_mut() {
            let other = record.get("name").and_then(Value::as_str);
            let Some(other) = other.filter(|other| *other != self.machine) else {
                continue;
            };
            let fared = self.link_fared(other);
            record["link"] = fared;
        }
        machines
    }

    /// How this node's link with `machine` fared, as its store keeps
    /// it: `dropped_last_day`, how many dropped in the last day, and
    /// `refused`, where a refusal stands, saying when it was kept
    /// ([`refused_said`]).
    fn link_fared(&self, machine: &str) -> Value {
        #[cfg(test)]
        LINKS_FARED.set(LINKS_FARED.get() + 1);
        let since = jiff::Timestamp::now().as_millisecond() - COUNTED;
        let mut fared = json!({"dropped_last_day": self.store.endings(machine, since)});
        if let Some(at) = self.store.link_refused_at(machine) {
            fared["refused"] = refused_said(at);
        }
        fared
    }
}

/// What a record says of a refusal kept at `at`, whole seconds since
/// the epoch: `at` as an instant in UTC to the second, left out
/// where no instant says such a time, so a refusal the store dates
/// so is said all the same. One the store says no time of is not
/// said at all ([`Shared::link_fared`]).
pub(super) fn refused_said(at: i64) -> Value {
    jiff::Timestamp::from_second(at).map_or_else(|_| json!({}), |at| json!({"at": at.to_string()}))
}
