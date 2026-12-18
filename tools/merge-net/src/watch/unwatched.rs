//! Rounds that don't end, told as a finding. A round that fails before
//! its tests run, as one does where main's checks can't be compared or
//! main can't be fetched, blames no merge and holds nothing: it says a
//! line in the net's log and is tried again two minutes on, for as long
//! as it fails. A round whose tests no builder takes ends and hands
//! them to the next (`handed.rs`); the next may find no builder
//! either, so it is counted here with those that don't end. No round
//! watches main meanwhile, and since 7 December a merge waits for no
//! round and for no one but its writer, so what guards main is this net
//! alone. Cadence says the net lags only once its head is three hours
//! old.
//!
//! The rounds that haven't ended are kept in `unwatched.json` in the
//! net's state, not in the net: a net restarts at every handover, and
//! one that kept the count itself would begin it again each time and
//! never tell. The file is there for as long as rounds go on not
//! ending, and is taken away by the first that ends.

use std::fs;
use std::path::PathBuf;

use serde_json::{Value, json};

use super::{Round, unasked};
use crate::state::{State, short};

/// How long rounds go on not ending, from when the first began, before
/// it is told: long enough for a builder to come back or a fetch to be
/// tried again a few times, and about two merges on a day main moves
/// every seven minutes.
pub const AFTER: u64 = 15 * 60;

/// How many rounds in a row don't end before it is told. One alone says
/// nothing, however long it took: the next may end.
pub const ROUNDS: u64 = 2;

/// The most of what a round said that a finding holds, as one line:
/// git and nix write it, and a finding is read by sessions.
const WHY: usize = 400;

/// Where the rounds that haven't ended are kept.
fn kept(state: &State) -> PathBuf {
    state.root.join("unwatched.json")
}

/// Whether the net wrote down, since `began`, that a hold starts nothing.
fn held_since(state: &State, began: u64) -> bool {
    // No file is no hold written down: the round was idle for nothing new.
    let held = fs::read_to_string(state.root.join("held.json")).ok();
    held.and_then(|text| serde_json::from_str::<Value>(&text).ok())
        .and_then(|held| held["at"].as_u64())
        .is_some_and(|at| at >= began)
}

/// Hears what a `round` that began at `times.0` came to at `times.1`,
/// says in the net's log why one didn't end, and gives the seconds the
/// net rests before the next. Once [`ROUNDS`] in a row haven't ended,
/// [`AFTER`] seconds or more after the first began, a finding says no
/// round watches main, once for those rounds. A round that ends takes
/// the count away; one a hold kept idle neither ends it nor adds to it,
/// since a hold starts nothing and mends nothing.
pub fn heard(state: &State, round: &Result<Round, String>, times: (u64, u64)) -> u64 {
    let (began, now) = times;
    let (rest, why) = match round {
        Ok(Round::Passed(_) | Round::Failed(_)) => return ended(state, 0),
        Ok(Round::Idle) if held_since(state, began) => return 60,
        Ok(Round::Idle) => return ended(state, 60),
        Ok(Round::Unfinished(head)) => (
            60,
            format!(
                "no builder took a test at {}, so the next round runs it at its own head",
                short(head)
            ),
        ),
        Err(why) => (120, why.clone()),
    };
    state.say(&why);
    // No file, or one that doesn't read, is no round before this one.
    let before = fs::read_to_string(kept(state)).ok();
    let before: Value = before
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default();
    let since = before["since"].as_u64().unwrap_or(began);
    let rounds = before["rounds"].as_u64().unwrap_or(0) + 1;
    let mut told = before["told"] == true;
    if !told && rounds >= ROUNDS && now.saturating_sub(since) >= AFTER {
        told = tell(state, &why, (since, rounds, now));
    }
    let keeps = json!({ "since": since, "rounds": rounds, "told": told, "at": now });
    if let Err(error) = crate::whole::write(&kept(state), &(keeps.to_string() + "\n")) {
        state.say(&format!(
            "the rounds that haven't ended couldn't be kept, so the next counts from \
             itself: {error}"
        ));
    }
    rest
}

