//! The tests of what a machine says its system was built from: the
//! commit its system's file names and since when, what it says and
//! tells its log where either file is not read, and how such a word
//! is read when another node says it.

use std::path::Path;

use serde_json::{Value, json};

use super::super::{Machine, Sources, SystemFiles, measure};

/// A commit, whole.
const COMMIT: &str = "0123456789abcdef0123456789abcdef01234567";

/// Another.
const OTHER: &str = "76543210fedcba9876543210fedcba9876543210";

/// What a system built from [`COMMIT`] lays to name it.
const NAMED: &str = "{\"commit\":\"0123456789abcdef0123456789abcdef01234567\"}\n";

/// What its switch wrote: the second it first ran [`COMMIT`], counted
/// since 1970 began.
const SINCE: &str = "0123456789abcdef0123456789abcdef01234567 1797180485\n";

/// What a system built from [`COMMIT`] lays to name it, spaced out
/// to `bytes` bytes.
fn named_in(bytes: usize) -> String {
    let spaces = " ".repeat(bytes - NAMED.len());
    format!("{{\"commit\":\"{COMMIT}\"{spaces}}}\n")
}

/// A line shaped as a link's reader reads one: an untagged enum,
/// which holds the line whole before it reads it.
#[derive(Debug, serde::Deserialize)]
#[serde(untagged)]
enum Line {
    Answered {
        ask: u64,
        reply: Result<crate::wire::Response, String>,
    },
    Count(u64),
}

/// A record with a number beside it, its fields flattened in.
#[derive(Debug, serde::Deserialize)]
struct Numbered {
    ask: u64,
    #[serde(flatten)]
    machine: Machine,
}

/// A record in an enum tagged from within.
#[derive(Debug, serde::Deserialize)]
#[serde(tag = "is")]
enum Within {
    Machine(Box<Machine>),
}

/// The text of a record of a machine named `tern` that says `word`
/// first, under `key`.
pub(super) fn said_with(key: &str, word: &str) -> String {
    let record = serde_json::to_string(&measure("tern", &Sources::nowhere())).expect("a record");
    let rest = record.strip_prefix('{').expect("a record is one object");
    format!("{{\"{key}\":{word},{rest}")
}

/// What a record read from text keeps under `key` where it says
/// `word` there, as the record says it again: null where it keeps
/// none. The rest of the record is read with it.
pub(super) fn heard_from_text(key: &str, word: &str) -> Value {
    let machine: Machine = serde_json::from_str(&said_with(key, word))
        .unwrap_or_else(|error| panic!("{word:.60} costs the whole record: {error}"));
    assert_eq!(machine.name, "tern", "and the rest of its record with it");
    serde_json::to_value(machine).expect("a record")[key].clone()
}

