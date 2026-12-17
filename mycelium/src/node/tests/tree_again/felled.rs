//! The trees a machine cut, taken down by the program it declares
//! once nothing there may begin in one again: a hold that ended as
//! asked, one that ended with nobody asking once its day laid aside
//! is over, and one whose session a carry landed elsewhere. A tree
//! stands while its hold lies there, while a line names it and
//! while a carry of its session is on its way; one the program
//! leaves stands, and the log says why once, and one it can't
//! judge now is asked for again later. The lines are laid as
//! JSON, as a node of any build keeps them, and the program is a
//! stand-in that says the fence it ran in and the name it was
//! given.

use super::super::comes_back::{goes, holds};
use super::super::told_lost::{ended_here, lane_on};
use super::*;
use crate::carry::ordered;

/// A second name a start here gives a tree it has cut.
const OTHER: &str = "sprout-1796900000001-0a1b2c3e";

/// What the stand-in does to take the tree it is named down.
const TAKES_DOWN: &str = "rm -rf -- \"$TREES/w-$1\"";

/// What the stand-in does where it refuses the tree it is named.
const REFUSES: &str = "echo 'it holds work its repository lacks' >&2\nexit 3";

/// What the stand-in does where it can't judge a tree the first
/// two times it is asked, and takes it down the third.
const JUDGES_LATER: &str = "asked=$(cat \"$TREES/asked\" 2>/dev/null || echo 0)\n\
                            echo $((asked + 1)) > \"$TREES/asked\"\n\
                            [ \"$asked\" -ge 2 ] || { echo 'the cut holds its lock' >&2\n\
                            exit 75\n}\n\
                            rm -rf -- \"$TREES/w-$1\"";

/// A time `minutes` ago, as a line says one.
fn ago(minutes: i64) -> String {
    (jiff::Timestamp::now() - jiff::SignedDuration::from_mins(minutes)).to_string()
}

/// Has `skiff` declare, beside its cut, that a program at `dir`'s
/// `fell` takes a tree down: a stand-in that says in `dir`'s
/// `felled` the fence it ran in and what it was given, and then
/// `does`, the trees it is named standing in the worker's home.
fn fells_trees(skiff: &Shared<Memory>, dir: &Path, does: &str) {
    cuts_trees(skiff, dir);
    let program = dir.join("fell");
    let text = format!(
        "#!/bin/sh\nTREES='{}'\n\
         printf '%s %s\\n' \"${{FENCED:-unfenced}}\" \"$*\" >> '{}'\n{does}\n",
        dir.join("worker").display(),
        dir.join("felled").display()
    );
    crate::stand_in::program(&program, &text);
    declares_fell(skiff, &json!(program));
}

/// Has `skiff` declare `fell` as what takes a tree down, beside
/// what it declares already; nothing, where `fell` is null.
fn declares_fell(skiff: &Shared<Memory>, fell: &Value) {
    let kept = fs::read(&skiff.declared).expect("what it declares");
    let mut said: Value = serde_json::from_slice(&kept).expect("JSON");
    let trees = said["trees"].as_object_mut().expect("it cuts trees");
    if fell.is_null() {
        trees.remove("fell");
    } else {
        trees.insert("fell".to_owned(), fell.clone());
    }
    fs::write(&skiff.declared, said.to_string()).expect("written");
}

/// Stands the tree `name` in `dir`'s worker's home, a file in it,
/// and answers its folder.
fn stands(dir: &Path, name: &str) -> PathBuf {
    let tree = dir.join("worker").join(format!("w-{name}"));
    fs::create_dir_all(tree.join("src").join(ZONE)).expect("the tree");
    fs::write(tree.join("src").join(ZONE).join("oar"), "an oar").expect("a file in it");
    tree
}

/// Lays the line skiff keeps in this boot of the hold `id`, begun
/// `minutes` ago, which held `session` in the tree `name` within
/// its agent fence, saying `more` besides.
fn kept_of(dir: &Path, id: &str, (session, name): (&str, &str), minutes: i64, more: &Value) {
    let folder = dir.join("comes-back");
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(&folder)
        .expect("the folder its lines are kept in");
    let boot = store::folders::boot_id().expect("this boot's id");
    let mut line = json!({"id": id, "boot": boot, "since": ago(minutes),
                          "folder": dir.join("worker"), "session": session,
                          "address": "ROWS01", "ran": "fence",
                          "tree": {"name": name, "zone": ZONE}});
    for (key, value) in more.as_object().into_iter().flatten() {
        line[key] = value.clone();
    }
    fs::write(folder.join(format!("{id}.json")), line.to_string()).expect("its line");
}

