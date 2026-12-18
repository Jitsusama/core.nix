//! What moved of the quests one machine shares, kept in the order it
//! moved, so a link's look can tell that nothing it serves moved
//! since its last whole look and ask nothing of the disk.
//!
//! A link looks once a second at every quest it serves, and a whole
//! look asks each quest's gift, lock and ledger of the disk though
//! nothing moved: a link a second for every quest. So what can move
//! a link's quests is told here as it moves, and a look reads this
//! before it reads anything else
//! ([`super::exchange::Exchange::look`]).
//!
//! One watch a state folder tells: it hears each ledger and each
//! mark as any process writes it, this one among them, since a
//! share, a gift and a stop are made by the command itself, and the
//! end of a link another machine dialled runs apart from its node.
//! A ledger held back unwritten tells nothing until it is written,
//! so a look asks of those apart
//! ([`super::ledger::Ledgers::unwritten_here`]). A lock's file tells
//! nothing, being taken by every look. The journal a node keeps of
//! every ledger's lines names no quest by moving, so the quests
//! its lines added since name are told, and any quest where those
//! can't be read ([`Heard`]). What the watch hears outside
//! the ledgers, the marks and the files a look reads beside them is
//! passed over, a node keeping much else in its state, and a path
//! it can't place counts as anything having moved.
//!
//! A folder of ledgers or of marks made after the watch began,
//! or of one machine's gifts,
//! is heard made and watched from the next look that reads
//! this. What was written in it before then told nothing, so
//! that look is told nothing, and looks whole.
//!
//! No more than [`MOST`] are kept: a look that last read this
//! before the oldest kept is told nothing, and looks whole.
//!
//! Each thing told is told at once to every link that waits on
//! this ([`Moved::tells`]), so a link need not wait out its pace
//! to look at what wakes it ([`Moved::wakes_since`]). A mark of
//! who was given what names the machine given, so only the link
//! with that machine is woken for it.
//!
//! What the marks said as a look last asked the disk of them is
//! remembered with the table, and answered from while the table
//! can say that none of them moved ([`remembered`]), and so is
//! which ledgers the disk held as this process keeps them as read.

use std::collections::{BTreeMap, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, Weak};

use notify::{RecursiveMode, Watcher};
use tokio::sync::watch;

use super::ledger::since::{Heard, is_journal};
use super::renamed::marks::FOLDER as RENAMED;
use super::watch::alters;
use crate::watching::{self, Answer};

mod given_whole;
mod remembered;

pub(super) use given_whole::Whole;
use remembered::Writes;
pub(super) use remembered::{
    Held, Marks, Recalled, Writing, recalled, recalled_apart, writing, wrote,
};

/// The most things moved that are kept at once.
pub(super) const MOST: usize = 4096;

/// The folder of a state that holds its ledgers.
pub(super) const LEDGERS: &str = "shared";

/// The folders of a state that hold the marks a look reads: who was
/// given what, what a worker began, what two workers hold between
/// them, what a session asked, what its sessions were told, and
/// which hyphae were renamed.
const MARKS: [&str; 6] = [
    GIVEN,
    "begun",
    "siblings",
    "asking",
    "told-changed",
    RENAMED,
];

/// The folder among them that holds who was given what, a folder
/// a machine.
const GIVEN: &str = "given";

/// The files a look reads in a state beside those folders: which
/// machine made this one and what it was told of that, the workers
/// beside it that are kept no more, and who was given what as it
/// is written anew.
const FILES: [&str; 4] = ["made-by", "said-made-by", "siblings-unkept", "given.new"];

/// Whether the watch hears a folder made under one it watches
/// whole only from a moment after it is made: Linux's does, each
/// folder being watched by itself, where a Mac's hears all that
/// lies under a path.
const HEARD_BY_FOLDER: bool = cfg!(target_os = "linux");

/// One thing that moved.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum What {
    /// The ledger of the quest named, or a file kept beside it.
    Ledger(String),
    /// What the machine named was given, or the folder of it: any
    /// quest may have moved, as with any mark, and the link with
    /// that machine is the one to say it.
    Gift(String),
    /// Any other mark, or something that can't be placed: any
    /// quest may have moved.
    Anything,
}

