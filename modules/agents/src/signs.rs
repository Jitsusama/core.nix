//! What Health's checks read of what another program already judges,
//! each by that program's own judgement and never a second rule: the
//! node's receptors by the state it says of each, and the budgets by
//! the two lines spend-watch's own Budgets row is made by. A source
//! that is silent, too old to be a reading of now, or says a word this
//! doesn't know gives no reading, and its check says "…".

use serde_json::Value;
use system::record::Health;

use crate::clock;
use crate::health::Reading;
use crate::spoken::Spoken;

/// How old spend-watch's budgets may be and still be a reading of now:
/// what `spend-watch budgets` trusts its own file by (its
/// `daemon::FAILING`, two of its five-minute passes and a minute).
const BUDGETS_STALE_MS: i64 = 11 * 60 * 1000;

/// The version of spend-watch's budgets this reads.
const BUDGETS_VERSION: u64 = 1;

/// Receptors, by the state the node says of each (`receptor` records,
/// mycelium's receptors.md): one `failing` is bad, one `off` is worth a
/// look, and `reading` and `quiet` are well. A state this doesn't know
/// is not read, so with nothing ill and one such the check isn't read
/// either: all are not known to take in.
#[must_use]
pub fn receptors<'a>(
    spoken: &Spoken,
    receptors: impl Iterator<Item = &'a Value>,
) -> Option<Reading> {
    let (mut failing, mut off, mut unknown, mut well) = (0_usize, 0_usize, 0_usize, 0_usize);
    for receptor in receptors {
        match receptor["state"].as_str() {
            Some("failing") => failing += 1,
            Some("off") => off += 1,
            Some("reading" | "quiet") => well += 1,
            _ => unknown += 1,
        }
    }
    let ill = failing + off;
    if ill > 0 {
        let health = if failing > 0 {
            Health::Bad
        } else {
            Health::Watch
        };
        let count = spoken.whole(ill);
        let said = spoken.say("agents:health:receptors/bad", &[("count", &count)]);
        return Some(Reading::new(health, said));
    }
    if unknown > 0 {
        return None;
    }
    let said = if well == 0 {
        spoken.none()
    } else {
        spoken.word("agents:health:receptors/good")
    };
    Some(Reading::new(Health::Good, said))
}

/// How one budget stands by its allowances, as spend-watch's Budgets
/// row judges it (its standing.rs `over` and collection.rs
/// `allowance_role`): over where one is refused or reached, past its
/// warning where one's share is at its `warn` or beyond, and worth a
/// look too where its feed reads other than fine, since a feed signed
/// out has no allowance read and would else read well.
fn budget(budget: &Value) -> Health {
    let allowances = budget["allowances"].as_array();
    let allowances = || allowances.into_iter().flatten();
    let share = |allowance: &Value| allowance["nearest"].as_f64();
    let over = |allowance: &Value| {
        allowance["state"] == "refused" || share(allowance).is_some_and(|share| share >= 1.0)
    };
    let warned = |allowance: &Value| {
        let warn = allowance["warn"].as_f64();
        share(allowance)
            .zip(warn)
            .is_some_and(|(share, warn)| share >= warn)
    };
    let feed = budget["health"].as_str();
    if allowances().any(over) {
        Health::Bad
    } else if allowances().any(warned) || feed.is_some_and(|feed| feed != "fine") {
        Health::Watch
    } else {
        Health::Good
    }
}

