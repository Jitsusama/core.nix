//! The tests of a run a machine beside asks naming a quest the machine that
//! made this one gave it no part in: let by its link's end on the word of
//! which machine made both machines, taken where the node reads its own
//! maker for itself, begun in a scratch kept for the asking machine alone,
//! for no quest, and counted and held as any run a machine beside asks.

use super::makers::{BESIDE, Keeps, a_machine};
use super::runs_beside::{
    GOES_ON, NOTHING, QUEST, a_machine_sharing, handed_on, heard, refused, taken,
};
use super::*;

/// A run of `script` on skiff as its link's end hands on one that
/// `machine`, a machine beside it, asked naming [`QUEST`], which the
/// machine that made skiff gave that machine no part in: marked as let on
/// the word of which machine made both machines, in the wire's own words,
/// as an end that knows that word says it.
fn let_alike(machine: &str, script: &str) -> Run {
    let asked = Run {
        folder: None,
        by: Some(By::Agent(crate::declared::Kind::Strict)),
        from: Some(machine.to_owned()),
        quest: Some(QUEST.to_owned()),
        ..run_of("skiff", script)
    };
    let mut said = serde_json::to_value(asked).expect("a run says itself");
    said["made_alike"] = json!(true);
    serde_json::from_value(said).expect("a run is heard")
}

/// The lines of skiff's record of runs that say a run began.
pub(super) fn begun(link: &Shared<Memory>) -> Vec<Value> {
    let kept = fs::read_to_string(&link.runs.journal).expect("the record of runs");
    let lines = kept
        .lines()
        .filter_map(|line| serde_json::from_str::<Value>(line).ok());
    lines.filter(|line| line["command"].is_array()).collect()
}

// KP0L6A, 7 December 2026 (f49f2f82), on the first run between two
// rooms: a seat's run on the room beside its own named its own quest,
// which the machine that made both gave that room no part in, so the
// far end refused it and no room ran anything for another. The far
// end now lets it on the word of which machine made both, and the
// node runs it for no quest: strictly fenced, begun in a scratch it
// keeps for the room that asked alone, never in the scratch of the
// quest named, which that room's word alone would else open.
#[tokio::test]
async fn a_worker_machine_runs_what_its_links_end_let_on_the_word_of_which_machine_made_both() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let link = a_machine_sharing(dir.path());
    let says = "echo ${FENCED:-unfenced}; pwd -P; echo \"$TMPDIR\"";
    let (on, said) = (link.run(let_alike(BESIDE, says)).await).expect("it is taken");
    assert_eq!(on, "skiff", "it runs on the machine it was asked of");
    let machines = dir.path().join("scratch").join(format!("beside.{BESIDE}"));
    let scratch = machines.join("tmp");
    let real = fs::canonicalize(&scratch).expect("the room's scratch was made");
    let (out, ended) = heard(said).await;
    assert_eq!(
        String::from_utf8_lossy(&out),
        format!("strict\n{}\n{}\n", real.display(), scratch.display()),
        "strictly fenced, begun in the scratch kept for the room that asked, which it is \
         told as its temporary folder"
    );
    assert_eq!(ended, Ran::Exited(0), "and it says how it ended");
    assert!(
        !dir.path().join("scratch").join(QUEST).exists(),
        "nothing is made in the scratch of the quest it names, which skiff shares"
    );
    // The record of runs names the machine, and the quest only as the word
    // its asker gave: it ran for none.
    let begun = begun(&link);
    assert_eq!(begun.len(), 1, "one line says it began: {begun:?}");
    assert_eq!(
        (&begun[0]["from"], &begun[0]["names"], &begun[0]["quest"]),
        (&json!(BESIDE), &json!(QUEST), &Value::Null),
        "naming the room beside, and its quest as named alone: {begun:?}"
    );
    // A second machine's begins in its own, apart from the first's.
    let (_, said) = (link.run(let_alike("osprey", "pwd -P")).await).expect("it is taken");
    let theirs = dir.path().join("scratch").join("beside.osprey").join("tmp");
    let theirs = fs::canonicalize(theirs).expect("the second room's scratch was made");
    assert_eq!(
        String::from_utf8_lossy(&heard(said).await.0),
        format!("{}\n", theirs.display()),
        "each room beside has a scratch of its own"
    );
}

