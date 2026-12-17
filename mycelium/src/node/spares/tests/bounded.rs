//! How much a node told where its sessions' harness keeps its state
//! reads of that harness's records: no more than a bound of names,
//! of records, of what they hold and of the sessions one names, and
//! what its log says of a record or a listing past one.

use std::time::Duration;

use super::harness::{
    PIPE_WITHIN, a_workers_harness, cut_under, ended_within, found, judged, records, unshared,
    works,
};
use super::*;

/// Has this thread's judgings read the time `by` later from now on.
pub(super) fn later(by: Duration) {
    said::later(by);
}

/// What the log said since `before` that holds `words`, in order.
pub(super) fn said_since(before: usize, words: &str) -> Vec<String> {
    let said = crate::lines::said();
    let holds = |one: &&String| one.contains(words);
    said[before..].iter().filter(holds).cloned().collect()
}

/// How a refusal of a run tern asked in the `src` of `tree` opens,
/// where the tree's records are another account's.
pub(super) fn lies(tree: &Path) -> String {
    let folder = tree.join("src");
    let folder = folder.display();
    format!("tern asked to run in {folder}, which lies in a work tree")
}

/// What ends each line the log is told of records it doesn't read.
pub(super) const MENDS: &str = "That is for whoever keeps skiff to mend";

/// What the log says, holding `words`, as a run tern asks in `tree`
/// is judged as in no work tree.
pub(super) fn plain_saying(
    machine: &Machine,
    trees: &Trees,
    tree: &Path,
    words: &str,
) -> Vec<String> {
    let before = crate::lines::said().len();
    let met = judged(machine, trees, tree);
    let plain = Ok(Ground::Plain(tree.join("src")));
    assert_eq!(met, plain, "its records name no tree");
    said_since(before, words)
}

/// The ids of `count` sessions, in their order.
fn sessions(count: usize) -> Vec<String> {
    (0..count).map(|one| format!("s-{one:02}")).collect()
}

/// The line the log is told where no record under `harness` names
/// anything, for `reason`.
pub(super) fn unread_for(harness: &Path, reason: &str) -> String {
    let (cut, root) = (harness.join("work/cut"), harness.join("work/trees"));
    format!(
        "skiff's node reads no record of a work tree under {}: {reason}. While that holds, \
         a run another machine's agent asks in a tree the node can find under {} is \
         refused, and any other is judged as in no work tree. {}",
        cut.display(),
        root.display(),
        MENDS
    )
}

/// Lays `count` records under `harness`, named `kind` and a number,
/// each naming a tree that is nowhere and holding `bytes` in all.
fn fills(harness: &Path, kind: &str, count: usize, bytes: usize) {
    let says = json!({"path": "/nowhere/tree", "sessions": []}).to_string();
    let padded = format!("{says}{}", " ".repeat(bytes.saturating_sub(says.len())));
    for one in 0..count {
        let name = format!("{kind}-{one:05}.json");
        fs::write(harness.join("work/cut").join(name), &padded).expect("written");
    }
}

/// The line the log is told where a listing under `harness` is past
/// half of a bound, `counted` being how many of how many of what.
fn half_for(harness: &Path, counted: &str, most: &str) -> String {
    let (cut, root) = (harness.join("work/cut"), harness.join("work/trees"));
    format!(
        "{}, where skiff's node reads the records of work trees, holds more than half of \
         what the node reads there ({counted}). Past {most} it reads none, and a run \
         another machine's agent asks in a work tree under {} is refused. {}",
        cut.display(),
        root.display(),
        MENDS
    )
}

/// The line the log is told of the record `name` under `harness`,
/// unread for `fault`.
fn unread_record(harness: &Path, name: &str, fault: &str) -> String {
    format!(
        "skiff's node can't read the record {name:?} of a work tree under {}: {fault}. \
         Until it is read it names no tree and no session holding one. {}",
        harness.join("work/cut").display(),
        MENDS
    )
}

