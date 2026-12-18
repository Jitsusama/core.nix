//! How a carry landed, as a link says it beside the carry's sworn
//! line and keeps it: a worker says the machine that made it what
//! the record of each arrival says, and that machine keeps each
//! word apart from the line it came beside.
//!
//! A sworn line is let go where it is kept while the move it is of
//! is still read, and each telling takes the place of the last, so
//! the word is kept in a file of its own. It is the worker's bare
//! claim, outside the hash its line is sworn by.

use super::*;
use crate::share::exchange::carried_beside::sworn::{self as swearing, HeldBy};

/// When skiff's record of an arrival here was written: half a
/// minute after its carry was ordered.
const CAME: &str = "2026-11-16T08:05:30Z";

/// `line` saying beside it that its carry landed `whole`.
fn landing(mut line: Value, whole: bool) -> Value {
    line["landed"] = json!({"at": CAME, "whole": whole});
    line
}

/// Writes `said` under `kept` as skiff's record of the arrival of
/// `session` on [`CARRIED`].
fn records(kept: &std::path::Path, session: &str, said: &Value) {
    let folder = places_in(kept).scratch.join(CARRIED).join("arrivals");
    std::fs::create_dir_all(&folder).expect("the folder of its arrivals");
    let record = folder.join(format!("{session}.json"));
    std::fs::write(record, said.to_string()).expect("the record is written");
}

// A session carried from wren to skiff, of a quest one of them
// began, leaves the record of its arrival on skiff, and no file of
// that quest goes to the machine that made the two. Skiff tells
// that machine each line sworn to it, so it says beside each what
// the record says: once, again where the record moved, and to no
// worker beside it.
#[tokio::test(start_paused = true)]
async fn a_worker_says_the_machine_that_made_it_how_each_carry_sworn_to_it_landed() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = Memory::default();
    let (_end, mut homes, _home) = skiff_linking(&skiff, (dir.path(), true), HOME).await;
    until_sworn(&mut homes).await;
    let (_end, mut wrens, mut wren) = skiff_linking(&skiff, (dir.path(), true), WREN).await;
    let line = sworn("wren", "skiff", CARRIED, "s1");
    let unrecorded = sworn("wren", "skiff", &quest(1), "s1");
    let both = [unrecorded.clone(), line.clone()];
    records(
        dir.path(),
        "s1",
        &json!({"at": CAME, "from": "wren", "whole": true}),
    );
    says_written(&mut wren, &json!({"Sworn": {"carries": both}})).await;
    heard_saying(&skiff, &mut wren, "sworn").await;
    tokio::time::advance(KEEP_EVERY).await;
    assert_eq!(
        until_sworn(&mut homes).await,
        json!([unrecorded, landing(line.clone(), true)]),
        "the machine that made skiff is told nothing of how a carry landed that left no \
         record, and that the one whose record says whole landed so"
    );
    let heard = through_keeps(&mut homes, 3).await;
    assert!(
        !said_of_sworn(&heard),
        "a record that stands as it was read is told no second time: {heard:?}"
    );
    // The scratch it came without is laid late, which the record
    // says from then on.
    let late = json!({
        "at": CAME, "from": "wren", "whole": true,
        "scratch": {"laid": true, "stayedNeeded": 0}, "scratchLate": "2026-11-16T08:09:00Z",
    });
    records(dir.path(), "s1", &late);
    tokio::time::advance(KEEP_EVERY).await;
    assert_eq!(
        until_sworn(&mut homes).await,
        json!([unrecorded, landing(line, false)]),
        "a record that moved is read again, and the carry is told as landed short"
    );
    // Skiff swears wren a line of a carry that left it, of the same
    // quest and session its own record is of.
    let key = format!("{}\n", key_of(SECRET, "skiff"));
    lays(dir.path(), "sworn-by", &key);
    let left = [left_for("skiff", "wren", "s1")];
    (skiff.put_told_carries("skiff", &left)).expect("the carries are kept");
    assert_eq!(
        until_sworn(&mut wrens).await,
        json!([sworn("skiff", "wren", CARRIED, "s1")]),
        "a worker beside skiff is sworn the line and told no word of a landing"
    );
}

