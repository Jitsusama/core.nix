//! What Health's checks read of what another program already judges,
//! each by that program's own judgement and never a second rule: the
//! node's receptors by the state it says of each, and the budgets by
//! the two lines spend-watch's own rows of them are made by. A source
//! that is silent, too old to be a reading of now, or says a word this
//! doesn't know gives no reading, and its check says "…".

use serde_json::Value;
use system::record::Health;

use crate::clock;
use crate::health::Reading;
use crate::spoken::Spoken;

/// How old spend-watch's budgets may be and still be a reading of now:
/// the age `spend-watch budgets` holds its own file to (its
/// `daemon::FAILING`, two of its five-minute passes and a minute). That
/// command asks too that its daemon still listens, which this doesn't,
/// so a spend-watch that stops is read as now for up to this long.
const BUDGETS_STALE_MS: i64 = 11 * 60 * 1000;

/// The version of spend-watch's budgets this reads.
const BUDGETS_VERSION: u64 = 1;

/// Receptors, by the state the node says of each (`receptor` records,
/// mycelium's receptors.md): one `failing` is bad, one `off` is worth a
/// look, and `reading` and `quiet` are well. A state this doesn't know
/// is not read, so with nothing ill and one such the check isn't read
/// either: all are not known to take in. Nor is it read where the node
/// says no receptor at all, which it says alike of a machine with none
/// and of a folder of them it couldn't read.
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
    if unknown > 0 || well == 0 {
        return None;
    }
    let said = spoken.word("agents:health:receptors/good");
    Some(Reading::new(Health::Good, said))
}

/// How one allowance stands, as spend-watch's own row of it is coloured
/// (its standing.rs `over` and collection.rs `allowance_role`): over
/// where its feed refuses or its share has reached the whole, past its
/// warning where its share is at its `warn` or beyond. One with no
/// share read is neither. How a budget's feed reads is not judged
/// here: spend-watch judges that as a finding of its own, only once it
/// has stood a while, which its file doesn't say.
fn allowance(allowance: &Value) -> Health {
    let share = allowance["nearest"].as_f64();
    let warn = allowance["warn"].as_f64();
    if allowance["state"] == "refused" || share.is_some_and(|share| share >= 1.0) {
        Health::Bad
    } else if share.zip(warn).is_some_and(|(share, warn)| share >= warn) {
        Health::Watch
    } else {
        Health::Good
    }
}

/// What an ill allowance's row says, in spend-watch's file's own words:
/// its budget's label, how it stands, and what its feed says of it. How
/// it stands is the budget's own where this is the allowance the budget
/// is named by, its first with a share read, and the allowance's
/// otherwise; and is left out while the screen is `sharing`, since it
/// may say an amount.
fn said_of(budget: &Value, ill: &Value, sharing: bool) -> String {
    let text = |said: &Value| said.as_str().unwrap_or_default().to_owned();
    let allowances = budget["allowances"].as_array();
    let mut read = allowances.into_iter().flatten();
    let nearest = read.find(|one| one["nearest"].is_number());
    let stands = match nearest {
        _ if sharing => String::new(),
        Some(nearest) if std::ptr::eq(nearest, ill) => text(&budget["standing"]),
        _ => text(&ill["standing"]),
    };
    let named = [text(&budget["label"]), stands].join(" ");
    Spoken::dotted(&[named.trim().to_owned(), text(&ill["said"]["state"])])
}