// The mark is one word, and a link's end says it of no run it says an
// agents' machine was given a part in: a node from before the word reads a
// run marked both as one given, and begins it in the scratch of the quest
// named. So a node that knows the word takes one marked both as no
// end's, and runs nothing of it.
#[tokio::test]
async fn a_run_marked_both_as_given_and_as_made_alike_runs_nothing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let link = a_machine_sharing(dir.path());
    let mut both = serde_json::to_value(let_alike(BESIDE, SAYS_ITS_FENCE)).expect("it writes");
    both["proven"] = json!(true);
    let both: Run = serde_json::from_value(both).expect("a run is heard");
    let why = refused(&link, both).await;
    assert!(
        why.contains("came marked both") && why.contains("a link's end says of no one run"),
        "one marked both ways is no end's: {why}"
    );
    assert!(
        !dir.path().join("scratch").join(QUEST).exists()
            && !dir.path().join("scratch").join("beside.wren").exists(),
        "and it began nowhere: no scratch was made for it"
    );
}

// The word is this machine's own maker held against the asking
// machine's, so it is taken only where the node reads its maker for itself,
// on the reading it grants its maker's own run by: not on a record kept on
// the first word of an end that said it made this machine, which a machine
// beside says as readily as its maker, nor on one it can't read or doesn't
// keep.
#[tokio::test]
async fn a_run_let_as_made_alike_is_taken_only_where_the_node_reads_its_maker() {
    let first = tempfile::tempdir().expect("a temporary folder");
    let link = a_machine_sharing(first.path());
    fs::write(first.path().join("state").join("said-made-by"), "tern").expect("the mark");
    let why = refused(&link, let_alike(BESIDE, SAYS_ITS_FENCE)).await;
    assert!(
        why.contains(NOTHING)
            && why.contains("was kept on the first word of an end that said it did"),
        "a room whose maker is known only by an end's first word takes no such run: {why}"
    );
    let unread = tempfile::tempdir().expect("a temporary folder");
    let link = a_machine_sharing(unread.path());
    let record = unread.path().join("state").join("made-by");
    fs::remove_file(&record).expect("its record is taken away");
    fs::create_dir(&record).expect("and a folder stands in its place");
    let why = refused(&link, let_alike(BESIDE, SAYS_ITS_FENCE)).await;
    assert!(
        why.contains(NOTHING)
            && why.ends_with("its record of which machine made it couldn't be read"),
        "a room that can't read which machine made it takes none: {why}"
    );
    let other = tempfile::tempdir().expect("a temporary folder");
    let (mut link, _) = a_machine(other.path(), Keeps::None, false);
    link.scratch = Some(other.path().join("scratch"));
    let why = refused(&link, let_alike(BESIDE, SAYS_ITS_FENCE)).await;
    assert!(
        why.ends_with("runs nothing asked from another machine"),
        "a room that keeps no maker runs nothing so marked: {why}"
    );
    // And it is believed, as the first mark is, only of a link's end.
    let fenced = tempfile::tempdir().expect("a temporary folder");
    let mut link = a_machine_sharing(fenced.path());
    link.client = Some(50);
    link.client_started = Some(500);
    let why = refused(&link, let_alike(BESIDE, SAYS_ITS_FENCE)).await;
    assert!(
        why.contains(NOTHING) && why.contains("its asker isn't a link's end, since "),
        "a fenced process saying a link's end let its run runs nothing: {why}"
    );
    assert!(
        !fenced.path().join("scratch").join("beside.wren").exists(),
        "and no scratch is made for a room on such a word"
    );
}