/// The machine `record`, a record's text, reads as under each reader
/// that holds it whole before it reads it, each with what it is.
pub(super) fn held_first(record: &str) -> [(&'static str, Result<Machine, String>); 3] {
    let rest = record.strip_prefix('{').expect("a record is one object");
    let line = format!("{{\"ask\":3,\"reply\":{{\"Ok\":{{\"Machine\":{record}}}}}}}");
    let untagged = match serde_json::from_str(&line) {
        Ok(Line::Answered {
            ask: 3,
            reply: Ok(crate::wire::Response::Machine(machine)),
        }) => Ok(*machine),
        other => Err(format!("{other:?}")),
    };
    let flattened = serde_json::from_str::<Numbered>(&format!("{{\"ask\":3,{rest}"))
        .map(|numbered| {
            assert_eq!(numbered.ask, 3, "the number beside the record");
            numbered.machine
        })
        .map_err(|error| error.to_string());
    let within = serde_json::from_str(&format!("{{\"is\":\"Machine\",{rest}"))
        .map(|Within::Machine(machine)| *machine)
        .map_err(|error| error.to_string());
    [
        ("an untagged enum", untagged),
        ("a flattened field", flattened),
        ("an enum tagged from within", within),
    ]
}

/// The file under `home` that names a system's commit.
fn names(home: &Path) -> std::path::PathBuf {
    home.join("system.json")
}

/// The file under `home` that says since when.
fn moment(home: &Path) -> std::path::PathBuf {
    home.join("since")
}

/// What is measured of a machine whose system's two files are the
/// ones under `home`.
fn a_system_under(home: &Path) -> Sources {
    Sources {
        system: SystemFiles {
            commit: names(home),
            since: moment(home),
            ..SystemFiles::nowhere()
        },
        ..Sources::nowhere()
    }
}

/// What a machine measured `times` over says it was built from, as
/// its record holds it, null where it says nothing; and each line its
/// log was told that names a file under `home`. It is measured on a
/// thread of its own, which has told its log nothing yet, as a
/// process just begun.
fn measured(home: &Path, times: usize) -> (Value, Vec<String>) {
    let sources = a_system_under(home);
    let under = home.display().to_string();
    std::thread::scope(|scope| {
        let measuring = scope.spawn(|| {
            let mut says = Value::Null;
            for _ in 0..times {
                let machine = serde_json::to_value(measure("tern", &sources));
                says = machine.expect("a machine's record")["built_from"].clone();
            }
            let told = crate::lines::said();
            (
                says,
                told.into_iter()
                    .filter(|line| line.contains(&under))
                    .collect(),
            )
        });
        measuring.join().expect("the measuring ended")
    })
}

/// As [`measured`] once, of a system that lays `commit` in the file
/// that names its commit and `since` in the one that says since when,
/// each laid only where one is given.
fn laying(commit: Option<&str>, since: Option<&str>) -> (Value, Vec<String>, tempfile::TempDir) {
    let home = tempfile::tempdir().expect("a folder");
    if let Some(commit) = commit {
        std::fs::write(names(home.path()), commit).expect("the file that names its commit");
    }
    if let Some(since) = since {
        std::fs::write(moment(home.path()), since).expect("the file that says since when");
    }
    let (says, told) = measured(home.path(), 1);
    (says, told, home)
}

// A machine says the commit its system's file names and the second
// its switch wrote for that commit; a key the file holds beside its
// commit is read past, and a file that is a link into another folder
// is followed, as a system lays it.
#[test]
fn a_machine_says_the_commit_its_system_was_built_from_and_since_when() {
    let whole = json!({"commit": COMMIT, "since": 1_797_180_485_u64});
    let (says, told, _home) = laying(Some(NAMED), Some(SINCE));
    assert_eq!(says, whole, "the commit, and the switch's second");
    assert_eq!(told, [""; 0], "and its log is told nothing");

    let wider = format!("{{\"dirty\":false,\"commit\":\"{COMMIT}\",\"made\":7}}");
    let (says, _, _home) = laying(Some(&wider), Some(SINCE.trim_end()));
    assert_eq!(
        says, whole,
        "other keys are read past, and a line's end is not needed"
    );

    let (says, told, _home) = laying(Some(&named_in(4096)), Some(SINCE));
    assert_eq!(says, whole, "a file of 4096 bytes is read");
    assert_eq!(told, [""; 0], "and its log is told nothing");

    let home = tempfile::tempdir().expect("a folder");
    let store = home.path().join("store");
    std::fs::create_dir(&store).expect("the folder a link leads into");
    std::fs::write(store.join("named"), NAMED).expect("what the link leads to");
    std::os::unix::fs::symlink(store.join("named"), names(home.path())).expect("a link");
    std::fs::write(moment(home.path()), SINCE).expect("the file that says since when");
    let (says, told) = measured(home.path(), 1);
    assert_eq!(says, whole, "a link is followed to what names the commit");
    assert_eq!(told, [""; 0], "and its log is told nothing");
}

// A system that lays no file naming a commit says nothing of what it
// was built from, whatever its other file says, and one that lays no
// moment says its commit alone: neither is a fault, so the log is
// told of neither.
#[test]
fn a_system_that_names_no_commit_says_nothing_and_one_with_no_moment_says_its_commit_alone() {
    let (says, told, _home) = laying(Some(NAMED), None);
    assert_eq!(
        says,
        json!({"commit": COMMIT}),
        "the commit, and no `since`"
    );
    assert_eq!(told, [""; 0], "no moment laid is no fault");

    let (says, told, _home) = laying(None, Some(SINCE));
    assert_eq!(says, Value::Null, "no commit named, so nothing is said");
    assert_eq!(told, [""; 0], "no commit laid is no fault");
}

// A moment that is another commit's, or in no shape a switch writes,
// is left out: the machine says its commit alone and its log is told
// why, in one line.
#[test]
fn a_moment_of_another_commit_or_in_no_shape_is_left_out_and_the_log_is_told_why() {
    const SHAPE: &str = "is no one line of a commit and a count of seconds";
    let others = format!("{OTHER} 1797180485\n");
    let capitals = format!("{} 1797180485\n", COMMIT.to_uppercase());
    let twice = format!("{SINCE}{SINCE}");
    let long = format!("{COMMIT} 1797180485{}\n", " ".repeat(4096));
    let rows = [
        (others.as_str(), "is of another commit than the system's"),
        (capitals.as_str(), SHAPE),
        (twice.as_str(), SHAPE),
        ("", SHAPE),
        ("1797180485\n", SHAPE),
        ("0123456789abcdef0123456789abcdef01234567\n", SHAPE),
        ("0123456789abcdef0123456789abcdef01234567 \n", SHAPE),
        ("0123456789abcdef0123456789abcdef01234567 0\n", SHAPE),
        ("0123456789abcdef0123456789abcdef01234567 -5\n", SHAPE),
        (
            "0123456789abcdef0123456789abcdef01234567 +1797180485\n",
            SHAPE,
        ),
        (
            "0123456789abcdef0123456789abcdef01234567  1797180485\n",
            SHAPE,
        ),
        (
            "0123456789abcdef0123456789abcdef01234567 1797180485 \n",
            SHAPE,
        ),
        (
            "0123456789abcdef0123456789abcdef01234567\t1797180485\n",
            SHAPE,
        ),
        ("0123456 1797180485\n", SHAPE),
        (
            "0123456789abcdef0123456789abcdef01234567 99999999999999999999999\n",
            "counts a moment later than a calendar holds",
        ),
        (long.as_str(), "holds more than 4096 bytes"),
    ];
    for (since, why) in rows {
        let (says, told, home) = laying(Some(NAMED), Some(since));
        assert_eq!(
            says,
            json!({"commit": COMMIT}),
            "{since:?} says no moment of this commit"
        );
        let line = format!(
            "{} {why}, so this machine says the commit its system was built from \
             and not since when",
            moment(home.path()).display()
        );
        assert_eq!(told, [line], "of {since:?}");
    }
}

// A file that names no commit whole, or is not read at all, is no
// fact: the machine says nothing of what it was built from, though
// its moment is laid, and its log is told why, in one line.
#[test]
fn a_file_that_names_no_commit_whole_is_no_fact_and_the_log_is_told_why() {
    const NO_COMMIT: &str = "names no commit";
    const NOT_WHOLE: &str = "names a commit that is not forty of 0-9 and a-f";
    let named = |commit: &str| format!("{{\"commit\":\"{commit}\"}}\n");
    let (short, long) = (named(&COMMIT[..39]), named(&format!("{COMMIT}0")));
    let (capitals, other_letters) = (
        named(&COMMIT.to_uppercase()),
        named(&COMMIT.replace('f', "g")),
    );
    let (spaced, padded) = (
        named(&format!(" {}", &COMMIT[..39])),
        format!("{}{NAMED}", " ".repeat(4096)),
    );
    let a_byte_past = named_in(4097);
    let rows = [
        ("", "is no JSON"),
        (COMMIT, "is no JSON"),
        ("{\"commit\":", "is no JSON"),
        ("[]", NO_COMMIT),
        ("{}", NO_COMMIT),
        ("{\"commit\":null}", NO_COMMIT),
        ("{\"commit\":7}", NO_COMMIT),
        (
            "{\"Commit\":\"0123456789abcdef0123456789abcdef01234567\"}",
            NO_COMMIT,
        ),
        ("{\"commit\":\"\"}", NOT_WHOLE),
        ("{\"commit\":\"0123456\"}", NOT_WHOLE),
        (short.as_str(), NOT_WHOLE),
        (long.as_str(), NOT_WHOLE),
        (capitals.as_str(), NOT_WHOLE),
        (other_letters.as_str(), NOT_WHOLE),
        (spaced.as_str(), NOT_WHOLE),
        (padded.as_str(), "holds more than 4096 bytes"),
        (a_byte_past.as_str(), "holds more than 4096 bytes"),
    ];
    let told_of = |home: &Path, why: &str| {
        format!(
            "{} {why}, so this machine says nothing of the commit its system was built from",
            names(home).display()
        )
    };
    for (commit, why) in rows {
        let (says, told, home) = laying(Some(commit), Some(SINCE));
        assert_eq!(says, Value::Null, "{commit:?} names no commit whole");
        assert_eq!(told, [told_of(home.path(), why)], "of {commit:?}");
    }

    let home = tempfile::tempdir().expect("a folder");
    std::fs::write(names(home.path()), [b'{', 0xff, b'}']).expect("bytes that are no text");
    let (says, told) = measured(home.path(), 1);
    assert_eq!(says, Value::Null, "bytes that are no text name no commit");
    assert_eq!(
        told,
        [told_of(home.path(), "holds bytes that are no UTF-8")],
        "the log is told the file holds no text"
    );

    let home = tempfile::tempdir().expect("a folder");
    std::fs::create_dir(names(home.path())).expect("a folder where the file is looked for");
    let (says, told) = measured(home.path(), 1);
    assert_eq!(says, Value::Null, "a folder in its place names no commit");
    assert_eq!(
        told,
        [told_of(home.path(), "can't be read: it isn't a plain file")],
        "the log is told a folder is no file to read"
    );
}

// A link that stands where a file is wanted and leads to no file is
// a fault, where no file at all is none: something laid it to name a
// commit. In the commit's place the machine says nothing, in the
// moment's its commit alone, and its log is told which.
#[test]
fn a_link_that_leads_to_no_file_is_told_to_the_log_where_no_file_is_not() {
    let home = tempfile::tempdir().expect("a folder");
    let gone = home.path().join("gone");
    std::os::unix::fs::symlink(&gone, names(home.path())).expect("a link to no file");
    std::fs::write(moment(home.path()), SINCE).expect("the file that says since when");
    let (says, told) = measured(home.path(), 1);
    assert_eq!(says, Value::Null, "a link to no file names no commit");
    let line = format!(
        "{} is a link that leads to no file, so this machine says nothing of the commit \
         its system was built from",
        names(home.path()).display()
    );
    assert_eq!(told, [line], "of the file that names the commit");

    let home = tempfile::tempdir().expect("a folder");
    let gone = home.path().join("gone");
    std::fs::write(names(home.path()), NAMED).expect("the file that names its commit");
    std::os::unix::fs::symlink(&gone, moment(home.path())).expect("a link to no file");
    let (says, told) = measured(home.path(), 1);
    assert_eq!(
        says,
        json!({"commit": COMMIT}),
        "the commit is said without its moment"
    );
    let line = format!(
        "{} is a link that leads to no file, so this machine says the commit its system \
         was built from and not since when",
        moment(home.path()).display()
    );
    assert_eq!(told, [line], "of the file that says since when");

    let (says, told, _home) = laying(None, None);
    assert_eq!(says, Value::Null, "no file at all names no commit");
    assert_eq!(told, [""; 0], "and its log is told nothing");
}

// A file far past the bytes read of one is told to the log by the
// bound these files are read within, 4096 bytes, and not by the
// bound every plain file is held to: the reader gives its own.
#[test]
fn a_file_far_past_the_bytes_read_is_told_by_the_bound_these_files_are_read_within() {
    let home = tempfile::tempdir().expect("a folder");
    let laid = std::fs::File::create(names(home.path())).expect("the file is made");
    laid.set_len(16 * 1024 * 1024 + 1)
        .expect("it is made a byte past the bound of all");
    let (says, told) = measured(home.path(), 1);
    assert_eq!(says, Value::Null, "a file that long names no commit");
    let line = format!(
        "{} holds more than 4096 bytes, so this machine says nothing of the commit its \
         system was built from",
        names(home.path()).display()
    );
    assert_eq!(told, [line], "in the words of these files' own bound");
}

// A moment later than the last a calendar holds is no moment, so no
// reader is handed a second it can show as no day. Laid in the file
// it is left out and the log is told; said by another node it is
// left out alone. The last second a calendar holds is a moment. The
// log is told of a count past it in words of its own: such a line
// is in the shape a switch writes.
#[test]
fn a_moment_past_any_a_calendar_holds_is_left_out_alone() {
    let last = u64::try_from(jiff::Timestamp::MAX.as_second()).expect("a count of seconds");
    let past = last + 1;

    let (says, told, _home) = laying(Some(NAMED), Some(&format!("{COMMIT} {last}\n")));
    assert_eq!(
        says,
        json!({"commit": COMMIT, "since": last}),
        "the last second a calendar holds is a moment"
    );
    assert_eq!(told, [""; 0], "and its log is told nothing");

    let (says, told, home) = laying(Some(NAMED), Some(&format!("{COMMIT} {past}\n")));
    assert_eq!(
        says,
        json!({"commit": COMMIT}),
        "a second past it is no moment"
    );
    let line = format!(
        "{} counts a moment later than a calendar holds, so this machine says the commit \
         its system was built from and not since when",
        moment(home.path()).display()
    );
    assert_eq!(told, [line], "of a second past the last");

    for (said, kept) in [(last, Some(last)), (past, None), (u64::MAX, None)] {
        let word = json!({"commit": COMMIT, "since": said}).to_string();
        let whole = kept.map_or_else(
            || json!({"commit": COMMIT}),
            |since| json!({"commit": COMMIT, "since": since}),
        );
        assert_eq!(
            heard_from_text("built_from", &word),
            whole,
            "a peer that says since {said}"
        );
    }
}

// A fault of either file is told to the log once, however often the
// machine is measured within the hour: a node measures its machine
// each time one is asked of it.
#[test]
fn a_fault_of_either_file_is_told_to_the_log_once_however_often_it_is_measured() {
    let home = tempfile::tempdir().expect("a folder");
    std::fs::write(names(home.path()), "{}").expect("a file that names no commit");
    let (says, told) = measured(home.path(), 5);
    assert_eq!(says, Value::Null, "no commit named, so nothing is said");
    assert_eq!(told.len(), 1, "one line for five measures: {told:?}");

    let home = tempfile::tempdir().expect("a folder");
    std::fs::write(names(home.path()), NAMED).expect("the file that names its commit");
    std::fs::write(moment(home.path()), "soon\n").expect("a moment in no shape");
    let (says, told) = measured(home.path(), 5);
    assert_eq!(
        says,
        json!({"commit": COMMIT}),
        "the commit is said without its moment"
    );
    assert_eq!(told.len(), 1, "one line for five measures: {told:?}");
}

// The log is told eight such lines within the hour and no ninth, so
// files written wrong over and over fill no log. The eight are of
// the system's files and the harness's together: a fault of a
// harness's file among the nine spends a line of the same eight.
#[test]
fn a_ninth_fault_within_the_hour_is_not_told_to_the_log() {
    let homes: Vec<_> = (0..9)
        .map(|_| tempfile::tempdir().expect("a folder"))
        .collect();
    for home in &homes {
        std::fs::write(names(home.path()), "{}").expect("a file that names no commit");
    }
    let build = homes[0].path().join("build");
    std::fs::create_dir_all(build.join("share/agentic-harness")).expect("a build");
    std::fs::write(build.join("share/agentic-harness/commit"), "89abcdef\n")
        .expect("a harness's file that names no commit");
    let profile = homes[0].path().join("node-harness");
    std::os::unix::fs::symlink(&build, &profile).expect("the profile pointed");
    let told = std::thread::scope(|scope| {
        let measuring = scope.spawn(|| {
            for home in &homes {
                let mut sources = a_system_under(home.path());
                if home.path() == homes[0].path() {
                    sources.system.commit = home.path().join("none");
                    sources.system.harness = profile.clone();
                }
                let _ = measure("tern", &sources);
            }
            crate::lines::said()
        });
        measuring.join().expect("the measuring ended")
    });
    let told_of = |home: &tempfile::TempDir| {
        let under = home.path().display().to_string();
        told.iter().filter(|line| line.contains(&under)).count()
    };
    for home in &homes[..8] {
        assert_eq!(
            told_of(home),
            1,
            "each of the first eight is told: {told:?}"
        );
    }
    assert_eq!(told_of(&homes[8]), 0, "the ninth is not told: {told:?}");
}

// A record read from the text a node sends keeps the rest of a
// machine whose word of what built it can't be read at all: a number
// past any counted, or a word nested deeper than is read, is none
// said, as a word in no shape is.
#[test]
fn a_word_that_cant_be_read_at_all_costs_a_record_read_from_text_only_itself() {
    let kept = |word: &str| heard_from_text("built_from", word);
    let whole = json!({"commit": COMMIT, "since": 1_797_180_485_u64});
    assert_eq!(
        kept(&whole.to_string()),
        whole,
        "a word said whole is kept from text too"
    );
    let deep = format!("{}{}", "[".repeat(200), "]".repeat(200));
    for word in [
        "1e999".to_owned(),
        format!("{{\"commit\":\"{COMMIT}\",\"since\":1e999}}"),
        format!("{{\"commit\":\"{COMMIT}\",\"by\":{deep}}}"),
        deep,
    ] {
        assert_eq!(kept(&word), Value::Null, "{word:.60} is none said");
    }
}

// A reader that holds a record whole before it reads it hands the
// word as a value and never as text: under an untagged enum, as a
// link's lines are read, a flattened field and an enum tagged from
// within, the word is kept as through a plain read, and one in no
// shape is none said there too.
#[test]
fn a_word_is_kept_through_each_reader_that_holds_the_record_whole_first() {
    let whole = json!({"commit": COMMIT, "since": 1_797_180_485_u64});
    for (word, kept) in [(whole.clone(), whole), (json!(7), Value::Null)] {
        let said = said_with("built_from", &word.to_string());
        for (reader, read) in held_first(&said) {
            let machine =
                read.unwrap_or_else(|why| panic!("{word} under {reader} costs the record: {why}"));
            assert_eq!(machine.name, "tern", "the rest of it under {reader}");
            assert_eq!(
                serde_json::to_value(machine).expect("a record")["built_from"],
                kept,
                "{word} under {reader}"
            );
        }
    }
    assert!(
        matches!(serde_json::from_str("7"), Ok(Line::Count(7))),
        "and a line that is no answer is read as what it is"
    );
}

// A reader that knows no name for a word's text may hand the word in
// pieces: a map of its own is read as that map, never as a text
// under its first key, and a word that is no map is none said, as
// through any reader.
#[test]
fn a_word_handed_in_pieces_is_read_as_the_word_it_is() {
    use serde::de::IntoDeserializer as _;
    use serde::de::value::{Error, MapDeserializer, SeqDeserializer, UnitDeserializer};

    use super::super::built_from::heard;

    let pieces = |pairs: &'static [(&'static str, &'static str)]| {
        MapDeserializer::<_, Error>::new(pairs.iter().copied())
    };
    let named = heard(pieces(&[("commit", COMMIT)])).expect("a map is read");
    assert_eq!(
        named.map(|built| built.commit).as_deref(),
        Some(COMMIT),
        "a map of the word's own is the word"
    );
    assert_eq!(
        heard(pieces(&[])).expect("an empty map is read"),
        None,
        "an empty map names no commit"
    );
    assert_eq!(
        heard(pieces(&[(
            "by",
            "{\"commit\":\"0123456789abcdef0123456789abcdef01234567\"}"
        )]))
        .expect("a map is read"),
        None,
        "a value that is a word's text is never read as the word"
    );
    let text: serde::de::value::StrDeserializer<'_, Error> = COMMIT.into_deserializer();
    assert_eq!(heard(text).expect("text is read"), None, "bare text");
    let count: serde::de::value::U64Deserializer<Error> = 7_u64.into_deserializer();
    assert_eq!(heard(count).expect("a count is read"), None, "a count");
    let list = SeqDeserializer::<_, Error>::new([COMMIT].into_iter());
    assert_eq!(heard(list).expect("a list is read"), None, "a list");
    assert_eq!(
        heard(UnitDeserializer::<Error>::new()).expect("nothing is read"),
        None,
        "nothing"
    );
}

