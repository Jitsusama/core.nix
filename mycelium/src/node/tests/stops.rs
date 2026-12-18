//! The tests of an agents' machine's stops folder: the records of the stops
//! the person said, kept and dropped by the machine's node at the word of
//! the machine that made it and of nobody else.
//!
//! A lead's line, 10 December 2026: a stop the person said where they
//! work reached no room, since the one road for its record onto a
//! room was a command run there as the person's, and a room whose
//! launcher runs commands as another account than its node's could
//! begin none.

use super::makers::{BESIDE, Keeps, MAKER, a_machine};
use super::*;
use crate::stop_kept::{
    CARRIED_FROM, MAKES_ROOM_AT as AT, MOST_RECORDS as MOST, NO_FOLDER, NO_ID, Record,
};

/// How `machine` says an ask of its stops folder ended, said as `said`
/// says at its socket: `ended` as JSON, or why it answered none.
async fn asked_of_stops(machine: &Shared<Memory>, said: Value) -> Result<Value, String> {
    let asked = serde_json::from_value(json!({"Stops": said})).map_err(|error| error.to_string());
    match answered(machine, asked).await {
        Answer::Ok(answer) => {
            let answer = serde_json::to_value(answer).expect("an answer is JSON");
            assert_eq!(answer["Stops"]["machine"], "skiff", "it names the room");
            Ok(answer["Stops"]["ended"].clone())
        }
        Answer::Err(why) => Err(why),
        Answer::Refused(refused) => Err(refused.why),
    }
}

/// What an ask refused for `why` is ended as.
fn refused(why: &str) -> Value {
    json!({"refused": {"why": why}})
}

/// What an ask of a machine that doesn't take its asker's word as its
/// maker's, for `why`, is ended as: apart from every other refusal,
/// since whoever asked goes on by another road.
fn not_its_maker(why: &str) -> Value {
    json!({"not-its-maker": {"why": why}})
}

/// Skiff, an agents' machine [`MAKER`] made that no person works on, asked
/// by the end of a link, keeping stops in the folder that comes second.
fn skiff_a_machine(dir: &Path) -> (Shared<Memory>, PathBuf) {
    let (mut machine, _) = a_machine(dir, Keeps::AsAWorker, false);
    let stops = dir.join("stops");
    fs::create_dir(&stops).expect("its stops folder stands");
    machine.stops = Some(stops.clone());
    (machine, stops)
}

/// An ask that skiff keep `record`, as `from` hands it on.
fn keep(record: &Value, from: &str) -> Value {
    json!({"machine": "skiff", "act": {"keep": record}, "from": from})
}

/// An ask that skiff drop the record of `id`, as `from` hands it on.
fn dropping(id: &str, from: &str) -> Value {
    json!({"machine": "skiff", "act": {"drop": id}, "from": from})
}

