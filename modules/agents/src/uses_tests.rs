//! The cases of `uses.rs`, in a file of their own: a reading read as
//! its node says it, a rate made of two, what can be said of a cell
//! with no reading, and the reader asking only while it's wanted.

use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixListener;
use std::thread;

use super::*;

const NOON: &str = "2026-12-14T12:00:00Z";
const SINCE: &str = "2026-12-14T08:00:00Z";

/// What a node says a session uses, read `seconds` after noon, with
/// its processor time, and the bytes it read and wrote, at `counts`.
fn uses(seconds: u8, counts: [u64; 3]) -> Value {
    json!({
        "at": format!("2026-12-14T12:00:{seconds:02}.702963674Z"), "since": SINCE,
        "cpu_usec": counts[0], "memory_bytes": 2_000_000_000_u64,
        "memory_peak_bytes": 3_500_000_000_u64, "read_bytes": counts[1],
        "written_bytes": counts[2], "processes": 19,
    })
}

/// The session `id`'s record, held here, bearing `uses`.
fn record(id: &str, uses: &Value) -> Value {
    json!({"held": "h-1", "here": true, "machine": "harbour",
        "presence": {"session": id}, "uses": uses})
}

/// A node's answer saying `uses` of the session `s-1`, heard at `heard`.
fn answer(uses: &Value, heard: Instant) -> Answer {
    let reply = json!({"Ok": {"Sessions": [record("s-1", uses)]}});
    Answer::of(Some(&reply), heard)
}

/// What `s-1` uses once each of `said` was heard in turn.
fn heard(said: &[Value]) -> Use {
    let (mut told, now) = (Told::default(), Instant::now());
    for uses in said {
        told.hear(answer(uses, now));
    }
    told.used("s-1", now).expect("a reading of it is in hand")
}

#[test]
fn a_reading_is_read_as_its_node_says_it_and_a_null_is_no_count() {
    let said = Used::said(&record("s-1", &uses(0, [7, 8, 9]))).expect("its reading reads");
    assert_eq!(
        (said.cpu_usec, said.memory, said.peak, said.processes),
        (Some(7), Some(2_000_000_000), Some(3_500_000_000), Some(19))
    );
    assert_eq!((said.read, said.written), (Some(8), Some(9)));
    assert_eq!(
        said.since, SINCE,
        "when its hold began, as the node says it"
    );
    let mut older = uses(0, [7, 8, 9]);
    older["memory_peak_bytes"] = Value::Null;
    older
        .as_object_mut()
        .expect("an object")
        .remove("read_bytes");
    let said = Used::said(&record("s-1", &older)).expect("a null is a reading still");
    assert_eq!(
        (said.peak, said.read, said.memory),
        (None, None, Some(2_000_000_000)),
        "a count the kernel says none of is none, never nought"
    );
    let unknown = [
        json!({"uses": null}),
        json!({}),
        json!({"uses": {"at": 5, "since": SINCE}}),
        json!({"uses": {"at": NOON}}),
        json!({"uses": {"at": NOON, "since": SINCE, "cpu_usec": 1.5}}),
        json!({"uses": {"at": NOON, "since": SINCE, "processes": "19"}}),
    ];
    for record in &unknown {
        assert_eq!(Used::said(record), None, "{record} bears no reading");
    }
    let listed = unknown.map(|record| Listed::of(&record));
    assert_eq!(
        listed[..2],
        [Listed::Bare, Listed::Bare],
        "a record with no uses is one its node says nothing of"
    );
    assert!(
        listed[2..].iter().all(|one| *one == Listed::Misread),
        "and one with uses in another shape is misread, not unsaid"
    );
}

#[test]
fn a_rate_is_made_of_two_readings_and_the_time_between_them() {
    let first = heard(&[uses(0, [1_000_000, 500, 900])]);
    assert_eq!(
        (first.memory, first.peak, first.processes),
        (
            Figure::Said(2_000_000_000),
            Figure::Said(3_500_000_000),
            Figure::Said(19)
        ),
        "its counts are said from the first reading"
    );
    assert_eq!(
        (first.cores, first.read, first.written, first.span),
        (Figure::Pending, Figure::Pending, Figure::Pending, None),
        "one reading says no rate"
    );
    let both = heard(&[
        uses(0, [1_000_000, 500, 900]),
        uses(5, [11_000_000, 1_000_500, 250_900]),
    ]);
    assert_eq!(
        both.cores,
        Figure::Said(2.0),
        "ten seconds of processor in five"
    );
    assert_eq!(
        (both.read, both.written),
        (Figure::Said(12_000_000), Figure::Said(3_000_000)),
        "a million bytes in five seconds is twelve a minute"
    );
    assert_eq!(both.span, Some(Duration::from_secs(5)));
    assert_eq!(
        both.hold(),
        Some(Hold {
            cores: 2.0,
            memory: 2_000_000_000
        })
    );
    assert_eq!(first.hold(), None, "no sum takes a cell with no rate yet");
}

