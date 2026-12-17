//! Readings through a tool gateway: what a reading asks of one and
//! says of its answers, over a stand-in that answers each read from
//! what a case tells it. What the gateway itself is sent, and the
//! built command, are `gateway_asked.rs`'s.

use std::sync::{Condvar, Mutex};
use std::time::Duration;

use changes_github::asking::{LEAST, OUT_OF_TIME, TIME};
use changes_github::ending::ending;
use changes_github::gateway::reading::{
    AT_ONCE, HANGS, LONGEST_READ, NO_REPOSITORY, RAN_OUT, SLOW, Time, read, turn,
};
use changes_github::gateway::{Pull, Read, Refused};
use changes_github::read::{Ended, Reading};
use sense_reader::line::Line;
use sense_reader::unit::Unit;
use serde_json::{Value, json};

mod answers;

use answers::{HEAD, TERN, open, passing, refused, threads};

/// How long a case waits for the changes asked after at once to be
/// under way together, far past what starting a few threads takes on a
/// loaded machine: it is waited out only where they never are.
const NEVER_TOGETHER: Duration = Duration::from_secs(60);

/// The change `number` of tern, merged.
fn merged(number: u64) -> Value {
    let mut pull = open(number);
    pull["state"] = json!("closed");
    pull["merged"] = json!(true);
    pull
}

/// What an untouched open change answers to `read`.
fn untouched(pull: &Pull, read: &Read) -> Value {
    match read {
        Read::Change => open(pull.number),
        Read::Reviews(_) => json!([]),
        Read::Checks(_) => passing(),
        Read::Threads(_) => threads(0, &[], None),
    }
}

/// The units `wanted` names: tern's changes by number.
fn changes(wanted: impl IntoIterator<Item = u64>) -> Vec<Unit> {
    wanted
        .into_iter()
        .map(|number| Unit::parse(&format!("{TERN}/{number}")).expect("a unit"))
        .collect()
}

/// A reading of `wanted` over `answer`, with every read it asked, and
/// the time a reading has unless a case gives another.
fn read_of(
    wanted: &[&str],
    time: Time,
    answer: impl Fn(&Pull, &Read) -> Result<Value, Refused> + Sync,
) -> (Reading, Vec<(u64, Read)>) {
    let asked = Mutex::new(Vec::new());
    let ask = |pull: &Pull, read: &Read, _: Duration| {
        asked
            .lock()
            .expect("the asked")
            .push((pull.number, read.clone()));
        answer(pull, read)
    };
    let units = wanted
        .iter()
        .map(|said| Unit::parse(said).unwrap_or_else(|| panic!("{said} is a unit")))
        .collect();
    let reading = read(units, &ask, time, 0);
    // Whatever a case is of, each line is one the reader takes.
    for line in &reading.lines {
        assert!(
            Line::parse(&line.to_string()).is_some(),
            "sense-reader would take nothing of {line}"
        );
    }
    (reading, asked.into_inner().expect("the asked"))
}

fn whole() -> Time {
    Time::new(TIME, LEAST)
}

#[test]
fn an_open_change_is_read_by_four_reads_and_says_what_each_holds() {
    let (reading, asked) = read_of(&[&format!("{TERN}/12")], whole(), |pull, read| {
        Ok(untouched(pull, read))
    });
    assert_eq!(
        asked,
        [
            (12, Read::Change),
            (12, Read::Reviews(1)),
            (12, Read::Checks(1)),
            (12, Read::Threads(None)),
        ]
    );
    assert_eq!(
        reading.lines,
        [json!({
            "unit": format!("{TERN}/12"), "ends": false,
            "fields": {
                "state": "open", "draft": "no", "head": HEAD,
                "updated": "2026-12-05T04:50:41Z", "review": "asked", "conflicts": "no",
                "comments": 1, "threads": 0,
                "checks": "passing", "passing": 1, "failing": 0, "pending": 0,
            },
        })]
    );
    assert_eq!(reading.ended(0), Ended::Whole);
}

#[test]
fn a_change_that_has_ended_costs_its_one_read() {
    let (reading, asked) = read_of(&[&format!("{TERN}/12")], whole(), |pull, read| {
        assert_eq!(*read, Read::Change, "an ended change is read no further");
        Ok(merged(pull.number))
    });
    assert_eq!(asked, [(12, Read::Change)]);
    assert_eq!(reading.lines[0]["ends"], true);
    assert_eq!(reading.lines[0]["fields"]["state"], "merged");
}

