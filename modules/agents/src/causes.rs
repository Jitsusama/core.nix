//! Why Health can't say Spec or Asked For, as the facts of that check's
//! drawer: one fact for each source short of a reading, named by the
//! source, and the time beside it where one is known. A check unread
//! for good is else a dead end, with only the journal saying why
//! (B3QV1X's ruling, 2026-12-15). Every word is the vocabulary's but
//! cadence's own `why`, which is cadence's.

use serde_json::{Value, json};

use crate::heads::{Headline, Stands};
use crate::signs::OPEN_WORK_STALE_MS;
use crate::spoken::Spoken;

/// The thing that names cadence here and holds its one word.
const CADENCE: &str = "agents:health:cadence";

/// The thing that names open work and holds its two words.
const OPEN_WORK: &str = "open-work:page";

/// The word for a source that answers and has no reading of now.
const UNREAD: &str = "spec:axis/unread";

/// A fact named by `thing` that says `said`.
fn fact(spoken: &Spoken, thing: &str, said: &str) -> Value {
    json!({"name": spoken.name(thing), "said": said})
}

/// The time a source last had a reading, which the shell words.
fn since(spoken: &Spoken, at_ms: i64) -> Value {
    json!({"name": spoken.name("agents:since"), "as": "moment", "at": at_ms})
}

/// Why cadence's headline of a place, as last `told`, is no count to
/// say: not answering where no watch of it stands, and not read yet
/// where cadence answers and says the place unread, or its reading ran
/// out, which is one state to him: it is being read. Cadence's own
/// `why` rides on the same fact, and the second a reading stood until
/// is said beside it once that has passed.
#[must_use]
pub fn cadence(spoken: &Spoken, told: Option<&Headline>, now_ms: i64) -> Vec<Value> {
    let Some(told) = told else {
        let silent = spoken.word("agents:health:cadence/silent");
        return vec![fact(spoken, CADENCE, &silent)];
    };
    let why = told.head["why"].as_str().unwrap_or_default().to_owned();
    let said = Spoken::dotted(&[spoken.word(UNREAD), why]);
    let mut facts = vec![fact(spoken, CADENCE, &said)];
    let until = match told.stands {
        Stands::Span { until, .. } => i64::try_from(until).ok(),
        Stands::Watched | Stands::Never => None,
    };
    let until = until.and_then(|until| until.checked_mul(1000));
    if let Some(until) = until.filter(|until| *until < now_ms) {
        facts.push(since(spoken, until));
    }
    facts
}

/// Why open work's `count`, a file once heard on this machine, is no
/// count to say: its record stopped coming where its pass says so, its
/// count stopped coming where the file went or its pass last ran too
/// long ago, with when that was, and not read yet for any other.
#[must_use]
pub fn open_work(spoken: &Spoken, count: Option<&Value>, now_ms: i64) -> Vec<Value> {
    let silent = || spoken.word("open-work:page/silent");
    let Some(count) = count else {
        return vec![fact(spoken, OPEN_WORK, &silent())];
    };
    if count["stopped"] == true {
        let stopped = spoken.word("open-work:page/stopped");
        return vec![fact(spoken, OPEN_WORK, &stopped)];
    }
    let ran = count["heartbeat"]
        .as_i64()
        .and_then(|ran| ran.checked_mul(1000));
    let late = ran.filter(|ran| now_ms.saturating_sub(*ran) > OPEN_WORK_STALE_MS);
    match late {
        Some(ran) => vec![fact(spoken, OPEN_WORK, &silent()), since(spoken, ran)],
        None => vec![fact(spoken, OPEN_WORK, &spoken.word(UNREAD))],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::spoken::spoken;
    use crate::survey::fixture::NOW;

    #[test]
    fn cadence_says_not_answering_or_not_read_yet_with_its_own_why_and_since_when() {
        let spoken = spoken();
        let told = |head: Value, stands: Stands| Headline { head, stands };
        let said = |told: Option<Headline>| cadence(&spoken, told.as_ref(), NOW);
        let before = u64::try_from(NOW / 1000).unwrap_or_default() - 90;
        assert_eq!(
            [
                said(None),
                said(Some(told(
                    json!({"unread": true, "why": "failed"}),
                    Stands::Watched
                ))),
                said(Some(told(json!({"unread": true}), Stands::Never))),
                said(Some(told(
                    json!({"unread": false, "out": 2}),
                    Stands::Span {
                        made: before - 60,
                        until: before
                    }
                ))),
                said(Some(told(
                    json!({"unread": true, "why": "stale"}),
                    Stands::Span {
                        made: before,
                        until: before + 600
                    }
                ))),
            ],
            [
                vec![json!({"name": "Cadence", "said": "not answering"})],
                vec![json!({"name": "Cadence", "said": "not read yet · failed"})],
                vec![json!({"name": "Cadence", "said": "not read yet"})],
                vec![
                    json!({"name": "Cadence", "said": "not read yet"}),
                    json!({"name": "Since", "as": "moment", "at": NOW / 1000 * 1000 - 90_000}),
                ],
                vec![json!({"name": "Cadence", "said": "not read yet · stale"})],
            ],
            "no watch standing is not answering; an unread place is not read yet, with \
             cadence's own why; a reading that ran out says the second it stood until, \
             and one that still stands says no time"
        );
    }

    #[test]
    fn open_work_says_which_stopped_coming_and_since_when() {
        let spoken = spoken();
        let said = |count: Option<Value>| open_work(&spoken, count.as_ref(), NOW);
        let ran = NOW / 1000 - 41 * 60;
        assert_eq!(
            [
                said(None),
                said(Some(
                    json!({"stopped": true, "heartbeat": NOW / 1000, "active": 3})
                )),
                said(Some(
                    json!({"stopped": false, "heartbeat": ran, "active": 3})
                )),
                said(Some(json!({"stopped": false, "heartbeat": NOW / 1000}))),
                said(Some(json!({"active": 3}))),
            ],
            [
                vec![json!({"name": "Open Work", "said": "count stopped coming"})],
                vec![json!({"name": "Open Work", "said": "record stopped coming"})],
                vec![
                    json!({"name": "Open Work", "said": "count stopped coming"}),
                    json!({"name": "Since", "as": "moment", "at": ran * 1000}),
                ],
                vec![json!({"name": "Open Work", "said": "not read yet"})],
                vec![json!({"name": "Open Work", "said": "not read yet"})],
            ],
            "a file gone or a pass too long ago is a count that stopped coming, the pass's \
             own word a record that did, and a file that says no count of now is not read"
        );
    }
}