/// What refuses a run tern asks in the `src` of `tree`, whose
/// records skiff's node does not read.
pub(super) fn unread_holders(tree: &Path) -> Result<Ground, String> {
    Err(format!(
        "{} whose records skiff's node does not read, so who holds it isn't known. What \
         mends it is skiff's node reading those records again, which is for whoever keeps \
         skiff to bring about. No run tern asks is let into that work tree until then: {}",
        lies(tree),
        crate::acts::TELLS
    ))
}

/// Holds that a run tern asks in `under`, a tree known by the root
/// alone, is refused as one whose records are unread.
fn refuses_under(machine: &Machine, trees: &Trees, under: &Path) {
    assert_eq!(
        judged(machine, trees, under),
        unread_holders(under),
        "and a tree known by the root is refused as one whose records are unread"
    );
}

// The node lists the folder at every run another machine's agent
// asks, so the sessions' account could make each as slow as it
// chose, and end the node, by how much it laid there.
#[test]
fn a_folder_listing_more_names_than_the_bound_names_nothing() {
    let machine = Machine::new();
    let (harness, apart) = a_workers_harness(&machine);
    works(&harness, "s-apart", OTHER);
    let under = cut_under(&harness, "s-under");
    let cut = harness.join("work/cut");
    // With its one record, the very bound.
    for one in 0..16_383 {
        fs::write(cut.join(format!("note-{one:05}")), "").expect("written");
    }
    let before = crate::lines::said().len();
    let trees = found(&harness);
    assert_eq!(
        judged(&machine, &trees, &apart),
        unshared(&apart),
        "a folder of the very bound is read"
    );
    assert_eq!(
        said_since(before, "more than half"),
        [half_for(&harness, "16384 of 16384 names", "16384")],
        "and the log is told it is past half of the names read"
    );
    fs::write(cut.join("one-more"), "").expect("written");
    assert_eq!(
        plain_saying(&machine, &trees, &apart, "reads no record"),
        [unread_for(&harness, "it lists more than 16384 names")],
        "and one past it names no tree"
    );
    refuses_under(&machine, &trees, &under);
}

#[test]
fn a_folder_holding_more_records_than_the_bound_names_nothing() {
    let machine = Machine::new();
    let (harness, apart) = a_workers_harness(&machine);
    works(&harness, "s-apart", OTHER);
    let under = cut_under(&harness, "s-under");
    // With its one record, the very half of the bound.
    fills(&harness, "early", 4095, 0);
    let before = crate::lines::said().len();
    let trees = found(&harness);
    assert_eq!(
        judged(&machine, &trees, &apart),
        unshared(&apart),
        "at half of the bound the records are read"
    );
    let none = said_since(before, "more than half");
    assert!(
        none.is_empty(),
        "half of the bound is not past it: {none:?}"
    );
    fills(&harness, "first", 1, 0);
    assert_eq!(
        judged(&machine, &trees, &apart),
        unshared(&apart),
        "and one past half they are read still"
    );
    assert_eq!(
        said_since(before, "more than half"),
        [half_for(&harness, "4097 of 8192 records", "8192")],
        "one past half of the bound is said"
    );
    // With those, the very bound.
    fills(&harness, "filler", 4095, 0);
    let met = [(); 2].map(|()| judged(&machine, &trees, &apart));
    assert_eq!(
        met,
        [unshared(&apart), unshared(&apart)],
        "a folder of the very bound is read"
    );
    assert_eq!(
        said_since(before, "more than half").len(),
        1,
        "and it is said no more within the hour"
    );
    fills(&harness, "more", 1, 0);
    assert_eq!(
        plain_saying(&machine, &trees, &apart, "reads no record"),
        [unread_for(&harness, "it holds more than 8192 records")],
        "and one past it names no tree"
    );
    refuses_under(&machine, &trees, &under);
}