#[test]
fn a_repository_s_unit_and_one_that_is_no_change_s_are_refused_unasked() {
    let wanted = [TERN, "changes/github.com/jsama", &format!("{TERN}/12")];
    let (reading, asked) = read_of(&wanted, whole(), |pull, read| Ok(untouched(pull, read)));
    assert_eq!(
        reading.lines[..2],
        [
            refused("changes/github.com/jsama", "too many beneath it"),
            refused(TERN, NO_REPOSITORY),
        ]
    );
    assert!(asked.iter().all(|(number, _)| *number == 12), "{asked:?}");
    assert_eq!((reading.answered, reading.refused), (1, 2));
    assert_eq!(reading.ended(0), Ended::Short);
}

#[test]
fn a_change_github_can_t_answer_is_refused_in_our_words_and_the_others_read() {
    let wanted: Vec<String> = (12..=16).map(|number| format!("{TERN}/{number}")).collect();
    let wanted: Vec<&str> = wanted.iter().map(String::as_str).collect();
    let own = "the tool gateway answered an error of its own";
    let (reading, _) = read_of(&wanted, whole(), |pull, read| match pull.number {
        13 => Err(Refused::Gone),
        14 => Err(Refused::Unread("GitHub answered 403".to_owned())),
        // An error to one call is that change's alone.
        15 => Err(Refused::Unread(own.to_owned())),
        // Another change than the one asked after is said of nothing.
        16 if *read == Read::Change => Ok(open(17)),
        _ => Ok(untouched(pull, read)),
    });
    assert_eq!(reading.lines[0]["fields"]["state"], "open");
    assert_eq!(
        reading.lines[1..],
        [
            refused(&format!("{TERN}/13"), "not there, or not readable here"),
            refused(&format!("{TERN}/14"), "GitHub answered 403"),
            refused(&format!("{TERN}/15"), own),
            refused(&format!("{TERN}/16"), "GitHub said nothing of it"),
        ]
    );
    assert_eq!(reading.unasked, None, "the gateway was asked throughout");
    assert_eq!(reading.ended(0), Ended::Short);
}

#[test]
fn a_read_beside_the_change_that_fails_leaves_unsaid_what_it_would_say() {
    let failing = Refused::Unread("GitHub answered 502".to_owned());
    for (failed, unsaid) in [
        (Read::Reviews(1), "review"),
        (Read::Checks(1), "checks"),
        (Read::Threads(None), "threads"),
    ] {
        let (reading, _) = read_of(&[&format!("{TERN}/12")], whole(), |pull, read| {
            if *read == failed {
                Err(failing.clone())
            } else {
                Ok(untouched(pull, read))
            }
        });
        let fields = &reading.lines[0]["fields"];
        assert_eq!(fields["state"], "open", "{failed:?}");
        for field in ["review", "checks", "threads"] {
            assert_eq!(
                fields.get(field).is_none(),
                field == unsaid,
                "{field} with {failed:?} failing"
            );
        }
        if unsaid == "checks" {
            for count in ["passing", "failing", "pending"] {
                assert_eq!(fields.get(count), None, "{count} with the checks unread");
            }
        }
        assert_eq!(reading.ended(0), Ended::Whole, "the change was read");
    }
}

/// A member's review, as the gateway's read answers one.
fn review(reviewer: u64, state: &str) -> Value {
    json!({"user": {"id": reviewer}, "state": state, "author_association": "MEMBER"})
}

