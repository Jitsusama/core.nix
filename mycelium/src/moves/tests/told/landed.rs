//! Cases of how a move between two machines kestrel made says it
//! landed: the machine a session landed on says so beside the sworn
//! line it tells kestrel, kestrel's node keeps each word apart from
//! the line, and the hour's moves read it for a carry whose
//! arrival's file comes home by no road.

use std::os::unix::fs::MetadataExt as _;
use std::time::{Duration, SystemTime};

use super::*;
use crate::moves::landed::{self, Said};

/// When tern's record of the arrival was written: a second before
/// the carry ended.
const CAME: &str = "2026-11-28T20:00:40Z";

/// The line skiff swore tern of the carry [`told`] tells of, as tern
/// tells it kestrel: its five words, and a hash nothing here reads.
fn sworn(session: &str) -> Value {
    json!({
        "from": "skiff", "to": "tern", "quest": QUEST, "session": session, "at": ORDERED,
        "sworn": "0".repeat(64),
    })
}

/// `line` saying beside it that its carry landed `whole`, by a
/// record written at `at`.
fn landing(line: Value, at: &str, whole: bool) -> Value {
    with(line, "landed", json!({"at": at, "whole": whole}))
}

/// Where kestrel keeps, under `home`, what `machine` said of how
/// the carries that came to it landed.
fn kept_of(home: &Path, machine: &str) -> PathBuf {
    home.join(landed::TOLD).join(machine)
}

/// The entries kestrel keeps, under `home`, of what `machine` said;
/// none where it keeps no file of that machine's.
fn entries_of(home: &Path, machine: &str) -> Vec<Value> {
    let held = fs::read(kept_of(home, machine)).unwrap_or_else(|_| b"[]".to_vec());
    serde_json::from_slice(&held).expect("the file holds a list")
}

/// Kestrel's node keeps, under `home`, what `teller` said beside
/// `lines` at `now`, and answers how many words it wrote.
fn hears_at(home: &Path, teller: &str, lines: &[Value], now: jiff::Timestamp) -> usize {
    landed::keep(home, teller, lines, now).expect("the words are kept")
}

/// Kestrel's node keeps what `teller` said beside `lines` as the
/// hour ends.
fn hears(home: &Path, teller: &str, lines: &[Value]) -> usize {
    hears_at(home, teller, lines, hour().1)
}

/// How each move kestrel reads under `home` landed, by its session.
fn landed_by_session(home: &Path) -> Vec<(String, Landed)> {
    let moves = read_by_kestrel(home);
    let one = |one: &Move| (one.of.clone(), one.landed);
    moves.iter().map(one).collect()
}

/// How the one move kestrel reads under `home` landed.
fn landed_alone(home: &Path) -> Landed {
    let landed = landed_by_session(home);
    assert_eq!(landed.len(), 1, "one carry told is one move: {landed:?}");
    landed[0].1
}

/// The record of an arrival of `session` on tern, under `scratch`.
fn record(scratch: &Path, session: &str) -> PathBuf {
    quest(scratch)
        .join("arrivals")
        .join(format!("{session}.json"))
}

/// Writes `said` as tern's record of the arrival of `session`.
fn records(scratch: &Path, session: &str, said: &str) {
    put(
        &quest(scratch).join("arrivals"),
        &format!("{session}.json"),
        said,
    );
}