/// The names in `folder`, sorted.
fn names(folder: &Path) -> Vec<String> {
    let mut names: Vec<_> = fs::read_dir(folder)
        .expect("the folder is read")
        .map(|entry| entry.expect("an entry").file_name())
        .map(|name| name.to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

/// The lines this test's thread said of a stop since line `before`.
fn said_of_stops(before: usize) -> Vec<String> {
    let said = crate::lines::said().into_iter().skip(before);
    said.filter(|line| line.starts_with("stop ")).collect()
}

/// The words of the stop these tests keep, which no log holds.
pub(super) const WORDS: &str = "halt every agent at once";

/// The stop these tests keep, as the tool that heard it hands it on.
fn stop_1() -> Value {
    json!({
        "id": "stop-1", "shadow": false, "said_by": "U1", "where": "a channel",
        "words": WORDS, "reaches": ["everything"], "resumed": null,
    })
}

#[tokio::test]
async fn a_stops_record_is_kept_and_dropped_at_the_word_its_makers_link_hands_on() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (machine, stops) = skiff_a_machine(dir.path());
    let before = crate::lines::said().len();
    assert_eq!(
        asked_of_stops(&machine, keep(&stop_1(), MAKER)).await,
        Ok(json!("kept"))
    );
    assert_eq!(
        names(&stops),
        ["stop-1.json"],
        "one file, named by its id, and nothing staged left beside it"
    );
    let file = stops.join("stop-1.json");
    let kept = fs::read_to_string(&file).expect("the record is a file");
    assert!(
        kept.ends_with('\n') && kept.lines().count() == 1,
        "one line, ended: {kept:?}"
    );
    assert_eq!(
        serde_json::from_str::<Value>(&kept).expect("a line of JSON"),
        json!({
            "id": "stop-1", "shadow": false, "said_by": "U1", "where": "a channel",
            "words": WORDS, "reaches": ["everything"], "carried_from": MAKER,
        }),
        "its fields as they were handed, a stop no longer in shadow among them, and \
         the machine that had it kept, which the node wrote"
    );
    let mode = fs::metadata(&file).expect("it stands").permissions().mode();
    assert_eq!(
        mode & 0o7777,
        0o644,
        "every account reads it, since a session runs as another than the node"
    );
    // Kept again, narrowed: the one of its id is replaced.
    let narrowed = json!({"id": "stop-1", "shadow": false, "reaches": ["one quest"]});
    assert_eq!(
        asked_of_stops(&machine, keep(&narrowed, MAKER)).await,
        Ok(json!("kept"))
    );
    let kept = fs::read_to_string(&file).expect("the record is a file");
    assert_eq!(
        serde_json::from_str::<Value>(&kept).expect("a line of JSON"),
        json!({
            "id": "stop-1", "shadow": false, "reaches": ["one quest"], "carried_from": MAKER,
        }),
        "whole, with nothing of the one before"
    );
    assert_eq!(names(&stops), ["stop-1.json"]);
    assert_eq!(
        asked_of_stops(&machine, dropping("stop-1", MAKER)).await,
        Ok(json!("dropped"))
    );
    assert!(names(&stops).is_empty(), "the record is gone");
    assert_eq!(
        asked_of_stops(&machine, dropping("stop-1", MAKER)).await,
        Ok(json!("dropped")),
        "one that isn't there is dropped already"
    );
    let by = format!(
        "by pid 31, of an account it doesn't name, in \
         /user.slice/user-1000.slice/session-4.scope, for {MAKER}"
    );
    let said = said_of_stops(before);
    let long = serde_json::to_vec(&serde_json::from_value::<Record>(stop_1()).expect("a record"))
        .expect("it is JSON")
        .len();
    assert_eq!(
        (said.len(), said[0].clone(), said[1].clone()),
        (
            8,
            format!("stop asked of skiff: to keep stop-1, {long} bytes, {by}"),
            format!("stop of skiff ended: stop-1 kept, asked {by}"),
        ),
        "each ask is logged with who asked, as the kernel says, and how it ended: {said:?}"
    );
    assert_eq!(
        (said[4].clone(), said[5].clone(), said[7].clone()),
        (
            format!("stop asked of skiff: to drop stop-1, {by}"),
            format!("stop of skiff ended: stop-1 dropped, its record taken away, asked {by}"),
            format!("stop of skiff ended: stop-1 dropped, none stood there, asked {by}"),
        ),
        "a drop says whether it took a record away, which frees sessions, or found none: {said:?}"
    );
    assert!(
        !crate::lines::said()
            .iter()
            .skip(before)
            .any(|line| line.contains(WORDS) || line.contains("one quest")),
        "and no line holds what the person said, or what it reaches"
    );
}

/// Why an agents' machine refuses an asker that hands on no word of its
/// maker's.
const NO_MAKERS: &str = "skiff keeps and drops a stop's record only at the word of the \
                         machine that made it, handed on by the end of its link with that \
                         machine, and this asker isn't believed to hand on that machine's \
                         word";

#[tokio::test]
async fn a_stops_record_is_kept_and_dropped_for_no_asker_but_the_end_of_its_makers_link() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut machine, stops) = skiff_a_machine(dir.path());
    // A client says no machine asked: a session here, or a hand.
    let unsaid = json!({"machine": "skiff", "act": {"keep": stop_1()}});
    assert_eq!(
        asked_of_stops(&machine, unsaid).await,
        Ok(not_its_maker(
            "skiff keeps and drops a stop's record only at the word of the machine that \
             made it, which the end of its link with that machine hands on: ask at that \
             machine, `mycelium stops keep skiff RECORD`"
        )),
        "asked at its own socket, it says where to ask"
    );
    // A machine beside it, which its record doesn't name.
    assert_eq!(
        asked_of_stops(&machine, keep(&stop_1(), BESIDE)).await,
        Ok(not_its_maker(NO_MAKERS))
    );
    // Where sessions run as the node's account any of them opens this
    // socket and says its maker's name.
    machine.starts_apart = false;
    assert_eq!(
        asked_of_stops(&machine, keep(&stop_1(), MAKER)).await,
        Ok(not_its_maker(NO_MAKERS))
    );
    machine.starts_apart = true;
    // A fenced process is no link's end, whatever it says.
    let (end, began) = (machine.client, machine.client_started);
    (machine.client, machine.client_started) = (Some(50), Some(500));
    assert_eq!(
        asked_of_stops(&machine, keep(&stop_1(), MAKER)).await,
        Ok(not_its_maker(NO_MAKERS))
    );
    (machine.client, machine.client_started) = (end, began);
    // A link's end asks of its own machine alone.
    let other = json!({"machine": "wren", "act": {"keep": stop_1()}, "from": MAKER});
    let asked = serde_json::from_value(json!({"Stops": other})).map_err(|error| error.to_string());
    let Answer::Ok(answer) = answered(&machine, asked).await else {
        panic!("it is answered how it ended");
    };
    assert_eq!(
        serde_json::to_value(answer).expect("an answer is JSON"),
        json!({"Stops": {"machine": "wren", "ended": {"refused": {"why":
            "a link's end asks a stop's record kept or dropped of its own machine alone, \
             and this names another than skiff"
        }}}})
    );
    assert!(names(&stops).is_empty(), "none of them kept a record");
    // Nor does one of them drop a record that stands.
    assert_eq!(
        asked_of_stops(&machine, keep(&stop_1(), MAKER)).await,
        Ok(json!("kept"))
    );
    assert_eq!(
        asked_of_stops(&machine, dropping("stop-1", BESIDE)).await,
        Ok(not_its_maker(NO_MAKERS))
    );
    let unsaid = json!({"machine": "skiff", "act": {"drop": "stop-1"}});
    assert_eq!(
        asked_of_stops(&machine, unsaid).await,
        Ok(not_its_maker(
            "skiff keeps and drops a stop's record only at the word of the machine that \
             made it, which the end of its link with that machine hands on: ask at that \
             machine, `mycelium stops drop skiff ID`"
        )),
        "a session here frees itself of no stop, and is told the command that drops"
    );
    assert_eq!(names(&stops), ["stop-1.json"], "the record stands");
}

