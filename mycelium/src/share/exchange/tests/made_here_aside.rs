//! A record a worker machine keeps with no ledger, of a quest the
//! machine that made it shares with it, as their link looks: it
//! waits and moves aside for the maker's copy, and the worker's
//! node shares it as no quest made there. And the record made
//! again where one moved aside, or a shared folder of a scratch
//! made again where one was renamed away: what is written in it is
//! said by each link whose watch held the one that went. Past
//! those, at the file's end: what the watcher a share's watch keeps
//! asks of the one under it for a path it is asked to watch again,
//! kept by a stand-in that holds a path by its name.

use std::sync::Mutex;

use notify::{Config, EventHandler, PathOp, RecursiveMode, Watcher, WatcherKind};

use super::*;
use crate::share::remade::Remade;

/// Links tern, which keeps a record of [`QUEST`] and no ledger of
/// it, to skiff, which made it and shares that quest with it, given
/// to `write` or to read; and holds tern's record to moving aside
/// for skiff's copy.
fn moves_aside_for_the_makers_copy(write: bool) {
    let (skiff, tern) = (Machine::new("skiff"), Machine::new("tern"));
    skiff.write("README.md", "# Skiff's\n");
    tern.write("README.md", "# Tern's own\n");
    let given = skiff.places.offer_to("tern", QUEST, &[]);
    given.expect("skiff shares it with tern");
    if write {
        let given = skiff.places.give_to_write("tern", QUEST);
        given.expect("and gives it to tern to write");
    }
    let mut near = skiff.exchange(&tern).for_worker();
    near.made = Made::ByThisEnd;
    let mut far = tern.exchange(&skiff);
    far.made = Made::ByTheOther;
    talk(&mut near, &mut far);
    talk(&mut near, &mut far);
    assert_eq!(
        (skiff.read("README.md"), tern.read("README.md")),
        (
            Some("# Skiff's\n".to_owned()),
            Some("# Skiff's\n".to_owned())
        ),
        "skiff's copy stands on both"
    );
    assert_eq!(
        kept_aside(&tern, "README.md"),
        "# Tern's own\n",
        "and tern's own is kept aside"
    );
    assert_eq!(
        crate::lines::said_holding("a hypha made here that nothing had shared"),
        Vec::<String>::new(),
        "tern's node shares it as no quest made there"
    );
}

// A walk at the link's first look would share such a record as the
// worker's own before the maker's word of what it shares was heard:
// the maker takes nothing of a quest it gave to read, and the worker
// would keep its own copy for good.
#[test]
fn a_record_with_no_ledger_of_a_quest_the_maker_gives_to_read_moves_aside_for_its_copy() {
    moves_aside_for_the_makers_copy(false);
}

#[test]
fn a_record_with_no_ledger_of_a_quest_the_maker_gives_to_write_moves_aside_for_its_copy() {
    moves_aside_for_the_makers_copy(true);
}

/// A quest tern shares whose record never moves, so tern's watchers
/// hear a mark made in it whatever they hear of [`QUEST`]'s.
const MARKED: &str = "QEST-20261217-MARKED";

/// Has `end`, a link of tern's, look once its watcher has heard a
/// mark made just now in [`MARKED`]'s record, and so all it was to
/// hear of what was made before the mark, and answers the files of
/// [`QUEST`] that look says tern holds. Nothing else is told to the
/// look: it walks what its watcher heard change. Where `written`
/// names a file made before the mark, the look waits for word of it
/// by name too, for as long as a watcher may take to tell one: a
/// mark made later under another watch was once heard first. A file
/// its watcher never tells is waited for that long and no longer,
/// and the look says what it then walks.
fn said_once_heard(
    tern: &Machine,
    end: &mut Exchange,
    mark: &str,
    written: Option<&Path>,
) -> BTreeSet<String> {
    put(&tern.places.quests, &format!("{MARKED}/{mark}"), "a mark\n");
    let mark = tern.places.quests.join(MARKED).join(mark);
    let mut named = vec![mark.as_path()];
    named.extend(written);
    let heard = end.watch.wait_for_each(&named, HEARD_WITHIN);
    let unheard = heard.err().unwrap_or_default();
    assert!(!unheard.contains(&mark), "the watcher hears the mark");
    let says = end.look().expect("tern looks");
    let of_quest = |say| match say {
        Say::Holds { quest, files } if quest == QUEST => files.into_keys().collect(),
        _ => Vec::new(),
    };
    says.into_iter().flat_map(of_quest).collect()
}

