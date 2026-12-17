//! How an armed node fills a machine as its link is let in, in
//! cases: what root's third file must say of the program, which
//! let-in of a machine's link counts and of which machines, that
//! the program is run with the machine's name alone, one machine at
//! a time and none again inside two minutes, and what its end, or
//! no link at all after a start, keeps as a line.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use jiff::Timestamp;
use serde_json::json;
use tokio::time::Instant;

use super::acts::{may, osprey, skiff_beside_osprey, skiff_that_made_osprey};
use super::armed::{folder, lay, me, mode};
use super::empties::{kept_lines, looks, only_kept_line};
use crate::node::Shared;
use crate::node::stops_starts::empties::Hands;
use crate::node::stops_starts::fills::{FILLED_AGAIN_AFTER, Filling, filling_as, linked_since};
use crate::store::Store as _;
use crate::store::memory::Memory;

/// The file under `dir` that would say how a node fills, in a
/// folder held as root's would be.
fn fills_at(dir: &Path) -> PathBuf {
    folder(dir).with_file_name("fills")
}

/// A program under `dir` that keeps what it was asked in `filled`,
/// a word a line, and ends as `ends` says.
pub(super) fn program(dir: &Path, ends: &str) -> PathBuf {
    let program = dir.join("fills-a-machine");
    crate::stand_in::program(
        &program,
        &format!(
            "#!/bin/sh\nprintf '%s\\n' \"$@\" >> '{asked}'\n{ends}\n",
            asked = dir.join("filled").display()
        ),
    );
    program
}

/// What the program under `dir` was asked, a word a line, none where
/// it wasn't run.
pub(super) fn filled_with(dir: &Path) -> Option<Vec<String>> {
    let asked = fs::read_to_string(dir.join("filled")).ok()?;
    Some(asked.lines().map(str::to_owned).collect())
}

/// How many files `folder` holds.
fn files_in(folder: &Path) -> usize {
    fs::read_dir(folder).expect("the folder reads").count()
}

/// What a node keeps of its acts whose last look was the one to
/// act and named `names` to fill.
fn naming(names: &[&str]) -> Hands {
    let hands = Hands::default();
    let names = names.iter().map(|&one| one.to_owned()).collect();
    hands.filling.named(Some(names));
    hands
}

/// One reading by `skiff` of the let-ins due a filling as of `now`,
/// and the filling of each as root's file says `with`, its lines
/// kept in `folder`: by hand, since no case runs the look's loop.
/// Answers whether any was due.
pub(super) async fn fills(
    skiff: &Shared<Memory>,
    hands: &Hands,
    with: Filling,
    (folder, now): (&Path, Instant),
) -> bool {
    let Some((turn, due)) = skiff.due_to_fill(&hands.filling, now) else {
        return false;
    };
    let held = (hands.stopping.clone(), turn);
    skiff.fills_each(with, due, held, folder).await;
    true
}

/// What the program was asked where it ran `times` for osprey: the
/// machine's name once for each, none where it never ran.
pub(super) fn osprey_times(times: usize) -> Option<Vec<String>> {
    (times > 0).then(|| vec!["osprey".to_owned(); times])
}

// Root's third file names the program that fills as its second names
// the one that empties: the word and then a whole path, a line each,
// taken only as root's own. No file, and the node fills nothing.
#[test]
fn roots_file_names_the_program_that_fills_or_is_not_taken() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let file = fills_at(dir.path());
    assert_eq!(filling_as(&file, me()), Filling::Off, "no file");
    lay(&file, "fills\n/run/fills-a-machine\n");
    let program = PathBuf::from("/run/fills-a-machine");
    assert_eq!(filling_as(&file, me()), Filling::On(program.clone()));
    lay(&file, "fills\n/run/fills-a-machine");
    assert_eq!(
        filling_as(&file, me()),
        Filling::On(program),
        "its last line not ended"
    );
    for said in [
        "",
        "fills\n",
        "fills\n/run/fills-a-machine\nmore\n",
        "empties\n/run/fills-a-machine\n",
        "fills\nfills-a-machine\n",
    ] {
        lay(&file, said);
        assert!(
            matches!(filling_as(&file, me()), Filling::Untaken(_)),
            "the file {said:?} isn't taken"
        );
    }
    lay(&file, "fills\n/run/fills-a-machine\n");
    mode(&file, 0o664);
    assert!(
        matches!(filling_as(&file, me()), Filling::Untaken(_)),
        "a file its group may write isn't taken"
    );
    assert!(
        matches!(filling_as(&file, me() + 1), Filling::Untaken(_)),
        "nor one another user owns"
    );
}