#[tokio::test]
async fn a_machine_that_keeps_no_maker_or_whose_maker_an_end_said_first_keeps_no_stop() {
    for (keeps, attended) in [
        (Keeps::None, false),
        (Keeps::None, true),
        (Keeps::AsNoWorker, true),
        (Keeps::AsNoWorker, false),
    ] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (mut machine, _) = a_machine(dir.path(), keeps, attended);
        let stops = dir.path().join("stops");
        fs::create_dir(&stops).expect("its stops folder stands");
        machine.stops = Some(stops.clone());
        assert_eq!(
            asked_of_stops(&machine, keep(&stop_1(), MAKER)).await,
            Ok(not_its_maker(NO_MAKERS)),
            "a machine this node doesn't read for itself as the one that made it, with a \
             person working here ({attended}) or none"
        );
        assert!(names(&stops).is_empty(), "and no record is kept");
    }
}

#[tokio::test]
async fn a_machine_told_of_no_stops_folder_says_so_to_its_maker_alone() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut machine, stops) = skiff_a_machine(dir.path());
    machine.stops = None;
    for asked in [keep(&stop_1(), MAKER), dropping("stop-1", MAKER)] {
        assert_eq!(
            asked_of_stops(&machine, asked).await,
            Ok(json!("no-folder")),
            "the fixed answer whoever asks falls back on, and nothing is written"
        );
    }
    assert_eq!(names(&stops), Vec::<String>::new());
    assert_eq!(
        asked_of_stops(&machine, keep(&stop_1(), BESIDE)).await,
        Ok(not_its_maker(NO_MAKERS)),
        "a room beside it learns nothing of what this one keeps"
    );
    let before = crate::lines::said().len();
    assert_eq!(
        asked_of_stops(&machine, dropping("stop-1", MAKER)).await,
        Ok(json!("no-folder"))
    );
    let said = said_of_stops(before);
    assert!(
        said.last().is_some_and(|line| line.starts_with(&format!(
            "stop of skiff ended: stop-1 no-folder: {NO_FOLDER}, "
        ))),
        "its log says why: {said:?}"
    );
}