// A session carried between two machines kestrel made, of a quest
// one of them began, leaves its arrival's file where it landed. The
// machine it landed on says how beside the line it tells kestrel of
// the carry, so the move says how it landed and the hour counts it.
#[test]
fn a_move_between_two_made_machines_lands_as_the_machine_it_went_to_said() {
    let home = tempfile::tempdir().expect("a folder");
    let carries = [
        told("node@skiff", "01b2"),
        told("7KX2QD", "01b3"),
        told("7KX2QD", "01b4"),
    ];
    tells(home.path(), "skiff", &carries);
    let lines = [
        landing(sworn("01b2"), CAME, true),
        landing(sworn("01b3"), CAME, false),
        sworn("01b4"),
    ];
    hears(home.path(), "tern", &lines);

    let moves = read_by_kestrel(home.path());

    let landed: Vec<(&str, Landed)> = (moves.iter())
        .map(|one| (one.of.as_str(), one.landed))
        .collect();
    assert_eq!(
        landed,
        [
            ("01b2", Landed::Whole),
            ("01b3", Landed::Short),
            ("01b4", Landed::Unknown)
        ],
        "each move lands as tern said of its carry, and one it said nothing of isn't known"
    );
    let line = moves[0].said();
    assert!(
        line.ends_with(" end=ok by=software landed=whole"),
        "the move's own line says it: {line}"
    );
    let hour = said(&moves, 1).unwrap_or_default();
    assert!(
        hour.ends_with("; 1 whole, 1 not, 1 not known"),
        "and the hour's line counts each: {hour}"
    );
}

// The word is the claim of the machine a session went to. It is
// taken only from the file named for that machine, of the carry
// whose five words its entry says, stamped inside that carry and in
// the shape a word has: anything else is no word, and never whole.
#[test]
fn a_word_is_taken_only_of_its_own_carry_from_the_machine_it_went_to_and_inside_it() {
    let entry = || landing(sworn("01b2"), CAME, true);
    let of = |key: &str, value: &str| json!([with(entry(), key, json!(value))]).to_string();
    let stamped = |at: &str| json!([landing(sworn("01b2"), at, true)]).to_string();
    let worded = |word: Value| json!([with(sworn("01b2"), "landed", word)]).to_string();
    let good = json!([entry()]).to_string();
    let none: [(&str, &str, String); 12] = [
        ("in the file of the machine it left", "skiff", good.clone()),
        (
            "in the file of a machine it never went to",
            "heron",
            good.clone(),
        ),
        (
            "of a carry that left another machine",
            "tern",
            of("from", "heron"),
        ),
        ("of a carry to another machine", "tern", of("to", "heron")),
        (
            "of another quest",
            "tern",
            of("quest", "QEST-20261128-LAGOON"),
        ),
        ("of another session", "tern", of("session", "01b9")),
        (
            "of a carry ordered at another time",
            "tern",
            of("at", ASKED),
        ),
        (
            "stamped a tenth of a second before its carry was ordered",
            "tern",
            stamped("2026-11-28T20:00:00.4Z"),
        ),
        (
            "stamped after its carry ended",
            "tern",
            stamped("2026-11-28T20:01:42Z"),
        ),
        (
            "that says whole in words",
            "tern",
            worded(json!({"at": CAME, "whole": "yes"})),
        ),
        (
            "that says no time",
            "tern",
            worded(json!({"at": "soon", "whole": true})),
        ),
        ("in a file that is no list", "tern", "torn".to_owned()),
    ];
    for (which, file, held) in none {
        let home = tempfile::tempdir().expect("a folder");
        tells(home.path(), "skiff", &[told("node@skiff", "01b2")]);
        put(&home.path().join(landed::TOLD), file, &held);
        assert_eq!(
            landed_alone(home.path()),
            Landed::Unknown,
            "a word {which} says nothing of the move"
        );
    }
    let home = tempfile::tempdir().expect("a folder");
    tells(home.path(), "skiff", &[told("node@skiff", "01b2")]);
    put(&home.path().join(landed::TOLD), "tern", &good);
    assert_eq!(
        landed_alone(home.path()),
        Landed::Whole,
        "and the same word, of the carry and in tern's file, is taken"
    );
    // A carry to the machine that reads lands by that machine's own
    // record, never by a file named for itself.
    let home = tempfile::tempdir().expect("a folder");
    let here = with(told("node@skiff", "01b2"), "to", json!("kestrel"));
    tells(home.path(), "skiff", &[here]);
    put(
        &home.path().join(landed::TOLD),
        "kestrel",
        &of("to", "kestrel"),
    );
    assert_eq!(
        landed_alone(home.path()),
        Landed::Unknown,
        "no file speaks for the machine that reads"
    );
}