/// Whether skiff keeps the tree of the hold `id` in `dir` as due to
/// be taken down.
fn due(dir: &Path, id: &str) -> bool {
    dir.join("comes-back").join(format!("{id}.fell")).exists()
}

/// What the stand-in in `dir` said of each time it ran: the fence
/// it ran in and what it was given, a line a run.
fn felled(dir: &Path) -> String {
    fs::read_to_string(dir.join("felled")).unwrap_or_default()
}

/// Has what skiff keeps as due of the hold `id` in `dir` say it was
/// last asked for eleven minutes ago, once it says it was asked
/// for `times` times, its tasks given their turn meanwhile.
async fn asked_long_ago(dir: &Path, id: &str, times: u64) {
    let laid = dir.join("comes-back").join(format!("{id}.fell"));
    let asked = async {
        loop {
            let due = fs::read(&laid).ok();
            let due = due.and_then(|due| serde_json::from_slice::<Value>(&due).ok());
            if let Some(due) = due.filter(|due| due["again"]["waits"] == json!(times)) {
                break due;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    };
    let mut due = tokio::time::timeout(PATIENCE, asked)
        .await
        .unwrap_or_else(|_| panic!("{id} is due again, asked {times} times, within {PATIENCE:?}"));
    due["again"]["at"] = json!(ago(11));
    fs::write(&laid, due.to_string()).expect("asked eleven minutes ago");
}

/// What skiff's log says since it held `before` lines, once it
/// holds `words`, its tasks given their turn meanwhile.
async fn said_since(before: usize, words: &str) -> String {
    let said = async {
        loop {
            let said = crate::lines::said()[before..].join("\n");
            if said.contains(words) {
                break said;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    };
    tokio::time::timeout(PATIENCE, said)
        .await
        .unwrap_or_else(|_| panic!("the log says {words:?} within {PATIENCE:?}"))
}

// Thirty machines held 173 trees their nodes had cut, 340 GiB of
// them, and nothing took one down: the program a machine declares
// for it was read and run nowhere. A hold that ended as asked
// begins nothing again, so the look after the one that takes its
// line away has the tree taken down, by its name, within the
// launcher of the fence its session ran in. One whose hold lies
// here still, as a parked one does, may be woken in its tree, and
// stands.
#[tokio::test]
async fn a_hold_that_ended_as_asked_has_its_tree_taken_down_and_a_parked_ones_stands() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = booted_apart(dir.path());
    fells_trees(&skiff, dir.path(), TAKES_DOWN);
    let (ended, parked) = (stands(dir.path(), NAME), stands(dir.path(), OTHER));
    kept_of(dir.path(), "f1", ("s-rows", NAME), 30, &json!({}));
    kept_of(
        dir.path(),
        "f2",
        ("s-oars", OTHER),
        30,
        &json!({"parked": true}),
    );
    holds(dir.path(), "f2", &json!({"parked": true}));
    ended_here(dir.path(), "f1", 0, &json!({"signal": 15, "asked": true}));
    let before = crate::lines::said().len();

    looks_at_holds(&skiff);
    assert!(
        line(dir.path(), "f1").is_none() && ended.exists(),
        "the look that takes its line away fells nothing yet"
    );
    looks_at_holds(&skiff);
    let took = format!("the tree {NAME} cut for the hold f1 is taken down");
    let said = said_since(before, &took).await;
    looks_at_holds(&skiff);

    assert!(!ended.exists(), "its tree is gone: {said}");
    assert_eq!(
        felled(dir.path()),
        format!("fence {NAME}\n"),
        "by its name alone, once, within the launcher of the fence it ran in"
    );
    assert!(
        parked.exists() && line(dir.path(), "f2").is_some(),
        "and a parked hold's tree stands, its line kept: {said}"
    );
    assert_eq!(said.matches(&took).count(), 1, "said once: {said}");
}

// A carry that fails brings its session back to the machine it left,
// into the tree it ran in, so a tree whose session is on its way
// stands, though its hold ended and its line went as the carry was
// ordered. Once the session runs where it was carried, nothing here
// begins in the tree again, and it is taken down.
#[tokio::test]
async fn a_carried_sessions_tree_stands_until_its_carry_has_landed_elsewhere() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = booted_apart(dir.path());
    fells_trees(&skiff, dir.path(), TAKES_DOWN);
    let tree = stands(dir.path(), NAME);
    kept_of(dir.path(), "f1", ("s-rows", NAME), 30, &json!({}));
    let carry = json!({"at": ago(1), "by": "person", "session": "s-rows",
                       "address": "ROWS01", "quest": "QEST-20261115-HARBOR",
                       "from": "skiff", "to": "tern", "fence": "none"});
    ordered::keep(&skiff.carries, &carry).expect("its carry is kept");
    ended_here(dir.path(), "f1", 0, &json!({"code": 0}));
    let before = crate::lines::said().len();

    for _ in 0..3 {
        looks_at_holds(&skiff);
    }
    assert!(
        line(dir.path(), "f1").is_none(),
        "its line goes as its session is carried from here"
    );
    assert!(
        due(dir.path(), "f1") && tree.exists() && felled(dir.path()).is_empty(),
        "and its tree stands, due, while the carry is on its way"
    );

    lane_on(&skiff.store, ("s-rows", "ROWS01"), ("tern", "t9"), 0);
    skiff.read_sessions();
    looks_at_holds(&skiff);
    let took = format!("the tree {NAME} cut for the hold f1 is taken down");
    let said = said_since(before, &took).await;
    assert!(
        !tree.exists() && !due(dir.path(), "f1"),
        "landed on tern, its tree here is taken down: {said}"
    );
    assert_eq!(
        felled(dir.path()),
        format!("fence {NAME}\n"),
        "once, by its name"
    );
}

// The program refuses a tree a session holds and one that holds
// work its repository doesn't, which only it can see. A tree it
// leaves stands, the log says why in the program's own words, and
// the node asks no more of it: a tree refused at every look would
// fill the log and start a program a minute for good.
#[tokio::test]
async fn a_tree_its_program_refuses_stands_and_the_log_says_why_once() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = booted_apart(dir.path());
    fells_trees(&skiff, dir.path(), REFUSES);
    let tree = stands(dir.path(), NAME);
    kept_of(dir.path(), "f1", ("s-rows", NAME), 30, &json!({}));
    ended_here(dir.path(), "f1", 0, &json!({"signal": 15, "asked": true}));
    let before = crate::lines::said().len();

    looks_at_holds(&skiff);
    looks_at_holds(&skiff);
    let why = format!(
        "the tree {NAME} cut for the hold f1 is left standing and asked for no more: what \
         takes it down ended 3, saying: it holds work its repository lacks"
    );
    said_since(before, &why).await;
    for _ in 0..3 {
        looks_at_holds(&skiff);
    }

    let said = crate::lines::said()[before..].join("\n");
    assert!(tree.exists(), "the tree stands: {said}");
    assert_eq!(said.matches(&why).count(), 1, "said once: {said}");
    assert!(
        !due(dir.path(), "f1") && felled(dir.path()) == format!("fence {NAME}\n"),
        "and it is due no longer, so the program ran once: {said}"
    );
}

// A program that fails and says nothing gave no reason to repeat.
// So the log says it said not why, and ends on no open «saying:».
#[tokio::test]
async fn a_tree_its_program_leaves_without_a_word_is_said_to_be_left_not_why() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = booted_apart(dir.path());
    fells_trees(&skiff, dir.path(), "exit 3");
    let tree = stands(dir.path(), NAME);
    kept_of(dir.path(), "f1", ("s-rows", NAME), 30, &json!({}));
    ended_here(dir.path(), "f1", 0, &json!({"signal": 15, "asked": true}));
    let before = crate::lines::said().len();

    looks_at_holds(&skiff);
    looks_at_holds(&skiff);
    let why = format!(
        "the tree {NAME} cut for the hold f1 is left standing and asked for no more: what \
         takes it down ended 3, and said not why"
    );
    let said = said_since(before, &why).await;
    assert!(tree.exists(), "the tree stands: {said}");
    assert!(!said.contains("saying:"), "nothing is quoted of it: {said}");
}

