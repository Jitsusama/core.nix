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

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    /// What tern's asker is answered for a take of mycelium kestrel `said`
    /// this to, kestrel's `taken` fact being `before` and then, once told
    /// it moved, each of `then` in turn.
    async fn answered(
        said: Result<Reply, Unsent>,
        before: Option<Value>,
        then: Vec<Option<Value>>,
    ) -> Reply {
        let take = Take {
            kind: Kind::Mycelium,
            path: "/nix/store/qqq-mycelium".into(),
        };
        let (tells, moved) = watch::channel(0_u64);
        let fact = std::sync::Mutex::new(before.clone());
        let then = std::sync::Mutex::new(then.into_iter());
        let taken = || {
            // Each read past the first is one the watch woke: the fact has
            // moved on to the next it says.
            let now = fact.lock().expect("the fact").clone();
            if let Some(next) = then.lock().expect("what follows").next() {
                *fact.lock().expect("the fact") = next;
                tells.send_modify(|moved| *moved += 1);
            }
            now
        };
        outcome(("kestrel", &take), said, before, moved, taken).await
    }

    /// A `taken` fact of the build asked, ended as `ended` at `at`.
    fn fact(ended: &str, at: &str) -> Value {
        json!({"kind": "mycelium", "path": "/nix/store/qqq-mycelium", "ended": ended, "at": at})
    }

    #[tokio::test(start_paused = true)]
    async fn the_asker_of_a_restarting_machine_is_answered_by_its_fact_once_it_moves() {
        let restarting = || Ok(Ok(Response::Taken(fact("restarting", "12:00"))));
        let other = json!({"kind": "mycelium", "path": "/nix/store/rrr-mycelium", "ended": "took",
            "at": "11:00"});
        assert_eq!(
            answered(
                restarting(),
                Some(other.clone()),
                vec![Some(other.clone()), None, Some(fact("took", "12:01"))]
            )
            .await,
            Ok(Response::Taken(fact("took", "12:01"))),
            "a fact of another build, and none while its link is down, are waited past"
        );
        assert_eq!(
            answered(
                restarting(),
                Some(fact("took", "09:00")),
                vec![
                    Some(fact("took", "09:00")),
                    Some(fact("pointed back", "12:02"))
                ]
            )
            .await,
            Ok(Response::Taken(fact("pointed back", "12:02"))),
            "the same build taken before isn't read as this take's ending"
        );
        let dropped = Unsent {
            why: "the link to kestrel dropped before it answered".to_owned(),
            sent: true,
        };
        assert_eq!(
            answered(Err(dropped), None, vec![None, Some(fact("took", "12:03"))]).await,
            Ok(Response::Taken(fact("took", "12:03"))),
            "a link that dropped before its answer is one restarting, so the fact answers"
        );
    }

    // Paused, so the five minutes a link has to return are waited on no clock.
    #[tokio::test(start_paused = true)]
    async fn the_asker_is_told_a_link_isnt_back_after_five_minutes() {
        let restarting = Ok(Ok(Response::Taken(fact("restarting", "12:00"))));
        assert_eq!(
            answered(restarting, None, vec![None]).await,
            Err(
                "kestrel said it restarts on /nix/store/qqq-mycelium, and its link isn't back to \
                 say how that ended after 300s; its `taken` fact says once it is"
                    .to_owned()
            )
        );
    }

    #[tokio::test(start_paused = true)]
    async fn a_refusal_and_a_harness_taken_are_answered_as_the_machine_said_them() {
        let took = json!({"kind": "harness", "path": "/nix/store/qqq-mycelium", "ended": "took",
            "at": "12:00"});
        assert_eq!(
            answered(Ok(Ok(Response::Taken(took.clone()))), None, Vec::new()).await,
            Ok(Response::Taken(took)),
            "an ending said is the answer"
        );
        let refused = "kestrel takes a build only when asked over a link its key proved";
        assert_eq!(
            answered(Ok(Err(refused.to_owned())), None, Vec::new()).await,
            Err(refused.to_owned()),
            "a refusal is answered at once"
        );
        let unsent = Unsent {
            why: "no link reaches kestrel now".to_owned(),
            sent: false,
        };
        assert_eq!(
            answered(Err(unsent), None, Vec::new()).await,
            Err("no link reaches kestrel now".to_owned()),
            "a take never sent waits on nothing"
        );
    }
}