/// What moved under one state folder, the newest last.
pub(super) struct Moved {
    /// What is kept of it, which the watch's handler tells too.
    told: Arc<Told>,
    /// The watch of the state's folders, where one could be made.
    watcher: Mutex<Option<Box<dyn Watcher + Send>>>,
    /// What the marks said as a look last asked the disk of them.
    marks: Mutex<Marks>,
    /// What this process writes of the state's gifts, counted.
    writes: Arc<Writes>,
}

/// What a table keeps, apart from its watch, which holds it too.
struct Told {
    /// The state folder, as this machine's places name it and as the
    /// disk does, either of which a watch may name it by.
    state: [PathBuf; 2],
    /// What moved, and where it stands.
    kept: Mutex<Kept>,
    /// How far into the node's journal the watch has heard.
    journal: Mutex<Heard>,
    /// Tells each link that waits on it that something moved
    /// ([`Moved::tells`]).
    woke: watch::Sender<()>,
}

#[derive(Default)]
struct Kept {
    /// How many things moved in all, which only rises.
    count: u64,
    /// The last of them, the newest last.
    moved: VecDeque<What>,
    /// Whether the watch hears every folder it was asked to.
    runs: bool,
    /// Whether a folder the watch should hear was made or went, so
    /// it is asked again before it is next trusted.
    again: Again,
    /// Whether the log was told the watch doesn't hear every folder,
    /// since it last did.
    deaf: bool,
    /// Whether a look is asking the watch again now: what a folder
    /// just made holds tells nothing until that ask has ended.
    asking: bool,
}

impl Kept {
    /// What moved since the count read `at`, the oldest first, and
    /// the count now, or none where the watch doesn't hear every
    /// folder or more moved since than is kept.
    fn since(&self, at: u64) -> Option<(Vec<What>, u64)> {
        let since = usize::try_from(self.count.checked_sub(at)?).ok()?;
        if !self.runs || since > self.moved.len() {
            return None;
        }
        let from = self.moved.len() - since;
        let moved = self.moved.iter().skip(from).cloned().collect();
        Some((moved, self.count))
    }
}

/// Whether a watch is to be asked again, and who was told so.
#[derive(Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord)]
enum Again {
    /// It hears the folders it was asked to.
    #[default]
    No,
    /// It is to be asked, and no link was woken to ask it.
    Owed,
    /// It is to be asked, and a link was woken to: no other is,
    /// since one look asks for every link of the state.
    Woken,
}

/// The table of each state folder a link of this process looks at.
static TABLES: Mutex<BTreeMap<PathBuf, Weak<Moved>>> = Mutex::new(BTreeMap::new());

fn tables() -> MutexGuard<'static, BTreeMap<PathBuf, Weak<Moved>>> {
    TABLES.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Whether a table made for a link watches its state folder: none
/// does in a test, whose looks are whole as they were before a look
/// could rest, unless the test makes one that does
/// ([`Moved::apart`]).
const fn watches() -> bool {
    !cfg!(test)
}

/// The quest a file among the ledgers is of: its name up to the
/// first dot.
fn quest_of(path: &Path) -> Option<String> {
    let name = path.file_name()?.to_str()?;
    let quest = name.split('.').next()?;
    (!quest.is_empty()).then(|| quest.to_owned())
}

impl Moved {
    /// The table of the state folder `state`, one for every link of
    /// this process that looks at it, watching it from its first.
    pub(super) fn of(state: &Path) -> Arc<Self> {
        let mut tables = tables();
        if let Some(table) = tables.get(state).and_then(Weak::upgrade) {
            return table;
        }
        let table = Arc::new(Self::new(state, watches()));
        tables.retain(|_, table| table.strong_count() > 0);
        tables.insert(state.to_owned(), Arc::downgrade(&table));
        table
    }

    /// A table of `state` of its own, which watches it.
    #[cfg(test)]
    pub(super) fn apart(state: &Path) -> Arc<Self> {
        Arc::new(Self::new(state, true))
    }

    /// A table of `state` of its own that watches nothing, read as
    /// one whose watch hears every folder: a test tells it by hand
    /// ([`Self::hear`]).
    #[cfg(test)]
    pub(super) fn by_hand(state: &Path) -> Arc<Self> {
        let table = Self::new(state, false);
        table.told.kept().runs = true;
        Arc::new(table)
    }