// A file of an arrival names no carry: a session that comes to a
// machine again leaves one file, and whose landing it says goes by
// its stamp. The machine's word beside a line is of that carry alone,
// so it is the move's where it was said, whatever a file that came
// home says. A carry said by two lines is one move, and the word
// reaches whichever line stands for it.
#[test]
fn a_word_wins_over_a_file_of_the_arrival_and_reaches_the_line_that_stands() {
    let home = tempfile::tempdir().expect("a folder");
    let came = scratch(home.path()).join("outbox.from-tern");
    put(&came, "01b2.arrival.json", &whole("01b2").to_string());
    put(&came, "01b7.arrival.json", &whole("01b7").to_string());
    let laid = [
        line("node@skiff", &[moved("01b7")]),
        line("node@skiff", &[moved("01b8")]),
    ];
    put(
        &scratch(home.path()).join("outbox.from-skiff"),
        "carried.jsonl",
        &format!("{}\n{}\n", laid[0], laid[1]),
    );
    let carries = [
        told("node@skiff", "01b2"),
        told("node@skiff", "01b7"),
        untimed(told("node@skiff", "01b8")),
    ];
    tells(home.path(), "skiff", &carries);
    let lines = [
        landing(sworn("01b2"), CAME, false),
        landing(sworn("01b7"), CAME, false),
        landing(sworn("01b8"), CAME, true),
    ];
    hears(home.path(), "tern", &lines);

    assert_eq!(
        landed_by_session(home.path()),
        [
            ("01b7".to_owned(), Landed::Short),
            ("01b8".to_owned(), Landed::Whole),
            ("01b2".to_owned(), Landed::Short)
        ],
        "each carry lands as tern said of it, counted once: the two a file that came home \
         says whole of land short, the told one and the one a laid line stands for, and \
         the one no file says of lands whole"
    );
}

// A sworn line is let go where it is kept while its move is still
// printed, and what a machine tells takes the place of what it told.
// So the word is kept apart: the first heard of a carry stands, a
// telling without it takes none away, and since a record can say
// whole and later that its scratch was laid late, short takes the
// place of whole and whole never of short. A telling that brings
// nothing new writes nothing.
#[test]
fn a_word_once_kept_stands_and_only_short_takes_the_place_of_whole() {
    let home = tempfile::tempdir().expect("a folder");
    tells(home.path(), "skiff", &[told("node@skiff", "01b2")]);
    let whole = landing(sworn("01b2"), CAME, true);
    let short = landing(sworn("01b2"), CAME, false);
    let file = kept_of(home.path(), "tern");
    let written = || {
        let held = fs::metadata(&file).expect("tern's file");
        (held.ino(), held.modified().expect("when it was written"))
    };

    let wrote = hears(home.path(), "tern", std::slice::from_ref(&whole));
    assert_eq!(
        (wrote, landed_alone(home.path())),
        (1, Landed::Whole),
        "the first word heard of a carry is kept, in one write"
    );
    let first = written();
    let tellings: [&[Value]; 3] = [std::slice::from_ref(&whole), &[sworn("01b2")], &[]];
    let wrote: Vec<usize> = (tellings.iter())
        .map(|lines| hears(home.path(), "tern", lines))
        .collect();
    assert_eq!(
        (wrote, written(), landed_alone(home.path())),
        (vec![0, 0, 0], first, Landed::Whole),
        "a telling that says the word again, the line without it or no line writes nothing \
         and takes nothing away: the very file stands, and the move reads whole"
    );
    let wrote = hears(home.path(), "tern", std::slice::from_ref(&short));
    assert_eq!(
        (wrote, landed_alone(home.path())),
        (1, Landed::Short),
        "a short word takes the place of a whole one, in one write more"
    );
    let wrote = hears(home.path(), "tern", &[whole]);
    assert_eq!(
        (wrote, landed_alone(home.path())),
        (0, Landed::Short),
        "and a whole word never takes the place of a short one"
    );
}