/// A round ended, so no rounds stand unended: gives `rest` on.
fn ended(state: &State, rest: u64) -> u64 {
    match fs::remove_file(kept(state)) {
        Err(error) if error.kind() != std::io::ErrorKind::NotFound => state.say(&format!(
            "a round ended, and the rounds kept as not ending couldn't be taken away: {error}"
        )),
        _ => {}
    }
    rest
}

/// The head the rounds stand at, and the last that passed: the one a
/// round began on, or else the last one looked at or passed.
fn stands(state: &State) -> (String, Option<String>) {
    let (passed, seen) = state.heads();
    let commit = state
        .under_way()
        .or(seen)
        .or_else(|| passed.clone())
        .unwrap_or_default();
    (commit, passed)
}

/// Writes the finding of an outage of the net's machine that has
/// lasted long (`unasked.rs`), at the head the rounds stand at, and
/// gives the head no round watches past. It counts no round: the one
/// under way waits with its runs, and neither ends nor fails. Nix
/// answering again is said in the net's log, which is what ends it;
/// the finding's file stays as written.
pub fn away(state: &State, long: &unasked::Long) -> Result<String, String> {
    let (commit, passed) = stands(state);
    state.find_anew(&json!({
        "kind": "unwatched", "test": "net", "commit": commit, "passed": passed,
        "since": long.since, "runs": long.runs, "why": long.why(), "at": long.now,
    }))?;
    Ok(short(passed.as_deref().unwrap_or(&commit)).to_owned())
}

