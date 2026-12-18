//! What stands of a record's file a worker's writer emptied and
//! wrote after, while the two ends talked between the two: home
//! lets the worker's empty copy be, laying nothing beside its own
//! and nothing over the worker's, so a writer that holds the file
//! open writes into the file its name still reaches; and what home
//! holds is kept, in its node's own folder, before a write into a
//! file the worker held cut takes its place. `emptied_here` holds
//! what stands of a file named for a machine that is emptied on
//! one end by no writer, and `kept_first` what is kept of one
//! written into there before its writer's copy is laid over it.

use std::io::Write as _;

use super::*;

mod emptied_here;
mod kept_first;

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
         and what it next writes there crosses as any write does"
    );
    assert_eq!(
        said,
        [line.as_str()],
        "wanted the log told once, in these words"
    );

    // Written and cut again on the same link: taken, let be, and
    // the log told no more that the file was let be.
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
        crate::lines::said_holding("holds it, cut to nothing"),
        [line],
        "wanted the log told once a link of one file, however often it is cut"
    );
}

/// What `machine`'s node keeps of the record's file at `path` in
/// its own folder of what went at another machine's word: the text
/// of each lot's copy, the first kept first.
pub(super) fn kept_of(machine: &Machine, path: &str) -> Vec<String> {
    let lots = machine.places.state.join("before-share/deleted");
    let listed = fs::read_dir(lots.join(QUEST))
        .into_iter()
        .flatten()
        .flatten();
    let mut lots: Vec<PathBuf> = listed.map(|lot| lot.path()).collect();
    lots.sort();
    let read = |lot: &PathBuf| fs::read_to_string(lot.join("record").join(path)).ok();
    lots.iter().filter_map(read).collect()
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

/// The log's line that skiff's copy of [`NOTES`] is kept as `at`.
fn kept_line(at: &Path) -> String {
    format!(
        "kept this machine's copy of record/{NOTES} of {QUEST} under {} before tern's took \
         its place: tern, a worker given it to write, wrote into a file it held cut to \
         nothing, so what it wrote may lack what that copy holds",
        at.display()
    )
}

// What is written into a file a worker held cut to nothing is taken
// as built on home's copy, which is what a command's output is. But
// a session that found the file empty and added to it wrote what
// lacks all home's copy held: so home keeps that copy first, in its
// node's own folder, says where, and tells the quest's sessions.
#[test]
fn homes_copy_is_kept_before_a_write_into_a_file_held_cut_takes_its_place() {
    let (skiff, tern, mut near, mut far) = both_holding_the_last_run();
    tern.write(NOTES, "");
    talked_out(&mut near, &mut far);
    let cut = serde_json::json!({ format!("record/{NOTES}"): content(BEFORE.as_bytes()).hash });
    assert_eq!(
        (cut_by_tern(&skiff), kept_of_notes(&skiff)),
        (cut, Vec::new()),
        "wanted skiff's ledger keeping which copy tern cut its own from, and nothing \
         kept of a file that is whole in its place"
    );
    near.findings();
    tern.write(NOTES, AFTER);
    talked_out(&mut near, &mut far);
    assert_eq!(
        (skiff.read(NOTES).as_deref(), cut_by_tern(&skiff)),
        (Some(AFTER), serde_json::Value::Null),
        "wanted tern's write taken, and the ledger keeping the file as cut no longer"
    );
    let kept = kept_of_notes(&skiff);
    let [(at, text)] = kept.as_slice() else {
        panic!("wanted one copy kept of what tern's write replaced, not {kept:?}");
    };
    assert_eq!(text, BEFORE, "wanted the kept copy holding skiff's text");
    assert!(
        !at.starts_with(&skiff.places.quests),
        "wanted the copy kept outside the quest's record, not at {}",
        at.display()
    );
    assert_eq!(
        crate::lines::said_holding("took its place"),
        [kept_line(at)],
        "wanted the log told where the copy lies, in these words"
    );
    let telling = format!(
        "record/{NOTES} of {QUEST} was written on tern into a file that stood empty there, \
         and tern's copy took the place of skiff's. What skiff held is kept on skiff under \
         {}, where a session on skiff can read it: if what was written was meant to add to \
         the file, what is missing is in that copy.",
        at.display()
    );
    assert_eq!(
        told_since(&mut near),
        [telling],
        "wanted the quest's sessions told once, in these words"
    );
}

// Cut and written twice on one link: a copy is kept each time and
// the log says each, but the quest's sessions are told once, so a
// command that sends its output into one file at each run tells
// them once a link.
#[test]
fn a_file_cut_and_written_twice_on_a_link_keeps_two_copies_and_tells_once() {
    let (skiff, tern, mut near, mut far) = both_holding_the_last_run();
    near.findings();
    for written in [AFTER, NEWER] {
        tern.write(NOTES, "");
        talked_out(&mut near, &mut far);
        tern.write(NOTES, written);
        talked_out(&mut near, &mut far);
    }
    let kept = kept_of_notes(&skiff);
    let texts: Vec<&str> = kept.iter().map(|(_, text)| text.as_str()).collect();
    assert_eq!(
        (skiff.read(NOTES).as_deref(), texts),
        (Some(NEWER), vec![BEFORE, AFTER]),
        "wanted tern's second write taken and each text it replaced kept, the first first"
    );
    let lines: Vec<String> = kept.iter().map(|(at, _)| kept_line(at)).collect();
    assert_eq!(
        crate::lines::said_holding("took its place"),
        lines,
        "wanted the log told of each copy"
    );
    assert_eq!(
        told_since(&mut near).len(),
        1,
        "wanted the quest's sessions told once a link of one file"
    );
}

// Where the copy can't be made nothing is written over a copy that
// isn't kept: home's stands, and the taking fails saying which file
// and where.
#[test]
fn a_write_into_a_file_held_cut_is_not_taken_where_homes_copy_cant_be_kept() {
    let (skiff, tern, mut near, mut far) = both_holding_the_last_run();
    tern.write(NOTES, "");
    talked_out(&mut near, &mut far);
    // A plain file where the folder of what is kept would be.
    let kept_in = skiff.places.state.join("before-share");
    fs::create_dir_all(&kept_in).expect("the folder above it made");
    fs::write(kept_in.join("deleted"), "in the way\n").expect("a file laid in the way");
    tern.write(NOTES, AFTER);
    let unheard = talk_unheard(&mut far, &mut near);
    assert_eq!(
        skiff.read(NOTES).as_deref(),
        Some(BEFORE),
        "wanted skiff's copy standing where it couldn't be kept first"
    );
    let unkept = format!("{NOTES} can't be kept as ");
    assert!(
        unheard.iter().any(|error| error.contains(&unkept)),
        "wanted the failure naming the file and where it couldn't be kept: {unheard:?}"
    );
}

// The copy is made before the write, so that nothing is written
// over a copy that isn't kept; where the write then fails the file
// is whole in its place, and no copy stays kept of it.
#[test]
fn a_copy_kept_is_taken_away_again_where_the_write_then_fails() {
    let (skiff, tern, mut near, mut far) = both_holding_the_last_run();
    tern.write(NOTES, "");
    talked_out(&mut near, &mut far);
    // A folder where the write stages its file, which it can't take
    // away as it would a file left there.
    let staged = format!(".notes.md.{}.mycelium.tmp", std::process::id());
    let attachments = skiff.places.quests.join(QUEST).join("attachments");
    fs::create_dir(attachments.join(staged)).expect("a folder laid in the write's way");
    tern.write(NOTES, AFTER);
    let unheard = talk_unheard(&mut far, &mut near);
    assert!(
        !unheard.is_empty(),
        "wanted the taking failed where skiff couldn't write the file"
    );
    assert_eq!(
        (skiff.read(NOTES).as_deref(), kept_of_notes(&skiff)),
        (Some(BEFORE), Vec::new()),
        "wanted skiff's copy whole in its place and no copy kept of it"
    );
    let cut = serde_json::json!({ format!("record/{NOTES}"): content(BEFORE.as_bytes()).hash });
    assert_eq!(
        cut_by_tern(&skiff),
        cut,
        "wanted the file kept as cut by tern still, so that the next taking keeps the copy"
    );
}

// What is kept so is held to the size a quest's kept files are: a
// lot kept long before goes once the new copy takes what is kept of
// the quest past it.
#[test]
fn a_copy_kept_before_a_write_counts_toward_the_size_a_quests_kept_files_are_held_to() {
    let (skiff, tern, mut near, mut far) = both_holding_the_last_run();
    let lots = skiff.places.state.join("before-share/deleted").join(QUEST);
    let old = lots.join("20200101T000000Z");
    fs::create_dir_all(old.join("record/attachments")).expect("an old lot made");
    let large = fs::File::create(old.join("large.bin")).expect("a file kept long before");
    large
        .set_len(KEPT_BYTES)
        .expect("made as large as a quest's kept files may be, holding nothing");
    drop(large);
    tern.write(NOTES, "");
    talked_out(&mut near, &mut far);
    tern.write(NOTES, AFTER);
    talked_out(&mut near, &mut far);
    let kept = kept_of_notes(&skiff);
    let texts: Vec<&str> = kept.iter().map(|(_, text)| text.as_str()).collect();
    assert_eq!(
        (texts, old.exists()),
        (vec![BEFORE], false),
        "wanted the copy just kept standing and the old lot taken away for it"
    );
}
