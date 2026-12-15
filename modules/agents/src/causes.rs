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
/// say: not answering where no watch of it stands; cadence's own
/// phrase where it read the place and that reading still stands, which
/// is then one short of a source of his; and not read yet where
/// cadence says the place unread, or its reading ran out, which is one
/// state to him: it is being read. Cadence's own `why` rides on that
/// fact, and the second a reading stood until is said beside it once
/// that second has passed: its own span's, or `lapsed`, the one the
/// follower found run out and told again with no span
/// (`Measured::lapsed`). Cadence's words are another program's, each
/// held to one line as any from outside is.
#[must_use]
pub fn cadence(
    spoken: &Spoken,
    told: Option<&Headline>,
    lapsed: Option<u64>,
    now_ms: i64,
) -> Vec<Value> {
    let Some(told) = told else {
        let silent = spoken.word("agents:health:cadence/silent");
        return vec![fact(spoken, CADENCE, &silent)];
    };
    let own = |part: &str| crate::drawer::one_line(told.head[part].as_str().unwrap_or_default());
    // Read only where it says so, as the check it explains reads it
    // (signs.rs's `counted`): an older cadence's says neither.
    let read = told.head["unread"] == false && told.of_now(now_ms).is_some();
    let phrase = Some(own("said")).filter(|phrase| read && !phrase.is_empty());
    let said = phrase.unwrap_or_else(|| Spoken::dotted(&[spoken.word(UNREAD), own("why")]));
    let mut facts = vec![fact(spoken, CADENCE, &said)];
    let until = match told.stands {
        Stands::Span { until, .. } => Some(until),
        Stands::Never => lapsed,
        Stands::Watched => None,
    };
    // A reading stands through its last second, so that has passed
    // only once the clock reads a later one.
    let now = u64::try_from(now_ms / 1000).ok();
    let passed = until.filter(|until| now.is_some_and(|now| now > *until));
    let passed = passed.and_then(|until| i64::try_from(until).ok()?.checked_mul(1000));
    if let Some(until) = passed {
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
        let said = |told: Option<Headline>| cadence(&spoken, told.as_ref(), None, NOW);
        let now = u64::try_from(NOW / 1000).unwrap_or_default();
        let before = now - 90;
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
    fn cadence_says_its_own_phrase_of_a_reading_that_stands_and_since_when_one_lapsed() {
        let spoken = spoken();
        let told = |head: Value, stands: Stands| Headline { head, stands };
        let now = u64::try_from(NOW / 1000).unwrap_or_default();
        let short = json!({"unread": false, "out": 0, "read": 4, "of": 5,
            "said": "4 of 5 read,\n none out"});
        let lasting = Stands::Span {
            made: now - 60,
            until: now,
        };
        let unread = json!({"unread": true, "why": "failed\u{202e} twice", "said": "no data"});
        let spent = json!({"unread": false, "out": 2, "said": "2 out of spec"});
        let unsaid = json!({"out": 3, "said": "3 readings out of spec"});
        assert_eq!(
            [
                cadence(
                    &spoken,
                    Some(&told(short.clone(), Stands::Watched)),
                    None,
                    NOW
                ),
                cadence(&spoken, Some(&told(short, lasting)), None, NOW + 500),
                cadence(
                    &spoken,
                    Some(&told(unread, Stands::Watched)),
                    Some(now - 90),
                    NOW
                ),
                cadence(&spoken, Some(&told(unsaid, Stands::Watched)), None, NOW),
                cadence(
                    &spoken,
                    Some(&told(spent, Stands::Never)),
                    Some(now - 90),
                    NOW
                ),
            ],
            [
                vec![json!({"name": "Cadence", "said": "4 of 5 read, none out"})],
                vec![json!({"name": "Cadence", "said": "4 of 5 read, none out"})],
                vec![json!({"name": "Cadence", "said": "not read yet \u{b7} failed twice"})],
                vec![json!({"name": "Cadence", "said": "not read yet"})],
                vec![
                    json!({"name": "Cadence", "said": "not read yet"}),
                    json!({"name": "Since", "as": "moment", "at": NOW / 1000 * 1000 - 90_000}),
                ],
            ],
            "a place cadence read whose reading stands, in its last second too, says \
             cadence's own phrase on one line and no time; one it says unread is not \
             read yet whatever its phrase, its why held to a line, and so is one that \
             says neither, as an older cadence's; \
             and a reading the follower told again with no span says the second it \
             last stood until, where one a watch vouches for says none"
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