// The desk's fourth and sixth pins: an id is one name in one folder,
// and is read before any log holds it.
#[tokio::test]
async fn an_id_that_names_no_file_is_refused_unread_and_never_logged() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (machine, stops) = skiff_a_machine(dir.path());
    let long = "a".repeat(201);
    let before = crate::lines::said().len();
    for id in [
        "..",
        ".",
        "",
        ".hidden",
        "../stop-1",
        "a/b",
        "/etc/passwd",
        "a b",
        "a:b",
        "a\nb",
        "a_b",
        "stop-1.json/..",
        long.as_str(),
    ] {
        let record = json!({"id": id, "shadow": false});
        assert_eq!(
            asked_of_stops(&machine, keep(&record, MAKER)).await,
            Ok(refused(NO_ID)),
            "no record is kept as {id:?}"
        );
        assert_eq!(
            asked_of_stops(&machine, dropping(id, MAKER)).await,
            Ok(refused(NO_ID)),
            "and none is dropped as {id:?}"
        );
    }
    assert!(names(&stops).is_empty(), "nothing is written in the folder");
    assert_eq!(
        names(dir.path())
            .iter()
            .filter(|name| *name == "stop-1")
            .count(),
        0,
        "nor beside it"
    );
    let said = said_of_stops(before);
    assert_eq!(said.len(), 26, "each refusal is logged once: {said:?}");
    for line in &said {
        assert!(
            line.starts_with(&format!(
                "stop asked of skiff is refused unread: {NO_ID}, by pid 31, "
            )),
            "with who asked and never the id, which is the asker's word: {line:?}"
        );
        assert!(
            !line.contains("..") && !line.contains("passwd") && !line.contains("a_b"),
            "{line:?}"
        );
    }
    // The longest id and the plainest are kept.
    for id in ["a".repeat(200), "A.b-9".to_owned()] {
        let record = json!({"id": id});
        assert_eq!(
            asked_of_stops(&machine, keep(&record, MAKER)).await,
            Ok(json!("kept")),
            "{id:?}"
        );
        assert!(stops.join(format!("{id}.json")).is_file());
    }
}

