//! What a link's looks ask of the watcher of its shared quests,
//! counted by a stand-in watcher: once a look for every quest new to
//! it, and for a quest it said before, as its quest is looked at.
//! Past the counts, at the file's end: the ledgers a look's batch
//! asks for, kept at the batch, and the paths each ask names, kept
//! by a watcher wrapped round the counting one.

use std::sync::Mutex;
use std::sync::atomic::Ordering::SeqCst;

use notify::{Config, EventHandler, PathOp, RecursiveMode, UpdatePathsError, Watcher, WatcherKind};

use super::*;
use crate::watching::counting::Counting;

/// `count` quests shared on `machine`, each a README, and its end
/// of a talk with `other`, whose watch is the counting watcher
/// `counting`, or one wrapped round it.
pub(super) fn watched_counting(
    machine: &Machine,
    other: &Machine,
    count: usize,
    counting: impl Watcher + Send + 'static,
) -> (Vec<String>, Exchange) {
    let quests: Vec<String> = (0..count)
        .map(|n| format!("QEST-20261101-WATCH{n}"))
        .collect();
    for id in &quests {
        shared(machine, id, "# A Quest\n");
    }
    let mut near = machine.exchange(other);
    let records = machine.places.quests.clone();
    near.watch = Watch::counted(machine.places.scratch.clone(), records, counting);
    (quests, near)
}

/// The quests `says` holds a README of.
pub(super) fn readmes_said(says: &[Say]) -> BTreeSet<String> {
    let readme = |say: &Say| match say {
        Say::Holds { quest, files } if files.contains_key(README) => Some(quest.clone()),
        _ => None,
    };
    says.iter().filter_map(readme).collect()
}

/// Whether `says` holds the note `a.md` of quest `id`'s folder
/// of scratch `notes`.
fn note_said(says: &[Say], id: &str) -> bool {
    let noted = |say: &Say| match say {
        Say::Holds { quest, files } => {
            quest == id && files.keys().any(|key| key.ends_with("notes/a.md"))
        }
        _ => false,
    };
    says.iter().any(noted)
}

// macOS's watcher starts its stream again at each change of what
// it watches, and whoever asked waits on each start. A first
// look that asked it for one quest at a time started it once a
// quest: on 11 December 2026 a Mac's end of a link started it
// 753 times at one first look, which took twenty-two minutes.
// A look asks for every quest new to it together, a folder of
// scratch among them, and a look that finds none new, nothing
// unwatched and nothing heard asks nothing and walks nothing.
// The stand-in watcher tells of nothing, so a look that says a
// change walked what it is in. A quest the link has said before
// is no batch's: one whose record is watched no longer is
// walked as it is looked at.
#[test]
fn a_first_look_of_many_quests_asks_the_watcher_once_and_the_next_look_not_at_all() {
    let (skiff, tern) = (Machine::new("skiff"), Machine::new("tern"));
    let (counting, starts) = Counting::made();
    let (quests, mut near) = watched_counting(&skiff, &tern, 6, counting);
    let notes = skiff.places.scratch.join(&quests[0]).join("notes");
    fs::create_dir_all(&notes).expect("made");
    fs::write(notes.join("a.md"), "a note\n").expect("written");
    let offered = skiff.places.offer(&quests[0], &["notes".to_owned()]);
    offered.expect("its notes shared");
    let all: BTreeSet<String> = quests.iter().cloned().collect();
    let change = |id: &str| {
        let readme = skiff.places.quests.join(id).join("README.md");
        fs::write(readme, "# A Quest, Changed\n").expect("written");
    };

    let said = near.look().expect("skiff looks");
    assert_eq!(readmes_said(&said), all, "the control: each is walked");
    assert!(
        note_said(&said, &quests[0]),
        "and so is the folder watched with them: {said:?}"
    );
    assert_eq!(starts.load(SeqCst), 1, "asked once for all six");
    change(&quests[3]);
    fs::write(notes.join("a.md"), "a note, changed\n").expect("written");
    let said = near.look().expect("skiff looks again");
    assert!(
        readmes_said(&said).is_empty() && !note_said(&said, &quests[0]),
        "a look that finds nothing new, unwatched or heard walks nothing: {said:?}"
    );
    assert_eq!(starts.load(SeqCst), 1, "and asks nothing");

    let more = "QEST-20261101-WATCH9";
    shared(&skiff, more, "# One More\n");
    let said = near.look().expect("skiff looks a third time");
    assert_eq!(
        (readmes_said(&said), starts.load(SeqCst)),
        (BTreeSet::from([more.to_owned()]), 2),
        "a quest shared since is walked, and asked for alone"
    );
    near.watch.forget(&quests[1]);
    change(&quests[1]);
    let said = near.look().expect("skiff looks a fourth time");
    assert_eq!(
        readmes_said(&said),
        BTreeSet::from([quests[1].clone()]),
        "a quest said before, its record watched no longer, is walked as it is looked at"
    );
}