// A machine the node started has come up once the node's own store
// says a link with that name was let in at its start or after, by a
// key or a dial that proved the name: no link, one let in before
// the start, another machine's, and one let in on its hello's word
// alone are each none.
#[test]
fn a_link_counts_only_let_in_since_the_start_and_held_to_its_name() {
    let store = Memory::default();
    assert!(!linked_since(&store, "osprey", 5_000), "never linked");
    store.mark_admitted("osprey", 4_999).expect("a link let in");
    assert!(
        !linked_since(&store, "osprey", 5_000),
        "let in before its start"
    );
    store.mark_admitted("osprey", 5_000).expect("a link let in");
    assert!(linked_since(&store, "osprey", 5_000), "let in as it began");
    assert!(
        !linked_since(&store, "kestrel", 5_000),
        "another machine's link says nothing of this one"
    );
    (store.mark_let_in_by_word("osprey", 5_000)).expect("its mark");
    assert!(
        !linked_since(&store, "osprey", 5_000),
        "let in on its hello's word alone"
    );
    store.mark_admitted("osprey", 6_000).expect("a link let in");
    assert!(
        linked_since(&store, "osprey", 5_000),
        "a later link, held to its name"
    );
}

// A machine the node started is filled once its link is let in
// again: the program root's file names is run with the machine's
// name and no word more, and its end is a line of the day's file.
// It is filled as any machine whose link is let in is, so the wait
// a start begins runs no program itself, or a machine started
// would be filled twice.
#[tokio::test]
async fn a_machine_it_started_is_filled_once_its_link_is_let_in() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = skiff_beside_osprey(dir.path(), &osprey(Some(0), 0, 0), "exit 0");
    let folder = looks(dir.path());
    let hands = naming(&["osprey"]);
    let since = Timestamp::now().as_millisecond();
    (skiff.store.mark_admitted("osprey", since)).expect("a link let in");
    let with = || Filling::On(program(dir.path(), "exit 0"));
    skiff
        .fills_by(with(), ("osprey", since), folder.clone())
        .await;
    assert_eq!(
        filled_with(dir.path()),
        None,
        "the wait for its link runs no program"
    );
    assert_eq!(files_in(&folder), 0, "nor keeps a line of a link that came");
    let now = Instant::now();
    assert!(
        fills(&skiff, &hands, with(), (&folder, now)).await,
        "its link's let-in is due a filling"
    );
    assert_eq!(
        filled_with(dir.path()),
        osprey_times(1),
        "the program is run once, with the machine's name alone"
    );
    let line = only_kept_line(&folder);
    assert_eq!(line["machine"], json!("skiff"));
    assert_eq!(line["word"], json!("armed"));
    assert_eq!(line["fill"], json!("osprey"));
    assert_eq!(line["ended"], json!("filled"));
}

// A program that ends otherwise leaves the machine unfilled: the
// line keeps the code it ended at and its last words, and nothing
// runs it again for that let-in.
#[tokio::test]
async fn a_program_that_ends_otherwise_leaves_it_unfilled_with_its_last_words() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = skiff_beside_osprey(dir.path(), &osprey(Some(0), 0, 0), "exit 0");
    let folder = looks(dir.path());
    let hands = naming(&["osprey"]);
    let let_in = Timestamp::now().as_millisecond();
    (skiff.store.mark_admitted("osprey", let_in)).expect("a link let in");
    let with = || Filling::On(program(dir.path(), "echo 'no key' >&2\nexit 3"));
    fills(&skiff, &hands, with(), (&folder, Instant::now())).await;
    assert_eq!(filled_with(dir.path()), osprey_times(1), "run once");
    let line = only_kept_line(&folder);
    assert_eq!(line["fill"], json!("osprey"));
    assert_eq!(
        line["ended"],
        json!({"unfilled": {"code": 3, "said": "no key"}})
    );
    let later = Instant::now() + FILLED_AGAIN_AFTER;
    assert!(
        !fills(&skiff, &hands, with(), (&folder, later)).await,
        "the same let-in is due no filling more"
    );
}