/// Kestrel, which shares [`QUEST`], linked to tern, which holds a
/// record of it that it doesn't share and shares [`MARKED`]: tern has
/// heard what kestrel shares and looked, its own record waiting where
/// it is, and nothing of kestrel's copy has come. Each record holds a
/// file under `attachments`, so that folder stands in the record that
/// goes and in the one made again. Answers the two machines, their
/// ends of the link, kestrel's first, and what kestrel has yet to say
/// to tern.
fn waiting_at_tern() -> (Machine, Machine, Exchange, Exchange, Vec<Say>) {
    let (kestrel, tern) = (Machine::new("kestrel"), Machine::new("tern"));
    kestrel.write("README.md", "# Kestrel's\n");
    kestrel.write("attachments/theirs.md", "kestrel's\n");
    tern.write("README.md", "# Tern's own\n");
    tern.write("attachments/own.md", "tern's own\n");
    share(&kestrel, QUEST);
    shared(&tern, MARKED, "# Marked\n");
    let (mut near, mut far) = (kestrel.exchange(&tern), tern.exchange(&kestrel));
    let says = near.look().expect("kestrel looks");
    let (shares, holds): (Vec<Say>, Vec<Say>) = says
        .into_iter()
        .partition(|say| matches!(say, Say::Shares { .. }));
    carry(shares, &mut near, &mut far);
    let looked = far.look().expect("tern looks, its record waiting");
    carry(looked, &mut far, &mut near);
    (kestrel, tern, near, far, holds)
}

// A link's end looks many times between hearing what the other end
// shares and taking the first file of its copy, so its watch holds
// the record that then moves aside. Seen on a rig of three machines:
// a session wrote notes into the record made again in its place, and
// the link that had moved the record never said them, for as long as
// its node ran.
#[test]
fn a_file_written_in_a_record_made_again_is_said_at_the_links_next_look() {
    let (_kestrel, tern, mut near, mut far, holds) = waiting_at_tern();
    carry(holds, &mut near, &mut far);
    talk(&mut near, &mut far);
    assert_eq!(
        (kept_aside(&tern, "README.md"), tern.read("README.md")),
        (
            "# Tern's own\n".to_owned(),
            Some("# Kestrel's\n".to_owned())
        ),
        "the control: tern's own record moved aside for kestrel's copy"
    );
    // The look that takes what the watcher heard of the move.
    said_once_heard(&tern, &mut far, "before.md", None);
    tern.write("attachments/notes.md", "a session's notes\n");
    let notes = tern.places.quests.join(QUEST).join("attachments/notes.md");
    let said = said_once_heard(&tern, &mut far, "after.md", Some(&notes));
    assert!(
        said.contains("record/attachments/notes.md"),
        "the link that moved the record says what is written in the one made again: {said:?}"
    );
}

// Each link of a machine keeps a watch of its own, and the record
// moves aside under them all: a link to a third machine watched the
// record that waited, and moved nothing itself.
#[test]
fn a_file_written_in_a_record_made_again_is_said_by_a_link_that_never_moved_it() {
    let (_kestrel, tern, mut near, mut far, holds) = waiting_at_tern();
    let osprey = Machine::new("osprey");
    let mut third = tern.exchange(&osprey);
    let looked = third.look();
    looked.expect("tern looks on its link to osprey, its record waiting");
    carry(holds, &mut near, &mut far);
    talk(&mut near, &mut far);
    assert_eq!(
        (kept_aside(&tern, "README.md"), tern.read("README.md")),
        (
            "# Tern's own\n".to_owned(),
            Some("# Kestrel's\n".to_owned())
        ),
        "the control: tern's own record moved aside for kestrel's copy"
    );
    said_once_heard(&tern, &mut third, "before.md", None);
    tern.write("attachments/notes.md", "a session's notes\n");
    let notes = tern.places.quests.join(QUEST).join("attachments/notes.md");
    let said = said_once_heard(&tern, &mut third, "after.md", Some(&notes));
    assert!(
        said.contains("record/attachments/notes.md"),
        "a link that watched the record moved says what is written in the one made again: \
         {said:?}"
    );
}

// Nothing of this is the move aside's own: a session that renames a
// shared folder of its scratch away and makes it again leaves the
// watch on the folder renamed, as the move aside left it on the
// record. A folder under it stands in the one that went and in the
// one made again, and is where the session then writes.
#[test]
fn a_file_written_in_a_scratch_folder_made_again_is_said_at_the_links_next_look() {
    let (tern, kestrel) = (Machine::new("tern"), Machine::new("kestrel"));
    tern.write("README.md", "# Tern's\n");
    put(
        &tern.places.scratch,
        &format!("{QUEST}/notes/kept/first.md"),
        "first\n",
    );
    let offered = tern.places.offer(QUEST, &["notes".to_owned()]);
    offered.expect("tern shares it with its notes");
    shared(&tern, MARKED, "# Marked\n");
    let (mut near, mut far) = (tern.exchange(&kestrel), kestrel.exchange(&tern));
    talk(&mut near, &mut far);
    let notes = tern.places.scratch.join(QUEST).join("notes");
    fs::rename(&notes, notes.with_file_name("notes-before")).expect("renamed away");
    fs::create_dir_all(notes.join("kept")).expect("made again");
    said_once_heard(&tern, &mut near, "before.md", None);
    put(
        &tern.places.scratch,
        &format!("{QUEST}/notes/kept/second.md"),
        "second\n",
    );
    let second = notes.join("kept/second.md");
    let said = said_once_heard(&tern, &mut near, "after.md", Some(&second));
    assert!(
        said.contains("scratch/notes/kept/second.md"),
        "the link says what is written in the folder made again: {said:?}"
    );
}