// What the records name is held together until the run is judged.
#[test]
fn records_holding_more_together_than_the_bound_name_nothing() {
    let machine = Machine::new();
    let (harness, apart) = a_workers_harness(&machine);
    works(&harness, "s-apart", OTHER);
    let under = cut_under(&harness, "s-under");
    let cut = harness.join("work/cut");
    // Fifteen of the most a record may hold, and one that with the
    // tree's own record makes the sixteenth: the very bound.
    fills(&harness, "filler", 15, 1 << 20);
    let own = fs::metadata(cut.join("s-apart.json")).expect("read").len();
    let own = usize::try_from(own).expect("a record's length");
    fills(&harness, "last", 1, (1 << 20) - own);
    let before = crate::lines::said().len();
    let trees = found(&harness);
    assert_eq!(
        judged(&machine, &trees, &apart),
        unshared(&apart),
        "records of the very bound together are read"
    );
    assert_eq!(
        said_since(before, "more than half"),
        [half_for(&harness, "16 of 16 MiB", "16")],
        "and the log is told they are past half of what is held"
    );
    fs::write(cut.join("more.json"), " ").expect("written");
    assert_eq!(
        plain_saying(&machine, &trees, &apart, "reads no record"),
        [unread_for(
            &harness,
            "its records hold more than 16 MiB together"
        )],
        "and a byte past it they name no tree"
    );
    refuses_under(&machine, &trees, &under);
}

// A record is read whole before it is believed, so how many it names
// is the sessions' account's to choose, as is each id's length.
#[test]
fn a_record_names_a_bound_of_sessions_each_once_by_an_id_of_a_bound() {
    let machine = Machine::new();
    let (harness, apart) = a_workers_harness(&machine);
    let (longest, long) = ("a".repeat(128), "a".repeat(129));
    let named = ["s-apart", "s-apart", longest.as_str(), long.as_str()];
    records(&harness, "s-apart", &apart, &named);
    // A second record of the tree names a holder the first names.
    records(&harness, "s-other", &apart, &["s-apart"]);
    let trees = found(&harness);
    assert_eq!(
        judged(&machine, &trees, &apart),
        Err(format!(
            "{} held by s-apart, {longest}, where pi keeps no hypha for s-apart, {longest}",
            lies(&apart)
        )),
        "an id named twice, in one record or two, is one holder; one of 128 bytes is \
         one, and one past it none"
    );
    fs::remove_file(harness.join("work/cut/s-other.json")).expect("taken away");
    let many = sessions(65);
    let many: Vec<&str> = many.iter().map(String::as_str).collect();
    records(&harness, "s-apart", &apart, &many[..64]);
    for session in &many[..64] {
        works(&harness, session, OTHER);
    }
    assert_eq!(
        judged(&machine, &trees, &apart),
        unshared(&apart),
        "a record naming 64 sessions names them, and pi's record of each is read"
    );
    records(&harness, "s-apart", &apart, &many);
    // A second tree, which a record of its own names with one holder.
    let beside = machine.outside.join("world").join("s-beside");
    fs::create_dir_all(beside.join("src")).expect("made");
    records(&harness, "s-beside", &beside, &["s-beside"]);
    works(&harness, "s-beside", OTHER);
    let before = crate::lines::said().len();
    // A node as it is made opens no tree a record names, so a
    // record that names too many is said by the judging that does.
    let trees = found(&harness);
    assert_eq!(
        said_since(before, "can't read the record"),
        Vec::<String>::new(),
        "a node made anew says nothing of a record it would have to open a tree for"
    );
    assert_eq!(
        judged(&machine, &trees, &apart),
        unread_holders(&apart),
        "one naming 65 names its tree still, and who holds it isn't known"
    );
    let told = format!(
        "skiff's node can't read the record \"s-apart.json\" of a work tree under {}: names \
         more than 64 sessions. Until it names fewer, a run another machine's agent asks in \
         its tree is refused. {}",
        harness.join("work/cut").display(),
        MENDS
    );
    assert_eq!(
        said_since(before, "can't read the record"),
        [told],
        "the judging says the crowded record once, by its name"
    );
    assert_eq!(
        judged(&machine, &trees, &beside),
        unshared(&beside),
        "and a tree another record names is judged by its own holder still"
    );
}