#[tokio::test]
async fn a_machines_stops_folder_holds_so_many_records_and_a_record_is_only_so_long() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (machine, stops) = skiff_a_machine(dir.path());
    // Every record there is counted, whoever laid it.
    for held in 0..MOST {
        fs::write(stops.join(format!("r-{held}.json")), "{}\n").expect("laid");
    }
    // What is no record counts nothing.
    fs::write(stops.join("notes.txt"), "no record").expect("laid");
    assert_eq!(
        asked_of_stops(&machine, keep(&stop_1(), MAKER)).await,
        Ok(refused(&format!(
            "its stops folder holds {MOST} records, none of them resumed, and keeps {MOST} at \
             most: a record dropped there makes room"
        ))),
        "a folder at its most, every record there standing, keeps no more"
    );
    assert!(!stops.join("stop-1.json").exists() && !stops.join(".stop-1.new").exists());
    // A keep of an id already there replaces it, and counts nothing.
    let there = json!({"id": "r-0", "shadow": false});
    assert_eq!(
        asked_of_stops(&machine, keep(&there, MAKER)).await,
        Ok(json!("kept"))
    );
    // And a record dropped makes room for one.
    assert_eq!(
        asked_of_stops(&machine, dropping("r-0", MAKER)).await,
        Ok(json!("dropped"))
    );
    assert_eq!(
        asked_of_stops(&machine, keep(&stop_1(), MAKER)).await,
        Ok(json!("kept"))
    );
    assert_eq!((AT, MOST), (256, 4096), "the bounds the page says");
    // A record is at most so long as it crosses.
    let most = Record::MOST_BYTES;
    assert_eq!(most, 32 * 1024, "the bound the page says");
    let record = |words: usize| json!({"id": "r-1", "words": "w".repeat(words)});
    let bare = serde_json::to_vec(&serde_json::from_value::<Record>(record(0)).expect("a record"))
        .expect("it is JSON")
        .len();
    assert_eq!(
        asked_of_stops(&machine, keep(&record(most - bare), MAKER)).await,
        Ok(json!("kept")),
        "one of the most bytes is kept"
    );
    assert_eq!(
        asked_of_stops(&machine, keep(&record(most - bare + 1), MAKER)).await,
        Ok(refused(&format!(
            "a stop's record is {} bytes as it crosses, and a room keeps one of at most {most}",
            most + 1
        ))),
        "and one a byte longer isn't"
    );
}

// The desk's second pin: a record is staged under a name made anew
// and never through a link. And a drop takes the name away whoever
// laid what is under it: a record a command run on the machine as the
// person's wrote, on an agents' machine whose node came to keep the folder
// since, is ended by this road, where one that took away only its
// own left that stop standing for good, asked each minute.
#[tokio::test]
async fn a_record_is_written_through_no_link_and_one_is_dropped_whoever_laid_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (machine, stops) = skiff_a_machine(dir.path());
    let outside = dir.path().join("outside");
    fs::write(&outside, "another's file\n").expect("a file outside the folder");
    let untouched = || fs::read_to_string(&outside).ok();
    // A link left where a record is staged, and one where it goes.
    std::os::unix::fs::symlink(&outside, stops.join(".stop-1.new")).expect("a link is laid");
    std::os::unix::fs::symlink(&outside, stops.join("stop-1.json")).expect("a link is laid");
    assert_eq!(
        asked_of_stops(&machine, keep(&stop_1(), MAKER)).await,
        Ok(json!("kept"))
    );
    assert_eq!(
        untouched().as_deref(),
        Some("another's file\n"),
        "what the links named is as it was"
    );
    assert_eq!(names(&stops), ["stop-1.json"], "and both links are gone");
    let kept = fs::symlink_metadata(stops.join("stop-1.json")).expect("it stands");
    assert!(kept.is_file(), "a file of its own in the link's place");
    // A link dropped is taken away itself, never what it names.
    std::os::unix::fs::symlink(&outside, stops.join("a-link.json")).expect("a link is laid");
    assert_eq!(
        asked_of_stops(&machine, dropping("a-link", MAKER)).await,
        Ok(json!("dropped"))
    );
    assert_eq!(untouched().as_deref(), Some("another's file\n"));
    // A record another road laid there bears no word of this one,
    // and is the same stop to every session that reads the folder.
    for (name, laid) in [
        ("by-a-run", "{\"id\":\"by-a-run\",\"shadow\":false}\n"),
        ("no-json", "halt\n"),
    ] {
        let file = stops.join(format!("{name}.json"));
        fs::write(&file, laid).expect("laid by another road");
        assert_eq!(
            asked_of_stops(&machine, dropping(name, MAKER)).await,
            Ok(json!("dropped")),
            "{name} is ended by this road, whoever laid it"
        );
        assert!(!file.exists(), "{name} is gone");
    }
    assert_eq!(
        names(&stops),
        ["stop-1.json"],
        "and no other name with them"
    );
    // What is no file under that name is said so, and stands.
    fs::create_dir(stops.join("a-folder.json")).expect("a folder in a record's place");
    let ended = asked_of_stops(&machine, dropping("a-folder", MAKER)).await;
    let why = ended
        .as_ref()
        .ok()
        .and_then(|ended| ended["refused"]["why"].as_str());
    assert!(
        why.is_some_and(
            |why| why.starts_with("the record of that id there couldn't be taken away: ")
        ),
        "{ended:?}"
    );
    fs::remove_dir(stops.join("a-folder.json")).expect("it goes");
    assert_eq!(CARRIED_FROM, "carried_from", "the field the page names");
    // And one this road kept is dropped.
    assert_eq!(
        asked_of_stops(&machine, dropping("stop-1", MAKER)).await,
        Ok(json!("dropped"))
    );
    assert!(!stops.join("stop-1.json").exists());
}