// What a machine says beside a line is its bare claim, so its node
// judges it before keeping it: only of a carry that came to the
// machine that tells, only a time that reads and a `whole` that is
// true or false, and only the five words and the word. It keeps
// the newest two hundred carries of one machine.
#[test]
fn what_is_kept_of_a_machine_is_judged_and_bounded() {
    let home = tempfile::tempdir().expect("a folder");
    let elsewhere = with(landing(sworn("01b2"), CAME, true), "to", json!("gull"));
    let before = landing(sworn("01b2"), "2026-11-28T20:00:00.4Z", true);
    let unshaped = [
        elsewhere,
        before,
        with(sworn("01b2"), "landed", json!({"at": CAME, "whole": "yes"})),
        with(sworn("01b2"), "landed", json!({"at": 7, "whole": true})),
        with(sworn("01b2"), "landed", json!("whole")),
        with(
            landing(sworn("01b2"), CAME, true),
            "session",
            json!("../01b2"),
        ),
    ];
    let wrote = hears(home.path(), "tern", &unshaped);
    assert_eq!(
        (wrote, kept_of(home.path(), "tern").exists()),
        (0, false),
        "a word of a carry to another machine, one stamped before its carry was ordered, \
         one out of shape and one of a line named unplainly are kept nowhere"
    );
    let told = with(landing(sworn("01b2"), CAME, true), "by", json!("anyone"));
    hears(home.path(), "tern", &[told]);
    assert_eq!(
        entries_of(home.path(), "tern"),
        [json!({
            "from": "skiff", "to": "tern", "quest": QUEST, "session": "01b2", "at": ORDERED,
            "landed": {"at": CAME, "whole": true},
        })],
        "an entry is the line's five words and its word, and nothing else the line says"
    );
    let many: Vec<Value> = (0..=landed::KEPT_OF_ONE)
        .map(|n| {
            let at = format!("2026-11-28T20:{:02}:{:02}Z", n / 60, n % 60);
            let line = with(sworn(&format!("02c{n}")), "at", json!(at));
            landing(with(line, "to", json!("gull")), &at, true)
        })
        .collect();
    // The newest come first, so the oldest ordered goes and not the
    // last told.
    let newest_first: Vec<Value> = many.into_iter().rev().collect();
    hears(home.path(), "gull", &newest_first);
    let held = entries_of(home.path(), "gull");
    let sessions: Vec<&str> = (held.iter())
        .filter_map(|entry| entry["session"].as_str())
        .collect();
    assert_eq!(
        (sessions.len(), sessions.first(), sessions.last()),
        (landed::KEPT_OF_ONE, Some(&"02c1"), Some(&"02c200")),
        "of two hundred and one carries the two hundred ordered last are kept, oldest first"
    );
}

// Machines are made and let go all day, and a file of one long gone
// is read by nothing: a told carry stands a day, and a day more once
// its link is gone. So as a machine's word is written, the files
// not written for a week go, sixty-four at a write.
#[test]
fn a_machines_file_not_written_for_a_week_is_let_go_as_another_is_written() {
    let home = tempfile::tempdir().expect("a folder");
    let folder = home.path().join(landed::TOLD);
    let now = hour().1;
    let aged = |name: &str, days: u64| {
        put(&folder, name, "[]");
        let file = fs::File::options().write(true).open(folder.join(name));
        let written = SystemTime::from(now) - Duration::from_secs(days * 24 * 60 * 60);
        (file.and_then(|file| file.set_modified(written))).expect("its time is set back");
    };
    for n in 0..70 {
        aged(&format!("old-{n}"), 8);
    }
    aged("heron", 6);
    fs::create_dir_all(folder.join("a-folder")).expect("a folder among the files");
    let names = || {
        let listed = fs::read_dir(&folder).expect("the folder lists");
        let mut names: Vec<String> = listed
            .map(|entry| {
                entry
                    .expect("an entry")
                    .file_name()
                    .to_string_lossy()
                    .into_owned()
            })
            .collect();
        names.sort();
        names
    };
    let old = || {
        names()
            .iter()
            .filter(|name| name.starts_with("old-"))
            .count()
    };

    hears_at(home.path(), "tern", &[sworn("01b2")], now);
    assert_eq!(
        old(),
        70,
        "a telling that writes nothing takes nothing away"
    );
    hears_at(
        home.path(),
        "tern",
        &[landing(sworn("01b2"), CAME, true)],
        now,
    );
    assert_eq!(
        old(),
        6,
        "the write takes away sixty-four of the seventy files a week unwritten"
    );
    hears_at(
        home.path(),
        "tern",
        &[landing(sworn("01b3"), CAME, true)],
        now,
    );
    assert_eq!(
        names(),
        ["a-folder", "heron", "tern"],
        "the next write takes the rest, and leaves the file written inside the week, the one \
         it wrote and what is no file"
    );
}