#[test]
fn a_reading_said_again_keeps_its_rate_and_one_of_another_hold_makes_none() {
    let (once, twice) = (uses(0, [1_000_000, 0, 0]), uses(5, [11_000_000, 0, 0]));
    let again = heard(&[once.clone(), twice.clone(), twice.clone()]);
    assert_eq!(
        again.cores,
        Figure::Said(2.0),
        "the node keeps a reading five seconds, and says it again inside them"
    );
    let mut began = uses(10, [500, 0, 0]);
    began["since"] = json!("2026-12-14T12:00:07Z");
    let anew = heard(&[once.clone(), twice.clone(), began]);
    assert_eq!(
        (anew.cores, anew.span),
        (Figure::Pending, None),
        "a hold begun since counts from nought, and is its own first reading"
    );
    let fell = heard(&[twice.clone(), uses(10, [500, 0, 0])]);
    assert_eq!(
        (fell.cores, fell.read),
        (Figure::Pending, Figure::Said(0)),
        "a count that fell says no rate, and one that stood says none moved"
    );
    let mut later = uses(0, [900_000_000, 0, 0]);
    later["at"] = json!("2026-12-14T12:02:00Z");
    let late = heard(&[once, later]);
    assert_eq!(
        late.cores,
        Figure::Pending,
        "over more than a minute it would be its average since, so it is none"
    );
    let mut bare = twice;
    bare["cpu_usec"] = Value::Null;
    let uncounted = heard(&[uses(0, [1, 0, 0]), bare]);
    assert_eq!(
        (uncounted.cores, uncounted.read),
        (Figure::Uncounted, Figure::Said(0)),
        "a count the kernel says none of is no rate to wait for"
    );
}

#[test]
fn what_was_heard_before_the_reader_rested_is_no_reading_of_now() {
    let (mut told, now) = (Told::default(), Instant::now());
    told.hear(answer(&uses(0, [1, 0, 0]), now));
    let rested = now + WANTED_FOR + PACE + Duration::from_secs(1);
    assert_eq!(told.used("s-1", rested), None);
    assert_eq!(told.used("s-2", now), None, "nor is one never said");
    told.hear(answer(&uses(5, [11_000_000, 0, 0]), rested));
    let anew = told.used("s-1", rested).expect("a reading of now");
    assert_eq!(
        anew.cores,
        Figure::Pending,
        "nor does it make a rate with the first read since"
    );
}

#[test]
fn a_reading_is_as_old_as_when_its_node_first_said_it() {
    let (mut told, now) = (Told::default(), Instant::now());
    let later = now + Duration::from_secs(10);
    let lapsed = now + WANTED_FOR + PACE + Duration::from_secs(1);
    told.hear(answer(&uses(5, [1, 0, 0]), now));
    told.hear(answer(&uses(5, [1, 0, 0]), later));
    assert!(
        told.used("s-1", later).is_some(),
        "said again inside its time, it stands"
    );
    assert_eq!(
        told.used("s-1", lapsed),
        None,
        "a reading the node never reads anew grows old, however often it is said"
    );
    let mut back = uses(0, [9, 0, 0]);
    back["memory_bytes"] = json!(7);
    told.hear(answer(&back, later));
    let stepped = told.used("s-1", lapsed).expect("the one read last");
    assert_eq!(
        (stepped.memory, stepped.cores, stepped.span),
        (Figure::Said(7), Figure::Pending, None),
        "one read at an earlier time takes its place, and makes no rate with it"
    );
    told.hear(Answer::of(
        Some(&json!({"Ok": {"Sessions": [record("s-1", &Value::Null)]}})),
        later,
    ));
    assert_eq!(
        told.used("s-1", later),
        None,
        "and one its node lists with none any more is said no longer"
    );
}

