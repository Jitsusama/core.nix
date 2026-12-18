//! A test that runs long, run behind its round.
//!
//! A round ends with its last test, and the next begins only then. On
//! 7 December vm-desktop-keeps-pace took 1355 to 1575 s in every round
//! a change to the desktop shell was in, where the round's other tests
//! were done in half that, and the round begun at 14:54 took 65
//! minutes: a merge then waited an hour to be judged, against the half
//! hour the net is held to.
//!
//! A test that runs `FROM` seconds or more (`State::lasted`) is handed to
//! the settler as its round begins. It runs beside the round's other
//! tests, as it would have, but the round ends without it and says
//! which tests go on behind it. What the test comes to is settled as a
//! round settles its own: a pass is said and clears a hold made since,
//! a stall is told, and a failure twice over or a flake hands on the
//! search or the list a round would have handed, in the run's place,
//! so each goes on the lane for its kind and within that lane's bound.
//!
//! One job a test is kept (`settling.rs`). A round that meets a run
//! still waiting behind an earlier round puts its own head in that
//! run's place, and one that meets a run under way leaves its head to
//! go once that ends, each from the base of the earliest, since
//! nothing has judged the test since; a run that passes moves the base
//! of the one that follows it to its own head. So a test runs no later
//! than a round would have run it, and no round waits on it. A test
//! with a run behind a round goes on behind the next, however long its
//! pass since took: handed to that round, what it came to there would
//! find the run's job in its way and be dropped.
//!
//! Left to the round: a test held, quarantined or listed, whose
//! failure the round writes where it stands, and one a search, a list
//! or a held test's run is kept for. A net that hands over to a new
//! build leaves a run behind a round as it leaves a search: its job is
//! kept, and the new build runs the test from its start.

use serde_json::json;

use super::settling::{Job, Settler};
use super::{
    Outcome, World, attempt, failed_twice, listed_on_main, newest_known, over, owner_of, stalled,
};
use crate::green::Came;
use crate::state::{State, now, short};

/// How long a test runs (`State::lasted`), in seconds, from which it
/// runs behind its round: fifteen minutes. It was twenty until 8 December, when
/// vm-desktop-looks, at 1165 s, kept the round at 953f2a19 going six
/// minutes past its next longest test, 795 s, and a merge waited 38
/// minutes to be judged. Not ten: eight tests of that round's 117 took
/// ten to fourteen minutes, more than run behind a round at once. The
/// time holds a test's wait for a builder, and one of the eight had
/// taken 890 s that evening.
pub const FROM: u64 = 15 * 60;

/// How many tests run behind their rounds at once, over the count a
/// round runs at, beside a round of more tests than that count from
/// its start; and so how many a round leaves behind it, its longest
/// first. On 8 December four tests' newest passes took fifteen
/// minutes or more (1960, 1450, 920 s, and 1095 s for vm-desktop-looks
/// in the round after the one above) and no round had moved all four.
/// It was three while two tests ran past twenty minutes, and four until
/// 14 December, when the round that ended at 11:34 held 37 tests of
/// fifteen minutes or more: four had a place here, 33 ran in the round,
/// and it stood 57 minutes. No more than eight: each is one more run a
/// machine may see from the net (`watch::most`), and at the highest
/// count a net takes that sum is 254 of the 256 callers a sandbox's
/// door to the nix store takes.
///
/// A test with no place here is left to its round, which says so.
/// The round at bb3dd6d8 that day ran on a machine whose load reached
/// 168, and fourteen tests passed in fifteen minutes or more; the
/// round after left all fourteen behind it, four at a time, where its
/// own sixteen at once would have judged them sooner.
///
/// A place is kept by the test that has it: one with a run behind an
/// earlier round follows it there whatever its length, so a round's
/// longest test may be the one with no place. And the bound is on
/// who comes in: a net that takes up more kept runs than this, as one
/// handed over by a build without the bound, runs them this many at a
/// time, and holds them for as long as rounds keep moving their tests.
pub const AT_ONCE: usize = 8;