// The program may be unable to judge a tree for a cause that
// passes, as while a cut holds its lock, and ends 75 then. Left for
// good at that, a tree would stand for as long as its machine. So
// it is laid due again, and asked for once ten minutes have gone,
// round after round, the log saying why the first time alone.
#[tokio::test]
async fn a_tree_its_program_cant_judge_now_is_asked_for_again_ten_minutes_on() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = booted_apart(dir.path());
    fells_trees(&skiff, dir.path(), JUDGES_LATER);
    let tree = stands(dir.path(), NAME);
    kept_of(dir.path(), "f1", ("s-rows", NAME), 30, &json!({}));
    ended_here(dir.path(), "f1", 0, &json!({"signal": 15, "asked": true}));
    let before = crate::lines::said().len();

    looks_at_holds(&skiff);
    looks_at_holds(&skiff);
    let later = format!(
        "the tree {NAME} cut for the hold f1 is left standing for now, and asked for again \
         no sooner than ten minutes on: what takes it down ended 75, saying: the cut holds \
         its lock"
    );
    said_since(before, &later).await;
    for _ in 0..3 {
        looks_at_holds(&skiff);
    }
    assert!(
        due(dir.path(), "f1") && tree.exists(),
        "the tree stands, due again"
    );
    assert_eq!(
        felled(dir.path()),
        format!("fence {NAME}\n"),
        "and isn't asked for again at the looks straight after"
    );

    asked_long_ago(dir.path(), "f1", 1).await;
    looks_at_holds(&skiff);
    asked_long_ago(dir.path(), "f1", 2).await;
    assert!(tree.exists(), "unjudged a second time, it stands still");
    looks_at_holds(&skiff);
    let took = format!("the tree {NAME} cut for the hold f1 is taken down");
    let said = said_since(before, &took).await;
    assert!(
        !tree.exists(),
        "asked a third time, it is taken down: {said}"
    );
    assert_eq!(
        felled(dir.path()),
        format!("fence {NAME}\nfence {NAME}\nfence {NAME}\n"),
        "at the third asking, ten minutes after each before it"
    );
    assert_eq!(
        said.matches("left standing for now").count(),
        1,
        "and why it was left is said once, not each round: {said}"
    );
}