/// Writes the finding, at the head the rounds stand at. A finding like it
/// may stand at that head from rounds before a round that ended, so it
/// is written anew. Whether it was written: the log says it is told
/// only once it is, and one that couldn't be is tried at the next round.
fn tell(state: &State, why: &str, (since, rounds, now): (u64, u64, u64)) -> bool {
    let (commit, passed) = stands(state);
    let plain = |letter: char| if letter.is_control() { ' ' } else { letter };
    let why: String = why.chars().map(plain).take(WHY).collect();
    let told = state.find_anew(&json!({
        "kind": "unwatched", "test": "net", "commit": commit, "passed": passed,
        "since": since, "rounds": rounds, "why": why, "at": now,
    }));
    match &told {
        Ok(_) => state.say(&format!(
            "{rounds} rounds in a row haven't ended, the first begun {} min ago, so no round \
             watches main past {}: told as a finding",
            now.saturating_sub(since) / 60,
            short(passed.as_deref().unwrap_or(&commit))
        )),
        Err(error) => state.say(&format!(
            "{rounds} rounds in a row haven't ended, and the finding that says so couldn't \
             be written, so the next round tries again: {error}"
        )),
    }
    told.is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::Scratch;

    fn told(state: &State) -> Vec<Value> {
        let mut told: Vec<Value> = fs::read_dir(state.root.join("findings"))
            .unwrap()
            .map(|entry| {
                serde_json::from_str(&fs::read_to_string(entry.unwrap().path()).unwrap()).unwrap()
            })
            .collect();
        told.sort_by_key(|finding| finding["at"].as_u64());
        told
    }

    fn said(state: &State) -> String {
        fs::read_to_string(state.root.join("logs/net.log")).unwrap()
    }

    fn fails(why: &str) -> Result<Round, String> {
        Err(why.to_owned())
    }

    fn unsent() -> Round {
        Round::Unfinished("0123456789abcdef".to_owned())
    }

    #[test]
    fn rounds_that_fail_are_told_once_a_quarter_hour_after_the_first_began() {
        let state = Scratch::named("unwatched-told");
        state.set_heads("passed", "seen").unwrap();
        state.begin("began").unwrap();
        let failed = fails("changed-checks failed: error: attribute 'x' missing");
        // Each round takes ten seconds to fail, the first from 990.
        for now in [1000, 1130, 1260, 1889] {
            assert_eq!(
                heard(&state, &failed, (now - 10, now)),
                120,
                "a round that failed isn't tried again two minutes on"
            );
            assert_eq!(
                told(&state),
                Vec::<Value>::new(),
                "rounds failing for under a quarter hour, at {now}, were told"
            );
        }
        // Told at the quarter hour to the second, by whichever net hears
        // it: nothing but the state's folder carries the count.
        let rests = [
            heard(&state, &failed, (1880, 1890)),
            heard(&state, &failed, (2010, 2020)),
        ];
        assert_eq!(rests, [120, 120], "a round that tells rests otherwise");
        assert_eq!(
            told(&state),
            [json!({
                "kind": "unwatched", "test": "net", "commit": "began", "passed": "passed",
                "since": 990, "rounds": 5, "at": 1890,
                "why": "changed-checks failed: error: attribute 'x' missing",
            })],
            "five rounds failing over a quarter hour weren't told once, at the head they \
             began on, with when the first began and why"
        );
        let said = said(&state);
        assert!(
            said.contains(
                " 5 rounds in a row haven't ended, the first begun 15 min ago, so no round \
                 watches main past passed: told as a finding"
            ) && said.matches("told as a finding").count() == 1
                && said.matches("attribute 'x' missing").count() == 6,
            "the net's log doesn't say once that main is unwatched, and each round's \
             failure: {said}"
        );
        let kept: Value = serde_json::from_str(&fs::read_to_string(kept(&state)).unwrap()).unwrap();
        assert_eq!(
            kept,
            json!({ "since": 990, "rounds": 6, "told": true, "at": 2020 }),
            "what stands in the state while rounds don't end"
        );
    }

    #[test]
    fn an_outage_of_the_nets_machine_that_lasted_long_is_a_finding_at_the_rounds_head() {
        let state = Scratch::named("unwatched-away");
        state.set_heads("passed", "seen").unwrap();
        state.begin("began").unwrap();
        let long = unasked::Long {
            since: 53_261,
            runs: 3,
            now: 55_061,
        };
        assert_eq!(
            (away(&state, &long).as_deref(), told(&state)),
            (
                Ok("passed"),
                vec![json!({
                    "kind": "unwatched", "test": "net", "commit": "began", "passed": "passed",
                    "since": 53_261, "runs": 3, "at": 55_061,
                    "why": "this machine has not asked nix since 14:47:41Z: `nix store info` \
                            doesn't answer, 3 runs waiting on it, and main is unread since \
                            then. It is over once the net's log says 'this machine asks nix \
                            again'; until then, ask this machine's keeper to start its nix \
                            daemon",
                })],
            ),
            "an outage that lasted long wasn't written as one finding at the head a round \
             began on, with when it began and how many runs wait, or no head was given \
             to say main is unwatched past"
        );
    }

    #[test]
    fn rounds_that_stop_ending_again_at_the_same_head_are_told_again() {
        let state = Scratch::named("unwatched-again");
        state.set_heads("passed", "seen").unwrap();
        let failed = fails("no fetch");
        heard(&state, &failed, (0, 10));
        heard(&state, &failed, (900, 910));
        // A hold written down before the round began didn't keep it idle.
        state.held("an older hold", None).unwrap();
        let later = crate::state::now() + 100;
        assert_eq!(
            heard(&state, &Ok(Round::Idle), (later, later + 10)),
            60,
            "an idle round rests otherwise"
        );
        assert!(
            !kept(&state).exists(),
            "a round that ended left the rounds before it kept as not ending"
        );
        heard(&state, &failed, (2000, 2010));
        heard(&state, &failed, (2900, 2910));
        let told = told(&state);
        assert!(
            told.len() == 2
                && told[0]["commit"] == "seen"
                && told[1]["commit"] == "seen"
                && told[0]["since"] == 0
                && told[1]["since"] == 2000
                && told[1]["rounds"] == 2,
            "rounds that stopped ending a second time at one head weren't told again: \
             {told:?}"
        );
    }

    #[test]
    fn one_round_or_a_round_that_ends_tells_nothing_and_a_hold_neither_ends_nor_counts() {
        let state = Scratch::named("unwatched-untold");
        state.set_heads("passed", "seen").unwrap();
        let (passed, failed) = (Ok(Round::Passed("p".to_owned())), fails("no fetch"));
        let lost = Ok(Round::Failed("f".to_owned()));
        // What each round came to, when it began and ended, and the rest.
        let heard_so = [
            (&Ok(unsent()), (1000, 4600), 60),
            (&passed, (4660, 4700), 0),
            (&failed, (5000, 9000), 120),
            (&lost, (9100, 9200), 0),
            (&failed, (10000, 20000), 120),
        ];
        for (round, times, rests) in heard_so {
            assert_eq!(
                heard(&state, round, times),
                rests,
                "the rest after {round:?} isn't the one the net has kept"
            );
        }
        // A hold lands: the round it keeps idle is no round that ended,
        // and no round that didn't.
        state.held("a hold", None).unwrap();
        let held = crate::state::now();
        assert_eq!(
            heard(&state, &Ok(Round::Idle), (held, held + 60)),
            60,
            "a held round rests otherwise"
        );
        assert_eq!(
            told(&state),
            Vec::<Value>::new(),
            "one round that didn't end, or one a hold kept idle, was told as main unwatched"
        );
        assert_eq!(
            said(&state)
                .matches(
                    " no builder took a test at 0123456789ab, so the next round runs it at \
                     its own head"
                )
                .count(),
            1,
            "a round whose test wasn't sent isn't said"
        );
        // The second in a row, the hold apart, with no head a round
        // began on: told at the last head looked at, from the first's
        // beginning.
        assert_eq!(
            heard(&state, &Ok(unsent()), (20100, 23700)),
            60,
            "a round whose test wasn't sent rests otherwise once told"
        );
        let told = told(&state);
        assert!(
            told.len() == 1
                && told[0]["commit"] == "seen"
                && told[0]["since"] == 10000
                && told[0]["rounds"] == 2
                && told[0]["why"]
                    == "no builder took a test at 0123456789ab, so the next round runs it at \
                        its own head",
            "two rounds in a row that didn't end, a hold between them, weren't told at \
             the last head looked at: {told:?}"
        );
    }

    #[test]
    fn a_finding_that_cant_be_written_isnt_said_as_told_and_is_tried_again() {
        let state = Scratch::named("unwatched-unwritten");
        state.set_heads("passed", "seen").unwrap();
        let findings = state.root.join("findings");
        fs::remove_dir_all(&findings).unwrap();
        fs::write(&findings, "").unwrap();
        let long = fails(&format!("fatal: no fetch\nhint: {}", "x".repeat(1000)));
        heard(&state, &long, (0, 10));
        heard(&state, &long, (900, 910));
        let unwritten = said(&state);
        assert!(
            !unwritten.contains("told as a finding")
                && unwritten.contains(
                    " 2 rounds in a row haven't ended, and the finding that says so \
                     couldn't be written, so the next round tries again: "
                ),
            "a finding that wasn't written was said as told, or not said at all: {unwritten}"
        );
        fs::remove_file(&findings).unwrap();
        fs::create_dir_all(&findings).unwrap();
        heard(&state, &long, (1000, 1010));
        let told = told(&state);
        let why = told[0]["why"].as_str().unwrap_or_default();
        assert!(
            told.len() == 1
                && told[0]["rounds"] == 3
                && why.starts_with("fatal: no fetch hint: xxx")
                && why.chars().count() == WHY,
            "the finding wasn't written by the next round, or holds more than one line \
             of {WHY} letters of what the round said: {told:?}"
        );
    }
}