// It is a machine beside's run all the same: counted with those its link's
// end let as given, four at once for one machine, and it runs where this
// machine puts it or nowhere.
#[tokio::test]
async fn a_run_let_as_made_alike_is_counted_and_held_as_a_machine_besides() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let link = a_machine_sharing(dir.path());
    let mut going = Vec::new();
    for _ in 0..4 {
        going.push(taken(&link, let_alike(BESIDE, GOES_ON)).await);
    }
    let fifth = refused(&link, let_alike(BESIDE, GOES_ON)).await;
    assert!(
        fifth.contains("4 runs for it go here already"),
        "a fifth for one room at once is refused: {fifth}"
    );
    drop(going);
    let named = Run {
        folder: Some(std::env::temp_dir()),
        ..let_alike(BESIDE, SAYS_ITS_FENCE)
    };
    let why = refused(&link, named).await;
    assert!(
        why.contains("names a folder to run in, which this machine alone chooses"),
        "one naming a folder runs nothing: {why}"
    );
    let unkept = tempfile::tempdir().expect("a temporary folder");
    let mut link = a_machine_sharing(unkept.path());
    link.scratch = None;
    let why = refused(&link, let_alike(BESIDE, SAYS_ITS_FENCE)).await;
    assert!(
        why.contains("begins nowhere") && why.contains("keeps no scratch for \"wren\""),
        "with no scratch to begin it in it runs nothing: {why}"
    );
}

// The eight an agents' machine runs at once for all the machines beside it
// are one eight, whichever word let each: a machine given a quest and a
// machine let on which machine made it fill it together, so the second word
// buys no machine a place the first wouldn't.
#[tokio::test]
async fn runs_let_as_made_alike_and_as_given_fill_the_same_eight() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let link = a_machine_sharing(dir.path());
    let mut going = Vec::new();
    for _ in 0..4 {
        going.push(taken(&link, let_alike(BESIDE, GOES_ON)).await);
        going.push(taken(&link, handed_on("osprey", GOES_ON)).await);
    }
    for ninth in [let_alike("kestrel", GOES_ON), handed_on("kestrel", GOES_ON)] {
        let why = refused(&link, ninth).await;
        assert!(
            why.contains("8 runs for rooms beside go here already"),
            "a ninth for a third room is refused, however it was let: {why}"
        );
    }
}

// The scratch kept for an agents' machine is that machine's to begin in
// only as a plain folder of that very name, as a quest's is for a run given
// it: through a link planted at its `tmp`, or where a session here holds
// the machine's folder as a work tree, it runs nothing, and is told of its
// machine's scratch, since it has no quest's.
#[tokio::test]
async fn a_run_let_as_made_alike_begins_only_in_its_machines_scratch_itself() {
    let planted = tempfile::tempdir().expect("a temporary folder");
    let link = a_machine_sharing(planted.path());
    let machines = planted.path().join("scratch").join("beside.wren");
    fs::create_dir_all(&machines).expect("the room's folder");
    std::os::unix::fs::symlink(planted.path(), machines.join("tmp")).expect("a planted link");
    let why = refused(&link, let_alike(BESIDE, SAYS_ITS_FENCE)).await;
    assert!(
        why.contains("begins nowhere") && why.contains("is no folder of its own"),
        "through a planted link it runs nothing: {why}"
    );
    let dir = tempfile::tempdir().expect("a temporary folder");
    let link = a_machine_sharing(dir.path());
    let places = link.shares.clone().expect("it shares");
    shares_quest(&places, QUEST, &["tern", BESIDE]);
    let tree = dir.path().join("scratch").join("beside.wren");
    let trees = &link.runs.trees;
    for made in [&tree, &trees.records, &trees.sessions] {
        fs::create_dir_all(made).expect("made");
    }
    fs::write(
        trees.records.join("scratch.json"),
        json!({"path": tree, "sessions": ["s-near"]}).to_string(),
    )
    .expect("the tree's record");
    fs::write(
        trees.sessions.join("s-near.json"),
        json!({"quest": QUEST}).to_string(),
    )
    .expect("its holder's quest");
    let why = refused(&link, let_alike(BESIDE, SAYS_ITS_FENCE)).await;
    assert!(
        why.contains("begins nowhere")
            && why.contains("isn't the scratch kept for that room itself"),
        "in a work tree it runs nothing, and is told of its room's scratch: {why}"
    );
    assert!(
        !why.contains("its quest"),
        "and of no quest's, which it runs for none of: {why}"
    );
}
