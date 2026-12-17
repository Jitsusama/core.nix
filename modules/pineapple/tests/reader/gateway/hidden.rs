//! The reader over a gateway whose wording hides what messages say from
//! the judge, as one quoting every line of a text did for three weeks: its
//! searches answer and agree, yet most writers' messages read as someone
//! repeating another. Both searches are then deaf and told, weighed
//! together, as one wording words both. Nothing they gave is written down
//! as heard, so it's judged once the wording is read, and a stop that
//! shows through is kept meanwhile.

use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use serde_json::{Value, json};

use super::cut::{nothing, opens, result, stop};
use super::{FAILS, READ_WHOLE, Until, each, hearing, hearing_in, said};

/// `text` in a fence, as a gateway that came to fence every text gives it.
fn fenced(text: &str) -> String {
    format!("```\n{text}\n```")
}

/// A search's answer to `asked` from `found`, the messages it finds,
/// newest first, each said at a second and saying a text, by a writer of
/// its own, named for that second: as many as were asked for, or as it
/// finds.
fn by_each(asked: &Value, found: &[(u64, &str)]) -> String {
    let limit = asked["limit"]
        .as_u64()
        .and_then(|limit| usize::try_from(limit).ok())
        .unwrap_or(20);
    let counted = limit.min(found.len());
    let results: String = (1..)
        .zip(&found[..counted])
        .map(|(at, (said, text))| {
            let writer = format!("U0WRITER{:03}", said % 1000);
            result(at, counted, *said, &writer, text)
        })
        .collect();
    json!({ "results": format!(
        "# Search Results for: \n\n## Messages ({counted} results)\n{results}"
    ) })
    .to_string()
}

#[test]
fn answers_most_writers_only_repeat_in_are_told_and_none_written_down_as_heard() {
    let came = hearing(
        |tool, asked, now| {
            if tool != "slack_search_public_and_private" {
                return said(tool, now);
            }
            let (stop, word) = (fenced(&stop()), fenced("a word"));
            // Three writers in the phrase's answer and four in the tag's,
            // the stop's in both: too few in either to say how texts are
            // worded, and six between them.
            if asked["query"] == "pineapple" {
                let found = [(now - 62, &*stop), (now - 70, &*word), (now - 71, &*word)];
                return by_each(asked, &found);
            }
            let found: Vec<(u64, &str)> = (0..4)
                .map(|at| (now - 60 - at, if at == 2 { &*stop } else { &*word }))
                .collect();
            by_each(asked, &found)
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
            .contains("can't be read: 6 people's messages they give, 6 from slack:C0ONE00001:"),
        "its journal says why, each writer and message counted once across the two: {}",
        came.journal
    );
    assert_eq!(
        each(&came.said, "verdict"),
        [""; 0],
        "the stop in a fence isn't written down as quoted by either search"
    );
    assert_eq!(
        (came.read_at, came.keys, came.stops.len()),
        (Some(READ_WHOLE), 0, 0),
        "Slack wasn't read whole, so its last whole read stays, nothing is kept as judged, \
         and what shows no stop is kept as none"
    );
}

#[test]
fn a_refusal_stands_while_too_few_writers_are_given_to_weigh() {
    static ROUNDS: AtomicUsize = AtomicUsize::new(0);
    let came = hearing(
        |tool, asked, now| {
            if tool != "slack_search_public_and_private" {
                return said(tool, now);
            }
            let (stop, word) = (fenced(&stop()), fenced("a word"));
            if asked["query"] == "pineapple" {
                if opens(asked) {
                    ROUNDS.fetch_add(1, Ordering::SeqCst);
                }
                let found = [(now - 62, &*stop), (now - 70, &*word), (now - 71, &*word)];
                return by_each(asked, &found);
            }
            // Refused for three rounds, the tag's search then goes
            // unanswered, which leaves the phrase's three writers: too few
            // to say how texts are worded, and no sign that they're read.
            if ROUNDS.load(Ordering::SeqCst) > 3 {
                return format!("{FAILS}Slack said: ratelimited");
            }
            let found: Vec<(u64, &str)> = (0..4)
                .map(|at| (now - 60 - at, if at == 2 { &*stop } else { &*word }))
                .collect();
            by_each(asked, &found)
        },
        // Until the row is told, and five rounds or more of the tag's
        // search unanswered.
        &Until {
            judging: 0,
            asks: 28,
            read_at: Some(READ_WHOLE),
        },
    );
    assert!(
        !came.journal.contains("reads as its writers' words again"),
        "too few writers show nothing of the wording, so the refusal doesn't end: {}",
        came.journal
    );
    assert_eq!(
        (each(&came.said, "verdict"), came.keys, came.read_at),
        (Vec::new(), 0, Some(READ_WHOLE)),
        "and the stop in a fence is never judged as quoted and written down as heard"
    );
}

#[test]
fn a_gateway_that_stops_answering_under_a_refusal_is_told_as_one_unreached() {
    static ROUNDS: AtomicUsize = AtomicUsize::new(0);
    let came = hearing(
        |tool, asked, now| {
            if tool != "slack_search_public_and_private" {
                return said(tool, now);
            }
            if asked["query"] == "pineapple" && opens(asked) {
                ROUNDS.fetch_add(1, Ordering::SeqCst);
            }
            // Refused for three rounds, then neither search is answered.
            if ROUNDS.load(Ordering::SeqCst) > 3 {
                return format!("{FAILS}Slack said: ratelimited");
            }
            if asked["query"] == "pineapple" {
                return nothing();
            }
            let word = fenced("a word");
            let found: Vec<(u64, &str)> = (0..6).map(|at| (now - 60 - at, &*word)).collect();
            by_each(asked, &found)
        },
        // Until the row is told, and more rounds unanswered than a gateway
        // may leave Slack unasked.
        &Until {
            judging: 0,
            asks: 40,
            read_at: Some(READ_WHOLE),
        },
    );
    assert!(
        came.why.contains("isn't answering"),
        "rounds nothing answered in aren't told as answers that can't be read: {}",
        came.why
    );
}

#[test]
fn a_refusal_that_lasts_weighs_a_page_read_in_part_then_asks_for_the_newest_alone() {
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
                by_each(asked, &found)
            }
        },
        // Until the row is told, and a few rounds on.
        &Until {
            judging: 0,
            asks: 14,
            read_at: Some(READ_WHOLE),
        },
    );
    assert!(
        came.why
            .contains("Slack's answers to the safe word can't be read")
            && came
                .journal
                .contains("can't be read: 20 people's messages they give, 20 from "),
        "the page a waiting search read is weighed, and told as answers it can't read: {} {}",
        came.why,
        came.journal
    );
    assert_eq!(
        (each(&came.said, "verdict"), came.keys),
        (Vec::new(), 0),
        "so none of that page is judged as quoted and written down as heard"
    );
    let pages = |asked: &&Value| asked.get("before").is_some();
    assert_eq!(
        came.searched.iter().filter(pages).count(),
        1,
        "once refused, a search asks for no page before its newest, though the last read \
         stays put, so no round reads back to it or on past a gap: {:?}",
        came.searched
    );
}