/// Budgets, from spend-watch's `budgets.json` as it stands at `now_ms`:
/// the worst of its allowances, and the first of those, since the file
/// lists budgets and allowances nearest first. It steps in to that
/// allowance's budget. No reading where the file is of another
/// version, stamped other than with a time, older than
/// [`BUDGETS_STALE_MS`] or ahead of the clock, or where allowances are
/// declared and none has a share read, so nothing was weighed.
#[must_use]
pub fn budgets(spoken: &Spoken, budgets: &Value, sharing: bool, now_ms: i64) -> Option<Reading> {
    if budgets["v"].as_u64() != Some(BUDGETS_VERSION) {
        return None;
    }
    // Text alone: a bare count would be read as milliseconds, whatever
    // it counted.
    let at = budgets["at"].as_str().map(Value::from);
    let age = now_ms.checked_sub(clock::ms_of(&at?)?)?;
    if !(0..=BUDGETS_STALE_MS).contains(&age) {
        return None;
    }
    let all: Vec<(&Value, &Value)> = budgets["budgets"]
        .as_array()?
        .iter()
        .flat_map(|budget| {
            let allowances = budget["allowances"].as_array();
            let allowances = allowances.into_iter().flatten();
            allowances.map(move |allowance| (budget, allowance))
        })
        .collect();
    let Some(worst) = all.iter().map(|(_, one)| allowance(one)).max() else {
        return Some(Reading::new(Health::Good, spoken.none()));
    };
    if worst == Health::Good {
        let read = all.iter().any(|(_, one)| one["nearest"].is_number());
        let said = spoken.word("agents:health:budgets/good");
        return read.then(|| Reading::new(Health::Good, said));
    }
    let (budget, ill) = all.iter().find(|(_, one)| allowance(one) == worst)?;
    let name = budget["name"].as_str().filter(|name| !name.is_empty());
    Some(Reading {
        to: name.map(|name| format!("budget/{name}")),
        ..Reading::new(worst, said_of(budget, ill, sharing))
    })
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
            None,
            "no receptor is what a node says too where it couldn't read them, so it is no \
             reading that all is well"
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

    /// A plan with the one allowance, listed ahead of a proxy's money
    /// well short of its own.
    fn plan(allowance: &Value) -> Value {
        json!([
            {"name": "plan", "label": "Your plan", "standing": "85% of 5 hours", "health": "fine",
                "allowances": [allowance]},
            {"name": "proxy", "label": "Your AI proxy token", "standing": "$24,349 of $40,000",
                "allowances": [{"nearest": 0.61, "warn": 0.9, "said": {"state": ""}}]},
        ])
    }

    /// A reading that steps in to the plan.
    fn of_plan(health: Health, said: &str) -> Reading {
        Reading {
            to: Some("budget/plan".to_owned()),
            ..Reading::new(health, said)
        }
    }

    #[test]
    fn budgets_read_as_spend_watchs_own_rows_judge_them() {
        assert_eq!(
            read(&plan(&json!({"nearest": 0.5, "warn": 0.8}))),
            Some(Reading::new(Health::Good, "none near its allowance"))
        );
        let warned = json!({"nearest": 0.85, "warn": 0.8, "said": {"state": "warned"}});
        assert_eq!(
            read(&plan(&warned)),
            Some(of_plan(
                Health::Watch,
                "Your plan 85% of 5 hours \u{b7} warned"
            )),
            "past where it warns, in its own words, stepping in to it"
        );
        assert_eq!(
            read(&plan(&json!({"nearest": 0.8, "warn": 0.8}))).map(|reading| reading.health),
            Some(Health::Watch),
            "at its warning is past it, as spend-watch's row has it"
        );
        assert_eq!(
            read(&plan(&json!({"nearest": 1.0, "warn": 0.8}))),
            Some(of_plan(Health::Bad, "Your plan 85% of 5 hours")),
            "one reached is bad though its feed refuses nothing, as the row draws it"
        );
        assert_eq!(
            read(&plan(&json!({"warn": 0.8}))),
            Some(Reading::new(Health::Good, "none near its allowance")),
            "an allowance with no reading is neither, beside one that was read"
        );
        assert_eq!(
            read(&plan(&json!({"nearest": 0.5, "warn": 0.8}))),
            read(&json!([{"label": "Your plan", "health": "signed-out",
                "allowances": [{"nearest": 0.5, "warn": 0.8}]}])),
            "how a feed reads is spend-watch's own finding, and no judgement here"
        );
    }

    #[test]
    fn the_worst_allowance_is_said_wherever_the_file_lists_it() {
        let later = json!([
            {"name": "proxy", "label": "Your AI proxy token", "standing": "$24,349 of $40,000",
                "allowances": [{"nearest": 0.61, "warn": 0.9, "said": {"state": ""}}]},
            {"name": "plan", "label": "Your plan", "standing": "50% of 5 hours",
                "allowances": [
                    {"nearest": 0.5, "warn": 0.8, "standing": "50% of 5 h"},
                    {"nearest": 0.4, "warn": 0.8, "state": "refused", "standing": "40% of a week",
                        "said": {"state": "refusing requests"}},
                ]},
        ]);
        assert_eq!(
            read(&later),
            Some(of_plan(
                Health::Bad,
                "Your plan 40% of a week \u{b7} refusing requests"
            )),
            "one its feed refuses is bad whatever share it says, and the row says that \
             allowance's standing, not the one its budget is named by"
        );
    }

    #[test]
    fn budgets_with_nothing_weighed_are_not_read_as_well() {
        let unread = json!([{"name": "plan", "label": "Your plan", "standing": "",
            "allowances": [{"warn": 0.8, "said": {"state": ""}}]}]);
        assert_eq!(
            read(&unread),
            None,
            "no allowance has a share read, so none is known to be short of its own"
        );
        assert_eq!(
            read(&json!([{"name": "plan", "label": "Your plan", "allowances": []}])),
            Some(Reading::new(Health::Good, "none")),
            "a budget with no allowance declared has none to be near"
        );
        assert_eq!(
            read(&json!([])),
            Some(Reading::new(Health::Good, "none")),
            "as no budget at all has"
        );
    }

    #[test]
    fn budgets_too_old_ahead_of_the_clock_or_of_another_version_are_not_read() {
        let spoken = spoken();
        let budgets = json!([{"label": "Your plan", "allowances": []}]);
        let at = |at: Value, v: u64| json!({"v": v, "at": at, "budgets": budgets});
        let read = |file: &Value| super::budgets(&spoken, file, false, NOW);
        assert!(
            read(&at(json!("2026-12-14T11:49:00Z"), 1)).is_some(),
            "eleven minutes old is still a reading"
        );
        assert_eq!(
            read(&at(json!("2026-12-14T11:48:59Z"), 1)),
            None,
            "older, a stopped daemon's file is no reading of now"
        );
        assert_eq!(read(&at(json!("2026-12-14T12:00:01Z"), 1)), None, "ahead");
        assert_eq!(
            read(&at(json!("2026-12-14T11:59:00Z"), 2)),
            None,
            "a version"
        );
        assert_eq!(read(&at(json!(NOW - 1000), 1)), None, "a count is no time");
        assert_eq!(read(&json!({"v": 1, "budgets": budgets})), None, "no time");
    }

    #[test]
    fn a_shared_screen_is_told_which_budget_and_not_how_it_stands() {
        let budgets = json!([{"name": "proxy", "label": "Your AI proxy token",
            "standing": "$39,000 of $40,000",
            "allowances": [{"nearest": 0.97, "warn": 0.9, "said": {"state": "warned"}}]}]);
        let shared = super::budgets(&spoken(), &file(&budgets), true, NOW);
        assert_eq!(
            shared.map(|reading| reading.said),
            Some("Your AI proxy token \u{b7} warned".to_owned()),
            "an amount is said on no shared screen"
        );
    }
}