// A machine is filled at each let-in of its link, whoever started
// it: one root's file names that this node asked nothing of is
// filled as its link is let in, once for that let-in, and again as
// its link is let in anew.
#[tokio::test]
async fn a_machine_is_filled_at_each_let_in_of_its_link_whoever_started_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = skiff_beside_osprey(dir.path(), &osprey(Some(0), 0, 0), "exit 0");
    let folder = looks(dir.path());
    let hands = naming(&["osprey"]);
    let with = || Filling::On(program(dir.path(), "exit 0"));
    assert!(
        !fills(&skiff, &hands, with(), (&folder, Instant::now())).await,
        "no link let in"
    );
    let let_in = Timestamp::now().as_millisecond();
    (skiff.store.mark_admitted("osprey", let_in)).expect("a link let in");
    assert!(
        fills(&skiff, &hands, with(), (&folder, Instant::now())).await,
        "its link let in, which no start of this node's went before"
    );
    assert_eq!(filled_with(dir.path()), osprey_times(1));
    assert_eq!(only_kept_line(&folder)["ended"], json!("filled"));
    let later = Instant::now() + FILLED_AGAIN_AFTER;
    assert!(
        !fills(&skiff, &hands, with(), (&folder, later)).await,
        "one let-in is filled once"
    );
    (skiff.store.mark_admitted("osprey", let_in + 1)).expect("a link let in");
    assert!(
        fills(&skiff, &hands, with(), (&folder, later)).await,
        "its link let in anew"
    );
    assert_eq!(filled_with(dir.path()), osprey_times(2));
    assert_eq!(kept_lines(&folder).len(), 2, "a line a filling");
}

// Only a let-in that proved the machine's name in this run of the
// node fills: one from before the node began says nothing of a
// boot since, and one on its hello's word alone could be any end's.
#[tokio::test]
async fn only_a_let_in_of_this_run_that_proved_the_name_fills() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = skiff_beside_osprey(dir.path(), &osprey(Some(0), 0, 0), "exit 0");
    let folder = looks(dir.path());
    let hands = naming(&["osprey"]);
    let with = || Filling::On(program(dir.path(), "exit 0"));
    let began = skiff.run.began;
    (skiff.store.mark_admitted("osprey", began - 1)).expect("a link let in");
    assert!(
        !fills(&skiff, &hands, with(), (&folder, Instant::now())).await,
        "let in before this node began"
    );
    (skiff.store.mark_let_in_by_word("osprey", began + 1)).expect("its mark");
    (skiff.store.mark_admitted("osprey", began + 1)).expect("a link let in");
    assert!(
        !fills(&skiff, &hands, with(), (&folder, Instant::now())).await,
        "let in on its hello's word alone"
    );
    assert_eq!(filled_with(dir.path()), None, "no program is run");
    (skiff.store.mark_admitted("osprey", began + 2)).expect("a link let in");
    assert!(
        fills(&skiff, &hands, with(), (&folder, Instant::now())).await,
        "a later link, held to its name"
    );
    assert_eq!(filled_with(dir.path()), osprey_times(1));
}

// The machines a look names to fill are those root's arming file
// names and the makes this node's own book holds, its own machine
// never: a let-in of any other machine runs nothing.
#[tokio::test]
async fn only_a_machine_roots_file_names_or_the_book_holds_is_filled() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = skiff_that_made_osprey(dir.path(), &osprey(Some(0), 0, 0), "exit 0");
    let folder = looks(dir.path());
    let names = skiff.to_fill(&may(&["tern", "skiff"]), &[]).await;
    assert_eq!(
        names,
        ["osprey", "tern"],
        "a make of its book and one root's file names, and not its own"
    );
    let hands = Hands::default();
    hands.filling.named(Some(names));
    let let_in = Timestamp::now().as_millisecond();
    for machine in ["kestrel", "osprey"] {
        (skiff.store.mark_admitted(machine, let_in)).expect("a link let in");
    }
    let with = Filling::On(program(dir.path(), "exit 0"));
    fills(&skiff, &hands, with, (&folder, Instant::now())).await;
    assert_eq!(
        filled_with(dir.path()),
        osprey_times(1),
        "kestrel, which neither names, is filled by nothing"
    );
}