// Pi's record of each holder is read as the run is judged, and a
// tree's records together may name as many holders as they like.
#[test]
fn a_tree_more_sessions_hold_than_the_bound_is_refused_with_none_of_pis_records_read() {
    let machine = Machine::new();
    let (harness, apart) = a_workers_harness(&machine);
    let many = sessions(65);
    let many: Vec<&str> = many.iter().map(String::as_str).collect();
    records(&harness, "s-apart", &apart, &many[..64]);
    records(&harness, "s-other", &apart, &many[64..]);
    for session in &many {
        works(&harness, session, SHARED);
    }
    assert_eq!(
        judged(&machine, &found(&harness), &apart),
        Err(format!(
            "{} held by s-00, s-01, s-02, s-03, s-04, s-05, s-06, s-07 and 57 more, more \
             sessions than the 64 whose hyphae skiff's node reads as it judges one run, so \
             what hypha each works isn't known. No run tern asks is let into that work \
             tree while so many hold it: {}",
            lies(&apart),
            crate::acts::TELLS
        )),
        "65 hold it, each working a quest shared with tern, and none is asked"
    );
}

// A refusal's words are read by an agent on another machine, so by
// another account's records it says eight ids of a kind at most.
#[test]
fn a_refusal_by_anothers_records_says_eight_ids_of_a_kind_and_how_many_more() {
    let machine = Machine::new();
    let (harness, apart) = a_workers_harness(&machine);
    let many = sessions(9);
    let many: Vec<&str> = many.iter().map(String::as_str).collect();
    let trees = found(&harness);
    let eight = "s-00, s-01, s-02, s-03, s-04, s-05, s-06, s-07";
    records(&harness, "s-apart", &apart, &many[..8]);
    assert_eq!(
        judged(&machine, &trees, &apart),
        Err(format!(
            "{} held by {eight}, where pi keeps no hypha for {eight}",
            lies(&apart)
        )),
        "eight are each said"
    );
    records(&harness, "s-apart", &apart, &many);
    assert_eq!(
        judged(&machine, &trees, &apart),
        Err(format!(
            "{} held by {eight} and 1 more, where pi keeps no hypha for {eight} and 1 more",
            lies(&apart)
        )),
        "and of nine the first eight, and that there is one more"
    );
}

// A record there and unread names nothing, which nothing said: the
// log is told of each by its name, eight an hour, and then once an
// hour that there are more.
#[test]
fn a_record_unread_is_said_in_the_log_by_its_name_eight_an_hour_at_most() {
    let machine = Machine::new();
    let (harness, apart) = a_workers_harness(&machine);
    works(&harness, "s-apart", OTHER);
    let cut = harness.join("work/cut");
    for one in 0..10 {
        fs::write(cut.join(format!("bad-{one}.json")), "no record").expect("written");
    }
    let before = crate::lines::said().len();
    let trees = found(&harness);
    let met = [(); 2].map(|()| judged(&machine, &trees, &apart));
    assert_eq!(
        met,
        [unshared(&apart), unshared(&apart)],
        "the record beside them is read"
    );
    let named = |one: usize| {
        let name = format!("bad-{one}.json");
        unread_record(&harness, &name, "holds no record the node can read")
    };
    let more = format!(
        "skiff's node can't read more of the records of work trees under {} than the eight \
         it has named, and names no more of them within the hour. Until each is read it \
         names no tree and no session holding one. {}",
        cut.display(),
        MENDS
    );
    let mut owed: Vec<String> = (0..8).map(named).collect();
    owed.push(more);
    assert_eq!(
        said_since(before, "can't read"),
        owed,
        "eight by name in order, then once that more are"
    );
    // Mended and come back, or laid once on purpose, a fault said
    // once in the node's life would never be said again.
    later(Duration::from_secs(30 * 60));
    assert_eq!(
        judged(&machine, &trees, &apart),
        unshared(&apart),
        "the record beside them is read half an hour on"
    );
    assert_eq!(
        said_since(before, "can't read").len(),
        9,
        "nothing more within the hour"
    );
    // The first eight by name each hour would leave a ninth never
    // named while they stood.
    later(Duration::from_secs(30 * 60));
    let met = [(); 2].map(|()| judged(&machine, &trees, &apart));
    assert_eq!(
        met,
        [unshared(&apart), unshared(&apart)],
        "and by two judgings an hour on"
    );
    owed.extend((8..10).chain(0..6).map(named));
    owed.push(owed[8].clone());
    assert_eq!(
        said_since(before, "can't read"),
        owed,
        "an hour on the names begin past the last one told and go on from the first, \
         eight that hour, then once that more are"
    );
    // Two mended, the eight that stand are each named the hour after:
    // begun past the last one told and no further, none would be.
    for gone in [6, 7] {
        fs::remove_file(cut.join(format!("bad-{gone}.json"))).expect("mended");
    }
    later(Duration::from_secs(60 * 60));
    let met = [(); 2].map(|()| judged(&machine, &trees, &apart));
    assert_eq!(
        met,
        [unshared(&apart), unshared(&apart)],
        "and by two more in the third hour"
    );
    owed.extend((8..10).chain(0..6).map(named));
    assert_eq!(
        said_since(before, "can't read"),
        owed,
        "eight that stand are each named, and nothing is said of more"
    );
    // One that holds no record may be any tree's, so a tree known
    // by the root alone is refused as one whose records are unread.
    let under = cut_under(&harness, "s-under");
    refuses_under(&machine, &trees, &under);
    assert_eq!(
        said_since(before, "can't read"),
        owed,
        "nor is more said by a judging after each was named"
    );
}