// A commit in no commit's shape, handed in pieces, is none said, as
// it is through any reader: the word's own map is read, and what it
// names is still judged. One that is the text of a whole word is no
// commit either: read as text under its key it would name one.
#[test]
fn a_commit_in_no_commits_shape_handed_in_pieces_is_none_said() {
    use serde::de::value::{Error, MapDeserializer};

    use super::super::built_from::heard;

    let a_words_text = json!({"commit": COMMIT}).to_string();
    for commit in ["{}", "0123456789abcdef", "", a_words_text.as_str()] {
        let pieces = MapDeserializer::<_, Error>::new([("commit", commit)].into_iter());
        assert_eq!(
            heard(pieces).expect("a map is read"),
            None,
            "a commit said as {commit:?}"
        );
    }
}

// A reader that holds a line whole before it reads it fails on a
// word that can't be read at all before any field of the line is
// asked: the line is lost, saying what the word is, and no field's
// reader mends that. A word that reads costs the same line nothing.
#[test]
fn a_word_past_reading_costs_a_line_held_whole_before_it_is_read() {
    let deep = format!("{}{}", "[".repeat(200), "]".repeat(200));
    for (word, says) in [
        ("1e999", "number out of range"),
        (deep.as_str(), "recursion limit exceeded"),
    ] {
        for (reader, read) in held_first(&said_with("built_from", word)) {
            let Err(why) = read else {
                panic!("{word:.60} under {reader} is read");
            };
            assert!(why.contains(says), "{word:.60} under {reader}: {why}");
        }
    }
    for (reader, read) in held_first(&said_with("built_from", "7")) {
        assert!(read.is_ok(), "7 under {reader}: {read:?}");
    }
}

