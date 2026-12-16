//! How a reader that runs as the worker's account says how it stands
//! as a source's receptor, `{"ReceptorSays": {...}}`, where it can't
//! write the node's own receptors' folder: on a worker machine the
//! node is an account of its own, so a record the reader wrote in its
//! own account's folder is read by nobody, and no receptor of that
//! machine shows among its cells.
//!
//! So the node writes the record itself, as a reader beside it would,
//! and only where its start line opens what cells sense on this socket
//! ([`Worker::senses`](super::Worker)), as it takes what was found. It
//! takes seven fields and no other: no item and no event, which only a
//! receptor beside its own person's node names, and no realm, the
//! record being the node's own realm's. The source is one the node
//! keeps what was found of: `changes`, or one its table of senses says.
//! Whose say it was is the kernel's word, the worker's account, said
//! on the node's log; the keeper's `pid` is the asker's word alone,
//! which marks the record off once no such process runs, so a wrong
//! one ends the record early and does no more. A source is said at
//! most [`MOST_A_MINUTE`] times within a minute and at most
//! [`MOST_SOURCES`] sources within one, the next refused so.

use std::collections::BTreeMap;
use std::path::PathBuf;

use serde::Deserialize;
use tokio::net::unix::OwnedWriteHalf;

use super::super::{Shared, write};
use super::asks::{Reply, Said};
use super::{Holdings, reads};
use crate::receptor::{self, Counts, Record, Source, State};
use crate::sense::{WORKER_SOCKET_SHUT, changes};
use crate::store::Store;

/// The most times a source is said within a minute: a reader reads
/// no oftener than every five seconds and says once a round.
pub(super) const MOST_A_MINUTE: u8 = 12;

/// The most sources said within a minute, more than any table of
/// senses a worker machine is started with says.
pub(super) const MOST_SOURCES: usize = 32;

/// How long a source's count of says stands from its first.
const WINDOW_SECS: i64 = 60;

/// How a receptor says it stands, as `mycelium receptors say` takes
/// it, of the fields that name no item.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Says {
    /// What it senses.
    source: String,
    /// How it stands.
    state: State,
    /// How often it reads, in seconds.
    every: u32,
    /// The process that keeps it, by the asker's word.
    pid: u32,
    /// Signals it brought in in the last hour.
    hour: u32,
    /// Signals it brought in today.
    today: u32,
    /// Of today's, those addressed to its person.
    addressed: u32,
}

/// How often each source was said, from the first say of its window.
#[derive(Debug, Default)]
pub(super) struct Paced(BTreeMap<String, (i64, u8)>);

impl Paced {
    /// Counts a say of `source` at `now`, in seconds, or why it is
    /// past the bound. A window that stood its minute is let go first,
    /// so the map holds no more than [`MOST_SOURCES`].
    fn take(&mut self, source: &str, now: i64) -> Result<(), String> {
        self.0.retain(|_, (from, _)| now - *from < WINDOW_SECS);
        if !self.0.contains_key(source) && self.0.len() >= MOST_SOURCES {
            return Err(format!(
                "a worker socket takes says of at most {MOST_SOURCES} receptors' sources a \
                 minute: say it again within the minute"
            ));
        }
        let (_, count) = self.0.entry(source.to_owned()).or_insert((now, 0));
        if *count >= MOST_A_MINUTE {
            return Err(format!(
                "a receptor of {source} is said at most {MOST_A_MINUTE} times a minute: say it \
                 again within the minute"
            ));
        }
        *count += 1;
        Ok(())
    }
}

/// Answers on `writing` the say `says`, where the node's start line
/// `opens` what cells sense on this socket.
pub(super) async fn answer<S: Store>(
    shared: &Shared<S>,
    holdings: &Holdings,
    opens: bool,
    says: Says,
    mut writing: OwnedWriteHalf,
) {
    let reply: Reply = if opens {
        written(shared, holdings, says).await
    } else {
        Err(WORKER_SOCKET_SHUT.to_owned())
    };
    let _ = write(&mut writing, &reply).await;
}

/// The record `says` written into the node's receptors' folder, or
/// why it isn't, judged whole before anything is written.
async fn written<S: Store>(shared: &Shared<S>, holdings: &Holdings, says: Says) -> Reply {
    let source = Source::of(&says.source)
        .filter(|_| says.source == changes::SOURCE || shared.sensing.tray.says(&says.source))
        .ok_or_else(|| {
            format!(
                "this node keeps a receptor of {} and of each source its table of senses says, \
                 and no other",
                changes::SOURCE
            )
        })?;
    let folder: PathBuf = shared
        .sensing
        .tray
        .receptors()
        .ok_or("this node keeps no receptors' folder")?
        .to_owned();
    let name = source.name().to_owned();
    let now = jiff::Timestamp::now();
    holdings
        .lock()
        .receptors_said
        .take(&name, now.as_second())?;
    let record = Record {
        source,
        realm: shared.realm.clone(),
        state: says.state,
        since: now,
        read_at: now,
        every: says.every,
        pid: says.pid,
        started: receptor::started_at(says.pid),
        counts: Counts {
            hour: says.hour,
            today: says.today,
            addressed: says.addressed,
        },
    };
    let realm = shared.realm.clone();
    let wrote = tokio::task::spawn_blocking(move || {
        receptor::write(&folder, &realm, record, &receptor::Here)
    });
    wrote
        .await
        .map_err(|error| error.to_string())?
        .map_err(|error| error.to_string())?;
    reads::told(format!(
        "the worker's account, by the kernel's word, said how its receptor of {name} stands"
    ));
    Ok(Said::Receptor)
}