// The machine a session landed on reads the record its arrival
// wrote, by the one rule a file of an arrival is read by, and says
// the word beside the line of that carry alone: none where the
// record is of an earlier carry, says it is arriving, is no record
// or is a link.
#[test]
fn the_machine_a_session_landed_on_says_how_by_its_arrivals_record() {
    let came = |more: Value| {
        let mut said = json!({"at": CAME, "from": "skiff", "whole": true});
        let said_more = more.as_object().expect("an object").clone();
        said.as_object_mut().expect("an object").extend(said_more);
        said.to_string()
    };
    let says: [(&str, String, Option<bool>); 9] = [
        (
            "whole and nothing of a scratch",
            came(json!({})),
            Some(true),
        ),
        (
            "whole, its scratch laid with nothing needed left",
            came(json!({"scratch": {"laid": true, "stayedNeeded": 0}})),
            Some(true),
        ),
        (
            "it didn't come whole",
            came(json!({"whole": false})),
            Some(false),
        ),
        (
            "its scratch wasn't laid",
            came(json!({"scratch": {"laid": false}})),
            Some(false),
        ),
        (
            "something needed stayed",
            came(json!({"scratch": {"laid": true, "stayedNeeded": 2}})),
            Some(false),
        ),
        (
            "its scratch was laid late",
            came(json!({"scratch": {"laid": true}, "scratchLate": "2026-11-28T20:09:00Z"})),
            Some(false),
        ),
        (
            "it is arriving",
            json!({"at": CAME, "arriving": true}).to_string(),
            None,
        ),
        (
            "it came whole twenty seconds before this carry was ordered",
            came(json!({"at": "2026-11-28T19:59:40.5Z"})),
            None,
        ),
        ("nothing that reads", "torn".to_owned(), None),
    ];
    for (which, said, whole) in says {
        let dir = tempfile::tempdir().expect("a folder");
        records(dir.path(), "01b2", &said);
        let told = Said::default().with_words(dir.path(), vec![sworn("01b2"), sworn("01b3")]);
        let its = whole.map_or_else(
            || sworn("01b2"),
            |whole| landing(sworn("01b2"), CAME, whole),
        );
        assert_eq!(
            told,
            [its, sworn("01b3")],
            "a record that says {which} is said so beside its carry's line alone, and the \
             line says all else as it did"
        );
    }
    let dir = tempfile::tempdir().expect("a folder");
    records(dir.path(), "elsewhere", &came(json!({})));
    let linked = record(dir.path(), "01b2");
    std::os::unix::fs::symlink(record(dir.path(), "elsewhere"), linked).expect("a link");
    let told = Said::default().with_words(dir.path(), vec![sworn("01b2")]);
    assert_eq!(
        told,
        [sworn("01b2")],
        "a link where the record goes is followed nowhere and says nothing"
    );
}