#[tokio::test]
async fn a_record_that_cant_be_kept_is_refused_saying_why() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut machine, stops) = skiff_a_machine(dir.path());
    // A folder where the record goes can't be renamed over.
    fs::create_dir(stops.join("stop-1.json")).expect("a folder in the record's place");
    fs::write(stops.join("stop-1.json").join("held"), "").expect("with a file in it");
    let unkept = asked_of_stops(&machine, keep(&stop_1(), MAKER)).await;
    let why = unkept.expect("it is answered")["refused"]["why"].clone();
    assert!(
        why.as_str()
            .is_some_and(|why| why.starts_with("its record couldn't be written: ")),
        "the asker is told it wasn't kept: {why}"
    );
    assert_eq!(
        names(&stops),
        ["stop-1.json"],
        "and nothing staged is left behind"
    );
    // A folder that isn't there is said, never made.
    machine.stops = Some(dir.path().join("gone"));
    let unkept = asked_of_stops(&machine, keep(&stop_1(), MAKER)).await;
    let why = unkept.expect("it is answered")["refused"]["why"].clone();
    assert!(
        why.as_str()
            .is_some_and(|why| why.starts_with("its stops folder couldn't be opened: ")),
        "{why}"
    );
    assert!(
        !dir.path().join("gone").exists(),
        "the node makes no folder"
    );
}

