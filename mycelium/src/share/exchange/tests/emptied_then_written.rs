//! What stands of a record's file a worker's writer emptied and
//! wrote after, while the two ends talked between the two: home
//! lets the worker's empty copy be, laying nothing beside its own
//! and nothing over the worker's, so a writer that holds the file
//! open writes into the file its name still reaches.

use std::io::Write as _;

use super::*;

const NEWER: &str = "what home wrote meanwhile\n";

const NOTES: &str = "attachments/notes.md";
const BEFORE: &str = "the last run's output\n";
const AFTER: &str = "this run's output\n";

/// skiff and tern, lent the quest to write, each holding [`BEFORE`]
/// as [`NOTES`], with each one's end of their link.
fn both_holding_the_last_run() -> (Machine, Machine, Exchange, Exchange) {
    let (skiff, tern, mut near, mut far) = lent("tern", "# A Quest\n", &journey_of(&[]));
    skiff.write(NOTES, BEFORE);
    talk(&mut near, &mut far);
    assert_eq!(
        tern.read(NOTES).as_deref(),
        Some(BEFORE),
        "wanted tern holding skiff's copy before anything is emptied"
    );
    (skiff, tern, near, far)
}

// A writer that empties the file, lets it go, and opens it anew for
// its write: what it writes then stands on the worker and comes home.
#[test]
fn what_is_written_into_a_file_emptied_and_opened_anew_stands() {
    let (skiff, tern, mut near, mut far) = both_holding_the_last_run();
    tern.write(NOTES, "");
    talked_out(&mut near, &mut far);
    tern.write(NOTES, AFTER);
    talked_out(&mut near, &mut far);
    assert_eq!(
        (tern.read(NOTES).as_deref(), skiff.read(NOTES).as_deref()),
        (Some(AFTER), Some(AFTER)),
        "wanted what was written after the emptying on tern and on skiff"
    );
}

// A file a worker makes holding nothing, where home holds none of
// that name, cuts nothing: it is taken as any new file is.
#[test]
fn a_file_a_worker_makes_empty_where_home_holds_none_is_taken() {
    const MADE: &str = "attachments/made.md";
    let (skiff, tern, mut near, mut far) = both_holding_the_last_run();
    tern.write(MADE, "");
    talked_out(&mut near, &mut far);
    assert_eq!(
        skiff.read(MADE).as_deref(),
        Some(""),
        "wanted the empty file tern made taken by skiff, which held none of that name"
    );
}

/// Runs on tern a command whose output, [`AFTER`], goes into
/// [`NOTES`]: the file is emptied and held open as a shell does,
/// the two ends talk while the command runs, it writes and ends,
/// and they talk again. Answers what tern's file read while the
/// command ran and as it had written.
fn ran_into_the_file(
    tern: &Machine,
    near: &mut Exchange,
    far: &mut Exchange,
) -> (Option<String>, Option<String>) {
    let held = tern.places.quests.join(QUEST).join(NOTES);
    let mut writer = fs::File::create(held).expect("the file emptied and held open");
    talked_out(near, far);
    let meanwhile = tern.read(NOTES);
    writer
        .write_all(AFTER.as_bytes())
        .expect("the command writes");
    drop(writer);
    let written = tern.read(NOTES);
    talked_out(near, far);
    (meanwhile, written)
}

// A command whose output goes into a file empties the file as it
// begins and holds it open until it ends. A copy laid over the name
// while it runs lands by a rename, and what the command then writes
// goes into a file no name reaches: so nothing is laid there, and
// the output stands on tern and comes home.
#[test]
fn what_a_command_writes_into_a_file_it_emptied_and_held_open_stands() {
    let (skiff, tern, mut near, mut far) = both_holding_the_last_run();
    let (meanwhile, written) = ran_into_the_file(&tern, &mut near, &mut far);
    assert_eq!(
        (
            meanwhile.as_deref(),
            written.as_deref(),
            tern.read(NOTES).as_deref(),
            skiff.read(NOTES).as_deref()
        ),
        (Some(""), Some(AFTER), Some(AFTER), Some(AFTER)),
        "wanted tern's file empty while the command ran, then the command's output on \
         tern as it wrote, on tern after the two talked, and on skiff"
    );
}