/// A held session with no reading: `s-2` here, or `s-3` on heron.
fn held(here: bool) -> Value {
    if here {
        json!({"held": "h-2", "here": true, "machine": "harbour",
            "presence": {"session": "s-2"}})
    } else {
        json!({"held": "h-3", "here": false, "machine": "heron",
            "presence": {"session": "s-3"}})
    }
}

/// A node's answer listing `records`, heard at `heard`.
fn listed_at(records: &[&Value], heard: Instant) -> Answer {
    Answer::of(Some(&json!({"Ok": {"Sessions": records}})), heard)
}

#[test]
fn a_cell_with_no_reading_says_why_it_has_none() {
    let now = Instant::now();
    let of = |told: &Told, record: &Value, mac: bool| told.of(Session(record), || 3, || mac, now);
    let (here, far) = (held(true), held(false));
    let unheld = json!({"here": true, "presence": {"session": "s-4"}});
    let hosted = json!({"held": "h-5", "here": true, "host": "7f", "presence": {"session": "s-5"}});
    let by_presence = json!({"here": false,
        "presence": {"session": "s-6", "hosted": {"host": "7f"}}});
    let unasked = Told::default();
    assert_eq!(of(&unasked, &far, false), Uses::Unread(Unread::Far));
    assert_eq!(
        of(&unasked, &here, false),
        Uses::Unread(Unread::Asked),
        "a node that has said nothing is asked, and its answer follows"
    );
    assert_eq!(of(&unasked, &unheld, false), Uses::Absent(Absent::Unheld));
    for record in [&hosted, &by_presence] {
        assert_eq!(
            of(&unasked, record, false),
            Uses::Absent(Absent::Hosted(3)),
            "{record} runs in a pi host, wherever it is and whatever holds it"
        );
    }
    let listing = |records: &[&Value]| listed_at(records, now);
    let mut silent = Told::default();
    silent.hear(Answer::of(None, now));
    assert_eq!(
        of(&silent, &here, false),
        Uses::Unread(Unread::Failed(Failed::Silent)),
        "no reply is a node that didn't answer in time"
    );
    let mut failed = Answer::of(None, now);
    failed.failed = Some(Failed::Unreached);
    silent.hear(failed);
    assert_eq!(
        of(&silent, &here, false),
        Uses::Unread(Unread::Failed(Failed::Unreached)),
        "and one the reader couldn't reach says that"
    );
    silent.hear(Answer::of(Some(&json!({"Ok": "Noted"})), now));
    assert_eq!(
        of(&silent, &here, false),
        Uses::Unread(Unread::Failed(Failed::Misshapen)),
        "a reply that is no list is one in no shape read here"
    );
    silent.hear(listing(&[]));
    assert_eq!(
        of(&silent, &here, false),
        Uses::Unread(Unread::Unnamed),
        "one that answers and hasn't listed it names no such session, as one begun since"
    );
    silent.hear(listing(&[&here]));
    assert_eq!(
        of(&silent, &here, false),
        Uses::Unread(Unread::Older),
        "a node that says no session's may be from before it counted them"
    );
    assert_eq!(
        of(&silent, &here, true),
        Uses::Absent(Absent::Unscoped),
        "but on a Mac no hold runs in a scope, whatever the node"
    );
    assert_eq!(
        of(&silent, &far, false),
        Uses::Unread(Unread::Far),
        "and this machine's node says nothing of a cell elsewhere"
    );
    let lapsed = now + WANTED_FOR + PACE + Duration::from_secs(1);
    assert_eq!(
        silent.of(Session(&here), || 3, || false, lapsed),
        Uses::Unread(Unread::Asked),
        "an answer from before the reader rested says nothing of now, and it is asked anew"
    );
}