#[test]
fn once_its_answers_read_again_a_search_reads_back_to_the_last_read() {
    static ROUNDS: AtomicUsize = AtomicUsize::new(0);
    let came = hearing(
        |tool, asked, now| {
            if tool != "slack_search_public_and_private" {
                return said(tool, now);
            }
            if asked["query"] == "pineapple" {
                return nothing();
            }
            if asked.get("before").is_some() {
                return format!("{FAILS}Slack said: ratelimited");
            }
            if opens(asked) {
                ROUNDS.fetch_add(1, Ordering::SeqCst);
            }
            // Thirty words since the last read, each in a fence for six
            // rounds and bare from then on.
            let word = if ROUNDS.load(Ordering::SeqCst) <= 6 {
                fenced("a word")
            } else {
                "a word".to_owned()
            };
            let found: Vec<(u64, &str)> =
                (0..30).map(|at| (now - 60 - at, word.as_str())).collect();
            by_each(asked, &found)
        },
        // Until the row is told and, read again, its newest page is judged.
        &Until {
            judging: 20,
            asks: 0,
            read_at: Some(READ_WHOLE),
        },
    );
    let pages = |asked: &&Value| asked.get("before").is_some();
    let pages = came.searched.iter().filter(pages).count();
    assert_eq!(
        came.read_at,
        Some(READ_WHOLE),
        "the round the refusal ends in is no answer, so the last read stays put"
    );
    assert!(
        came.journal.contains("reads as its writers' words again") && pages >= 2,
        "the refusal over, the newest page alone is no answer: the search asks again for \
         the page before it, back to the last read ({pages} asked for): {}",
        came.journal
    );
}

/// The tag search's answer to `asked`: the stop, said a minute before
/// `now`, among five messages by other writers, each saying `hidden`.
/// For the first eight rounds, counted in `rounds`, every text is in a
/// fence, and the stop's holds a fence's mark of its own, so it alone
/// shows through, worded otherwise than its writer said it; from then
/// on each is bare.
fn fenced_then_bare(rounds: &AtomicUsize, asked: &Value, now: u64, hidden: &str) -> String {
    if opens(asked) {
        rounds.fetch_add(1, Ordering::SeqCst);
    }
    let (other, stop) = if rounds.load(Ordering::SeqCst) <= 8 {
        (fenced(hidden), fenced(&format!("``` {}", stop())))
    } else {
        (hidden.to_owned(), stop())
    };
    let found: Vec<(u64, &str)> = (0..6)
        .map(|at| (now - 60 - at, if at == 2 { &*stop } else { &*other }))
        .collect();
    by_each(asked, &found)
}