// Forgotten together an hour after the first of them was said, a
// name said late in that hour would be said again minutes on, and
// more than eight within an hour.
#[test]
fn a_record_named_late_in_an_hour_is_named_again_an_hour_after_it_was() {
    let machine = Machine::new();
    let (harness, apart) = a_workers_harness(&machine);
    works(&harness, "s-apart", OTHER);
    let cut = harness.join("work/cut");
    let lay = |one: usize| {
        fs::write(cut.join(format!("bad-{one}.json")), "no record").expect("written");
    };
    let named = |one: usize| {
        let name = format!("bad-{one}.json");
        unread_record(&harness, &name, "holds no record the node can read")
    };
    (0..3).for_each(lay);
    let before = crate::lines::said().len();
    let trees = found(&harness);
    later(Duration::from_secs(50 * 60));
    (3..8).for_each(lay);
    assert_eq!(
        judged(&machine, &trees, &apart),
        unshared(&apart),
        "the record beside the eight is read"
    );
    let mut owed: Vec<String> = (0..8).map(named).collect();
    assert_eq!(
        said_since(before, "can't read"),
        owed,
        "three are named as the node is made and five fifty minutes on"
    );
    later(Duration::from_secs(10 * 60));
    assert_eq!(
        judged(&machine, &trees, &apart),
        unshared(&apart),
        "and ten minutes on"
    );
    owed.extend((0..3).map(named));
    assert_eq!(
        said_since(before, "can't read"),
        owed,
        "an hour after the three were named they alone are named again"
    );
    later(Duration::from_secs(50 * 60));
    assert_eq!(
        judged(&machine, &trees, &apart),
        unshared(&apart),
        "and fifty minutes after that"
    );
    owed.extend((3..8).map(named));
    assert_eq!(
        said_since(before, "can't read"),
        owed,
        "and the five an hour after they were"
    );
}

// An hour is the least a name waits to be said again: a minute short
// of it the log holds the name once still.
#[test]
fn a_record_named_is_not_named_again_a_minute_short_of_its_hour() {
    let machine = Machine::new();
    let (harness, apart) = a_workers_harness(&machine);
    works(&harness, "s-apart", OTHER);
    fs::write(harness.join("work/cut/bad.json"), "no record").expect("written");
    let named = unread_record(&harness, "bad.json", "holds no record the node can read");
    let before = crate::lines::said().len();
    let trees = found(&harness);
    later(Duration::from_secs(59 * 60));
    assert_eq!(
        judged(&machine, &trees, &apart),
        unshared(&apart),
        "the record beside it is read fifty-nine minutes on"
    );
    assert_eq!(
        said_since(before, "can't read"),
        std::slice::from_ref(&named),
        "a minute short of the hour it is not named again"
    );
    later(Duration::from_secs(60));
    assert_eq!(
        judged(&machine, &trees, &apart),
        unshared(&apart),
        "and read a minute after that"
    );
    assert_eq!(
        said_since(before, "can't read"),
        [named.clone(), named],
        "at the hour it is named again"
    );
}

