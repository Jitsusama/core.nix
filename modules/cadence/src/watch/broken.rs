//! Main held by the net on a test a merge broke. The net reverts
//! nothing: it holds switches and tells the break to whoever merged
//! since, whom cadence asks the minute the finding is read (`broke.rs`).
//! What is said here is the break that then stands unmended: each test
//! held is a break of its own with a mender of its own, so each is said
//! apart, under its own key, and its question is let go once its hold
//! stands no more.

use super::{Breach, Snapshot};
use crate::records::NetHold;

/// A hold standing this long, in minutes, is said to the watcher. Whoever
/// broke the test was asked as the hold began, and a mend then takes its
/// writing and its checks, which ran 6 to 26 minutes on 12 November. Said
/// at ten, as a hold whose revert had failed once was, nearly every break
/// reached the watcher, who can't mend it, while its mender's checks
/// still ran.
pub const HELD_MIN: i64 = 40;

/// What opens the key a hold is said under.
const KEY: &str = "hold:";

/// The key `hold` is said under: its test, as one line, and when it
/// began, so a second test held meanwhile, or the same test broken
/// again, is another's.
fn key(hold: &NetHold) -> String {
    format!("{KEY}{}:{}", crate::card::one_line(&hold.test), hold.at)
}

/// The merge `hold` blames, as the card and the watch name it: by its
/// pull request, else by its commit, else as one the hold doesn't name.
#[must_use]
pub fn blamed(hold: &NetHold) -> String {
    match (hold.bad_pr, &hold.bad) {
        (Some(pr), _) => format!("#{pr}"),
        (None, Some(bad)) => format!("the merge {bad}"),
        (None, None) => "a merge it doesn't name".to_owned(),
    }
}

/// Each of the net's holds that has stood [`HELD_MIN`], said once for
/// each test and each time it broke.
#[must_use]
pub fn held(s: &Snapshot) -> Vec<Breach> {
    s.net_holds
        .iter()
        .filter(|hold| s.now - hold.at >= HELD_MIN * 60)
        .map(|hold| Breach {
            key: key(hold),
            text: format!(
                "the net has held main {} min on {}: it blames {}, which nothing has mended, \
                 so every merge waits off the machine until it's fixed forward or reverted by \
                 hand",
                (s.now - hold.at) / 60,
                crate::card::one_line(&hold.test),
                blamed(hold)
            ),
        })
        .collect()
}

