//! What the node that asked another machine to take a build answers its
//! asker.
//!
//! A harness taken is answered by the far machine itself. A machine that
//! takes mycelium answers only that it restarts, and may end its link
//! before even that crosses, so how its take ended is read from its
//! `taken` fact, as its link says it again: the asking node waits for
//! that fact to move and to name the build, on the watch its machines'
//! facts move, for at most [`BACK_WITHIN`].

use std::path::Path;
use std::time::Duration;

use serde_json::Value;
use tokio::sync::watch;

use super::{Kind, RESTARTING, Take};
use crate::link::starts::Unsent;
use crate::wire::{Reply, Response};

/// How long a machine restarting on a build has to say how its take
/// ended before its asker is told its link isn't back.
pub const BACK_WITHIN: Duration = Duration::from_secs(300);

/// What the asker of `take` on `machine` is answered, given what the
/// machine `said` to the ask, its `taken` fact from `before` the ask,
/// and that fact as `taken` reads it each time `moved` says the
/// machines' facts did.
///
/// A refusal is answered as said, and a harness's ending as said. A
/// machine that said it restarts, or one asked to take mycelium whose
/// link dropped before it answered, is answered by its `taken` fact once
/// that names the build and differs from the one before.
///
/// # Errors
///
/// When the machine refused, was never asked, or its fact hasn't said
/// how the take ended within [`BACK_WITHIN`].
pub async fn outcome(
    (machine, take): (&str, &Take),
    said: Result<Reply, Unsent>,
    before: Option<Value>,
    mut moved: watch::Receiver<u64>,
    taken: impl Fn() -> Option<Value>,
) -> Reply {
    let unheard = match said {
        Ok(Ok(Response::Taken(said))) if said["ended"] != RESTARTING => {
            return Ok(Response::Taken(said));
        }
        Ok(Ok(Response::Taken(_))) => None,
        Ok(Ok(other)) => {
            return Err(format!(
                "{machine} answered {other:?}, not how its take ended"
            ));
        }
        Ok(Err(why)) => return Err(why),
        Err(Unsent { why, sent: true }) if take.kind == Kind::Mycelium => Some(why),
        Err(unsent) => return Err(unsent.into()),
    };
    let settled = async {
        loop {
            let now = taken().filter(|now| names(now, &take.path) && Some(now) != before.as_ref());
            if let Some(now) = now {
                return now;
            }
            if moved.changed().await.is_err() {
                // A node that is stopping says nothing more.
                std::future::pending::<()>().await;
            }
        }
    };
    let path = take.path.display();
    match (tokio::time::timeout(BACK_WITHIN, settled).await, unheard) {
        (Ok(taken), _) => Ok(Response::Taken(taken)),
        (Err(_), None) => Err(format!(
            "{machine} said it restarts on {path}, and its link isn't back to say how that \
             ended after {BACK_WITHIN:?}; its `taken` fact says once it is"
        )),
        (Err(_), Some(why)) => Err(format!(
            "{machine} answered nothing ({why}), and its link isn't back to say whether it \
             took {path} after {BACK_WITHIN:?}; its `taken` fact says once it is"
        )),
    }
}

/// Whether the `taken` fact names the build at `path`.
fn names(taken: &Value, path: &Path) -> bool {
    taken["path"]
        .as_str()
        .is_some_and(|named| Path::new(named) == path)
}