// The same command, home's copy changing while it runs: nothing of
// home's is laid over the name either. The command's output, built
// on the copy home held before, is then one written apart: home's
// stands, the output is kept beside it, and only then does tern
// take home's.
#[test]
fn what_a_command_writes_stands_though_homes_copy_changed_while_it_ran() {
    let (skiff, tern, mut near, mut far) = both_holding_the_last_run();
    skiff.write(NOTES, NEWER);
    let (meanwhile, written) = ran_into_the_file(&tern, &mut near, &mut far);
    assert_eq!(
        (meanwhile.as_deref(), written.as_deref()),
        (Some(""), Some(AFTER)),
        "wanted tern's file empty while the command ran and its output there as it wrote"
    );
    assert_eq!(
        (
            skiff.read(NOTES).as_deref(),
            skiff.read(&theirs_beside(NOTES, "tern")).as_deref(),
            tern.read(NOTES).as_deref()
        ),
        (Some(NEWER), Some(AFTER), Some(NEWER)),
        "wanted home's newer copy standing, the command's output kept beside it, and \
         tern holding home's once its own was kept"
    );
}

// What home does with the empty copy itself: nothing is written,
// nothing is laid beside, nothing goes back, and its log says so
// once.
#[test]
fn a_workers_copy_cut_to_nothing_is_let_be_and_said_once() {
    let (skiff, tern, mut near, mut far) = both_holding_the_last_run();
    tern.write(NOTES, "");
    talked_out(&mut near, &mut far);
    assert_eq!(
        (skiff.read(NOTES).as_deref(), tern.read(NOTES).as_deref()),
        (Some(BEFORE), Some("")),
        "wanted skiff's copy standing and tern's left as tern cut it"
    );
    assert!(
        none_beside(&skiff, NOTES, "tern"),
        "wanted no copy of tern's laid beside skiff's"
    );
    let said = crate::lines::said_holding("cut to nothing");
    let line = format!(
        "left record/{NOTES} of {QUEST} as tern, a worker given it to write, holds it, \
         cut to nothing: this machine's copy stands, nothing is laid over the worker's, \
         and what it next writes there is taken"
    );
    assert_eq!(
        said,
        [line.as_str()],
        "wanted the log told once, in these words"
    );

    // Written and cut again on the same link: taken, let be, and
    // the log told nothing more of that file.
    tern.write(NOTES, AFTER);
    talked_out(&mut near, &mut far);
    tern.write(NOTES, "");
    talked_out(&mut near, &mut far);
    assert_eq!(
        (skiff.read(NOTES).as_deref(), tern.read(NOTES).as_deref()),
        (Some(AFTER), Some("")),
        "wanted what tern wrote between taken, and its second emptying let be"
    );
    assert_eq!(
        crate::lines::said_holding("cut to nothing"),
        [line],
        "wanted the log told once a link of one file, however often it is cut"
    );
}

/// The copies skiff's node keeps of [`NOTES`] in its own folder of
/// what went at another machine's word, each with its text, the
/// first kept first.
fn kept_of_notes(skiff: &Machine) -> Vec<(PathBuf, String)> {
    let lots = skiff.places.state.join("before-share/deleted").join(QUEST);
    if !lots.is_dir() {
        return Vec::new();
    }
    let mut kept = Vec::new();
    for lot in fs::read_dir(lots).expect("the lots listed") {
        let folder = lot.expect("a lot").path().join("record/attachments");
        for file in fs::read_dir(folder).expect("a lot's files listed") {
            kept.push(file.expect("a kept file").path());
        }
    }
    kept.sort();
    let read = |at: PathBuf| {
        let text = fs::read_to_string(&at).expect("a kept copy read");
        (at, text)
    };
    kept.into_iter().map(read).collect()
}

/// What skiff's ledger of the quest keeps of the files tern holds
/// cut to nothing, as it is written: null where it keeps none.
fn cut_by_tern(skiff: &Machine) -> serde_json::Value {
    let ledger = skiff.places.ledgers().read(QUEST);
    let ledger = ledger.expect("skiff's ledger read");
    let written = serde_json::to_value(&*ledger).expect("a ledger is written as JSON");
    written["cut_by"]["tern"].clone()
}

// A worker that writes a file anew without ever holding it cut to
// nothing wrote on this end's copy, as any change is: nothing of
// what it replaces is kept and nobody is told.
#[test]
fn a_write_into_a_file_never_held_cut_keeps_nothing_and_tells_nobody() {
    let (skiff, tern, mut near, mut far) = both_holding_the_last_run();
    near.findings();
    tern.write(NOTES, AFTER);
    talked_out(&mut near, &mut far);
    assert_eq!(
        skiff.read(NOTES).as_deref(),
        Some(AFTER),
        "wanted tern's write taken"
    );
    assert_eq!(
        (kept_of_notes(&skiff), told_since(&mut near)),
        (Vec::new(), Vec::new()),
        "wanted no copy kept of what tern's write replaced, and no session told"
    );
    assert_eq!(
        cut_by_tern(&skiff),
        serde_json::Value::Null,
        "wanted skiff's ledger keeping nothing as cut by tern"
    );
}