// The three of a record's faults a listing can meet that no record's
// words bring about: each is said by its name, and a pipe laid there
// is opened without waiting and holds nothing to read.
#[test]
fn a_record_too_long_a_link_or_a_pipe_is_said_by_its_name() {
    ended_within(PIPE_WITHIN, each_is_said_by_its_name);
}

/// What the case of a record too long, a link and a pipe holds, on
/// whichever thread runs it.
fn each_is_said_by_its_name() {
    let machine = Machine::new();
    let (harness, apart) = a_workers_harness(&machine);
    works(&harness, "s-apart", OTHER);
    let cut = harness.join("work/cut");
    let long = fs::File::create(cut.join("long.json")).expect("made");
    long.set_len((1 << 20) + 1)
        .expect("a byte past the most a record holds");
    symlink(cut.join("s-apart.json"), cut.join("link.json")).expect("linked");
    let pipe = std::process::Command::new("mkfifo")
        .arg(cut.join("pipe.json"))
        .status()
        .expect("mkfifo runs");
    assert!(pipe.success(), "mkfifo made no pipe: {pipe}");
    fs::create_dir(cut.join("dir.json")).expect("a folder at a record's name");
    let under = cut_under(&harness, "s-under");
    let before = crate::lines::said().len();
    let trees = found(&harness);
    assert_eq!(
        judged(&machine, &trees, &apart),
        unshared(&apart),
        "the record beside them is read"
    );
    let said = said_since(before, "can't read the record");
    let [dir, link, long, pipe] = &said[..] else {
        panic!("each is said once, in the order of their names: {said:?}")
    };
    let unplain = "is no plain file";
    assert_eq!(
        dir,
        &unread_record(&harness, "dir.json", unplain),
        "a folder at a record's name is said as no plain file"
    );
    let opens = format!(
        "skiff's node can't read the record \"link.json\" of a work tree under {}: ",
        cut.display()
    );
    assert!(
        link.starts_with(&opens) && link.to_lowercase().contains("symbolic link"),
        "a link is opened nowhere, with the system's word: {link}"
    );
    assert_eq!(
        long,
        &unread_record(&harness, "long.json", "holds more than 1 MiB"),
        "a record a byte past the most is said as long"
    );
    assert_eq!(
        pipe,
        &unread_record(&harness, "pipe.json", unplain),
        "a pipe is read nowhere: it says it holds nothing and feeds what its writer likes"
    );
    assert_eq!(
        judged(&machine, &trees, &under),
        unread_holders(&under),
        "and a tree known by the root alone may be one of theirs, so who holds it \
         isn't known"
    );
}

// A path not whole from the root would be opened from wherever the
// node was started, as this test's own folder is here.
#[test]
fn a_record_naming_its_tree_by_no_whole_path_names_nothing() {
    let machine = Machine::new();
    let (harness, _) = a_workers_harness(&machine);
    records(&harness, "s-here", Path::new("."), &["s-apart"]);
    let here = fs::canonicalize(".").expect("where the test runs");
    let met = ground(
        "skiff",
        &here,
        "tern",
        &found(&harness),
        Some(&machine.places),
    );
    assert_eq!(
        met.map(|footing| footing.ground),
        Ok(Ground::Plain(here)),
        "the folder the node runs in is no tree by it"
    );
}