// A watcher whose stream doesn't start past a number of paths, as
// macOS's doesn't, leaves the watch deaf whether the paths came
// a quest at a time or together: every quest is still walked at
// that look, and a change after it is found at the fifteenth
// look since, as a deaf watch walks a quest. The watcher is
// asked twice at the first look, for its quests together and
// by the first quest walked deaf, where it was asked once a
// quest. A quest shared while it is deaf is walked and asks
// nothing, and the one quest that asks does so once in fifteen
// looks.
#[test]
fn a_first_look_past_what_the_watcher_holds_walks_every_quest_and_asks_twice() {
    let (skiff, tern) = (Machine::new("skiff"), Machine::new("tern"));
    let (counting, starts) = Counting::holding_at_most(3);
    let (quests, mut near) = watched_counting(&skiff, &tern, 5, counting);
    let all: BTreeSet<String> = quests.iter().cloned().collect();

    let said = near.look().expect("skiff looks");
    assert_eq!(
        readmes_said(&said),
        all,
        "each is walked though none is watched"
    );
    assert_eq!(starts.load(SeqCst), 2, "asked for together, and once deaf");
    let more = "QEST-20261101-WATCH9";
    shared(&skiff, more, "# One More\n");
    let last = skiff.places.quests.join(&quests[4]).join("README.md");
    fs::write(last, "# A Quest, Changed\n").expect("written");
    let mut found = BTreeSet::new();
    for _ in 2..=15 {
        found.extend(readmes_said(&near.look().expect("skiff looks on")));
    }
    assert_eq!(
        (found, starts.load(SeqCst)),
        (BTreeSet::from([more.to_owned()]), 2),
        "the quest shared since is walked, and no look's ask is made of a deaf watch"
    );
    let said = near.look().expect("skiff looks a sixteenth time");
    assert_eq!(
        (
            readmes_said(&said).contains(&quests[4]),
            starts.load(SeqCst)
        ),
        (true, 3),
        "at its fifteenth look since, a quest is walked again, its change found, and \
         the one quest that asks does so again"
    );
}

// A record the watcher refuses, as Linux's does out of watches,
// stops the look's one ask where it stands, and the rest go in a
// second: the quest refused is walked at each look for being
// unwatched, and the others wait on the watcher's word. It is
// asked for once a look as it was: by the look's ask at the
// first, not again as its quest is looked at then, and alone
// as its quest is looked at from the next on.
#[test]
fn a_record_the_watcher_refuses_costs_the_look_one_ask_more_and_is_walked_each_look() {
    let (skiff, tern) = (Machine::new("skiff"), Machine::new("tern"));
    let refused = skiff.places.quests.join("QEST-20261101-WATCH2");
    let (counting, starts) = Counting::refusing(refused);
    let asks = counting.asks();
    let (quests, mut near) = watched_counting(&skiff, &tern, 5, counting);
    let all: BTreeSet<String> = quests.iter().cloned().collect();

    let said = near.look().expect("skiff looks");
    assert_eq!(readmes_said(&said), all, "the control: each is walked");
    assert_eq!(
        (starts.load(SeqCst), asks.load(SeqCst)),
        (2, 2),
        "two before the one refused, two after, and the one refused not asked for alone"
    );
    for id in [&quests[2], &quests[3]] {
        let readme = skiff.places.quests.join(id).join("README.md");
        fs::write(readme, "# A Quest, Changed\n").expect("written");
    }
    let said = near.look().expect("skiff looks again");
    assert_eq!(
        (readmes_said(&said), starts.load(SeqCst)),
        (BTreeSet::from([quests[2].clone()]), 2),
        "the one refused is walked unwatched; the one watched waits to be heard"
    );
    assert_eq!(
        asks.load(SeqCst),
        3,
        "and the one refused is asked for once more, as its quest is looked at"
    );
}