#[test]
fn a_cell_its_node_lists_with_no_reading_says_what_the_node_said_of_it() {
    let now = Instant::now();
    let of = |told: &Told, record: &Value, mac: bool| told.of(Session(record), || 3, || mac, now);
    let listing = |records: &[&Value]| listed_at(records, now);
    let (here, far) = (held(true), held(false));
    let counted = record("s-1", &uses(0, [1, 0, 0]));
    let mut says = Told::default();
    says.hear(listing(&[&counted]));
    assert_eq!(
        of(&says, &here, false),
        Uses::Unread(Unread::Unnamed),
        "a node that counts others hasn't said this one has none until it lists it"
    );
    says.hear(listing(&[&counted, &here, &far]));
    assert_eq!(
        of(&says, &here, false),
        Uses::Absent(Absent::Unscoped),
        "listed with none by a node that counts others, it has no scope to count"
    );
    assert_eq!(
        of(&says, &far, false),
        Uses::Unread(Unread::Far),
        "which this machine's node says of no cell elsewhere, though it lists them"
    );
    let mut odd = here.clone();
    odd["uses"] = json!({"at": NOON, "since": SINCE, "processes": "19"});
    says.hear(listing(&[&counted, &odd]));
    assert_eq!(
        of(&says, &here, false),
        Uses::Unread(Unread::Misread),
        "one said in a shape unknown here has a figure that isn't read, not none"
    );
    says.hear(Answer::of(None, now));
    assert_eq!(
        of(&says, &here, false),
        Uses::Unread(Unread::Misread),
        "and what the node last said of it stands while the node is silent"
    );
    assert_eq!(
        of(&says, &counted, false).hold(),
        None,
        "one reading is said, and holds no rate to sum"
    );
    let own = json!({"here": false, "host": "7f", "presence": {"session": "s-1"}});
    assert!(
        matches!(of(&says, &own, false), Uses::Said(_)),
        "a reading in hand is said, though its record names a host and no hold"
    );
}

#[test]
fn a_cell_elsewhere_says_what_its_own_machines_node_answered_of_it() {
    let now = Instant::now();
    let lapsed = now + WANTED_FOR + PACE + Duration::from_secs(1);
    let far = held(false);
    let of = |told: &Told| told.of(Session(&far), || 3, || false, now);
    let asked = ["s-3".to_owned()];
    let brought = |reply: &Value| crate::uses_far::answer("heron", &asked, Some(reply), now);
    let counted = json!({"Ok": {"Uses": {"s-3": uses(0, [1, 2, 3])}}});
    let mut told = asked_of(&["s-3"], now);
    assert_eq!(
        of(&told),
        Uses::Unread(Unread::Asked),
        "asked of, its node has still to say, which is not that nothing asks it"
    );
    told.hear(brought(&counted));
    assert!(
        matches!(of(&told), Uses::Said(_)),
        "a reading brought from its machine's node is said as this machine's is"
    );
    told.hear(listed_at(&[&far], now));
    assert!(
        matches!(of(&told), Uses::Said(_)),
        "and this machine's node, which lists it with none, takes nothing from that"
    );
    assert_eq!(
        told.of(Session(&far), || 3, || false, lapsed),
        Uses::Unread(Unread::Far),
        "until nothing shows it, when its node is asked no more"
    );
    let mut bare = asked_of(&["s-3"], now);
    bare.hear(brought(&json!({"Ok": {"Uses": {}}})));
    assert_eq!(
        of(&bare),
        Uses::Absent(Absent::Unscoped),
        "one its own machine's node leaves out has no figure there, whatever else it says"
    );
    let why = "heron is reached by no link here now";
    let mut refused = asked_of(&["s-3"], now);
    refused.hear(brought(&json!({"Err": why})));
    assert_eq!(
        of(&refused),
        Uses::Refused(why.to_owned()),
        "a refusal is said in the node's own words"
    );
    assert_eq!(
        refused.of(Session(&far), || 3, || false, lapsed),
        Uses::Unread(Unread::Far),
        "for as long as it is one of now"
    );
    refused.hear(brought(&json!({"Ok": {"Uses": {}}})));
    assert_eq!(
        of(&refused),
        Uses::Absent(Absent::Unscoped),
        "and an answer ends it, whatever that answer says"
    );
    told.hear(brought(&json!({"Err": why})));
    assert!(
        matches!(of(&told), Uses::Said(_)),
        "while a reading of now stands through a refusal after it"
    );
}

/// What the nodes said, with heron's asked of `sessions` at `at`.
fn asked_of(sessions: &[&str], at: Instant) -> Told {
    let sessions = sessions.iter().map(|id| (*id).to_owned()).collect();
    let mut told = Told::default();
    told.asked(&BTreeMap::from([("heron".to_owned(), sessions)]), at, PACE);
    told
}