/// What a watcher that holds each path by its name was asked, oldest
/// first, and the paths it holds.
#[derive(Default)]
struct Told {
    asked: Vec<String>,
    held: BTreeSet<PathBuf>,
}

/// A watcher that holds a path by its name whatever folder stands
/// there, as Linux's does, and keeps what it is asked.
#[derive(Default)]
struct ByName(Arc<Mutex<Told>>);

impl ByName {
    /// Keeps that it was asked to `act` on `path`.
    fn asked(&self, act: &str, path: &Path) -> std::sync::MutexGuard<'_, Told> {
        let mut told = self.0.lock().expect("what it was told");
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        told.asked.push(format!("{act} {name}"));
        told
    }
}

impl Watcher for ByName {
    fn new<F: EventHandler>(_handler: F, _config: Config) -> notify::Result<Self> {
        Ok(Self::default())
    }

    fn watch(&mut self, path: &Path, _mode: RecursiveMode) -> notify::Result<()> {
        self.asked("watch", path).held.insert(path.to_owned());
        Ok(())
    }

    fn unwatch(&mut self, path: &Path) -> notify::Result<()> {
        if self.asked("unwatch", path).held.remove(path) {
            Ok(())
        } else {
            Err(notify::Error::watch_not_found())
        }
    }

    fn watched_paths(&self) -> notify::Result<Vec<(PathBuf, RecursiveMode)>> {
        let told = self.0.lock().expect("what it was told");
        let held = told.held.iter();
        Ok(held
            .map(|path| (path.clone(), RecursiveMode::Recursive))
            .collect())
    }

    fn kind() -> WatcherKind {
        WatcherKind::NullWatcher
    }
}

/// The watcher a share's watch keeps, over one that holds paths by
/// name, asked to watch the folder `notes` under tern's scratch:
/// answers it, that folder and what the one under it is told.
fn watching_notes(tern: &Machine) -> (Box<dyn Watcher + Send>, PathBuf, Arc<Mutex<Told>>) {
    let notes = tern.places.scratch.join("notes");
    fs::create_dir_all(&notes).expect("the folder made");
    let under = ByName::default();
    let told = Arc::clone(&under.0);
    let mut watcher = Remade::boxed(under);
    watch_again(watcher.as_mut(), &notes);
    (watcher, notes, told)
}

/// Asks `watcher` to watch `path`, in a batch as a share's watch asks.
fn watch_again(watcher: &mut (dyn Watcher + Send), path: &Path) {
    let asked = watcher.update_paths(vec![PathOp::watch_recursive(path)]);
    asked.expect("the path is watched");
}

/// What the watcher under was asked, oldest first.
fn asked_of(told: &Arc<Mutex<Told>>) -> Vec<String> {
    told.lock().expect("what it was told").asked.clone()
}

#[test]
fn a_path_where_another_folder_stands_is_given_back_before_it_is_watched_again() {
    let tern = Machine::new("tern");
    let (mut watcher, notes, told) = watching_notes(&tern);
    fs::rename(&notes, notes.with_file_name("notes-before")).expect("renamed away");
    fs::create_dir(&notes).expect("made again");
    watch_again(watcher.as_mut(), &notes);
    assert_eq!(
        asked_of(&told),
        ["watch notes", "unwatch notes", "watch notes"],
        "the path is given back, then watched"
    );
}

// Giving a path back costs macOS a start of its stream, so a folder
// that still stands is asked for and nothing more.
#[test]
fn a_path_whose_folder_still_stands_is_not_given_back() {
    let tern = Machine::new("tern");
    let (mut watcher, notes, told) = watching_notes(&tern);
    watch_again(watcher.as_mut(), &notes);
    assert_eq!(
        asked_of(&told),
        ["watch notes", "watch notes"],
        "the path is watched and nothing given back"
    );
}

// A watcher lets a folder removed go by itself: asked to give back
// a path it no longer holds it would refuse, and the batch that
// held the ask would stop there. The folder is renamed away here,
// so that the one made again is surely another, and the stand-in
// is made to let its path go as a watcher does of one removed.
#[test]
fn a_path_its_watcher_let_go_is_not_given_back() {
    let tern = Machine::new("tern");
    let (mut watcher, notes, told) = watching_notes(&tern);
    fs::rename(&notes, notes.with_file_name("notes-before")).expect("renamed away");
    told.lock().expect("what it was told").held.clear();
    fs::create_dir(&notes).expect("made again");
    watch_again(watcher.as_mut(), &notes);
    assert_eq!(
        asked_of(&told),
        ["watch notes", "watch notes"],
        "the path is watched and nothing given back"
    );
}