// A folder the watcher refuses, of a quest whose record it
// takes, is asked for once a look as it was: by the look's ask
// at the first, which puts records before folders and so ends
// at it with every record taken, and alone as its quest is
// looked at from the next on. It is walked at each look for
// being unwatched.
#[test]
fn a_folder_the_watcher_refuses_is_asked_for_once_a_look_and_walked_each_look() {
    let (skiff, tern) = (Machine::new("skiff"), Machine::new("tern"));
    let notes = skiff.places.scratch.join("QEST-20261101-WATCH0/notes");
    let (counting, starts) = Counting::refusing(notes.clone());
    let asks = counting.asks();
    let (quests, mut near) = watched_counting(&skiff, &tern, 3, counting);
    fs::create_dir_all(&notes).expect("made");
    fs::write(notes.join("a.md"), "a note\n").expect("written");
    let offered = skiff.places.offer(&quests[0], &["notes".to_owned()]);
    offered.expect("its notes shared");

    let said = near.look().expect("skiff looks");
    assert!(
        note_said(&said, &quests[0]),
        "the control: the folder refused is walked: {said:?}"
    );
    assert_eq!(
        (starts.load(SeqCst), asks.load(SeqCst)),
        (1, 1),
        "the look's one ask takes the records and ends at the folder, which is \
         not asked for again as its quest is looked at"
    );
    fs::write(notes.join("a.md"), "a note, changed\n").expect("written");
    let said = near.look().expect("skiff looks again");
    assert!(
        note_said(&said, &quests[0]),
        "it is walked again, unwatched as it is: {said:?}"
    );
    assert_eq!(
        (starts.load(SeqCst), asks.load(SeqCst)),
        (1, 2),
        "and asked for once more, alone, as its quest is looked at"
    );
}

// A quest stays new to a link until a look that stands has said
// it, so while looks fail a quest whose record the watcher
// refuses is put to each look's batch. The folders an earlier
// batch had watched are left be by the next: the record alone
// is asked for again, once a look.
#[test]
fn a_look_that_fails_asks_again_only_for_what_no_batch_before_it_had_watched() {
    let (skiff, tern) = (Machine::new("skiff"), Machine::new("tern"));
    let refused = skiff.places.quests.join("QEST-20261101-WATCH2");
    let (counting, _) = Counting::refusing(refused);
    let asks = counting.asks();
    let (quests, mut near) = watched_counting(&skiff, &tern, 3, counting);
    let scratch = skiff.places.scratch.join(&quests[2]);
    let notes = scratch.join("notes");
    fs::create_dir_all(&notes).expect("made");
    put(&scratch, "logs/first.txt", "first\n");
    let named = ["logs".to_owned(), "notes".to_owned()];
    let offered = skiff.places.offer(&quests[2], &named);
    offered.expect("its folders shared");
    fs::remove_dir(&notes).expect("removed");
    fs::write(&notes, "no folder\n").expect("written");

    assert!(
        near.look().is_err(),
        "the control: a look that can't walk a folder fails"
    );
    assert_eq!(
        asks.load(SeqCst),
        2,
        "the records, ending at the one refused, and then the folders"
    );
    assert!(near.look().is_err(), "and so does the look after it");
    assert_eq!(
        asks.load(SeqCst),
        3,
        "which asks for the record refused and no folder: each is watched"
    );
    fs::remove_file(&notes).expect("removed");
    put(&scratch, "notes/a.md", "a note\n");
    let said = near.look().expect("skiff looks, the folder a folder again");
    assert!(
        note_said(&said, &quests[2]),
        "a look that stands walks the quest whole: {said:?}"
    );
    assert_eq!(asks.load(SeqCst), 4, "at one ask more, for its record");
}

// A quest shared only for the one under it is withheld from an
// end the quests above are withheld from: a look passes it over
// and puts nothing of it to the watcher, at its first look or
// after. Once those above are withheld no longer, the ones
// passed over until then are asked for together, as quests new
// to the look are.
#[test]
fn quests_withheld_are_put_to_no_watcher_and_asked_for_together_once_they_are_not() {
    let (skiff, tern) = (Machine::new("skiff"), Machine::new("tern"));
    let tops = ["QEST-20261007-WCJQSG", "QEST-20261008-TOPTWO"];
    let under = ["QEST-20261115-5XF89V", "QEST-20261116-UNDER2"];
    under_top(&skiff, tops[0], under[0]);
    under_top(&skiff, tops[1], under[1]);
    let (counting, starts) = Counting::made();
    let mut near = skiff.exchange(&tern);
    let records = skiff.places.quests.clone();
    near.watch = Watch::counted(skiff.places.scratch.clone(), records, counting);
    near.withhold_above(true);
    let watched = |near: &mut Exchange, ids: [&str; 2]| {
        ids.map(|id| near.watch.record_heard_at(id).is_some())
    };

    near.look().expect("skiff looks");
    assert_eq!(
        starts.load(SeqCst),
        1,
        "the two under them are asked for together"
    );
    assert_eq!(
        (watched(&mut near, under), watched(&mut near, tops)),
        ([true, true], [false, false]),
        "each quest under one is watched, the control, and neither withheld is"
    );
    near.look().expect("skiff looks again");
    assert_eq!(
        (starts.load(SeqCst), watched(&mut near, tops)),
        (1, [false, false]),
        "nor at a look after, which asks nothing"
    );
    near.withhold_above(false);
    near.look().expect("skiff looks, withholding none");
    assert_eq!(
        (starts.load(SeqCst), watched(&mut near, tops)),
        (2, [true, true]),
        "those passed over until now are asked for together"
    );
}

