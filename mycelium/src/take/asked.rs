//! What the node that asked another machine to take a build answers its
//! asker.
//!
//! A harness taken is answered by the far machine itself, and so is a
//! build of mycelium it runs by its link already. A machine that takes
//! any other build of mycelium answers only that it restarts, and may
//! end its link before even that crosses, so how its take ended is read
//! from its `taken` fact, as its link says it again; and a machine that
//! has the very build on trial, asked it by another first,
//! answers that ([`super::passed::ON_TRIAL`]), so that its trial's
//! ending is read from that fact too. The asking node waits for
//! that fact to move and to name the build, on the watch its machines'
//! facts move, for at most [`BACK_WITHIN`]. That is the sum of the
//! longest each part of a take may be from its answer to its fact, so a
//! part that lengthens lengthens it: the node's stop, the proof of a
//! build whose node stood linked, a build that won't stop, the longest
//! a link waits before it dials again, and the time between a link's
//! sayings of its machine, with [`SLACK`] for two starts.
//!
//! The node's stop is counted as long as a service manager allows one,
//! since that is what ends a node still draining what its machine
//! lends, whatever its own `--lends-drain-within` says. A machine
//! whose unit allows a stop longer may say its fact after its asker
//! was told it hasn't. Nor does the wait cover a take whose answer
//! never came: that machine may still be fetching the build, which has
//! ceilings of its own, and the asker is told so.
//!
//! The asking node knows the machine's fact only as its link last said
//! it, which may be behind. So where the machine said when it restarts,
//! a fact that ended before then is an earlier take's and is waited
//! past.

use std::path::Path;
use std::time::Duration;

use serde_json::Value;
use tokio::sync::watch;

use super::passed::ON_TRIAL;
use super::started::{LINKED_WITHIN, STOPS_WITHIN};
use super::{Kind, RESTARTING, Take};
use crate::link::KEEP_EVERY;
use crate::link::starts::Unsent;
use crate::node::REDIAL_MOST;
use crate::wire::{Reply, Response};

/// How long a machine restarting on a build has to say how its take
/// ended before its asker is told it hasn't: its node's stop, its
/// proof, a second stop where that fails, a dial and a link's saying.
pub const BACK_WITHIN: Duration = Duration::from_secs(
    STOPS_WITHIN.as_secs()
        + LINKED_WITHIN.as_secs()
        + STOPS_WITHIN.as_secs()
        + REDIAL_MOST.as_secs()
        + KEEP_EVERY.as_secs()
        + SLACK.as_secs(),
);

/// What two starts of a node are allowed within [`BACK_WITHIN`],
/// beyond the parts that have a ceiling of their own.
const SLACK: Duration = Duration::from_secs(30);

/// What the asker of `take` on `machine` is answered, given what the
/// machine `said` to the ask, its `taken` fact from `before` the ask,
/// and that fact as `taken` reads it each time `moved` says the
/// machines' facts did.
///
/// A refusal is answered as said, and a harness's ending as said. A
/// machine that said it restarts or has the build on trial, or one
/// asked to take mycelium whose link dropped before it answered, is
/// answered by its `taken` fact once that names the build, differs
/// from the one before and ended no earlier than the machine said so.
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
    let path = take.path.display();
    let (after, since) = match said {
        Ok(Ok(Response::Taken(said))) if said["ended"] == RESTARTING => {
            let saying = format!("{machine} said it restarts on {path}");
            (After::Said(saying), when(&said))
        }
        Ok(Ok(Response::Taken(said))) if said["ended"] == ON_TRIAL => {
            let saying = format!("{machine} said it has {path} on trial");
            (After::Said(saying), when(&said))
        }
        Ok(Ok(Response::Taken(said))) => return Ok(Response::Taken(said)),
        Ok(Ok(other)) => {
            return Err(format!(
                "{machine} answered {other:?}, not how its take ended"
            ));
        }
        Ok(Err(why)) => return Err(why),
        Err(Unsent { why, sent: true }) if take.kind == Kind::Mycelium => {
            (After::Unheard(why), None)
        }
        Err(unsent) => return Err(unsent.into()),
    };
    let settled = async {
        loop {
            let now = taken().filter(|now| {
                names(now, &take.path) && Some(now) != before.as_ref() && !ended_before(now, since)
            });
            if let Some(now) = now {
                return now;
            }
            if moved.changed().await.is_err() {
                // A node that is stopping says nothing more.
                std::future::pending::<()>().await;
            }
        }
    };
    match (tokio::time::timeout(BACK_WITHIN, settled).await, after) {
        (Ok(taken), _) => Ok(Response::Taken(taken)),
        (Err(_), After::Said(saying)) => Err(format!(
            "{saying}, and its `taken` fact hasn't said how that ended after {BACK_WITHIN:?}; \
             it says once its link is back"
        )),
        (Err(_), After::Unheard(why)) => Err(format!(
            "{machine} answered nothing ({why}), and its `taken` fact hasn't said whether it \
             took {path} after {BACK_WITHIN:?}; it may still be fetching it, and says once \
             its take has ended and its link is back"
        )),
    }
}