// The asker's finding, 10 December 2026: an id stands again after it
// was resumed, in a copy that may be the first one's very words, and
// a keep that went unanswered may land after the one sent since. A
// stop resumed was then left standing on a room by its own late
// keep, with nothing that asks holding it to drop. So each copy says
// when it was sent, and none is written over one of its id sent
// later.
#[tokio::test]
async fn a_copy_is_never_written_over_one_of_its_id_sent_later() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (machine, stops) = skiff_a_machine(dir.path());
    let copy = |sent: Option<u64>, resumed: bool| {
        let mut copy = json!({"id": "stop-1", "shadow": false, "words": WORDS});
        if let Some(sent) = sent {
            copy["sent"] = json!(sent);
        }
        if resumed {
            copy["resumed"] = json!({"at": 5, "by": "U1"});
        }
        keep(&copy, MAKER)
    };
    let stands = || {
        let read = fs::read_to_string(stops.join("stop-1.json")).expect("it stands");
        let read: Value = serde_json::from_str(&read).expect("a record is JSON");
        (read["sent"].as_u64(), !read["resumed"].is_null())
    };
    let overtaken = |theirs: u64, ours: u64| {
        Ok(refused(&format!(
            "the record of that id there was sent at {theirs}, later than this one's {ours}, so \
             it stands as it is"
        )))
    };
    // The stop, sent at 10, went unanswered, and its resume, sent at
    // 20, lands first.
    assert_eq!(
        asked_of_stops(&machine, copy(Some(20), true)).await,
        Ok(json!("kept"))
    );
    assert_eq!(
        asked_of_stops(&machine, copy(Some(10), false)).await,
        overtaken(20, 10),
        "the keep that lands late is refused"
    );
    assert_eq!(stands(), (Some(20), true), "and the stop stays resumed");
    assert_eq!(
        asked_of_stops(&machine, copy(Some(20), true)).await,
        Ok(json!("kept")),
        "the same copy asked again is kept again"
    );
    // The id stands again, in the first copy's words but for when.
    assert_eq!(
        asked_of_stops(&machine, copy(Some(30), false)).await,
        Ok(json!("kept"))
    );
    assert_eq!(
        asked_of_stops(&machine, copy(Some(25), true)).await,
        overtaken(30, 25),
        "and a resume from before it, landing late, lifts nothing"
    );
    assert_eq!(stands(), (Some(30), false), "the stop stays standing");
    // A copy that says no time asks no order, as one a hand keeps,
    // and over one that says none any copy is kept.
    assert_eq!(
        asked_of_stops(&machine, copy(None, true)).await,
        Ok(json!("kept"))
    );
    assert_eq!(stands(), (None, true));
    assert_eq!(
        asked_of_stops(&machine, copy(Some(1), false)).await,
        Ok(json!("kept"))
    );
    assert_eq!(stands(), (Some(1), false));
    // What another road laid there in no shape a record is read from
    // orders nothing, nor does a link, which is never read through.
    let outside = dir.path().join("outside");
    fs::write(&outside, "{\"sent\":99}\n").expect("a file outside the folder");
    for laid in ["halt\n", "{\"sent\":\"later\"}\n", "[99]\n", ""] {
        fs::write(stops.join("stop-1.json"), laid).expect("laid by another road");
        assert_eq!(
            asked_of_stops(&machine, copy(Some(2), false)).await,
            Ok(json!("kept")),
            "{laid:?} orders nothing"
        );
        fs::remove_file(stops.join("stop-1.json")).expect("it goes");
        std::os::unix::fs::symlink(&outside, stops.join("stop-1.json")).expect("a link is laid");
        assert_eq!(
            asked_of_stops(&machine, copy(Some(2), false)).await,
            Ok(json!("kept")),
            "a link to a record sent later orders nothing"
        );
    }
    // A drop takes the record away whenever it was sent, and forgets
    // the order with it: it is the person's hand's.
    assert_eq!(
        asked_of_stops(&machine, dropping("stop-1", MAKER)).await,
        Ok(json!("dropped"))
    );
    assert_eq!(
        asked_of_stops(&machine, copy(Some(0), false)).await,
        Ok(json!("kept")),
        "so a keep sent before a drop and landing after is kept"
    );
}