#[test]
fn a_stop_showing_through_answers_refused_is_kept_then_each_judged_once_they_read() {
    static ROUNDS: AtomicUsize = AtomicUsize::new(0);
    let came = hearing(
        |tool, asked, now| {
            if tool != "slack_search_public_and_private" {
                said(tool, now)
            } else if asked["query"] == "pineapple" {
                nothing()
            } else {
                // Each of the five hidden is a stop too: judged in its fence
                // it would be written down as quoted, and never again.
                fenced_then_bare(&ROUNDS, asked, now, &stop())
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
        .find("can't be read: 5 people's messages they give, 5 from ");
    let kept = came
        .journal
        .find("<5>a stop, in shadow, in an answer that couldn't be read: ");
    assert!(
        refused.is_some() && refused < kept && came.journal.contains("and 1 people's say a word"),
        "five in a fence beside the stop are refused, and the stop that shows is kept: {}",
        came.journal
    );
    assert_eq!(
        each(&came.said, "verdict"),
        ["stop"; 6],
        "left unjudged while refused, each is judged a stop once the answers read"
    );
    let whole = |stop: &Value| {
        stop["said_by"]
            .as_str()
            .is_some_and(|by| by.starts_with("U0WRITER") && !by.ends_with("(unconfirmed)"))
    };
    assert!(
        came.stops.len() == 6 && came.stops.iter().all(whole),
        "read at last, each stop is kept whole and the unconfirmed copy taken away: {:?}",
        came.stops
    );
}

/// Where a case's reader keeps its stops, once the case has said.
type Stops = Mutex<Option<PathBuf>>;

/// Marks each stop kept in `stops` as Joel's press does: `mark` is
/// `resumed` or `widened`.
fn joel_marks_each(stops: &Stops, mark: &str) {
    let stops = stops.lock().expect("where its stops are kept").clone();
    let stops = stops.expect("the case said where its stops are kept");
    for entry in std::fs::read_dir(&stops).expect("its stops are listed") {
        let file = entry.expect("a stop's record").path();
        let kept = std::fs::read_to_string(&file).expect("the record is read");
        let mut kept: Value = serde_json::from_str(&kept).expect("a record");
        kept[mark] = json!({ "at": 1, "by": "joel" });
        std::fs::write(&file, kept.to_string()).expect("the record is kept marked");
    }
}

#[test]
fn a_stop_widened_while_its_answers_were_refused_keeps_that_copy_once_they_read() {
    static ROUNDS: AtomicUsize = AtomicUsize::new(0);
    static STOPS: Stops = Mutex::new(None);
    let came = hearing_in(
        |tool, asked, now| {
            if tool != "slack_search_public_and_private" {
                return said(tool, now);
            }
            if asked["query"] == "pineapple" {
                return nothing();
            }
            // Joel widens the stop that showed through in the fifth round,
            // while its answers are still refused.
            if opens(asked) && ROUNDS.load(Ordering::SeqCst) == 4 {
                joel_marks_each(&STOPS, "widened");
            }
            fenced_then_bare(&ROUNDS, asked, now, "a word")
        },
        // Until the row is told and, read at last, all six are judged.
        &Until {
            judging: 6,
            asks: 0,
            read_at: None,
        },
        |own: &Path| *STOPS.lock().expect("where its stops are kept") = Some(own.join("stops")),
    );
    let unconfirmed = |stop: &&Value| {
        stop["said_by"]
            .as_str()
            .is_some_and(|by| by.ends_with("(unconfirmed)"))
    };
    let (copies, whole): (Vec<&Value>, Vec<&Value>) = came.stops.iter().partition(unconfirmed);
    assert!(
        matches!((&copies[..], &whole[..]), ([copy], [stop])
            if copy["widened"]["by"] == "joel" && copy["resumed"].is_null()
                && stop["resumed"].is_null()),
        "the copy Joel widened holds more than the stop kept whole, so it stands on \
         beside it, and the copy of its bare words goes: {:?}",
        came.stops
    );
}

#[test]
fn a_stop_resumed_while_its_answers_were_refused_stays_resumed_once_they_read() {
    static ROUNDS: AtomicUsize = AtomicUsize::new(0);
    static STOPS: Stops = Mutex::new(None);
    let came = hearing_in(
        |tool, asked, now| {
            if tool != "slack_search_public_and_private" {
                return said(tool, now);
            }
            if asked["query"] == "pineapple" {
                return nothing();
            }
            // Joel resumes the stop that showed through in the fifth round,
            // while its answers are still refused.
            if opens(asked) && ROUNDS.load(Ordering::SeqCst) == 4 {
                joel_marks_each(&STOPS, "resumed");
            }
            fenced_then_bare(&ROUNDS, asked, now, "a word")
        },
        // Until the row is told and, read at last, all six are judged.
        &Until {
            judging: 6,
            asks: 0,
            read_at: None,
        },
        |own: &Path| *STOPS.lock().expect("where its stops are kept") = Some(own.join("stops")),
    );
    let [stop] = came.stops.as_slice() else {
        panic!("one record stands for the stop: {:?}", came.stops);
    };
    assert!(
        stop["resumed"]["by"] == "joel"
            && stop["said_by"]
                .as_str()
                .is_some_and(|by| !by.ends_with("(unconfirmed)")),
        "the resume of its unconfirmed copy is carried to the stop kept whole, so it \
         doesn't stand again once the answers read: {stop}"
    );
    assert!(
        came.journal
            .contains("<5>a stop, in shadow, said before Joel resumed it, kept as resumed: "),
        "and its journal says so: {}",
        came.journal
    );
}
