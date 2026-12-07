//! A test that runs long, run behind its round.
//!
//! A round ends with its last test, and the next begins only then. On
//! 7 December vm-desktop-keeps-pace took 1355 to 1575 s in every round
//! a change to the desktop shell was in, where the round's other tests
//! were done in half that, and the round begun at 14:54 took 65
//! minutes: a merge then waited an hour to be judged, against the half
//! hour the net is held to.
//!
//! A test whose newest pass took `FROM` seconds or more is handed to
//! the settler as its round begins. It runs beside the round's other
//! tests, as it would have, but the round ends without it and says
//! which tests go on behind it. What the test comes to is settled as a
//! round settles its own: a pass is said, a failure twice over has its
//! merge searched for and held, a flaky one is listed, a stall is told.
//!
//! One job a test is kept (`settling.rs`). A round that meets a run
//! still waiting behind an earlier round puts its own head in that
//! run's place, and one that meets a run under way leaves its head to
//! go once that ends, each from the base of the earliest, since
//! nothing has judged the test since. So a test runs no later than a
//! round would have run it, and no round waits on it.
//!
//! Left to the round: a test held, quarantined or listed, whose
//! failure the round writes where it stands, and one a search, a list
//! or a held test's run is kept for.

use serde_json::json;

use super::settling::{Job, Settler};
use super::{
    Outcome, World, ask_before_settling, attempt, failed_while_held, list_flaky_unless_mended,
    listed_on_main, newest_known, owner_of, search, settle, stalled,
};
use crate::state::{State, now, short};

/// How long a test's newest pass took, in seconds, from which it runs
/// behind its round: twenty minutes. A round's other tests are done in
/// ten to fifteen, so a shorter one costs the round little.
pub const FROM: u64 = 20 * 60;

/// How many tests run behind their rounds at once. Each takes a turn
/// among the round's own runs, and on 7 December two ran so long.
pub const AT_ONCE: usize = 3;

/// Hand each of `tests` that runs long to `settler`, to run at `head`
/// behind the round that compares it with `base`, unless it is
/// `left_be`: those it took, and the rest, which the round runs.
pub fn hand(
    state: &State,
    settler: &Settler,
    (base, head): (&str, &str),
    tests: &[String],
    left_be: &dyn Fn(&str) -> bool,
) -> (Vec<String>, Vec<String>) {
    let lasted = state.lasted();
    let taken = |test: &String| {
        lasted.get(test).is_some_and(|&seconds| seconds >= FROM)
            && !left_be(test)
            && settler.trail(Job::Trail {
                base: base.to_owned(),
                head: head.to_owned(),
                test: test.clone(),
                beside: tests.to_vec(),
            })
    };
    tests.iter().cloned().partition(taken)
}

/// What a round that passed at `head` says, naming each test that goes
/// on behind it.
pub fn said(head: &str, behind: &[String]) -> String {
    let passed = format!("{} passed every check it changed", short(head));
    if behind.is_empty() {
        return passed;
    }
    format!(
        "{passed} in the round; running long, these go on behind it: {}",
        behind.join(", ")
    )
}

/// Run `test` at `head` behind its round, which compared `head` with
/// `base` and ran `beside`, and settle what it comes to as the round
/// would have. A run no builder took, or one a held net meets, keeps
/// its job, which the next round takes up again.
pub fn run(
    settler: &Settler,
    (world, state): (&dyn World, &State),
    (base, head): (&str, &str),
    test: &str,
    beside: &[String],
) -> Result<(), String> {
    if world.held().is_some() {
        return Ok(());
    }
    state.say(&format!(
        "{test}, which runs long, runs at {} behind its round",
        short(head)
    ));
    let outcome = attempt(world, state, head, test);
    let listed = |commit: &str| world.quarantined(commit).iter().any(|kept| kept == test);
    let kept_out = || listed(head) || newest_known(world).is_some_and(|newest| listed(&newest));
    let owner = || owner_of(world, base, head, test, beside);
    match outcome {
        Outcome::Passed => {
            state.say(&format!(
                "{test} passed at {}, behind its round",
                short(head)
            ));
            settler.trailed(test)
        }
        Outcome::Unsent => {
            state.say(&format!(
                "no builder took {test} at {}, behind its round, so the next round takes it \
                 up again",
                short(head)
            ));
            Ok(())
        }
        Outcome::Flaky
            if kept_out() || settler.held_for(test) || state.found("flaky", test, head) =>
        {
            settler.trailed(test)
        }
        Outcome::Flaky => {
            let listed = list_flaky_unless_mended(world, state, head, test, owner());
            settler.write(|| listed.and_then(|()| settler.trailed(test)))
        }
        Outcome::Failed if kept_out() => {
            state.find(&json!({
                "kind": "failed-in-quarantine",
                "test": test,
                "commit": head,
                "owner_pr": owner(),
                "log": state.log(head, test, 2).display().to_string(),
                "at": now(),
            }))?;
            settler.trailed(test)
        }
        Outcome::Failed => failed(settler, (world, state), (base, head), test),
        Outcome::Stalled => {
            stalled(state, head, test, owner())?;
            settler.trailed(test)
        }
    }
}

/// Settle `test`, which failed twice at `head` behind its round: its
/// failure is written to a hold that stands on it, and otherwise the
/// merge since `base` that broke it is searched for, held and told.
fn failed(
    settler: &Settler,
    (world, state): (&dyn World, &State),
    (base, head): (&str, &str),
    test: &str,
) -> Result<(), String> {
    failed_while_held(state, settler, test, head)?;
    if listed_on_main(world, head, test) || settler.held_for(test) {
        return settler.trailed(test);
    }
    let found = search(world, state, base, head, test, &|| settler.splits())?;
    if let Some(found) = &found {
        ask_before_settling(world, state, head, found);
    }
    settler.write(|| {
        if let Some(found) = found {
            settle(world, state, base, head, found)?;
        }
        settler.trailed(test)
    })
}