// What asks resumes a stop by keeping its record again, so the order
// it was sent in stays read on the machine. Left to pile up, the resumed
// would have the bound refuse a stop that stands for the sake of
// ones that hold nobody.
#[tokio::test]
async fn a_full_folder_makes_room_by_the_resumed_record_sent_longest_ago() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (machine, stops) = skiff_a_machine(dir.path());
    for held in 0..AT - 4 {
        let stands = format!("{{\"id\":\"r-{held}\",\"sent\":1}}\n");
        fs::write(stops.join(format!("r-{held}.json")), stands).expect("laid");
    }
    for (name, said) in [
        ("resumed-at-7", "{\"resumed\":{\"at\":1},\"sent\":7}\n"),
        ("resumed-at-5", "{\"resumed\":{},\"sent\":5}\n"),
        ("resumed-untimed", "{\"resumed\":{\"by\":\"U1\"}}\n"),
        // One that says it was not: it stands.
        ("resumed-null", "{\"resumed\":null,\"sent\":0}\n"),
    ] {
        fs::write(stops.join(format!("{name}.json")), said).expect("laid");
    }
    let before = crate::lines::said().len();
    let newer = |id: &str| keep(&json!({"id": id, "shadow": false, "sent": 9}), MAKER);
    for (id, went) in [
        ("stop-1", "resumed-untimed"),
        ("stop-2", "resumed-at-5"),
        ("stop-3", "resumed-at-7"),
    ] {
        assert_eq!(
            asked_of_stops(&machine, newer(id)).await,
            Ok(json!("kept")),
            "{id} is kept, a resumed record making room for it"
        );
        assert!(
            !stops.join(format!("{went}.json")).exists(),
            "{went} went for {id}: the one sent longest ago, one that says no time first"
        );
        assert_eq!(
            names(&stops).len(),
            AT,
            "and the folder holds as many as it did"
        );
        let said = format!(
            "stop asked of skiff: its folder held {AT} records, so {went}, the resumed one \
             sent longest ago, was taken away to make room for {id}"
        );
        let lines: Vec<_> = crate::lines::said().into_iter().skip(before).collect();
        assert!(lines.contains(&said), "its log says which went: {lines:?}");
    }
    // A stop the person said holds whatever the count: where every
    // record there stands, none is taken away and it is kept beside.
    assert_eq!(
        asked_of_stops(&machine, newer("stop-4")).await,
        Ok(json!("kept")),
        "where every record stands none is taken away for another, and it is kept"
    );
    assert_eq!(names(&stops).len(), AT + 1, "the folder holds one more");
    assert!(stops.join("resumed-null.json").exists());
    // A name that is no id is taken away as readily, and not said.
    fs::write(stops.join("no id.json"), "{\"resumed\":{}}\n").expect("laid");
    assert_eq!(
        asked_of_stops(&machine, newer("stop-5")).await,
        Ok(json!("kept"))
    );
    assert!(!stops.join("no id.json").exists(), "it went for stop-5");
    let lines: Vec<_> = crate::lines::said().into_iter().skip(before).collect();
    assert!(
        lines
            .iter()
            .any(|line| line.contains("so a record whose name is no id, the resumed")),
        "{lines:?}"
    );
    assert!(
        !lines.iter().any(|line| line.contains("no id.json")),
        "{lines:?}"
    );
}

// A question from the cell of the tool that hears the person's
// stops, 10 December 2026: it reads `refused` as nothing of a keep
// in place, so a room that answered so is owed no resume. But a
// record renamed into place whose folder then couldn't be synced
// was said `refused`, while every session there read it.
#[test]
fn an_act_done_whose_folder_couldnt_be_synced_is_unknown_and_never_refused() {
    use crate::node::stops::{DROPPED_UNSYNCED, KEPT_UNSYNCED, settled};
    use crate::stop_kept::Ended;
    use rustix::io::Errno;

    assert_eq!(settled(Ok(()), Ended::Kept, KEPT_UNSYNCED), Ended::Kept);
    assert_eq!(
        settled(Ok(()), Ended::Dropped, DROPPED_UNSYNCED),
        Ended::Dropped
    );
    for (done, unsynced, opens) in [
        (
            Ended::Kept,
            KEPT_UNSYNCED,
            "its record was put in place and ",
        ),
        (
            Ended::Dropped,
            DROPPED_UNSYNCED,
            "its record was taken away and ",
        ),
    ] {
        assert!(
            unsynced.starts_with(opens),
            "what was done first: {unsynced}"
        );
        assert_eq!(
            settled(Err(Errno::IO), done, unsynced),
            Ended::Unknown {
                why: format!("{unsynced}: {}", Errno::IO),
            },
            "done, and maybe not for good: asked again, where a refusal says the record \
             is as it was"
        );
    }
}