// A hold that ended with nobody asking is laid aside for a day, in
// which a regrow begins its session again in the tree it ran in. So
// its tree stands for that day, and is taken down once what was
// laid aside is gone and nothing begins it again.
#[tokio::test]
async fn a_hold_that_ended_unasked_keeps_its_tree_for_the_day_it_may_be_regrown() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = booted_apart(dir.path());
    fells_trees(&skiff, dir.path(), TAKES_DOWN);
    let tree = stands(dir.path(), NAME);
    kept_of(dir.path(), "f1", ("s-rows", NAME), 30, &json!({}));
    ended_here(dir.path(), "f1", 3, &json!({"code": 1}));
    let before = crate::lines::said().len();

    for _ in 0..3 {
        looks_at_holds(&skiff);
    }
    let aside = dir.path().join("comes-back").join("f1.past");
    assert!(
        line(dir.path(), "f1").is_none() && aside.exists(),
        "outlived, its line is laid aside for a regrow"
    );
    assert!(
        due(dir.path(), "f1") && tree.exists() && felled(dir.path()).is_empty(),
        "and its tree stands, due, while a regrow may begin in it"
    );

    let laid = fs::read(&aside).expect("what was laid aside");
    let mut laid: Value = serde_json::from_slice(&laid).expect("a line");
    laid["ended"] = json!(ago(25 * 60));
    fs::write(&aside, laid.to_string()).expect("laid aside a day ago");
    looks_at_holds(&skiff);
    assert!(!aside.exists(), "a day on, what was laid aside is gone");
    looks_at_holds(&skiff);
    let took = format!("the tree {NAME} cut for the hold f1 is taken down");
    let said = said_since(before, &took).await;
    assert!(
        !tree.exists(),
        "and nothing begins in its tree again: {said}"
    );
}

// A session begun again stands in a newer hold in the tree it ran
// in, so two holds are cut the one tree. It stands while the line
// of either names it, and is taken down once, however many holds
// it was cut for.
#[tokio::test]
async fn a_tree_two_holds_were_cut_stands_while_a_line_names_it_and_is_taken_down_once() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = booted_apart(dir.path());
    fells_trees(&skiff, dir.path(), TAKES_DOWN);
    let tree = stands(dir.path(), NAME);
    kept_of(dir.path(), "f1", ("s-rows", NAME), 60, &json!({}));
    kept_of(dir.path(), "f2", ("s-rows", NAME), 30, &json!({}));
    holds(dir.path(), "f2", &json!({}));
    ended_here(dir.path(), "f1", 0, &json!({"signal": 15, "asked": true}));
    let before = crate::lines::said().len();

    for _ in 0..3 {
        looks_at_holds(&skiff);
    }
    assert!(
        due(dir.path(), "f1") && tree.exists() && felled(dir.path()).is_empty(),
        "the older hold's end takes down no tree the newer one's line names"
    );

    goes(dir.path(), "f2");
    ended_here(dir.path(), "f2", 0, &json!({"signal": 15, "asked": true}));
    looks_at_holds(&skiff);
    looks_at_holds(&skiff);
    let took = format!("the tree {NAME} cut for the hold");
    let said = said_since(before, &took).await;
    looks_at_holds(&skiff);

    assert!(!tree.exists(), "both ended, the tree is taken down: {said}");
    assert_eq!(
        felled(dir.path()),
        format!("fence {NAME}\n"),
        "once, though two holds were cut it"
    );
    assert!(
        !due(dir.path(), "f1") && !due(dir.path(), "f2"),
        "and neither hold's tree is due any longer: {said}"
    );
}