// One machine is filled at a time for the whole node: while a turn
// is out no other begins, the machines due are filled in the order
// their links were let in, and a machine let in anew while it waits
// is filled once, for its newest let-in.
#[tokio::test]
async fn one_machine_is_filled_at_a_time_and_a_waiting_one_for_its_newest_let_in() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = skiff_beside_osprey(dir.path(), &osprey(Some(0), 0, 0), "exit 0");
    let folder = looks(dir.path());
    let hands = naming(&["osprey", "tern"]);
    let let_in = Timestamp::now().as_millisecond();
    (skiff.store.mark_admitted("tern", let_in)).expect("a link let in");
    (skiff.store.mark_admitted("osprey", let_in + 1)).expect("a link let in");
    let now = Instant::now();
    let (turn, due) = (skiff.due_to_fill(&hands.filling, now)).expect("two machines are due");
    assert_eq!(due, ["tern", "osprey"], "the first let in first");
    assert!(
        skiff.due_to_fill(&hands.filling, now).is_none(),
        "no second turn begins while one is out"
    );
    (skiff.store.mark_admitted("osprey", let_in + 5)).expect("a link let in");
    let with = || Filling::On(program(dir.path(), "exit 0"));
    let held = (hands.stopping.clone(), turn);
    skiff.fills_each(with(), due, held, &folder).await;
    assert_eq!(
        filled_with(dir.path()),
        Some(vec!["tern".to_owned(), "osprey".to_owned()]),
        "each once, one after the other"
    );
    let later = Instant::now() + FILLED_AGAIN_AFTER;
    assert!(
        !fills(&skiff, &hands, with(), (&folder, later)).await,
        "osprey was filled for its newest let-in, and no older one waits"
    );
}

// No machine is filled again inside two minutes of its last
// filling's end, however that ended, so a link that comes and goes
// runs the program no oftener: a let-in inside them waits, and is
// filled once they are past.
#[tokio::test]
async fn a_machine_is_filled_again_no_sooner_than_two_minutes_after_its_last_filling() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = skiff_beside_osprey(dir.path(), &osprey(Some(0), 0, 0), "exit 0");
    let folder = looks(dir.path());
    let hands = naming(&["osprey"]);
    let let_in = Timestamp::now().as_millisecond();
    (skiff.store.mark_admitted("osprey", let_in)).expect("a link let in");
    let with = || Filling::On(program(dir.path(), "exit 3"));
    assert!(
        fills(&skiff, &hands, with(), (&folder, Instant::now())).await,
        "its first let-in is filled at once"
    );
    let ended = Instant::now();
    (skiff.store.mark_admitted("osprey", let_in + 1)).expect("a link let in");
    let inside = ended + FILLED_AGAIN_AFTER - Duration::from_secs(1);
    for now in [ended, inside] {
        assert!(
            !fills(&skiff, &hands, with(), (&folder, now)).await,
            "let in again inside two minutes of a filling that ended badly"
        );
    }
    assert_eq!(filled_with(dir.path()), osprey_times(1), "run once so far");
    let past = ended + FILLED_AGAIN_AFTER;
    assert!(
        fills(&skiff, &hands, with(), (&folder, past)).await,
        "the let-in that waited is filled once they are past"
    );
    assert_eq!(filled_with(dir.path()), osprey_times(2));
}

// A machine whose stop this node is asking is filled by nothing:
// the let-in is passed over, whatever the stop comes to, and the
// machine is filled at its link's next.
#[tokio::test]
async fn a_machine_whose_stop_is_asked_is_filled_by_nothing_at_that_let_in() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = skiff_beside_osprey(dir.path(), &osprey(Some(0), 0, 0), "exit 0");
    let folder = looks(dir.path());
    let hands = naming(&["osprey"]);
    let let_in = Timestamp::now().as_millisecond();
    (skiff.store.mark_admitted("osprey", let_in)).expect("a link let in");
    assert!(hands.stopping.begin("osprey", Instant::now()), "its stop");
    let with = || Filling::On(program(dir.path(), "exit 0"));
    fills(&skiff, &hands, with(), (&folder, Instant::now())).await;
    hands.stopping.end("osprey", Instant::now());
    assert!(
        !fills(&skiff, &hands, with(), (&folder, Instant::now())).await,
        "the let-in is passed over once its stop has ended too"
    );
    assert_eq!(filled_with(dir.path()), None, "no program is run");
    assert_eq!(files_in(&folder), 0, "and no line is kept");
    (skiff.store.mark_admitted("osprey", let_in + 1)).expect("a link let in");
    assert!(
        fills(&skiff, &hands, with(), (&folder, Instant::now())).await,
        "its link let in anew, no stop of it asked"
    );
    assert_eq!(filled_with(dir.path()), osprey_times(1));
}