#[test]
fn what_a_node_asked_less_often_said_is_a_reading_of_now_that_much_longer() {
    let now = Instant::now();
    let slow = crate::uses_far::LENS_PACE;
    let (far, here) = (held(false), record("s-2", &uses(0, [1, 2, 3])));
    let asked = ["s-3".to_owned()];
    let shown = BTreeMap::from([("heron".to_owned(), asked.to_vec())]);
    let brought = |seconds: u8, cpu: u64, heard: Instant| {
        let reply = json!({"Ok": {"Uses": {"s-3": uses(seconds, [cpu, 2, 3])}}});
        crate::uses_far::answer("heron", &asked, Some(&reply), heard)
    };
    let mut told = Told::default();
    told.asked(&shown, now, slow);
    told.hear(brought(0, 1_000_000, now));
    told.hear(listed_at(&[&here], now));
    let next = now + slow;
    assert!(
        matches!(told.of(Session(&far), || 3, || false, next), Uses::Said(_)),
        "a reading the lens asked for stands until its machine is asked again"
    );
    assert_eq!(
        told.used("s-2", next),
        None,
        "while this machine's, read each pace, is one of now no longer than it was"
    );
    told.asked(&shown, next, slow);
    told.hear(brought(30, 16_000_000, next));
    let Uses::Said(used) = told.of(Session(&far), || 3, || false, next) else {
        panic!("a reading of now is said");
    };
    assert_eq!(
        used.cores,
        Figure::Said(0.5),
        "and a rate is made of two readings that far apart"
    );
    assert_eq!(
        told.of(
            Session(&far),
            || 3,
            || false,
            next + slow + WANTED_FOR + PACE
        ),
        Uses::Unread(Unread::Far),
        "until its machine is asked no more"
    );
}

#[test]
fn a_cell_elsewhere_says_its_node_is_unanswered_only_while_it_is_asked_of() {
    let now = Instant::now();
    let far = held(false);
    let of = |told: &Told, record: &Value| told.of(Session(record), || 3, || false, now);
    let asked = ["s-3".to_owned()];
    let mut told = asked_of(&["s-3"], now);
    told.hear(crate::uses_far::answer("heron", &asked, None, now));
    assert_eq!(
        of(&told, &far),
        Uses::Unread(Unread::Failed(Failed::Silent)),
        "an ask nothing answered in time says so"
    );
    // This machine's node answers of another cell there: nothing was
    // asked of this one in that answer, so its own is still to come.
    let other = ["s-9".to_owned()];
    let of_other = json!({"Ok": {"Uses": {"s-9": uses(0, [1, 2, 3])}}});
    let mut stepped = asked_of(&["s-3", "s-9"], now);
    stepped.hear(crate::uses_far::answer(
        "heron",
        &other,
        Some(&of_other),
        now,
    ));
    assert_eq!(
        of(&stepped, &far),
        Uses::Unread(Unread::Asked),
        "a cell its machine's last answer wasn't asked of is asked, never one it lists no more"
    );
    let counted = json!({"Ok": {"Uses": {"s-3": uses(0, [1, 2, 3])}}});
    told.hear(crate::uses_far::answer(
        "heron",
        &asked,
        Some(&counted),
        now,
    ));
    let beside = json!({"held": "h-7", "here": false, "machine": "heron",
        "presence": {"session": "s-7"}});
    assert_eq!(
        of(&told, &beside),
        Uses::Unread(Unread::Far),
        "a cell nobody asks of says so, though its machine's node answers of another"
    );
    let why = "heron is reached by no link here now";
    told.hear(crate::uses_far::answer(
        "heron",
        &asked,
        Some(&json!({"Err": why})),
        now,
    ));
    assert_eq!(
        of(&told, &beside),
        Uses::Unread(Unread::Far),
        "and though it refuses the ask of another"
    );
    let mut closed = asked_of(&["s-3"], now);
    closed.hear(crate::uses_far::answer(
        "heron",
        &asked,
        Some(&json!({"Err": why})),
        now,
    ));
    closed.asked(&BTreeMap::new(), now, PACE);
    assert_eq!(
        of(&closed, &far),
        Uses::Unread(Unread::Far),
        "once nothing shows it, it is asked of no more, whatever its node last said"
    );
    let late = now + WANTED_FOR + PACE + Duration::from_secs(1);
    assert_eq!(
        asked_of(&["s-3"], now).of(Session(&far), || 3, || false, late),
        Uses::Unread(Unread::Far),
        "and an asker that fell silent is believed no longer than a reading is"
    );
}

