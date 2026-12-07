//! Rounds that don't end, told as a finding. A round that fails before
//! its tests run, as one does where main's checks can't be compared or
//! main can't be fetched, blames no merge and holds nothing: it says a
//! line in the net's log and is tried again two minutes on, for as long
//! as it fails. So does a round whose tests no builder takes. Main goes
//! unwatched meanwhile, and since 7 December a merge waits for no round
//! and for no one but its writer, so what guards main is this net alone.
//! Cadence says the net lags only once its head is three hours old.

use serde_json::json;

use super::Round;
use crate::state::{State, short};

/// How long rounds go on not ending before it is told: long enough for
/// a builder to come back or a fetch to be tried again a few times,
/// and about two merges on a day main moves every seven minutes.
pub const AFTER: u64 = 15 * 60;

/// How many rounds in a row don't end before it is told, so that one
/// long round whose tests weren't taken, and then one more, say nothing.
pub const ROUNDS: u32 = 3;

/// The rounds in a row that haven't ended, and when the first was heard.
#[derive(Debug, Default)]
pub struct Unended {
    since: Option<u64>,
    rounds: u32,
}

impl Unended {
    /// Hears what a `round` came to at `now`, says in the net's log why
    /// one didn't end, and gives the seconds the net rests before the
    /// next. Once [`ROUNDS`] in a row haven't ended, over [`AFTER`]
    /// seconds or more, a finding says main is unwatched.
    pub fn heard(&mut self, state: &State, round: &Result<Round, String>, now: u64) -> u64 {
        let (rest, why) = match round {
            Ok(Round::Passed(_) | Round::Failed(_)) => {
                *self = Self::default();
                return 0;
            }
            Ok(Round::Idle) => {
                *self = Self::default();
                return 60;
            }
            Ok(Round::Unfinished(head)) => (
                60,
                format!(
                    "{} isn't done: a test wasn't sent, so it runs again",
                    short(head)
                ),
            ),
            Err(why) => (120, why.clone()),
        };
        state.say(&why);
        self.rounds += 1;
        let since = *self.since.get_or_insert(now);
        if self.rounds >= ROUNDS && now.saturating_sub(since) >= AFTER {
            self.tell(state, &why, since, now);
        }
        rest
    }

    /// Writes the finding, once for the head the rounds stand at: the
    /// one a round began on, or else the last one looked at or passed.
    fn tell(&self, state: &State, why: &str, since: u64, now: u64) {
        let (passed, seen) = state.heads();
        let commit = state
            .under_way()
            .or(seen)
            .or_else(|| passed.clone())
            .unwrap_or_default();
        if state.found("unwatched", "net", &commit) {
            return;
        }
        state.say(&format!(
            "{} rounds in a row haven't ended, the first {} min ago, so nothing watches main \
             past {}: told as a finding",
            self.rounds,
            now.saturating_sub(since) / 60,
            short(passed.as_deref().unwrap_or(&commit))
        ));
        let told = state.find(&json!({
            "kind": "unwatched", "test": "net", "commit": commit, "passed": passed,
            "since": since, "rounds": self.rounds, "why": why, "at": now,
        }));
        if let Err(error) = told {
            state.say(&error);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use serde_json::Value;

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

    fn fails(why: &str) -> Result<Round, String> {
        Err(why.to_owned())
    }

    #[test]
    fn rounds_that_fail_to_begin_are_told_once_a_quarter_hour_of_them_has_gone_by() {
        let state = Scratch::named("unwatched-told");
        state.set_heads("passed", "seen").unwrap();
        state.begin("began").unwrap();
        let mut unended = Unended::default();
        let failed = fails("changed-checks failed: error: attribute 'x' missing");
        for at in [1000, 1120, 1240, 1899] {
            assert_eq!(
                unended.heard(&state, &failed, at),
                120,
                "a round that failed isn't tried again two minutes on"
            );
            assert_eq!(
                told(&state),
                Vec::<Value>::new(),
                "rounds failing for under a quarter hour, at {at}, were told as main unwatched"
            );
        }
        unended.heard(&state, &failed, 1900);
        unended.heard(&state, &failed, 2020);
        assert_eq!(
            told(&state),
            [json!({
                "kind": "unwatched", "test": "net", "commit": "began", "passed": "passed",
                "since": 1000, "rounds": 5, "at": 1900,
                "why": "changed-checks failed: error: attribute 'x' missing",
            })],
            "five rounds failing over a quarter hour weren't told once, at the head they \
             began on, with when they began to fail and why"
        );
        let said = fs::read_to_string(state.root.join("logs/net.log")).unwrap();
        assert!(
            said.contains(
                " 5 rounds in a row haven't ended, the first 15 min ago, so nothing watches \
                 main past passed: told as a finding"
            ) && said.matches("told as a finding").count() == 1
                && said.matches("attribute 'x' missing").count() == 6,
            "the net's log doesn't say once that main is unwatched, and each round's \
             failure: {said}"
        );
    }

    #[test]
    fn a_round_that_ends_or_too_few_that_dont_tell_nothing() {
        let state = Scratch::named("unwatched-untold");
        state.set_heads("passed", "seen").unwrap();
        let mut unended = Unended::default();
        let unsent = Ok(Round::Unfinished("0123456789abcdef".to_owned()));
        // Two rounds an hour long whose tests weren't sent, and then
        // rounds that end, each of which begins the count again.
        let heard = [
            (&unsent, 1000, 60),
            (&unsent, 4600, 60),
            (&Ok(Round::Passed("p".to_owned())), 4700, 0),
            (&unsent, 5000, 60),
            (&fails("no fetch"), 9000, 120),
            (&Ok(Round::Idle), 9100, 60),
            (&fails("no fetch"), 9200, 120),
            (&unsent, 9900, 60),
            (&Ok(Round::Failed("f".to_owned())), 9950, 0),
            (&fails("no fetch"), 10000, 120),
            (&fails("no fetch"), 20000, 120),
        ];
        for (round, at, rests) in heard {
            assert_eq!(
                unended.heard(&state, round, at),
                rests,
                "the rest after {round:?} isn't the one the net has kept"
            );
        }
        assert_eq!(
            told(&state),
            Vec::<Value>::new(),
            "fewer than three rounds in a row that didn't end were told as main unwatched"
        );
        let said = fs::read_to_string(state.root.join("logs/net.log")).unwrap();
        assert!(
            said.matches(" 0123456789ab isn't done: a test wasn't sent, so it runs again")
                .count()
                == 4,
            "a round whose test wasn't sent isn't said each time: {said}"
        );
        // The third in a row, with no head a round began on: told at
        // the last head looked at.
        unended.heard(&state, &unsent, 20100);
        let told = told(&state);
        assert!(
            told.len() == 1
                && told[0]["commit"] == "seen"
                && told[0]["since"] == 10000
                && told[0]["rounds"] == 3
                && told[0]["why"]
                    == "0123456789ab isn't done: a test wasn't sent, so it runs again",
            "three rounds in a row that didn't end weren't told at the last head looked \
             at: {told:?}"
        );
    }
}