    /// A table of `state`, watching it where `watching` and a watcher
    /// can be made.
    fn new(state: &Path, watching: bool) -> Self {
        let named = state.canonicalize().unwrap_or_else(|_| state.to_owned());
        let told = Arc::new(Told {
            state: [state.to_owned(), named],
            kept: Mutex::new(Kept::default()),
            journal: Mutex::default(),
            woke: watch::channel(()).0,
        });
        let made = watching.then(|| watching::watcher(Hears(Arc::clone(&told))));
        let watcher = made.and_then(|made| {
            let unmade = |error: &notify::Error| {
                told.kept().deaf = true;
                unwatched(state, &error.to_string());
            };
            let watcher = made.inspect_err(unmade).ok()?;
            let watcher: Box<dyn Watcher + Send> = Box::new(watcher);
            Some(watcher)
        });
        let table = Self {
            told,
            watcher: Mutex::new(watcher),
            marks: Mutex::default(),
            writes: remembered::writes_of(state),
        };
        table.watch();
        table
    }

    /// Asks the watch for the state's folders that are there, and
    /// keeps whether it hears the state itself, with its ledgers'
    /// folder and every folder of marks that is there: a look rests
    /// on nothing less. The state is asked for first, so a folder
    /// not there as the others are looked for is heard made by the
    /// state's own watch, and the watch is asked again at the next
    /// look ([`Self::since`]): one told made while this asks is not
    /// forgotten here.
    fn watch(&self) {
        let mut watcher = self.watcher.lock().unwrap_or_else(PoisonError::into_inner);
        let Some(watcher) = watcher.as_mut() else {
            return;
        };
        let [_, state] = &self.told.state;
        let own = [(state.clone(), RecursiveMode::NonRecursive)];
        let (first, unstarted) = watching::answer_why(watcher.as_mut(), &[], &own);
        let mut new = Vec::new();
        let ledgers = state.join(LEDGERS);
        if ledgers.is_dir() {
            new.push((ledgers, RecursiveMode::NonRecursive));
        }
        let marks = MARKS.iter().map(|folder| state.join(folder));
        new.extend(
            marks
                .filter(|folder| folder.is_dir())
                .map(|folder| (folder, RecursiveMode::Recursive)),
        );
        let (answers, later) = watching::answer_why(watcher.as_mut(), &[], &new);
        let unstarted = unstarted.or(later);
        let mut answers = first.iter().chain(&answers);
        let heard = answers.all(|answer| *answer == Answer::Watched);
        let runs = heard && unstarted.is_none();
        let mut kept = self.told.kept();
        kept.runs = runs;
        let said = std::mem::replace(&mut kept.deaf, !runs);
        drop(kept);
        if !runs && !said {
            let refused = || "its watch took not every folder".to_owned();
            let why = unstarted.map_or_else(refused, |error| error.to_string());
            unwatched(state, &why);
        }
    }

    /// How many things moved in all, to be read before a look reads
    /// anything else, so what moves while it looks is told after it.
    pub(super) fn count(&self) -> u64 {
        self.told.kept().count
    }

    /// What moved since the count read `at`, the oldest first, and
    /// the count it then read, or none where that can't be told:
    /// the watch doesn't hear every folder, more moved since than
    /// is kept, or a folder the watch should hear was made or
    /// went. The watch is then asked again, and what such a
    /// folder held before that told nothing, so the look that
    /// asks is whole.
    pub(super) fn since(&self, at: u64) -> Option<(Vec<What>, u64)> {
        let mut kept = self.told.kept();
        if std::mem::take(&mut kept.again) != Again::No {
            kept.asking = true;
            drop(kept);
            self.watch();
            self.told.kept().asking = false;
            return None;
        }
        kept.since(at)
    }

    /// What moved since the count read `at`, as [`Self::since`]
    /// says it, for what is remembered of the marks: it asks
    /// nothing of the watch and takes from no look the word that
    /// the watch is to be asked again, and tells nothing until a
    /// look has asked it and the ask has ended.
    fn heard_since(&self, at: u64) -> Option<(Vec<What>, u64)> {
        let kept = self.told.kept();
        if kept.again != Again::No || kept.asking {
            return None;
        }
        kept.since(at)
    }

    /// What a link waits on to be told that something moved: it is
    /// told of what moves from this call on, so one that reads what
    /// moved before it ([`Self::wakes_since`]) and then waits misses
    /// nothing.
    pub(super) fn tells(&self) -> watch::Receiver<()> {
        self.told.woke.subscribe()
    }