// A record names no carry, and a session that comes to tern again
// has its record written over the one before. So a line's word is of
// the first record stamped since its carry was ordered: the record
// of a landing before it says nothing, and once the line has its
// word a record stamped at another time is another arrival's, while
// the same arrival's record, written again, still turns it short.
#[test]
fn a_record_of_another_arrival_says_nothing_of_a_line() {
    let dir = tempfile::tempdir().expect("a folder");
    let file = record(dir.path(), "01b2");
    let mut written = 0;
    // Each record is written a second after the last, so each moved.
    let mut writes = |said: Value| {
        written += 1;
        records(dir.path(), "01b2", &said.to_string());
        let held = fs::File::options().write(true).open(&file);
        let at = SystemTime::UNIX_EPOCH + Duration::from_secs(written);
        (held.and_then(|held| held.set_modified(at))).expect("its time is set");
    };
    let mut said = Said::default();
    let mut tells = || said.with_words(dir.path(), vec![sworn("01b2")]);

    writes(json!({"at": "2026-11-28T19:59:40.5Z", "whole": false}));
    assert_eq!(
        tells(),
        [sworn("01b2")],
        "the record of a landing twenty seconds before the carry was ordered says nothing"
    );
    writes(json!({"at": CAME, "whole": true}));
    assert_eq!(
        tells(),
        [landing(sworn("01b2"), CAME, true)],
        "the record written since the carry was ordered is its word"
    );
    writes(json!({"at": "2026-11-28T20:02:10Z", "whole": false}));
    assert_eq!(
        tells(),
        [landing(sworn("01b2"), CAME, true)],
        "the record of the session's next landing there, short as it is, changes nothing"
    );
    let late = json!({
        "at": CAME, "whole": true,
        "scratch": {"laid": true}, "scratchLate": "2026-11-28T20:09:00Z",
    });
    writes(late);
    assert_eq!(
        tells(),
        [landing(sworn("01b2"), CAME, false)],
        "and its own arrival's record, written again, turns its word short"
    );
}

// A link tells its lines again each minute only where they differ,
// and a record is some kilobytes a fenced session wrote. So a line's
// record is read again only where its size or its time moved, a
// line once said short is looked at no more, and what was said is
// said again as it was.
#[test]
fn a_record_is_read_again_only_where_it_moved_and_short_stands() {
    let dir = tempfile::tempdir().expect("a folder");
    let file = record(dir.path(), "01b2");
    // Two records of one length, so only the time tells them apart.
    let whole = format!(r#"{{"at":"{CAME}","whole":true }}"#);
    let short = format!(r#"{{"at":"{CAME}","whole":false}}"#);
    let in_place = |said: &str, written: SystemTime| {
        let held = fs::File::options().write(true).open(&file);
        let held = held.expect("the record opens");
        (std::io::Write::write_all(&mut &held, said.as_bytes())).expect("it is written");
        held.set_modified(written).expect("its time is set");
    };
    let mut said = Said::default();
    let mut tells = || said.with_words(dir.path(), vec![sworn("01b2")]);
    let says = |whole: bool| [landing(sworn("01b2"), CAME, whole)];

    records(dir.path(), "01b2", &whole);
    let written = fs::metadata(&file).expect("the record");
    let written = written.modified().expect("when it was written");
    assert_eq!(
        tells(),
        says(true),
        "the record is read as its line is first told"
    );
    in_place(&short, written);
    assert_eq!(
        tells(),
        says(true),
        "a record whose size and time stand is not read again, whatever it holds"
    );
    in_place(&short, written + Duration::from_nanos(1));
    assert_eq!(
        tells(),
        says(false),
        "one whose time moved by a nanosecond is read again, and short takes whole's place"
    );
    in_place(&whole, written + Duration::from_secs(2));
    assert_eq!(
        tells(),
        says(false),
        "a line once said short is said short for good, whatever its record says since"
    );
    // A record written again at the same time and longer has moved.
    let mut said = Said::default();
    let mut tells = || said.with_words(dir.path(), vec![sworn("01b2")]);
    assert_eq!(
        tells(),
        says(true),
        "a link that opens later reads the record anew"
    );
    let longer = format!(r#"{{"at":"{CAME}","whole":false,"said":[]}}"#);
    in_place(&longer, written + Duration::from_secs(2));
    assert_eq!(
        tells(),
        says(false),
        "a record whose size moved is read again though its time stands"
    );
}
