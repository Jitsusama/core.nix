//! This machine's node told which window a join is in ([`Told`]),
//! and how far a join takes the words its node says reach its
//! session ([`Takes`]).

use std::path::{Path, PathBuf};
use std::time::Duration;

use tokio::io::{AsyncBufReadExt as _, AsyncWriteExt as _};

use super::listed::Says;
use super::{Target, Waits};
use crate::record::Window;
use crate::wire::{Reply, Request, Response};

/// How far a join takes the words that what answers at its node's
/// socket says reach its session from here. Either way it takes them
/// only of a connection whose far end the system says runs as the
/// join's own account ([`Over::account`](super::over::Over::account)): what a folder's path
/// says of a socket says nothing of what is connected to there, and
/// another account could else name a program run as this one
/// (our council 000103 of 9 December 2026).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Takes {
    /// At each try, from the first that follows words other than
    /// those it ran last, and where its session moved to another
    /// machine.
    AtEachTry,
    /// Only where its session moved to another machine. Every try
    /// at the machine it joins runs the words it was given, as a
    /// join through a room does: the way to the room may stand where
    /// no link of the node's own reaches the session's machine, and
    /// the node says no words once that link goes, so a way swapped
    /// for them would leave the window on words that reach nothing.
    WhereItMoved,
}

/// This machine's node told, by a join here, which window it is in,
/// for as long as this is kept: let go, the word goes with it.
pub struct Told(
    /// What tells the node, ended as this is let go.
    pub(super) tokio::task::JoinHandle<()>,
    /// The node told, the machine joined, the window and the waits
    /// between tellings: what the node is told of another session
    /// by ([`Told::of`]).
    (PathBuf, String, Window, Waits),
);

impl Drop for Told {
    fn drop(&mut self) {
        self.0.abort();
    }
}

impl Told {
    /// This word let go, and the node told that the same window
    /// joins `target` on the same machine, as [`tells`] tells it: a
    /// join led on is in the window it was in ([`Joining::led`](super::Joining::led)).
    pub(super) fn of(self, target: &Target) -> Self {
        let (node, on, window, waits) = self.1.clone();
        drop(self);
        tells(node, &on, target, window, waits)
    }
}

/// Tells the node at `node` that a join of `target` on `on` runs in
/// `window`, on a connection kept open for as long as the [`Told`]
/// answered is kept, as the node keeps the word only while that
/// connection stands. A node that goes is told again once it is
/// back, after a wait of `waits.first` doubling to `waits.most`, and
/// a part of a second more that this process's number sets, so the
/// joins of a node started again don't all ask it at once. The wait
/// begins again at `waits.first` only after a word the node kept for
/// `waits.held`: one it let go sooner waits on doubling, so a node
/// that takes each word and drops it is not asked every second by
/// every join on its machine. A node
/// that refuses the word, or is too old to know it, is told nothing
/// more. It runs on the runtime this is called within.
#[must_use]
pub fn tells(node: PathBuf, on: &str, target: &Target, window: Window, waits: Waits) -> Told {
    let (held, host, conversation) = match target.clone() {
        Target::Held(id) => (Some(id), None, None),
        Target::Hosted { host, conversation } => (None, Some(host), Some(conversation)),
    };
    let again = (node.clone(), on.to_owned(), window.clone(), waits);
    let ask = Request::Joined {
        on: on.to_owned(),
        held,
        host,
        conversation,
        window,
    };
    let apart = Duration::from_millis(u64::from(std::process::id() % 1000));
    let telling = tokio::spawn(async move {
        let mut wait = waits.first;
        loop {
            match told_to(&node, &ask).await {
                Heard::Kept(lines, _asked) => {
                    let kept = tokio::time::Instant::now();
                    // The node says nothing more; its going ends this.
                    // Read as bytes, so no line it says is held whole.
                    let mut says = lines.into_inner();
                    let _ = tokio::io::copy(&mut says, &mut tokio::io::sink()).await;
                    if kept.elapsed() >= waits.held {
                        wait = waits.first;
                    }
                }
                Heard::Refused => return,
                Heard::Unreached => {}
            }
            tokio::time::sleep(wait + apart).await;
            wait = (wait * 2).min(waits.most);
        }
    });
    Told(telling, again)
}

/// How a node took a join's word of its window.
enum Heard {
    /// It keeps it while the connection stands: what it says from
    /// then, which is nothing, and the half the word was written to,
    /// which held keeps the connection open.
    Kept(Says, tokio::net::unix::OwnedWriteHalf),
    /// It refused it, or answered otherwise.
    Refused,
    /// It couldn't be reached.
    Unreached,
}

/// What the node at `node` makes of `ask`.
async fn told_to(node: &Path, ask: &Request) -> Heard {
    let Ok(stream) = tokio::net::UnixStream::connect(node).await else {
        return Heard::Unreached;
    };
    let (reading, mut writing) = stream.into_split();
    let Ok(mut line) = serde_json::to_vec(ask) else {
        return Heard::Refused;
    };
    line.push(b'\n');
    if writing.write_all(&line).await.is_err() {
        return Heard::Unreached;
    }
    let mut lines = tokio::io::BufReader::new(reading).lines();
    let Ok(Some(first)) = lines.next_line().await else {
        return Heard::Unreached;
    };
    match serde_json::from_str::<Reply>(&first) {
        Ok(Ok(Response::Joined)) => Heard::Kept(lines, writing),
        _ => Heard::Refused,
    }
}