// The node's own records are read as they were, and one there and
// unread is said as another account's is.
#[test]
fn a_record_of_the_nodes_own_unread_is_said_in_the_log_once() {
    let machine = Machine::new();
    fs::write(machine.trees.records.join("bad.json"), "no record").expect("written");
    let before = crate::lines::said().len();
    let met = [(); 2].map(|()| machine.ground(&machine.outside, "tern"));
    let plain = Ok(Ground::Plain(machine.outside.clone()));
    assert_eq!(
        met,
        [plain.clone(), plain],
        "a run in no work tree is judged as in none, both times"
    );
    let told = format!(
        "skiff's node can't read the record \"bad.json\" of a work tree under {}: holds no \
         record the node can read. Until it is read it names no tree and no session \
         holding one. {}",
        machine.trees.records.display(),
        MENDS
    );
    assert_eq!(
        said_since(before, "can't read the record"),
        [told],
        "the node's own record unread is said once, by its name"
    );
}

// The node's own records are its own account's word wherever they
// lie: read whatever the mode of their folder, however many sessions
// one names.
#[test]
fn the_nodes_own_records_are_read_whatever_their_folders_mode_and_however_many_they_name() {
    use std::os::unix::fs::PermissionsExt as _;
    let machine = Machine::new();
    let many = sessions(65);
    let many: Vec<&str> = many.iter().map(String::as_str).collect();
    machine.cut("many", &many);
    for session in &many {
        machine.works(session, SHARED);
    }
    let anyones = fs::Permissions::from_mode(0o777);
    fs::set_permissions(&machine.trees.records, anyones).expect("opened to anyone");
    assert_eq!(
        machine.ground(&machine.tree("many"), "tern"),
        Ok(Ground::Shared {
            folder: machine.tree("many"),
            quests: vec![SHARED.to_owned()],
        }),
        "a tree its 65 holders all work a shared hypha in is spared"
    );
}

// Pi's record of a session is another account's too, and is read no
// further than a record of a work tree is.
#[test]
fn pis_record_of_a_session_is_read_no_further_than_the_bound() {
    let machine = Machine::new();
    let (harness, apart) = a_workers_harness(&machine);
    works(&harness, "s-apart", OTHER);
    let record = harness.join("quest-workflow/sessions/s-apart.json");
    let says = fs::read_to_string(&record).expect("read");
    let padded = |bytes: usize| format!("{says}{}", " ".repeat(bytes - says.len()));
    fs::write(&record, padded(1 << 20)).expect("written");
    let trees = found(&harness);
    let read = judged(&machine, &trees, &apart);
    let quested = |why: &String| why.ends_with(", none of which is shared with tern");
    assert!(
        read.as_ref().is_err_and(quested),
        "one of the very bound is read, so its hypha refuses: {read:?}"
    );
    fs::write(&record, padded((1 << 20) + 1)).expect("written");
    let long = judged(&machine, &trees, &apart);
    let unquested = |why: &String| why.ends_with(", where pi keeps no hypha for s-apart");
    assert!(
        long.as_ref().is_err_and(unquested),
        "and one a byte past it names no hypha: {long:?}"
    );
}

// A record that says it holds more than the most is not read, so
// however many lie there cost none of what the records of a folder
// may hold together.
#[test]
fn records_that_say_they_are_long_count_nothing_toward_what_is_read_together() {
    let machine = Machine::new();
    let (harness, apart) = a_workers_harness(&machine);
    works(&harness, "s-apart", OTHER);
    for one in 0..17 {
        let long = harness.join(format!("work/cut/long-{one:02}.json"));
        let long = fs::File::create(long).expect("made");
        long.set_len((1 << 20) + 1)
            .expect("a byte past the most a record holds");
    }
    let before = crate::lines::said().len();
    let trees = found(&harness);
    let read = judged(&machine, &trees, &apart);
    let quested = |why: &String| why.ends_with(", none of which is shared with tern");
    assert!(
        read.as_ref().is_err_and(quested),
        "the record beside seventeen long ones is read, none having cost a read: {read:?}"
    );
    assert_eq!(
        said_since(before, "reads no record"),
        Vec::<String>::new(),
        "and the folder is said past no bound"
    );
}