// Only the node whose look is the one to act fills: one that stands
// back names no machine to fill, so a let-in it sees runs nothing
// and waits for the look at which it acts.
#[tokio::test]
async fn a_node_that_is_not_the_one_to_act_fills_nothing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = skiff_beside_osprey(dir.path(), &osprey(Some(0), 0, 0), "exit 0");
    let folder = looks(dir.path());
    let hands = Hands::default();
    let let_in = Timestamp::now().as_millisecond();
    (skiff.store.mark_admitted("osprey", let_in)).expect("a link let in");
    let with = || Filling::On(program(dir.path(), "exit 0"));
    assert!(
        !fills(&skiff, &hands, with(), (&folder, Instant::now())).await,
        "no look of its own has acted"
    );
    assert_eq!(filled_with(dir.path()), None, "no program is run");
    hands.filling.named(Some(vec!["osprey".to_owned()]));
    assert!(
        fills(&skiff, &hands, with(), (&folder, Instant::now())).await,
        "its look acts, and the let-in it saw standing back is due"
    );
    assert_eq!(filled_with(dir.path()), osprey_times(1));
    hands.filling.named(None);
    (skiff.store.mark_admitted("osprey", let_in + 1)).expect("a link let in");
    let later = Instant::now() + FILLED_AGAIN_AFTER;
    assert!(
        !fills(&skiff, &hands, with(), (&folder, later)).await,
        "it stands back again"
    );
}

// Where root laid no file, or one that isn't taken, a let-in fills
// nothing and keeps no line, and is passed over: a file laid later
// fills from each machine's next let-in. A file not taken is said
// once for as long as its reason stands.
#[tokio::test]
async fn a_let_in_with_no_file_taken_is_passed_over_and_the_file_said_once() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = skiff_beside_osprey(dir.path(), &osprey(Some(0), 0, 0), "exit 0");
    let folder = looks(dir.path());
    let hands = naming(&["osprey"]);
    let let_in = Timestamp::now().as_millisecond();
    (skiff.store.mark_admitted("osprey", let_in)).expect("a link let in");
    fills(&skiff, &hands, Filling::Off, (&folder, Instant::now())).await;
    let with = || Filling::On(program(dir.path(), "exit 0"));
    assert!(
        !fills(&skiff, &hands, with(), (&folder, Instant::now())).await,
        "a let-in from while no file stood is passed over"
    );
    assert_eq!(files_in(&folder), 0, "no line is kept");
    let why = || Some("another user than root owns it".to_owned());
    let said = hands
        .filling
        .untaken(why())
        .expect("a file not taken is said");
    assert!(said.contains("another user than root owns it"), "{said}");
    assert_eq!(hands.filling.untaken(why()), None, "once");
    assert_eq!(
        hands.filling.untaken(None),
        None,
        "a file taken says nothing"
    );
    assert!(hands.filling.untaken(why()).is_some(), "and anew after it");
    (skiff.store.mark_admitted("osprey", let_in + 1)).expect("a link let in");
    assert!(
        fills(&skiff, &hands, with(), (&folder, Instant::now())).await,
        "its next let-in, the file taken"
    );
    assert_eq!(filled_with(dir.path()), osprey_times(1));
}

// A machine whose link is never let in after its start is filled by
// nothing: the node waits ten minutes and no longer, runs no
// program, and keeps that as a line.
#[tokio::test(start_paused = true)]
async fn a_machine_that_never_links_is_left_unfilled_ten_minutes_on() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = skiff_beside_osprey(dir.path(), &osprey(Some(0), 0, 0), "exit 0");
    let folder = looks(dir.path());
    let since = Timestamp::now().as_millisecond();
    (skiff.store.mark_admitted("osprey", since - 1)).expect("a link let in");
    let with = Filling::On(program(dir.path(), "exit 0"));
    skiff
        .fills_by(with, ("osprey", since), folder.clone())
        .await;
    assert_eq!(filled_with(dir.path()), None, "no program is run");
    let line = only_kept_line(&folder);
    assert_eq!(line["fill"], json!("osprey"));
    assert_eq!(line["ended"], json!("unlinked"));
}

// Where root laid no file, or one that isn't taken, a machine the
// node started is filled by nothing and no line is kept of it.
#[tokio::test]
async fn no_file_or_one_not_taken_fills_nothing_and_keeps_no_line() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = skiff_beside_osprey(dir.path(), &osprey(Some(0), 0, 0), "exit 0");
    let folder = looks(dir.path());
    let since = Timestamp::now().as_millisecond();
    (skiff.store.mark_admitted("osprey", since)).expect("a link let in");
    let off = Filling::Off;
    skiff.fills_by(off, ("osprey", since), folder.clone()).await;
    let untaken = Filling::Untaken("another user owns it".to_owned());
    skiff
        .fills_by(untaken, ("osprey", since), folder.clone())
        .await;
    assert_eq!(files_in(&folder), 0, "no line is kept");
}
