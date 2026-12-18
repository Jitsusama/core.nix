//! A join here of a conversation a pi host on this machine holds,
//! said to this machine's node for as long as somebody is at it.
//! Such a conversation runs in no hold, so no holder counts the
//! terminals joined to it: its node counts the joins said to it,
//! and says that count of a sprout the conversation asks
//! (PROTOCOL.md's `Joined`).
//!
//! A join in a terminal is at it for as long as it runs. One that
//! is a hold's own program, as a window's session is, runs on with no
//! terminal joined to its hold, and nobody is at it then: it is said
//! only while that hold counts a terminal ([`Windows`]).

use std::path::Path;
use std::time::Duration;

use tokio::io::{AsyncBufReadExt as _, AsyncWriteExt as _};

use crate::record::Window;
use crate::rejoin::{self, Target, Waits, Windows};
use crate::ssh::By;
use crate::wire::{Reply, Request, Response};

/// Runs `joining`, a join here of `conversation` through the pi
/// host `host` of this machine, to its end, and answers what it
/// ended as; while it runs, the node at `node` is told of the join
/// whenever somebody is at it ([`tells`]). A join another
/// machine's link key asks is told so too: it is a view of the
/// conversation from that machine, counted by this machine's
/// node, where the conversation is. One whose key's words said,
/// as `by`, that it is an agent's there is told to no node: an
/// agent's view is nobody's, so it joins and is counted nowhere.
pub async fn told_while<T>(
    node: &Path,
    (host, conversation): (&str, &str),
    by: Option<By>,
    joining: impl Future<Output = T>,
) -> T {
    if by == Some(By::Agent) {
        return joining.await;
    }
    let telling = tells(node, host, conversation);
    tokio::pin!(joining, telling);
    tokio::select! {
        ended = &mut joining => ended,
        // The node is told nothing more: the join runs on untold.
        () = &mut telling => joining.await,
    }
}

/// Tells the node at `node` that this process joins `conversation`,
/// which the pi host `host` holds on this machine, in the window its
/// terminal names ([`window`]), for as long as this is polled and
/// somebody is at the join: always, of a join in a terminal; of one
/// that is a hold's own program, whenever that hold counts a
/// terminal joined to it, the word let go each time it counts none
/// and said again once it counts one ([`rejoin::tells`]). A join
/// named a hold that isn't its own, or one that says no count, is
/// said always too ([`Windows::counts`]).
///
/// The join names this machine as its node does, so the node is
/// asked its name first. One that can't be reached, or doesn't
/// answer within [`crate::follow::ANSWERS_WITHIN`], is asked again
/// after a second doubling to thirty, and a part of a second more
/// that this process's number sets, so the joins of a node started
/// again don't all ask it at once. One that answers anything but
/// its machine is asked nothing more and told of no join, and this
/// ends; otherwise it never does.
async fn tells(node: &Path, host: &str, conversation: &str) {
    let mut own = Windows::of_own_hold();
    let target = Target::Hosted {
        host: host.to_owned(),
        conversation: conversation.to_owned(),
    };
    let window = window(|name| std::env::var(name).ok());
    let waits = Waits::default();
    let apart = Duration::from_millis(u64::from(std::process::id() % 1000));
    let mut wait = waits.first;
    let here = loop {
        match named_by(node).await {
            Named::As(name) => break name,
            Named::Otherwise => return,
            Named::Unreached => {}
        }
        tokio::time::sleep(wait + apart).await;
        wait = (wait * 2).min(waits.most);
    };
    let tell = || rejoin::tells(node.to_owned(), &here, &target, window.clone(), waits);
    let counted = match own.as_mut() {
        Some(own) => own.counts().await,
        None => false,
    };
    if let Some(mut own) = own.filter(|_| counted) {
        loop {
            own.turns(true).await;
            let told = tell();
            own.turns(false).await;
            drop(told);
        }
    }
    let _told = tell();
    std::future::pending::<()>().await;
}

/// The window this join runs in, as the variables `named` gives name
/// it ([`crate::hold::attach::window_of`]). A terminal that names
/// none is a join all the same, so it is said as `unnamed`, by this
/// process's own number, which no other join here has while this
/// one stands.
fn window(named: impl Fn(&str) -> Option<String>) -> Window {
    let unnamed = || Window {
        terminal: "unnamed".to_owned(),
        id: std::process::id().to_string(),
        within: None,
        app_id: named("MYCELIUM_APP_ID").filter(|app_id| !app_id.is_empty()),
        joined_at: None,
    };
    crate::hold::attach::window_of(&named).unwrap_or_else(unnamed)
}

/// What a node said of its own machine's name.
enum Named {
    /// Its name.
    As(String),
    /// Something else than its machine, a refusal among them.
    Otherwise,
    /// Nothing: it couldn't be reached, or didn't answer in time.
    Unreached,
}

/// What the node at `node` names its own machine.
async fn named_by(node: &Path) -> Named {
    let asked = async {
        let stream = tokio::net::UnixStream::connect(node).await.ok()?;
        let (reading, mut writing) = stream.into_split();
        let mut line = serde_json::to_vec(&Request::Machine).ok()?;
        line.push(b'\n');
        writing.write_all(&line).await.ok()?;
        let mut lines = tokio::io::BufReader::new(reading).lines();
        lines.next_line().await.ok()?
    };
    let Ok(Some(answer)) = tokio::time::timeout(crate::follow::ANSWERS_WITHIN, asked).await else {
        return Named::Unreached;
    };
    match serde_json::from_str::<Reply>(&answer) {
        Ok(Ok(Response::Machine(machine))) => Named::As(machine.name),
        _ => Named::Otherwise,
    }
}