// A machine that declares no program has no tree taken down, as
// before one could be declared: its node lays nothing due, and
// takes away what was laid due while it declared one, running
// nothing.
#[tokio::test]
async fn a_machine_that_declares_no_program_lays_no_tree_due_and_runs_nothing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = booted_apart(dir.path());
    fells_trees(&skiff, dir.path(), TAKES_DOWN);
    let (first, second) = (stands(dir.path(), NAME), stands(dir.path(), OTHER));
    kept_of(dir.path(), "f1", ("s-rows", NAME), 30, &json!({}));
    kept_of(dir.path(), "f2", ("s-oars", OTHER), 30, &json!({}));
    holds(dir.path(), "f2", &json!({}));
    ended_here(dir.path(), "f1", 0, &json!({"signal": 15, "asked": true}));

    looks_at_holds(&skiff);
    assert!(
        due(dir.path(), "f1"),
        "declaring one, the tree of a hold that ended as asked is laid due"
    );

    declares_fell(&skiff, &Value::Null);
    goes(dir.path(), "f2");
    ended_here(dir.path(), "f2", 0, &json!({"signal": 15, "asked": true}));
    for _ in 0..3 {
        looks_at_holds(&skiff);
    }
    assert!(
        line(dir.path(), "f2").is_none() && !due(dir.path(), "f2"),
        "declaring none, a hold that ends has its line go and nothing laid due"
    );
    assert!(
        !due(dir.path(), "f1"),
        "what was laid due before is taken away"
    );
    assert!(
        first.exists() && second.exists() && felled(dir.path()).is_empty(),
        "and nothing was run: both trees stand"
    );
}

// What is laid due names a tree to a program run as the session's
// account, so it is believed only in the shape a node gives a
// tree's name: any other is handed to no program, and the log says
// the tree is left.
#[tokio::test]
async fn a_tree_named_as_no_node_names_one_is_handed_to_no_program() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = booted_apart(dir.path());
    fells_trees(&skiff, dir.path(), TAKES_DOWN);
    kept_of(dir.path(), "f1", ("s-rows", "../worker"), 30, &json!({}));
    ended_here(dir.path(), "f1", 0, &json!({"signal": 15, "asked": true}));
    let before = crate::lines::said().len();

    for _ in 0..3 {
        looks_at_holds(&skiff);
    }
    let said = crate::lines::said()[before..].join("\n");
    let left = "the tree ../worker cut for the hold f1 is left standing and asked for no \
                more: what was laid due of it could be written by another account than this \
                node's, or names a tree as no node here names one";
    assert_eq!(said.matches(left).count(), 1, "said once: {said}");
    assert!(
        !due(dir.path(), "f1") && felled(dir.path()).is_empty(),
        "it is due no longer, and the program was run for nothing: {said}"
    );
}

// A program named as no whole path is left out alone: a machine
// told one its node can't run cuts each start's tree as it did,
// and its start is answered that tree.
#[tokio::test]
async fn a_machine_whose_program_is_no_whole_path_cuts_a_starts_tree_all_the_same() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, _) = skiff_apart(dir.path(), false);
    declares_agent_fence(&skiff.declared, |_| {});
    let cut = cuts_trees(&skiff, dir.path());
    declares_fell(&skiff, &json!("bin/fell"));
    skiff.holds_kept = Some(dir.path().join("comes-back"));

    let started = match skiff.relayed("tern", carrying_a_zone()).await {
        Ok(Response::Started(started)) => started,
        other => panic!("a start carrying a zone starts: {other:?}"),
    };

    let given = fs::read_to_string(dir.path().join("given")).expect("the holder was given it");
    let given: Vec<String> = given.lines().map(str::to_owned).collect();
    let within = within(&given);
    assert!(
        within.contains(&cut.display().to_string()),
        "its start goes within the cut: {within:?}"
    );
    assert_eq!(
        started.tree.as_ref().map(|tree| tree.zone.as_path()),
        Some(Path::new(ZONE)),
        "and is answered the tree cut for its zone: {started:?}"
    );
}