/// Budgets, from spend-watch's `budgets.json` as it stands at `now_ms`:
/// the worst of its budgets, in that budget's own words, its label, how
/// it stands and what its nearest allowance's feed says of it. No
/// reading where the file is of another version, older than
/// [`BUDGETS_STALE_MS`] or ahead of the clock. While the screen is
/// `sharing`, how it stands is left out, since it may say an amount.
#[must_use]
pub fn budgets(spoken: &Spoken, budgets: &Value, sharing: bool, now_ms: i64) -> Option<Reading> {
    if budgets["v"].as_u64() != Some(BUDGETS_VERSION) {
        return None;
    }
    let age = now_ms - clock::ms_of(&budgets["at"])?;
    if !(0..=BUDGETS_STALE_MS).contains(&age) {
        return None;
    }
    // Spend-watch lists them nearest first, so the first of the worst
    // is the one its own row is judged by.
    let listed = budgets["budgets"].as_array()?;
    let worst = listed.iter().map(budget).max()?;
    if worst == Health::Good {
        let said = spoken.word("agents:health:budgets/good");
        return Some(Reading::new(Health::Good, said));
    }
    let ill = listed.iter().find(|one| budget(one) == worst)?;
    let text = |said: &Value| said.as_str().unwrap_or_default().to_owned();
    let stands = if sharing {
        String::new()
    } else {
        text(&ill["standing"])
    };
    let named = [text(&ill["label"]), stands].join(" ");
    let feed = text(&ill["allowances"][0]["said"]["state"]);
    let said = Spoken::dotted(&[named.trim().to_owned(), feed]);
    Some(Reading::new(worst, said))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::spoken::spoken;
    use crate::survey::fixture::NOW;

    fn stood(states: &[&str]) -> Option<Reading> {
        let records: Vec<Value> = states.iter().map(|state| json!({"state": state})).collect();
        receptors(&spoken(), records.iter())
    }

    #[test]
    fn receptors_read_by_the_state_the_node_says_of_each() {
        assert_eq!(
            stood(&["reading", "quiet"]),
            Some(Reading::new(Health::Good, "all taking in")),
            "one quiet is taking in, with nothing to take"
        );
        assert_eq!(
            stood(&["reading", "off"]),
            Some(Reading::new(Health::Watch, "1 not taking in")),
            "one switched off is worth a look"
        );
        assert_eq!(
            stood(&["failing", "off", "quiet"]),
            Some(Reading::new(Health::Bad, "2 not taking in")),
            "one failing is bad, and both are counted"
        );
        assert_eq!(
            stood(&[]),
            Some(Reading::new(Health::Good, "none")),
            "a node with no receptor has none to be ill"
        );
    }

    #[test]
    fn a_receptor_standing_a_way_unknown_is_not_read_as_well() {
        assert_eq!(
            stood(&["reading", "dozing"]),
            None,
            "all are not known to take in"
        );
        assert_eq!(
            stood(&["failing", "dozing"]),
            Some(Reading::new(Health::Bad, "1 not taking in")),
            "one known to fail is bad whatever else is unknown"
        );
    }

    /// Spend-watch's budgets a minute old, holding `budgets`.
    fn file(budgets: &Value) -> Value {
        json!({"v": 1, "at": "2026-12-14T11:59:00Z", "budgets": budgets})
    }

    fn read(budgets: &Value) -> Option<Reading> {
        super::budgets(&spoken(), &file(budgets), false, NOW)
    }

    #[test]
    fn budgets_read_as_spend_watchs_own_row_judges_them() {
        let plan = |allowance: Value| {
            json!([
                {"label": "Your plan", "standing": "85% of 5 hours", "health": "fine",
                    "allowances": [allowance]},
                {"label": "Your AI proxy token", "standing": "$24,349 of $40,000",
                    "allowances": [{"nearest": 0.61, "warn": 0.9, "said": {"state": ""}}]},
            ])
        };
        assert_eq!(
            read(&plan(json!({"nearest": 0.5, "warn": 0.8}))),
            Some(Reading::new(Health::Good, "none near its allowance"))
        );
        assert_eq!(
            read(&plan(
                json!({"nearest": 0.85, "warn": 0.8, "said": {"state": "warned"}})
            )),
            Some(Reading::new(
                Health::Watch,
                "Your plan 85% of 5 hours \u{b7} warned"
            )),
            "past where it warns, in its own words"
        );
        assert_eq!(
            read(&plan(json!({"nearest": 1.0, "warn": 0.8}))),
            Some(Reading::new(Health::Bad, "Your plan 85% of 5 hours")),
            "one reached is bad though its feed refuses nothing, as the row draws it"
        );
        let refused = json!({"nearest": 0.4, "warn": 0.8, "state": "refused",
            "said": {"state": "refusing requests"}});
        assert_eq!(
            read(&plan(refused)).map(|reading| reading.health),
            Some(Health::Bad),
            "one its feed refuses is bad whatever share it says"
        );
        assert_eq!(
            read(&plan(json!({"warn": 0.8}))),
            Some(Reading::new(Health::Good, "none near its allowance")),
            "an allowance with no reading is neither"
        );
    }

    #[test]
    fn a_budget_whose_feed_reads_other_than_fine_is_worth_a_look() {
        let signed_out = json!([{"label": "Your plan", "standing": "", "health": "signed-out",
            "allowances": [{"warn": 0.8, "said": {"state": ""}}]}]);
        assert_eq!(
            read(&signed_out),
            Some(Reading::new(Health::Watch, "Your plan")),
            "with no allowance read it would else read well"
        );
    }

    #[test]
    fn budgets_too_old_ahead_of_the_clock_or_of_another_version_are_not_read() {
        let spoken = spoken();
        let budgets = json!([{"label": "Your plan", "allowances": []}]);
        let at = |at: &str, v: u64| json!({"v": v, "at": at, "budgets": budgets});
        let read = |file: &Value| super::budgets(&spoken, file, false, NOW);
        assert!(
            read(&at("2026-12-14T11:49:00Z", 1)).is_some(),
            "eleven minutes old is still a reading"
        );
        assert_eq!(
            read(&at("2026-12-14T11:48:59Z", 1)),
            None,
            "older, a stopped daemon's file is no reading of now"
        );
        assert_eq!(read(&at("2026-12-14T12:00:01Z", 1)), None, "ahead");
        assert_eq!(read(&at("2026-12-14T11:59:00Z", 2)), None, "a version");
        assert_eq!(read(&json!({"v": 1, "budgets": budgets})), None, "no time");
    }

    #[test]
    fn a_shared_screen_is_told_which_budget_and_not_how_it_stands() {
        let budgets = json!([{"label": "Your AI proxy token", "standing": "$39,000 of $40,000",
            "allowances": [{"nearest": 0.97, "warn": 0.9, "said": {"state": "warned"}}]}]);
        assert_eq!(
            super::budgets(&spoken(), &file(&budgets), true, NOW),
            Some(Reading::new(
                Health::Watch,
                "Your AI proxy token \u{b7} warned"
            )),
            "an amount is said on no shared screen"
        );
    }
}