/// Hand each of `tests` that runs long, or has a run behind an earlier
/// round, to `settler`, to run at `head` behind the round that compares
/// it with `base`, unless it is `left_be`: those it took, and the rest,
/// which the round runs. The longest is handed first, as the settler
/// takes only as many tests new to it as run behind a round at once.
pub fn hand(
    state: &State,
    settler: &Settler,
    (base, head): (&str, &str),
    tests: &[String],
    left_be: &dyn Fn(&str) -> bool,
) -> (Vec<String>, Vec<String>) {
    let lasted = state.lasted();
    let took = |test: &String| lasted.get(test).copied().unwrap_or(0);
    let mut long: Vec<&String> = tests
        .iter()
        .filter(|test| (took(test) >= FROM || settler.trails(test)) && !left_be(test))
        .collect();
    long.sort_by_key(|test| std::cmp::Reverse(took(test)));
    // A run handed may answer at once, as one read from the record
    // does, so the head is waited on before the first is handed.
    crate::green::handed(state, head, &[]);
    let mut unplaced = Vec::new();
    long.retain(|test| {
        let taken = settler.trail(Job::Trail {
            base: base.to_owned(),
            head: head.to_owned(),
            test: (*test).clone(),
            beside: tests.to_vec(),
        });
        // Refused for a search or a flake's list that waits for it,
        // the test is held; and where no test runs behind a round, as
        // in a watch of one, no place was asked for. A job that ends
        // between the two looks is told as a place refused.
        if !taken && settler.leaves_behind() && !settler.holds(test) {
            unplaced.push(test.as_str());
        }
        taken
    });
    if !unplaced.is_empty() {
        unplaced.sort_unstable();
        state.say(&format!(
            "running long with no place behind the round, where {} tests' runs wait or go \
             and {AT_ONCE} go at once, these run in it: {}",
            settler.behind(),
            unplaced.join(", ")
        ));
    }
    let (behind, ran): (Vec<String>, Vec<String>) =
        tests.iter().cloned().partition(|test| long.contains(&test));
    // A test handed may end before its round does, so the head waits
    // on each from here.
    crate::green::handed(state, head, &behind);
    (behind, ran)
}

/// Say that the round at `head` passed, having run `ran` itself with
/// `behind` handed to run behind it, and then what that makes of the
/// head's being green (`green.rs`). A test main keeps out at the
/// head, or that is a check there no more, can't be broken there;
/// where the checks can't be asked, it is taken to be one still.
pub fn passed_round(
    (world, state): (&dyn World, &State),
    head: &str,
    (behind, ran): (&[String], &[String]),
) {
    let passed = said(head, behind, &world.elsewhere(head));
    state.say(&over::beside(state, head, passed));
    let asked = |broken: &[String]| gone(world, head, broken);
    crate::green::passed_round(state, head, (behind, ran), &asked);
}

/// Which of `broken` can't be broken at `head`: those main keeps out
/// there, and those that are checks there no more, asked of a builder
/// once for them all, since each ask alone is an evaluation that the
/// round's own thread waits for. A check of a Mac is a check still, as
/// `has_check` has it, and a subtest is asked of by its whole test.
fn gone(world: &dyn World, head: &str, broken: &[String]) -> Vec<String> {
    let kept_out = world.quarantined(head);
    let (mut gone, rest): (Vec<String>, Vec<String>) = broken
        .iter()
        .cloned()
        .partition(|test| kept_out.contains(test));
    let whole = |test: &String| crate::subtests::whole(test).to_owned();
    let asks = |test: &&String| crate::macs::base_of(test).is_none();
    let mut asked: Vec<String> = rest.iter().filter(asks).map(whole).collect();
    asked.sort_unstable();
    asked.dedup();
    if asked.is_empty() {
        return gone;
    }
    let lacks = world.lacking(head, &asked).unwrap_or_default();
    let lacked = |test: &String| asks(&test) && lacks.contains(&whole(test));
    gone.extend(rest.into_iter().filter(lacked));
    gone
}

/// Tell `green.rs` that the round at `head` failed, with the tests of
/// `ran` that passed there, on a first run or a second, and those no
/// builder took. The next round compares with this head whatever
/// failed here, a folder's gate among it (`handed.rs`), so what
/// passed here mends what was broken.
pub fn failed_round(state: &State, head: &str, (ran, outcomes): (&[String], &[Outcome])) {
    let (passed, unsent) = passed_and_unsent(ran, outcomes);
    crate::green::failed_round(state, head, (&passed, &unsent));
}

/// Tell `green.rs` that the round at `head` ended with nothing
/// failed and a test of `ran` that no builder took. It is the next
/// round's base all the same, and that round is handed the test
/// (`handed.rs`): until 18 December the round was looked at again
/// at its own head, minute after minute, while main moved on.
pub fn unsent_round(state: &State, head: &str, (ran, outcomes): (&[String], &[Outcome])) {
    let (passed, unsent) = passed_and_unsent(ran, outcomes);
    crate::green::unsent_round(state, head, (&passed, &unsent));
}