// A record keeps what another node said a machine's system was built
// from, and writes no such key where none was said. A moment that
// counts no seconds is left out alone; a word that names no commit
// whole is none said, and costs the record nothing else.
#[test]
fn a_record_keeps_the_commit_another_node_said_and_reads_any_other_word_as_none_said() {
    let heard = serde_json::to_value(measure("tern", &Sources::nowhere())).expect("a record");
    assert_eq!(
        heard.get("built_from"),
        None,
        "a machine that says nothing of it writes no such key"
    );
    let kept = |word: Value| {
        let mut heard = heard.clone();
        heard["built_from"] = word;
        let machine: Machine = serde_json::from_value(heard).expect("the machine is still read");
        assert_eq!(machine.name, "tern", "and the rest of its record with it");
        serde_json::to_value(machine).expect("a record")["built_from"].clone()
    };
    let whole = json!({"commit": COMMIT, "since": 1_797_180_485_u64});
    assert_eq!(kept(whole.clone()), whole, "the word as it was said");
    let alone = json!({"commit": COMMIT});
    assert_eq!(kept(alone.clone()), alone, "a commit said alone");
    for since in [
        json!(0),
        json!(-7),
        json!(1.5),
        json!("1797180485"),
        Value::Null,
    ] {
        assert_eq!(
            kept(json!({"commit": COMMIT, "since": since})),
            alone,
            "a moment said as {since} counts no seconds"
        );
    }
    let newer = json!({"commit": COMMIT, "since": 1_797_180_485_u64, "by": "a newer node"});
    assert_eq!(kept(newer), whole, "a key not known here is read past");
    for word in [
        json!({"commit": &COMMIT[..7], "since": 1_797_180_485_u64}),
        json!({"commit": COMMIT.to_uppercase()}),
        json!({"since": 1_797_180_485_u64}),
        json!({"commit": 7}),
        json!(COMMIT),
        json!([COMMIT]),
        json!(7),
        Value::Null,
    ] {
        assert_eq!(
            kept(word.clone()),
            Value::Null,
            "{word} names no commit whole"
        );
    }
}