#[test]
fn reviews_and_threads_are_read_page_after_page_and_left_unsaid_past_what_is_read() {
    let comments: Vec<Value> = (0..100).map(|_| review(2, "COMMENTED")).collect();
    let (reading, asked) = read_of(&[&format!("{TERN}/12")], whole(), |pull, read| {
        Ok(match read {
            Read::Reviews(1) => json!(comments),
            Read::Reviews(_) => json!([review(1, "APPROVED")]),
            Read::Threads(None) => threads(3, &[false, true], Some("then")),
            Read::Threads(Some(mark)) => {
                assert_eq!(mark, "then", "the next page is asked by the mark given");
                threads(3, &[false], None)
            }
            _ => untouched(pull, read),
        })
    });
    assert!(asked.contains(&(12, Read::Reviews(2))), "{asked:?}");
    assert!(!asked.contains(&(12, Read::Reviews(3))), "{asked:?}");
    let fields = &reading.lines[0]["fields"];
    assert_eq!(
        (&fields["review"], &fields["threads"]),
        (&json!("approved"), &json!(2))
    );

    // Reviews and threads that never end are left at a few pages each.
    let (reading, asked) = read_of(&[&format!("{TERN}/12")], whole(), |pull, read| {
        Ok(match read {
            Read::Reviews(_) => json!(comments),
            Read::Threads(_) => threads(1000, &[false; 20], Some("then")),
            _ => untouched(pull, read),
        })
    });
    let pages = |of: fn(&Read) -> bool| asked.iter().filter(|(_, read)| of(read)).count();
    assert_eq!(pages(|read| matches!(read, Read::Reviews(_))), 3);
    assert_eq!(pages(|read| matches!(read, Read::Threads(_))), 5);
    let fields = &reading.lines[0]["fields"];
    assert_eq!((fields.get("review"), fields.get("threads")), (None, None));
    assert_eq!(fields["checks"], "passing", "what was read whole is said");
}

/// A page of `runs` passing check runs of `head`, of `all` there are,
/// saying whether `more` follow and what the tool sums the whole as.
fn page_of_checks(head: &str, runs: usize, all: u64, more: bool) -> Value {
    let build = json!({
        "source": "check_run", "name": "build", "status": "completed", "conclusion": "success",
    });
    json!({
        "head_sha": head, "check_runs_total": all, "status_contexts_total": 0,
        "overall_state": "pending", "checks": vec![build; runs],
        "pagination": {"has_more": more, "complete": !more},
    })
}

#[test]
fn checks_are_read_page_after_page_and_counted_where_the_pages_hold_them_all() {
    let checks_of = |answer: fn(u64) -> Value| {
        let (reading, asked) = read_of(&[&format!("{TERN}/12")], whole(), |pull, read| {
            Ok(match read {
                Read::Checks(page) => answer(*page),
                _ => untouched(pull, read),
            })
        });
        let pages = asked
            .iter()
            .filter(|(_, read)| matches!(read, Read::Checks(_)))
            .count();
        (reading.lines[0]["fields"].clone(), pages)
    };
    // Two pages hold them all: each is counted.
    let (fields, pages) = checks_of(|page| page_of_checks(HEAD, 60, 120, page == 1));
    assert_eq!(pages, 2);
    assert_eq!(
        (&fields["checks"], &fields["passing"]),
        (&json!("passing"), &json!(120))
    );
    // Checks that never end are left at a few pages, and said as the
    // tool sums the whole of them, with no count.
    let (fields, pages) = checks_of(|_| page_of_checks(HEAD, 100, 1000, true));
    assert_eq!(pages, 3);
    assert_eq!(fields["checks"], "pending");
    assert_eq!(fields.get("passing"), None, "700 went unread");
    // Pages of two heads, as where the change was pushed to between
    // them, say nothing of either.
    let (fields, pages) = checks_of(|page| {
        let head = if page == 1 {
            HEAD
        } else {
            "0000000000000000000000000000000000000000"
        };
        page_of_checks(head, 60, 120, page == 1)
    });
    assert_eq!(pages, 2);
    assert_eq!(fields.get("checks"), None);
}

#[test]
fn once_the_gateway_can_t_be_asked_nothing_more_is_and_each_change_is_refused() {
    let wanted: Vec<String> = (1..=40).map(|number| format!("{TERN}/{number}")).collect();
    let wanted: Vec<&str> = wanted.iter().map(String::as_str).collect();
    let down = "the tool gateway wasn't reached: a stand-in";
    let (reading, asked) = read_of(&wanted, whole(), |_, _| {
        Err(Refused::Unasked(down.to_owned()))
    });
    assert!(
        asked.len() <= AT_ONCE,
        "{} reads were asked of a gateway that is down",
        asked.len()
    );
    assert_eq!(reading.refused, 40);
    for line in &reading.lines {
        assert_eq!(line["refused"], "GitHub couldn't be asked");
    }
    assert_eq!(reading.unasked.as_deref(), Some(down));
    assert_eq!(reading.ended(0), Ended::Unasked);
    // It ends as a GitHub that couldn't be asked, and nobody is sent to
    // a broker that wasn't.
    let failure = ending(&reading, 0, true).expect_err("nothing was read");
    assert_eq!(failure.code(), terminal_kit::Exit::Unavailable.code());
}