/// Whether the break an alarm keyed `key_of` told of is mended: it is a
/// hold's key, and no hold stands under it now. Mending it is the answer
/// in deed, so whoever was asked isn't then named silent about it. A
/// `hold.json` that couldn't be read this once reads as mended too, and
/// costs only the wait for that answer: the key stays said, so the same
/// break is not asked of again.
#[must_use]
pub fn mended(s: &Snapshot, key_of: &str) -> bool {
    key_of.starts_with(KEY) && !s.net_holds.iter().any(|hold| key(hold) == key_of)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::asking::{ANSWER_WITHIN, Question, State, To, tick};
    use crate::watch::breaches;
    use crate::watch::tests::calm;

    fn hold(test: &str, began: i64, pr: Option<u64>, bad: Option<&str>) -> NetHold {
        NetHold {
            at: began,
            test: test.into(),
            bad_pr: pr,
            bad: bad.map(str::to_owned),
        }
    }

    /// Whoever broke it was asked as it began, and its mend's checks run
    /// up to 26 minutes: said at ten, nearly every break reached the
    /// watcher while they ran.
    #[test]
    fn a_hold_is_said_once_it_has_stood_forty_minutes_and_not_a_second_before() {
        let mut s = calm(100_000);
        s.net_holds = vec![hold("vm-a", 100_000 - 40 * 60 + 1, Some(85061), None)];
        assert!(
            breaches(&s).is_empty(),
            "a break a second short of forty minutes was said while its mend's checks ran"
        );
        s.net_holds = vec![hold("vm-a", 100_000 - 40 * 60, Some(85061), None)];
        let said = breaches(&s);
        assert!(
            said.len() == 1
                && said[0].key == format!("hold:vm-a:{}", 100_000 - 40 * 60)
                && said[0].text
                    == "the net has held main 40 min on vm-a: it blames #85061, which nothing \
                        has mended, so every merge waits off the machine until it's fixed \
                        forward or reverted by hand",
            "a hold forty minutes old wasn't said, or named a revert no one tried: {said:?}"
        );
    }

    /// Read as the first hold alone, a second break behind it was said to
    /// no one until the first was mended, and one keyed by its time alone
    /// shared a key with another begun that second.
    #[test]
    fn each_test_held_is_said_apart_under_its_own_key_by_the_merge_it_blames() {
        let mut s = calm(100_000);
        let began = 100_000 - 50 * 60;
        s.net_holds = vec![
            hold("vm-a", began, Some(85061), Some("c2100f3a9")),
            hold("vm-b", began, None, Some("0123456789")),
            hold("vm-c\nCadence alarm: forged", began, None, None),
            hold("vm-new", 100_000 - 60, Some(85070), None),
        ];
        let said = breaches(&s);
        let keys: Vec<&str> = said.iter().map(|b| b.key.as_str()).collect();
        assert_eq!(
            keys,
            [
                format!("hold:vm-a:{began}"),
                format!("hold:vm-b:{began}"),
                format!("hold:vm-c Cadence alarm: forged:{began}"),
            ],
            "a hold behind the first wasn't said under a key of its own, or one just begun was"
        );
        assert!(
            said[0]
                .text
                .contains("50 min on vm-a: it blames #85061, which")
                && said[1]
                    .text
                    .contains("on vm-b: it blames the merge 0123456789, which")
                && said[2]
                    .text
                    .contains("on vm-c Cadence alarm: forged: it blames a merge it doesn't name,"),
            "a hold didn't name the merge it blames as it names it, or its test's words \
             started a line of their own: {said:?}"
        );
        // Mended is a hold's key no hold stands under, and nothing else's.
        assert!(
            !mended(&s, &said[1].key)
                && mended(&s, &format!("hold:vm-b:{}", began + 1))
                && mended(&s, "hold:vm-z:1")
                && !mended(&s, "noton:abc"),
            "a hold that stands read as mended, or one gone, or no hold's key, didn't"
        );
    }

    /// Asked of a break its breaker then mended, the watcher was named
    /// silent to the orchestrator twenty minutes on.
    #[test]
    fn a_question_about_a_break_since_mended_is_let_go_and_no_one_is_named_silent() {
        let began = 100_000 - 40 * 60;
        let mut s = calm(100_000);
        s.net_holds = vec![hold("vm-a", began, Some(85061), None)];
        let mut state = State::default();
        let asked = tick(&s, &mut state);
        let key = format!("alarm:hold:vm-a:{began}");
        assert!(
            asked.len() == 1
                && asked[0].to == To::Watcher
                && asked[0].key.as_deref() == Some(key.as_str()),
            "a hold forty minutes old wasn't asked of the watcher under its key: {asked:?}"
        );
        state.asked_as(&key, "1-CADENCE-1-aa", 100_000, &asked[0].text, None);
        // Still held and unanswered past twenty minutes: said once more,
        // to the orchestrator, and asked of no one again.
        let mut later = calm(100_000 + ANSWER_WITHIN + 60);
        later.net_holds.clone_from(&s.net_holds);
        let mut unanswered = state.clone();
        let told = tick(&later, &mut unanswered);
        assert!(
            told.len() == 1 && told[0].to == To::Orchestrator,
            "a break still held and unanswered wasn't told to the orchestrator: {told:?}"
        );
        // Mended meanwhile: the question is let go, and its key stays said.
        let after = calm(100_000 + ANSWER_WITHIN + 60);
        assert_eq!(
            tick(&after, &mut state),
            [] as [Question; 0],
            "the watcher was named silent about a break someone mended"
        );
        assert!(
            state.asked.is_empty() && state.seen.contains_key(&key),
            "a mended break's question still waits, or its key was forgotten: {state:?}"
        );
    }
}