// The word rides beside a line and is no part of it: where the
// machine that made a worker can't keep the word, the line is kept
// all the same, and its log says why once a link, the error last
// since nothing bounds it.
#[tokio::test(start_paused = true)]
async fn a_word_that_cant_be_kept_costs_its_line_nothing_which_the_log_says_once() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = Memory::default();
    lays(dir.path(), "landed-told", "a file where the folder goes");
    let booked = (booked_by_a_make as Shaped, true);
    let (_end, _lines, mut writing) =
        skiff_linking_as(&skiff, (dir.path(), false), MADE, booked).await;
    let line = sworn("tern", "sand-box-1", CARRIED, "s1");
    for mark in ["told", "told-again"] {
        let told = [landing(line.clone(), true)];
        says_written(&mut writing, &json!({"Sworn": {"carries": told}})).await;
        heard_saying(&skiff, &mut writing, mark).await;
    }
    assert_eq!(
        kept_in(dir.path(), "sworn-told/sand-box-1"),
        Some(json!([line])),
        "the line is kept as sworn though its word can't be"
    );
    let said = crate::lines::said_holding("told of how its carries landed");
    let opens = "what sand-box-1 told of how its carries landed can't be kept, said once while \
                 this link stands: ";
    assert!(
        said.len() == 1 && said[0].starts_with(opens),
        "the log says once, however often it is told, that the word can't be kept: {said:?}"
    );
}

// The machine that made a worker keeps what the worker says of how
// each carry to it landed, in a file of its own under the worker's
// name: a word stands there while the sworn line it came beside is
// told no more, since the hour's moves are read after the line is
// let go. It keeps a word only of a telling it kept, and only one
// that reads; the line's hash is of its five words alone, so the
// word moves nothing a line is given by.
#[tokio::test(start_paused = true)]
async fn the_machine_that_made_a_worker_keeps_how_each_carry_landed_apart_from_its_line() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = Memory::default();
    let booked = (booked_by_a_make as Shaped, true);
    let (end, lines, mut writing) =
        skiff_linking_as(&skiff, (dir.path(), false), MADE, booked).await;
    let kept = |file: &str| kept_in(dir.path(), &format!("{file}/sand-box-1"));
    let line = sworn("tern", "sand-box-1", CARRIED, "s1");
    // A telling refused whole, for its line of a carry to another
    // machine, keeps no word either.
    let elsewhere = landing(sworn("tern", "gull", CARRIED, "s2"), true);
    let refused = [landing(line.clone(), true), elsewhere];
    says_written(&mut writing, &json!({"Sworn": {"carries": refused}})).await;
    heard_saying(&skiff, &mut writing, "elsewhere").await;
    assert_eq!(
        (kept("sworn-told"), kept("landed-told")),
        (None, None),
        "a telling that is kept in no part leaves no word of a landing"
    );
    let unread = sworn("tern", "sand-box-1", &quest(1), "s3");
    let mut unshaped = unread.clone();
    unshaped["landed"] = json!({"at": CAME, "whole": "yes"});
    let told = [landing(line.clone(), true), unshaped];
    says_written(&mut writing, &json!({"Sworn": {"carries": told}})).await;
    heard_saying(&skiff, &mut writing, "told").await;
    let word = json!([{
        "from": "tern", "to": "sand-box-1", "quest": CARRIED, "session": "s1", "at": AT,
        "landed": {"at": CAME, "whole": true},
    }]);
    assert_eq!(
        (kept("sworn-told"), kept("landed-told")),
        (Some(json!([line, unread])), Some(word.clone())),
        "each line is kept as sworn, without the word; the word that reads is kept apart, \
         under the five words of its carry, and one out of shape costs its line nothing"
    );
    says_written(&mut writing, &json!({"Sworn": {"carries": []}})).await;
    heard_saying(&skiff, &mut writing, "none").await;
    assert_eq!(
        (kept("sworn-told"), kept("landed-told")),
        (None, Some(word.clone())),
        "once the worker tells of none, the word it said of the carry stands"
    );
    drop((lines, writing));
    hung_up(end).await;
    let (_end, _lines, _writing) =
        skiff_linking_as(&skiff, (dir.path(), false), MADE, booked).await;
    assert_eq!(
        kept("landed-told"),
        Some(word),
        "and it stands as the worker's next link opens, which lets its lines go"
    );
    // The hash a line is given by is of its five words: the word
    // beside them, or one out of shape, moves it nowhere.
    let places = places_in(dir.path());
    let key = (places.swears_by("tern", HeldBy::Make(WAY))).expect("tern's key");
    let sworn = swearing::swear(&key, &left_for("tern", "sand-box-1", "s1"));
    let sworn = sworn.expect("tern swears its carry");
    let mut torn = sworn.clone();
    torn["landed"] = json!("whole, by its own word");
    let mut another = landing(sworn.clone(), true);
    another["session"] = json!("s2");
    let said = [sworn.clone(), landing(sworn, true), torn, another];
    let holds = said.map(|line| places.sworn_holds(&line, HeldBy::Make(WAY)).ok());
    assert_eq!(
        holds,
        [Some(true), Some(true), Some(true), Some(false)],
        "a line holds under its key with no word, with one and with one out of shape, and \
         a line of another session holds under none whatever word it bears"
    );
}