#[test]
fn why_the_node_listed_no_sessions_is_said_for_the_journal() {
    let listed = Ok(json!({"Ok": {"Sessions": []}}));
    assert_eq!(unlisted(&listed), None, "a list, though empty, is one");
    let refused = unlisted(&Ok(json!({"Err": "no such ask"})));
    assert_eq!(
        refused.as_deref(),
        Some("the node answered {\"Err\":\"no such ask\"}")
    );
    let silent = unlisted(&Err(sprout::Unanswered::Silent));
    assert_eq!(silent.as_deref(), Some("the node didn't answer in time"));
}

#[test]
fn a_pi_hosts_sessions_are_counted_by_its_key_on_its_machine() {
    let hosted = |id: &str, machine: &str, host: &str| {
        let presence = json!({ "session": id });
        json!({"machine": machine, "host": host, "presence": presence})
    };
    let records = [
        hosted("s-1", "harbour", "7f"),
        hosted("s-2", "harbour", "7f"),
        hosted("s-3", "harbour", "9a"),
        hosted("s-4", "heron", "7f"),
        json!({"machine": "harbour", "presence": {"session": "s-5"}}),
    ];
    let all = || records.iter().map(Session);
    assert_eq!(
        sharing(Session(&records[0]), all()),
        2,
        "itself and one more"
    );
    assert_eq!(sharing(Session(&records[2]), all()), 1, "alone in its host");
    assert_eq!(
        sharing(Session(&records[4]), all()),
        1,
        "one whose record names no host is counted alone"
    );
}

/// A node at a socket of its own, answering one line with `reply`, and
/// what it was asked.
fn node(name: &str, reply: String) -> (std::path::PathBuf, thread::JoinHandle<String>) {
    let socket =
        std::env::temp_dir().join(format!("agents-uses-{name}-{}.sock", std::process::id()));
    let _ = std::fs::remove_file(&socket);
    let listener = UnixListener::bind(&socket).expect("a socket to stand in for the node");
    let asked = thread::spawn(move || {
        let (stream, _) = listener.accept().expect("the node is asked");
        let mut answering = stream.try_clone().expect("a stream to answer on");
        let mut line = String::new();
        BufReader::new(stream).read_line(&mut line).expect("a line");
        writeln!(answering, "{reply}").expect("the node answers");
        line
    });
    (socket, asked)
}

#[test]
fn the_node_is_asked_for_its_sessions_once_a_place_shows_what_one_uses() {
    let reply = json!({"Ok": {"Sessions": [record("s-1", &uses(0, [1, 2, 3]))]}});
    let (socket, asked) = node("asked", reply.to_string());
    let wanted = Arc::new(Wanted::default());
    let (told, hears) = std::sync::mpsc::channel();
    let reader = {
        let (socket, wanted) = (socket.clone(), Arc::clone(&wanted));
        thread::spawn(move || {
            read_while_wanted(&socket, &wanted, |answer| {
                let _ = told.send(answer);
                false
            });
        })
    };
    // Long enough for a reader that didn't wait to have asked; one
    // slow to start can only pass this, never fail it.
    let unwanted = hears.recv_timeout(Duration::from_millis(100));
    assert!(
        unwanted.is_err(),
        "nothing is asked while no place shows one"
    );
    wanted.want(Instant::now());
    let answer = hears
        .recv_timeout(Duration::from_secs(30))
        .expect("it asks once a maker shows one");
    assert_eq!(asked.join().expect("the node was asked"), "\"Sessions\"\n");
    let said = answer.said.expect("the node answered");
    let read = match &said["s-1"] {
        Listed::Used(used) => used.cpu_usec,
        Listed::Bare | Listed::Misread => None,
    };
    assert_eq!(read, Some(1), "each session's, by pi's id");
    assert_eq!(answer.machine, "", "said by this machine's own node");
    reader
        .join()
        .expect("the reader ends once its hearer has gone");
    let _ = std::fs::remove_file(socket);
}

#[test]
fn a_node_that_cant_be_reached_answers_nothing() {
    let nowhere = std::env::temp_dir().join("agents-uses-no-such-node.sock");
    let wanted = Arc::new(Wanted::default());
    wanted.want(Instant::now());
    let (told, hears) = std::sync::mpsc::channel();
    read_while_wanted(&nowhere, &wanted, |answer| {
        let _ = told.send(answer);
        false
    });
    let answer = hears.try_recv().expect("an answer is told all the same");
    assert_eq!(
        (answer.said, answer.failed),
        (None, Some(Failed::Unreached)),
        "so its cells say this machine's node couldn't be reached"
    );
}