#[test]
fn a_gateway_that_stops_answering_part_way_leaves_what_it_answered_said() {
    let down = "the tool gateway answered 503";
    let (reading, _) = read_of(&[&format!("{TERN}/12")], whole(), |pull, read| match read {
        Read::Threads(_) => Err(Refused::Unasked(down.to_owned())),
        _ => Ok(untouched(pull, read)),
    });
    assert_eq!(reading.answered, 1, "a change under way is still said");
    let fields = &reading.lines[0]["fields"];
    assert_eq!(fields["checks"], "passing");
    assert_eq!(fields.get("threads"), None);
    assert_eq!(reading.unasked.as_deref(), Some(down));
    assert_eq!(reading.ended(0), Ended::Short, "its lines are to be taken");
}

#[test]
fn a_slow_read_is_its_change_s_alone_until_a_few_have_been_slow() {
    // One change's own read is slow: it is refused, and the next read.
    let wanted = [format!("{TERN}/12"), format!("{TERN}/13")];
    let wanted: Vec<&str> = wanted.iter().map(String::as_str).collect();
    let (reading, _) = read_of(&wanted, whole(), |pull, read| match pull.number {
        12 => Err(Refused::Slow),
        _ => Ok(untouched(pull, read)),
    });
    assert_eq!(reading.lines[0], refused(&format!("{TERN}/12"), SLOW));
    assert_eq!(reading.lines[1]["fields"]["state"], "open");
    assert_eq!(reading.unasked, None, "one slow read stops nothing");

    // A gateway that answers nothing in time is left after a few
    // waits, not one a change.
    let wanted: Vec<String> = (1..=40).map(|number| format!("{TERN}/{number}")).collect();
    let wanted: Vec<&str> = wanted.iter().map(String::as_str).collect();
    let (reading, asked) = read_of(&wanted, whole(), |_, _| Err(Refused::Slow));
    assert!(
        asked.len() < 2 * AT_ONCE,
        "{} reads were waited out of a gateway that hangs",
        asked.len()
    );
    assert_eq!(reading.unasked.as_deref(), Some(HANGS));
    assert_eq!(reading.refused, 40);
    for line in &reading.lines {
        let why = line["refused"].as_str().expect("a refusal");
        assert!([SLOW, "GitHub couldn't be asked"].contains(&why), "{why}");
    }

    // It is the fourth slow read that stops the asking: the three
    // beside one change don't, and one more of another change does.
    let beside_slow = |pull: &Pull, read: &Read| match (pull.number, read) {
        (12, Read::Change) => Ok(untouched(pull, read)),
        _ => Err(Refused::Slow),
    };
    let (reading, _) = read_of(&[&format!("{TERN}/12")], whole(), beside_slow);
    assert_eq!(reading.unasked, None, "three slow reads stopped the asking");
    assert_eq!(reading.answered, 1);
    let wanted = [format!("{TERN}/12"), format!("{TERN}/13")];
    let wanted: Vec<&str> = wanted.iter().map(String::as_str).collect();
    let (reading, _) = read_of(&wanted, whole(), beside_slow);
    assert_eq!(reading.unasked.as_deref(), Some(HANGS), "four did not");
}

#[test]
fn each_read_is_given_no_longer_than_the_reading_has_left_nor_the_longest_a_read_waits() {
    for (whole, most) in [
        (TIME, LONGEST_READ),
        (Duration::from_secs(7), Duration::from_secs(7)),
    ] {
        let given = Mutex::new(Vec::new());
        let ask = |pull: &Pull, read: &Read, within: Duration| {
            given.lock().expect("the given").push(within);
            Ok(untouched(pull, read))
        };
        let reading = read(
            changes([12]),
            &ask,
            Time::new(whole, Duration::from_secs(1)),
            0,
        );
        assert_eq!(reading.answered, 1);
        let given = given.into_inner().expect("the given");
        assert_eq!(given.len(), 4, "a change is four reads");
        for within in given {
            assert!(
                within <= most && !within.is_zero(),
                "a read was given {within:?} of a reading with {whole:?}"
            );
        }
    }
    // A read the reading's own end cut short says so, and not that the
    // gateway is slow or down.
    let short = Time::new(Duration::from_secs(7), Duration::from_secs(1));
    let (reading, _) = read_of(&[&format!("{TERN}/12")], short, |_, _| Err(Refused::Slow));
    assert_eq!(reading.lines, [refused(&format!("{TERN}/12"), RAN_OUT)]);
    assert_eq!(reading.unasked, None);
}