/// The paths of each ask to watch, oldest first.
type Paths = Arc<Mutex<Vec<Vec<PathBuf>>>>;

/// The counting watcher, keeping the paths of each ask to watch it
/// is put, alone or in a batch, whatever comes of the ask: a batch of
/// unwatches alone is none, as the counting watcher counts.
struct Asked {
    counting: Counting,
    paths: Paths,
}

impl Asked {
    /// `counting` wrapped, and the paths it will have been asked for.
    fn of(counting: Counting) -> (Self, Paths) {
        let paths = Paths::default();
        let asked = Self {
            counting,
            paths: Arc::clone(&paths),
        };
        (asked, paths)
    }

    fn keep(&self, paths: Vec<PathBuf>) {
        self.paths.lock().expect("the paths kept").push(paths);
    }
}

impl Watcher for Asked {
    fn new<F: EventHandler>(handler: F, config: Config) -> notify::Result<Self> {
        Ok(Self::of(Counting::new(handler, config)?).0)
    }

    fn watch(&mut self, path: &Path, mode: RecursiveMode) -> notify::Result<()> {
        self.keep(vec![path.to_owned()]);
        self.counting.watch(path, mode)
    }

    fn unwatch(&mut self, path: &Path) -> notify::Result<()> {
        self.counting.unwatch(path)
    }

    fn update_paths(&mut self, ops: Vec<PathOp>) -> Result<(), UpdatePathsError> {
        let watch = |op: &PathOp| match op {
            PathOp::Watch(path, _) => Some(path.clone()),
            PathOp::Unwatch(_) => None,
        };
        let paths: Vec<PathBuf> = ops.iter().filter_map(watch).collect();
        if !paths.is_empty() {
            self.keep(paths);
        }
        self.counting.update_paths(ops)
    }

    fn watched_paths(&self) -> notify::Result<Vec<(PathBuf, RecursiveMode)>> {
        self.counting.watched_paths()
    }

    fn kind() -> WatcherKind {
        Counting::kind()
    }
}

/// What `paths` holds from its `from`th ask on.
fn asked_from(paths: &Paths, from: usize) -> Vec<Vec<PathBuf>> {
    paths.lock().expect("the paths kept")[from..].to_vec()
}

/// The quests whose ledgers a batch asked for on this thread since
/// last asked, in order of their ids.
fn batch_looked() -> Vec<String> {
    let mut looked = batch_looked_here();
    looked.sort();
    looked
}

/// Why `near`'s look failed, where it did.
fn failed(near: &mut Exchange) -> Option<String> {
    near.look().err().map(|error| error.to_string())
}

// A quest passed over while those above it are withheld is kept
// as passed over by a look that stands, and the batch of each
// look after asks for no ledger of it: asked for there at each
// look, it would cost a read a quest a look for nothing put to
// the watcher. The first look's batch asks for it, not yet
// knowing it withheld, and so does the batch of the look at
// which it is withheld no longer.
#[test]
fn a_quest_passed_over_is_asked_of_no_ledger_by_the_batch_of_a_look_after() {
    let (skiff, tern) = (Machine::new("skiff"), Machine::new("tern"));
    let (top, under) = ("QEST-20261007-WCJQSG", "QEST-20261115-5XF89V");
    under_top(&skiff, top, under);
    let mut near = skiff.exchange(&tern);
    let records = skiff.places.quests.clone();
    near.watch = Watch::counted(skiff.places.scratch.clone(), records, Counting::made().0);
    near.withhold_above(true);
    let none: [&str; 0] = [];
    drop(batch_looked_here());

    near.look().expect("skiff looks");
    assert_eq!(
        batch_looked(),
        [top, under],
        "the control: the first look's batch asks for each, none passed over yet"
    );
    for look in ["again", "a third time"] {
        near.look().expect("skiff looks once more");
        assert_eq!(
            batch_looked(),
            none,
            "looking {look}, the batch asks for neither: one is said, one passed over"
        );
    }
    near.withhold_above(false);
    near.look().expect("skiff looks, withholding none");
    assert_eq!(
        batch_looked(),
        [top],
        "the control: passed over no longer, it is asked for, to be put to the watcher"
    );
}