/// The tests of `ran` that passed, on a first run or a second, and
/// those no builder took.
fn passed_and_unsent(ran: &[String], outcomes: &[Outcome]) -> (Vec<String>, Vec<String>) {
    let came = |as_one: &dyn Fn(Outcome) -> bool| -> Vec<String> {
        let tests = ran.iter().zip(outcomes);
        let tests = tests.filter(|(_, outcome)| as_one(**outcome));
        tests.map(|(test, _)| test.clone()).collect()
    };
    let passed = came(&|outcome| matches!(outcome, Outcome::Passed | Outcome::Flaky));
    (passed, came(&|outcome| outcome == Outcome::Unsent))
}

/// What a round that passed at `head` says, naming each test that goes
/// on behind it, and each of `elsewhere`, its tests with a pass counted
/// from another machine, with the machine (`elsewhere.rs`). With tests
/// behind it the line says the head isn't said green yet: until 14
/// December it said only that they went on, and was read as a green
/// (`green.rs`).
pub fn said(head: &str, behind: &[String], elsewhere: &[(String, String)]) -> String {
    let passed = format!("{} passed every check it changed", short(head));
    let elsewhere = crate::elsewhere::said(elsewhere);
    if behind.is_empty() {
        return passed + &elsewhere;
    }
    format!(
        "{passed} in the round, and isn't said green before these, which run long behind \
         it, end there: {}{elsewhere}",
        behind.join(", ")
    )
}

/// What is said where `test` passed at `head` behind its round, which
/// compared `head` with `base`. A test is handed as its round begins,
/// so it may pass while that round goes on, and the line then names a
/// head no round has ended at: on 8 December four such lines at
/// 75866ffc, thirteen minutes before its round passed, were read as
/// the round being past it. So the line says where the round goes on
/// still, with what it compares, as the round's own first line does.
/// It names no head as passed: the state keeps only the head the next
/// round compares with, which a round that failed sets too. A pass
/// counted from another machine names it, as its round's line would.
fn passed(state: &State, test: &str, (base, head): (&str, &str), on: Option<&str>) -> String {
    let said = format!(
        "{test} passed at {}, behind its round{}",
        short(head),
        on.map_or_else(String::new, |machine| format!(", on {machine}"))
    );
    if state.under_way().as_deref() != Some(head) {
        return said;
    }
    format!(
        "{said}, which goes on still, comparing {} with it",
        short(base)
    )
}

/// Run `test` at `head` behind its round, which compared `head` with
/// `base` and ran `beside`, and settle what it comes to as the round
/// would have, handing on the search or the list that takes. A run no
/// builder took, or one a held net meets, keeps its job, which the
/// next round takes up again.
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
    // A pass on a second run counts for its head as a first does.
    if outcome == Outcome::Flaky {
        crate::green::heard(state, head, test, Came::Passed);
    }
    match outcome {
        Outcome::Passed => {
            let elsewhere = world.elsewhere(head);
            let on = elsewhere.iter().find(|(ran, _)| ran == test);
            let on = on.map(|(_, machine)| machine.as_str());
            state.say(&passed(state, test, (base, head), on));
            crate::green::heard(state, head, test, Came::Passed);
            // A hold made since the test was handed is cleared as a
            // round's own pass clears one.
            if state.hold_of(test).is_some() {
                let how = format!("passes again at {}, behind its round", short(head));
                settler.write(|| settler.clear(test, head, &how))?;
            }
            settler.passed_behind(test, head)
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
        Outcome::Flaky => settler.hand_on(Job::Flaky {
            head: head.to_owned(),
            test: test.to_owned(),
            owner: owner(),
        }),
        Outcome::Failed if kept_out() => {
            crate::green::heard(state, head, test, Came::KeptOut);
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
        // Its failure is written to a hold that stands on it, and
        // otherwise the merge since `base` that broke it is searched
        // for, held and told, by the search handed on.
        Outcome::Failed => {
            failed_twice(state, settler, test, head)?;
            if listed_on_main(world, head, test) || settler.held_for(test) {
                return settler.trailed(test);
            }
            settler.hand_on(Job::Search {
                base: base.to_owned(),
                head: head.to_owned(),
                test: test.to_owned(),
            })
        }
        Outcome::Stalled => {
            stalled(state, head, test, owner())?;
            settler.trailed(test)
        }
    }
}