    /// Whether anything moved since the count read `at` that `wakes`
    /// says calls for a look, and the count it then read. A folder
    /// the watch should hear that was made or went, and none has
    /// looked since, calls for one, since what such a folder holds
    /// told nothing: of the first link to ask and no other, or
    /// every link of a node looked whole at one moment. Its look
    /// asks the watch again for them all, and the rest look whole
    /// at their pace, as each does where more moved since than is
    /// kept, which calls for none. It asks nothing of the watch and
    /// takes that word from no look ([`Self::since`]), and judges
    /// by what was told though the watch hears not every folder.
    /// `wakes` is asked once the table is let go, since the asking
    /// may read the disk.
    pub(super) fn wakes_since(&self, at: u64, wakes: impl Fn(&What) -> bool) -> (bool, u64) {
        let mut kept = self.told.kept();
        let now = kept.count;
        let since = usize::try_from(now.saturating_sub(at)).unwrap_or(usize::MAX);
        if since == 0 {
            return (false, now);
        }
        let again = kept.again == Again::Owed;
        if again {
            kept.again = Again::Woken;
        }
        let from = kept.moved.len().saturating_sub(since);
        let moved: Vec<What> = kept.moved.iter().skip(from).cloned().collect();
        drop(kept);
        (again || moved.iter().any(wakes), now)
    }

    /// Tells the table that the file at `path` moved, as its watch
    /// does, for a test that waits on no watcher.
    #[cfg(test)]
    pub(super) fn hear(&self, path: &Path) {
        self.told.hear(path);
    }