// `a_look_that_fails_asks_again_only_for_what_no_batch_before_it_had_watched`,
// by the paths of each ask. The first look puts the records and
// the folders to the watcher together, which ends at the record
// it refuses, and asks again for the folders alone. A look after
// a look that failed asks for that record and for no folder,
// since each folder the first look's asks watched is left be.
// The watcher here tells of nothing, so the folder made anew for
// the look that stands is asked for by that look neither: its
// one ask, for the record alone, is this stand-in's.
#[test]
fn a_look_after_one_that_failed_asks_for_the_record_refused_and_for_no_folder() {
    let (skiff, tern) = (Machine::new("skiff"), Machine::new("tern"));
    let refused = skiff.places.quests.join("QEST-20261101-WATCH2");
    let (asked, paths) = Asked::of(Counting::refusing(refused.clone()).0);
    let (quests, mut near) = watched_counting(&skiff, &tern, 3, asked);
    let scratch = skiff.places.scratch.join(&quests[2]);
    let notes = scratch.join("notes");
    fs::create_dir_all(&notes).expect("made");
    put(&scratch, "logs/first.txt", "first\n");
    let named = ["logs".to_owned(), "notes".to_owned()];
    let offered = skiff.places.offer(&quests[2], &named);
    offered.expect("its folders shared");
    fs::remove_dir(&notes).expect("removed");
    fs::write(&notes, "no folder\n").expect("written");

    let first = failed(&mut near);
    assert!(
        first
            .as_deref()
            .is_some_and(|why| why.contains("Not a directory")),
        "the control: a look fails at the folder that is a file: {first:?}"
    );
    let records: Vec<PathBuf> = quests
        .iter()
        .map(|id| skiff.places.quests.join(id))
        .collect();
    let folders = vec![scratch.join("logs"), scratch.join("notes")];
    let together: Vec<PathBuf> = records.iter().chain(&folders).cloned().collect();
    assert_eq!(
        asked_from(&paths, 0),
        [together, folders],
        "two asks: records and folders together, ended at the record refused, then the folders"
    );
    assert_eq!(failed(&mut near), first, "and so does the look after it");
    assert_eq!(
        asked_from(&paths, 2),
        [vec![refused.clone()]],
        "which asks for the record refused and for no folder"
    );
    fs::remove_file(&notes).expect("removed");
    put(&scratch, "notes/a.md", "a note\n");
    near.look().expect("skiff looks, the folder a folder again");
    assert_eq!(
        asked_from(&paths, 3),
        [vec![refused]],
        "and a look that stands asks once more, for that record"
    );
}

// The case above of a first look of many quests ends at a quest
// said before whose record is watched no longer, and counts no
// ask there. It is no batch's: it is asked for once, as its
// quest is looked at, by its record and the folder of its
// scratch together, and the look says it anew.
#[test]
fn a_quest_said_before_and_watched_no_longer_is_asked_for_once_as_it_is_looked_at() {
    let (skiff, tern) = (Machine::new("skiff"), Machine::new("tern"));
    let (asked, paths) = Asked::of(Counting::made().0);
    let (quests, mut near) = watched_counting(&skiff, &tern, 3, asked);
    let records: Vec<PathBuf> = quests
        .iter()
        .map(|id| skiff.places.quests.join(id))
        .collect();
    let notes = skiff.places.scratch.join(&quests[1]).join("notes");
    fs::create_dir_all(&notes).expect("made");
    let offered = skiff.places.offer(&quests[1], &["notes".to_owned()]);
    offered.expect("its notes shared");
    let mut first = records.clone();
    first.push(notes.clone());
    drop(batch_looked_here());

    near.look().expect("skiff looks");
    assert_eq!(
        (asked_from(&paths, 0), batch_looked()),
        (vec![first], quests.clone()),
        "the control: one ask, for the three records and the folder, each quest the batch's"
    );
    near.watch.forget(&quests[1]);
    let readme = records[1].join("README.md");
    fs::write(readme, "# A Quest, Changed\n").expect("written");
    let said = near.look().expect("skiff looks again");
    assert_eq!(
        (asked_from(&paths, 1), batch_looked()),
        (vec![vec![records[1].clone(), notes]], Vec::new()),
        "one ask more, for its record and its folder together, and the batch's none"
    );
    assert_eq!(
        readmes_said(&said),
        BTreeSet::from([quests[1].clone()]),
        "and it is walked and said anew"
    );
}
