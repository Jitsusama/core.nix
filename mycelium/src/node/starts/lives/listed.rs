//! The starts that began a hold, as the daemon interface's `start`
//! kind lists them.
//!
//! A start is answered the moment its holder holds, and what
//! becomes of the hold is known only later: a session names it, or
//! its program leaves and the book keeps how ([`super::ended`]). A
//! program that began a hold could hear of neither but by asking
//! again of every hold, over and over. So the newest start the book
//! holds of each hold is a record here: it says the hold and the
//! machine it landed on, when the start was asked, the session it
//! reopens where it said one, the first session that named its hold
//! once the book keeps one ([`super::first_session`]), and how its
//! hold ended once the book keeps that. It says nothing else a
//! start names: no folder,
//! program or title, and not the name it was asked under, which is
//! its asker's own word, as long as the asker made it.
//!
//! The key is the machine and the hold's id, `<machine>/<held>`. A
//! hold's id is unlike only the others of its own machine, and the
//! book keeps the starts of every machine, so two machines' holds
//! of one id are two records. A machine's name holds no `/`, so the
//! key splits one way, at its first.
//!
//! The kind's watchers are told as a start that began a hold is
//! kept, as the book keeps the first session that named a hold or
//! how a hold ended, and as it lets the newest start of a hold go.

use std::collections::BTreeMap;

use serde_json::{Value, json};
use tokio::sync::watch;

use super::landed;
use crate::daemon;
use crate::node::starts::{Kept, Starts};

/// The kind the starts that began a hold are listed as.
pub const KIND: &str = "start";

/// The fields of a record that move: how its hold ended and the
/// first session that named it, each said once the book keeps it.
pub const LIVE: [&str; 2] = ["ended", "first_session"];

/// What tells the kind's watchers that what it lists may have moved.
#[derive(Debug)]
pub(super) struct Told(watch::Sender<u64>);

impl Default for Told {
    fn default() -> Self {
        Self(watch::channel(0).0)
    }
}

impl Told {
    /// Tells them so. It is said under the book's lock, which a
    /// reading of the records takes, so none reads the book as it
    /// was before.
    pub(super) fn tell(&self) {
        self.0.send_modify(|told| *told = told.wrapping_add(1));
    }
}

/// The record of `start`, the newest the book holds of the hold
/// `held` on `machine`, under its key, heard when it was asked.
fn record((machine, held): (&str, &str), start: &Kept) -> (String, Value) {
    let id = format!("{machine}/{held}");
    let mut fields = json!({"held": held, "machine": machine, "at": start.at});
    let said = [
        ("reopens", start.reopens.as_ref().map(|opens| json!(opens))),
        ("ended", start.ended.as_ref().map(|ended| json!(ended))),
        (
            "first_session",
            start.first_session.as_ref().map(|first| json!(first)),
        ),
    ];
    for (name, value) in said {
        if let Some(value) = value {
            fields[name] = value;
        }
    }
    let record = daemon::record(KIND, &id, start.at, fields);
    (daemon::key(KIND, &id), record)
}

impl Starts {
    /// The starts that began a hold as the daemon interface holds
    /// them: the newest of each hold, a record a machine's hold,
    /// read under one hold of the book.
    pub(in crate::node) fn records(&self) -> BTreeMap<String, Value> {
        let book = self.lock();
        let began = |start: &&Kept| start.refused.is_none();
        let newest: BTreeMap<(&str, &str), &Kept> = (book.lines().filter(began))
            .filter_map(|start| Some((landed(start)?, start)))
            .collect();
        (newest.into_iter())
            .map(|(hold, start)| record(hold, start))
            .collect()
    }

    /// Told as what [`Self::records`] lists may have moved.
    pub(in crate::node) fn told(&self) -> watch::Receiver<u64> {
        self.lock().past.told.0.subscribe()
    }
}