    /// Waits up to `within` for more to have moved than the count
    /// read `at`, for a test that must see a watch hear.
    #[cfg(test)]
    pub(super) fn waits_past(&self, at: u64, within: std::time::Duration) -> bool {
        let until = std::time::Instant::now() + within;
        while self.count() <= at {
            if std::time::Instant::now() >= until {
                return false;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        true
    }
}

impl Told {
    fn kept(&self) -> MutexGuard<'_, Kept> {
        self.kept.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Keeps that `what` moved, letting the oldest go past the most,
    /// and tells each link that waits on it.
    fn tell(&self, what: What) {
        let mut kept = self.kept();
        kept.count += 1;
        if kept.moved.len() == MOST {
            kept.moved.pop_front();
        }
        kept.moved.push_back(what);
        drop(kept);
        self.woke.send_replace(());
    }

    /// Keeps what the file at `path` moving tells, if anything, and
    /// that the watch is to be asked again where a folder it should
    /// hear was made or went.
    fn hear(&self, path: &Path) {
        let Some((what, again)) = placed(&self.state, path) else {
            return;
        };
        if matches!(what, What::Ledger(_)) && is_journal(path) {
            let mut journal = self.journal.lock().unwrap_or_else(PoisonError::into_inner);
            let named = journal.named(path);
            drop(journal);
            match named {
                Some(quests) => quests
                    .into_iter()
                    .for_each(|quest| self.tell(What::Ledger(quest))),
                None => self.tell(What::Anything),
            }
            return;
        }
        // Kept before it is told, so a link the telling wakes finds
        // that the watch is to be asked again.
        if again {
            let mut kept = self.kept();
            kept.again = kept.again.max(Again::Owed);
        }
        self.tell(what);
    }
}

/// What the file at `path` moving tells of the state named by
/// either of `state`, and whether it is a folder the watch should
/// hear: none for a lock, which every look takes, and for what
/// holds neither a ledger nor a mark nor a file a look reads.
pub(super) fn placed(state: &[PathBuf; 2], path: &Path) -> Option<(What, bool)> {
    let under = state.iter().find_map(|state| path.strip_prefix(state).ok());
    let Some(under) = under.and_then(Path::to_str) else {
        return Some((What::Anything, false));
    };
    let names: Vec<&str> = under.split('/').filter(|name| !name.is_empty()).collect();
    if names.last().is_some_and(|name| is_lock(name)) {
        return None;
    }
    match names.as_slice() {
        [LEDGERS, file] => {
            let quest = quest_of(Path::new(file));
            Some((quest.map_or(What::Anything, What::Ledger), false))
        }
        [] => Some((What::Anything, true)),
        [folder] if *folder == LEDGERS || MARKS.contains(folder) => Some((What::Anything, true)),
        [file] if FILES.contains(file) => Some((What::Anything, false)),
        // A machine's own folder of them, made or gone: on Linux a
        // folder is heard from a moment after it is made, and marks
        // laid in one before then tell nothing.
        [GIVEN, machine] => Some((What::Gift((*machine).to_owned()), HEARD_BY_FOLDER)),
        [GIVEN, machine, ..] => Some((What::Gift((*machine).to_owned()), false)),
        [folder, ..] if MARKS.contains(folder) => Some((What::Anything, false)),
        _ => None,
    }
}

/// Tells the log, of the state folder `state`, that its watch
/// doesn't hear every folder a look rests on, as `why` says.
fn unwatched(state: &Path, why: &str) {
    said!(
        "the folders of {} that hold what this machine shares are unwatched, so every \
         look of every link is whole: {why}",
        state.display()
    );
}

/// Whether `name` is a lock's file.
fn is_lock(name: &str) -> bool {
    let kind = Path::new(name).extension();
    kind.is_some_and(|kind| kind == "lock")
}

/// What a state's watch tells its table.
struct Hears(Arc<Told>);

impl notify::EventHandler for Hears {
    fn handle_event(&mut self, event: notify::Result<notify::Event>) {
        match event {
            Ok(event) if event.need_rescan() => self.0.tell(What::Anything),
            // A file opened or read holds nothing new.
            Ok(event) if !alters(event.kind) => {}
            Ok(event) => {
                for path in &event.paths {
                    self.0.hear(path);
                }
            }
            Err(_) => self.0.tell(What::Anything),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::super::watch::HEARD_WITHIN;
    use super::*;

    /// A table that watches a state made empty under `dir`, and
    /// that state.
    fn watched(dir: &Path) -> (Arc<Moved>, PathBuf) {
        let state = dir.join("state");
        fs::create_dir(&state).expect("the state is made");
        (Moved::apart(&state), state)
    }

    // A machine's first share makes the folder of its ledgers under
    // a table that watches its state alone. What is written there
    // before the watch is asked for the folder tells no table, so
    // a look that then rested said a share up to a minute late.
    #[test]
    fn what_a_folder_held_before_its_watch_was_asked_makes_the_next_look_whole() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (table, state) = watched(dir.path());
        let ledgers = state.join(LEDGERS);
        fs::create_dir(&ledgers).expect("the folder of ledgers is made");
        let heard = table.waits_past(0, HEARD_WITHIN);
        assert!(heard, "the folder is heard made");
        let at = table.count();
        let unheard = ledgers.join("QEST-20261217-UNHEARD.json");
        fs::write(unheard, "{}").expect("a ledger is written");
        assert_eq!(
            table.since(at),
            None,
            "a ledger written before the watch was asked for its folder told nothing, \
             and the look was told that nothing moved"
        );
        let after = table.count();
        let trusted = table.since(after).is_some();
        assert!(trusted, "the watch asked, what moved can be told again");
        let later = ledgers.join("QEST-20261217-HEARD1.json");
        fs::write(later, "{}").expect("another ledger is written");
        let heard = table.waits_past(after, HEARD_WITHIN);
        assert!(heard, "and a ledger written after the ask is heard");
    }

    // A folder made while the watch is being asked is told as it is
    // made. An ask that then forgot it left the folder unwatched
    // for as long as the process ran.
    #[test]
    fn a_folder_told_while_the_watch_is_asked_is_asked_for_at_the_next_look() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (table, state) = watched(dir.path());
        // As the watch's handler tells it while an ask runs.
        table.hear(&state.join(LEDGERS));
        table.watch();
        let at = table.count();
        assert_eq!(
            table.since(at),
            None,
            "the ask forgot the folder told while it ran, so no later ask watches it"
        );
    }

    // Linux watches each folder by itself, from a moment after it
    // is made. A machine's first gift makes its folder of marks,
    // and the mark laid in it before then told nothing: a look
    // told only of the folder was told what moved, and trusted it.
    #[cfg(target_os = "linux")]
    #[test]
    fn a_machines_folder_of_gifts_made_makes_the_next_look_whole() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (table, state) = watched(dir.path());
        table.hear(&state.join(GIVEN).join("gull"));
        let at = table.count();
        assert_eq!(
            table.since(at),
            None,
            "a mark laid in the folder before it was watched told nothing, and the \
             look was told that nothing more moved"
        );
        let trusted = table.since(table.count()).is_some();
        assert!(trusted, "the watch asked, what moved can be told again");
    }
}