/// What a machine's `taken` fact is waited on after.
enum After {
    /// What the machine said of the take, in this node's words: that
    /// it restarts on the build, or has it on trial.
    Said(String),
    /// Why no answer came from a machine that was asked.
    Unheard(String),
}

/// Whether the `taken` fact names the build at `path`.
fn names(taken: &Value, path: &Path) -> bool {
    taken["path"]
        .as_str()
        .is_some_and(|named| Path::new(named) == path)
}

/// When what a machine said of a take says it was, where it says so in
/// a way this build reads.
fn when(said: &Value) -> Option<jiff::Timestamp> {
    said["at"].as_str()?.parse().ok()
}

/// Whether the `taken` fact ended before `since`, the moment its
/// machine said it restarts, and so is an earlier take's. One that
/// doesn't say when, or a machine that didn't, is never known to be.
fn ended_before(taken: &Value, since: Option<jiff::Timestamp>) -> bool {
    since.is_some_and(|since| when(taken).is_some_and(|ended| ended < since))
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
        answered_of(Kind::Mycelium, said, before, then).await
    }

    /// As [`answered`], for a take of a build of `kind`.
    async fn answered_of(
        kind: Kind,
        said: Result<Reply, Unsent>,
        before: Option<Value>,
        then: Vec<Option<Value>>,
    ) -> Reply {
        let take = Take {
            kind,
            path: "/nix/store/qqq-mycelium".into(),
            onward: crate::take::Onward::No,
            named: false,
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

    /// A `taken` fact of the build asked, ended as `ended` at `at`, an
    /// hour and a minute of one day.
    fn fact(ended: &str, at: &str) -> Value {
        json!({"kind": "mycelium", "path": "/nix/store/qqq-mycelium", "ended": ended,
            "at": format!("2026-12-01T{at}:00Z")})
    }

    // Each of these is another part of the node's to set. The wait is
    // their sum with its slack, so one lengthened lengthens it and
    // fails nothing here. This fails for a part left out of the sum or
    // counted otherwise, and for the proof of a build whose node stood
    // alone made longer than that of one whose node stood linked, which
    // is the proof the sum counts.
    #[test]
    fn the_wait_on_a_fact_outlasts_all_a_take_may_take_to_say_one() {
        use crate::lend::lender::LENDS_DRAIN_WITHIN;
        use crate::take::started::PROVEN_WITHIN;
        assert!(
            STOPS_WITHIN >= LENDS_DRAIN_WITHIN,
            "a node's stop is counted as long as a stop is allowed, which the drain a node \
             is given unless told another ends within"
        );
        let proof = LINKED_WITHIN.max(PROVEN_WITHIN);
        let longest = STOPS_WITHIN + proof + STOPS_WITHIN + REDIAL_MOST + KEEP_EVERY;
        assert_eq!(
            BACK_WITHIN,
            longest + SLACK,
            "a stop of the node, the longer proof of a build, a build that won't stop, the \
             longest wait before a dial and a link's next saying come to {longest:?}, which \
             the wait is with its slack"
        );
    }

    /// A link that dropped once the ask was sent, before its answer.
    fn dropped() -> Unsent {
        Unsent {
            why: "the link to kestrel dropped before it answered".to_owned(),
            sent: true,
        }
    }

    #[tokio::test(start_paused = true)]
    async fn the_asker_of_a_restarting_machine_is_answered_by_its_fact_once_it_moves() {
        let restarting = || Ok(Ok(Response::Taken(fact("restarting", "12:00"))));
        let other = json!({"kind": "mycelium", "path": "/nix/store/rrr-mycelium", "ended": "took",
            "at": "2026-12-01T11:00:00Z"});
        let harness = json!({"kind": "harness", "path": "/nix/store/sss-harness", "ended": "took",
            "at": "2026-12-01T12:01:00Z"});
        assert_eq!(
            answered(
                restarting(),
                Some(other.clone()),
                vec![
                    Some(other),
                    None,
                    Some(harness),
                    Some(fact("took", "12:01"))
                ]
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
        assert_eq!(
            answered(
                Err(dropped()),
                None,
                vec![None, Some(fact("took", "12:03"))]
            )
            .await,
            Ok(Response::Taken(fact("took", "12:03"))),
            "a link that dropped before its answer is one restarting, so the fact answers"
        );
    }

    #[tokio::test(start_paused = true)]
    async fn an_ending_from_before_the_machine_said_it_restarts_is_an_earlier_takes() {
        let restarting = Ok(Ok(Response::Taken(fact("restarting", "12:00"))));
        assert_eq!(
            answered(
                restarting,
                None,
                vec![
                    None,
                    Some(fact("pointed back", "11:59")),
                    Some(fact("took", "12:00"))
                ]
            )
            .await,
            Ok(Response::Taken(fact("took", "12:00"))),
            "an ending this node hadn't heard of when it asked is waited past"
        );
    }

    // Paused, so the wait a fact has to say within is waited on no clock.
    #[tokio::test(start_paused = true)]
    async fn the_asker_is_told_the_fact_hasnt_said_once_the_wait_on_it_is_over() {
        let restarting = Ok(Ok(Response::Taken(fact("restarting", "12:00"))));
        assert_eq!(
            answered(restarting, None, vec![None]).await,
            Err(
                "kestrel said it restarts on /nix/store/qqq-mycelium, and its `taken` fact \
                 hasn't said how that ended after 630s; it says once its link is back"
                    .to_owned()
            )
        );
        assert_eq!(
            answered(Err(dropped()), None, vec![None]).await,
            Err(
                "kestrel answered nothing (the link to kestrel dropped before it answered), \
                 and its `taken` fact hasn't said whether it took /nix/store/qqq-mycelium \
                 after 630s; it may still be fetching it, and says once its take has ended \
                 and its link is back"
                    .to_owned()
            )
        );
    }

    // A machine passed the build it has on trial takes nothing and says
    // only that, so how the trial ends is its `taken` fact's to say,
    // as it is of a machine that restarts: answered as the machine said
    // it, the one that passed the build on would ask the next while
    // this one's trial still ran.
    #[tokio::test(start_paused = true)]
    async fn the_asker_of_a_machine_with_the_build_on_trial_is_answered_by_its_fact() {
        let on_trial = || Ok(Ok(Response::Taken(fact("on trial", "12:00"))));
        assert_eq!(
            answered(
                on_trial(),
                Some(fact("took", "09:00")),
                vec![
                    Some(fact("took", "09:00")),
                    Some(fact("pointed back", "11:59")),
                    Some(fact("took", "12:01"))
                ]
            )
            .await,
            Ok(Response::Taken(fact("took", "12:01"))),
            "how the trial ended answers, and no ending from before the room said so"
        );
        assert_eq!(
            answered(on_trial(), None, vec![None]).await,
            Err(
                "kestrel said it has /nix/store/qqq-mycelium on trial, and its `taken` fact \
                 hasn't said how that ended after 630s; it says once its link is back"
                    .to_owned()
            )
        );
    }

    #[tokio::test(start_paused = true)]
    async fn a_harness_whose_link_dropped_waits_on_no_fact() {
        assert_eq!(
            answered_of(Kind::Harness, Err(dropped()), None, vec![None]).await,
            Err("the link to kestrel dropped before it answered".to_owned()),
            "only a machine taking mycelium ends its link by taking"
        );
        assert_eq!(
            answered(Ok(Ok(Response::Machines(Vec::new()))), None, Vec::new()).await,
            Err("kestrel answered Machines([]), not how its take ended".to_owned()),
            "an answer that is no ending is said as it was"
        );
    }

    #[tokio::test(start_paused = true)]
    async fn a_refusal_and_a_harness_taken_are_answered_as_the_machine_said_them() {
        let took = json!({"kind": "harness", "path": "/nix/store/qqq-mycelium", "ended": "took",
            "at": "2026-12-01T12:00:00Z"});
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