#[test]
fn no_change_is_begun_with_less_time_to_go_than_the_least() {
    let short = Time::new(Duration::from_secs(3), Duration::from_secs(5));
    let (reading, asked) = read_of(&[&format!("{TERN}/12")], short, |pull, read| {
        Ok(untouched(pull, read))
    });
    assert_eq!(asked, []);
    assert_eq!(
        reading.lines,
        [refused(&format!("{TERN}/12"), "GitHub couldn't be asked")]
    );
    assert_eq!(reading.unasked.as_deref(), Some(OUT_OF_TIME));
}

#[test]
fn a_few_changes_are_asked_after_at_once() {
    // The first read of each of the first few changes waits for the
    // others' to be under way with it, which they are only where that
    // many changes are asked after at once.
    let (under_way, moved) = (Mutex::new(0), Condvar::new());
    let ask = |pull: &Pull, read: &Read, _: Duration| {
        if *read == Read::Change && usize::try_from(pull.number).is_ok_and(|at| at <= AT_ONCE) {
            let mut count = under_way.lock().expect("the count");
            *count += 1;
            moved.notify_all();
            let (count, waited) = moved
                .wait_timeout_while(count, NEVER_TOGETHER, |count| *count < AT_ONCE)
                .expect("the count");
            assert!(
                !waited.timed_out(),
                "{count} changes were asked after at once, not {AT_ONCE}"
            );
        }
        Ok(untouched(pull, read))
    };
    let reading = read(changes(1..=8), &ask, whole(), 0);
    assert_eq!(reading.answered, 8);
}

#[test]
fn which_change_is_asked_after_first_turns_and_their_lines_keep_their_order() {
    // A gateway that is down is asked after no more changes than are
    // asked after at once: the first few from the one the turn counts
    // to, round to the first again.
    for (turn, first) in [
        (0, [1, 2, 3, 4]),
        (4, [5, 6, 7, 8]),
        (6, [7, 8, 1, 2]),
        (12, [5, 6, 7, 8]),
    ] {
        let begun = Mutex::new(Vec::new());
        let ask = |pull: &Pull, _: &Read, _: Duration| {
            begun.lock().expect("the begun").push(pull.number);
            Err::<Value, _>(Refused::Unasked("a stand-in is down".to_owned()))
        };
        let reading = read(changes([3, 8, 1, 6, 2, 7, 4, 5]), &ask, whole(), turn);
        let begun = begun.into_inner().expect("the begun");
        assert!(!begun.is_empty(), "turn {turn} asked after nothing");
        for number in &begun {
            assert!(first.contains(number), "turn {turn} began with {number}");
        }
        let units: Vec<Value> = reading
            .lines
            .iter()
            .map(|line| line["unit"].clone())
            .collect();
        let ordered: Vec<Value> = (1..=8)
            .map(|number| json!(format!("{TERN}/{number}")))
            .collect();
        assert_eq!(units, ordered, "turn {turn}");
    }
    // Whatever the turn, a change's line says that change: the one
    // GitHub says isn't there is refused on its own line and no other.
    for turn in 0..8 {
        let ask = |pull: &Pull, read: &Read, _: Duration| match pull.number {
            5 => Err(Refused::Gone),
            _ => Ok(untouched(pull, read)),
        };
        let reading = read(changes(1..=8), &ask, whole(), turn);
        for (line, number) in reading.lines.iter().zip(1..=8) {
            assert_eq!(line["unit"], format!("{TERN}/{number}"), "turn {turn}");
            assert_eq!(
                line.get("refused").is_some(),
                number == 5,
                "turn {turn} said {line} of {number}"
            );
        }
    }
}

#[test]
fn a_reading_s_turn_is_its_minute() {
    for (seconds, minute) in [(0, 0), (59, 0), (60, 1), (119, 1), (3_600, 60)] {
        assert_eq!(turn(Duration::from_secs(seconds)), minute, "{seconds} s");
    }
}
