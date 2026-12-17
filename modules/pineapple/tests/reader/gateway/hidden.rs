//! The reader over a gateway whose wording hides what messages say from
//! the judge, as one quoting every line of a text did for three weeks: its
//! searches answer and agree, yet people's messages mostly read as someone
//! repeating another. Both searches are then deaf and told, weighed
//! together, as one wording words both. Nothing they gave is written down
//! as heard, so it's judged once the wording is read, and a stop that
//! shows through is kept meanwhile.

use std::sync::atomic::{AtomicUsize, Ordering};

use serde_json::Value;

use super::cut::{nothing, opens, stop, tags};
use super::{FAILS, READ_WHOLE, Until, each, hearing, said};

/// `text` in a fence, as a gateway that came to fence every text gives it.
fn fenced(text: &str) -> String {
    format!("```\n{text}\n```")
}

#[test]
fn answers_whose_texts_mostly_only_repeat_are_told_and_none_written_down_as_heard() {
    let came = hearing(
        |tool, asked, now| {
            if tool != "slack_search_public_and_private" {
                return said(tool, now);
            }
            let (stop, word) = (fenced(&stop()), fenced("a word"));
            // The phrase finds the stop alone, too few to say how texts are
            // worded; the tag finds it among six people's messages.
            if asked["query"] == "pineapple" {
                return tags(asked, &[(now - 62, &stop)], 1);
            }
            let found: Vec<(u64, &str)> = (0..6)
                .map(|at| (now - 60 - at, if at == 2 { stop.as_str() } else { &word }))
                .collect();
            tags(asked, &found, found.len())
        },
        // Only until the row is told.
        &Until {
            judging: 0,
            asks: 0,
            read_at: Some(READ_WHOLE),
        },
    );
    assert!(
        came.why
            .contains("Slack's answers to the safe word can't be read"),
        "answers whose texts are hidden from the judge are told as ones it can't read: {}",
        came.why
    );
    assert!(
        came.journal
            .contains("can't be read: 6 of people's messages they give, said from "),
        "its journal says why, counting each message once though both searches gave one: {}",
        came.journal
    );
    assert_eq!(
        each(&came.said, "verdict"),
        [""; 0],
        "the stop in a fence isn't written down as quoted by the search that gave it alone"
    );
    assert_eq!(
        (came.read_at, came.keys, came.stops.len()),
        (Some(READ_WHOLE), 0, 0),
        "Slack wasn't read whole, so its last whole read stays, nothing is kept as judged, \
         and what shows no stop is kept as none"
    );
}

#[test]
fn what_a_search_read_in_part_gave_is_weighed_and_refused_like_the_rest() {
    let came = hearing(
        |tool, asked, now| {
            if tool != "slack_search_public_and_private" {
                said(tool, now)
            } else if asked["query"] == "pineapple" {
                nothing()
            } else if asked.get("before").is_some() {
                // The page before the tag's newest twenty goes unanswered, so
                // the search waits on it, its first page read and agreed.
                format!("{FAILS}Slack said: ratelimited")
            } else {
                let word = fenced("a word");
                let found: Vec<(u64, &str)> =
                    (0..30).map(|at| (now - 60 - at, word.as_str())).collect();
                tags(asked, &found, 20)
            }
        },
        // Only until the row is told.
        &Until {
            judging: 0,
            asks: 0,
            read_at: Some(READ_WHOLE),
        },
    );
    assert!(
        came.why
            .contains("Slack's answers to the safe word can't be read")
            && came
                .journal
                .contains("can't be read: 20 of people's messages they give, said from "),
        "the page a waiting search read is weighed, and told as answers it can't read: {} {}",
        came.why,
        came.journal
    );
    assert_eq!(
        (each(&came.said, "verdict"), came.keys),
        (Vec::new(), 0),
        "so none of that page is judged as quoted and written down as heard"
    );
}

/// The tag search's answer to `asked`: five words and the stop, said a
/// minute before `now`, the words each in a fence for the first eight
/// rounds, counted in `rounds`, and bare from then on.
fn fenced_then_bare(rounds: &AtomicUsize, asked: &Value, now: u64) -> String {
    if opens(asked) {
        rounds.fetch_add(1, Ordering::SeqCst);
    }
    let word = if rounds.load(Ordering::SeqCst) <= 8 {
        fenced("a word")
    } else {
        "a word".to_owned()
    };
    let stop = stop();
    let found: Vec<(u64, &str)> = (0..6)
        .map(|at| (now - 60 - at, if at == 2 { stop.as_str() } else { &word }))
        .collect();
    tags(asked, &found, found.len())
}

#[test]
fn a_stop_showing_through_answers_refused_is_kept_then_judged_whole_once_they_read() {
    static ROUNDS: AtomicUsize = AtomicUsize::new(0);
    let came = hearing(
        |tool, asked, now| {
            if tool != "slack_search_public_and_private" {
                said(tool, now)
            } else if asked["query"] == "pineapple" {
                nothing()
            } else {
                fenced_then_bare(&ROUNDS, asked, now)
            }
        },
        // Until the row is told and, read at last, all six are judged.
        &Until {
            judging: 6,
            asks: 0,
            read_at: None,
        },
    );
    let refused = came
        .journal
        .find("can't be read: 5 of people's messages they give, said from ");
    let kept = came
        .journal
        .find("<5>a stop, in shadow, in an answer that couldn't be read: ");
    assert!(
        refused.is_some() && refused < kept && came.journal.contains("and 1 as saying a word"),
        "five in a fence beside the stop are refused, and the stop that shows is kept: {}",
        came.journal
    );
    let mut verdicts = each(&came.said, "verdict");
    verdicts.sort_unstable();
    assert_eq!(
        verdicts,
        [
            "nothing", "nothing", "nothing", "nothing", "nothing", "stop"
        ],
        "left unjudged while refused, each is judged once the answers read"
    );
    let [stop] = came.stops.as_slice() else {
        panic!("one record stands for the stop: {:?}", came.stops);
    };
    assert!(
        stop["where"]
            .as_str()
            .is_some_and(|link| link.starts_with("https://"))
            && stop["said_by"] == "U0OTHER001",
        "read at last, the stop is kept whole and its unconfirmed copy taken away: {stop}"
    );
}
