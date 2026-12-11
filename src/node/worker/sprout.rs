//! A lane a worker's session sprouts below the hold it runs in: asked on
//! the worker socket by its words, started as any strict lane on this
//! machine, or at a room's fence level where this machine is a room
//! ([`beside::fenced_as`]), counted toward the cell that asked, and ended once
//! the hold above it is gone. Which hold that is, the node keeps in its
//! book of starts and, for as long as the sprout is held, in a file of
//! its own beside that book ([`kept_by`]), so the book letting its line
//! go never parts a sprout from its family. One that names a room
//! beside this one ([`beside::begins`]) is asked of that room instead, in a
//! tree it cuts for the zone named, and is no sprout of a hold here.
//!
//! Who asks is never what the ask says. The kernel names the asking
//! process, the node's own record of the holds names the one it runs
//! below, and the node's own listing names the one session in that hold.
//! The ask carries its words and, at most, a folder within that
//! hold's tree, the word that asks for no repository ([`asks_none`]),
//! or a room beside and a zone; a name for its start; and
//! what a person's sprout may say too: the model its session runs on,
//! where the machine's choice is only the default, what the machine it
//! begins on must be, and the cell its work comes from. None of those
//! chooses who asked, its fence or the cell it counts toward, so a
//! session can't ask for a looser lane than its own, a setting, a
//! folder it may only read, or a start counted toward another cell.

mod asked;
mod below;
mod beside;

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use super::super::{Shared, Vouched};
use super::own;
use crate::forage;
use crate::hold::is_an_id;
use crate::placement::{DeclaredFence, FenceFrom, Need, Work};
use crate::record::{Session, State};
use crate::store::Store;
use crate::wire::{By, Maker, Response, Start, Started};
pub(super) use asked::{Lane, Sprouting, Told, told};
use asked::{command, first_words, stood};
pub(super) use beside::{Asks, EndStarted, Ended, ended, lacking, said_looser};
use beside::{Begins, begins, fenced_as};

/// The most bytes of words a sprout takes: a page of what to do, not a
/// file sent as one.
const WORDS_MOST: usize = 8192;

/// Starts the lane `asked` sprouts below the hold the process `client`
/// runs in, while it is still the one that connected
/// ([`own::asker_hold`]),
/// as a bare `pi` in the strict fence on this machine, or the agent
/// fence where it is a room and the hold is one the node says is
/// looser than strict ([`fenced_as`]), through the
/// node's own start, so its limits, the person's stop and the machine's
/// most sessions hold it as they hold any agent's start; or why not, in
/// one line. It waits for no room: one refused now is refused. A lane
/// begun here is answered once a session of it is present, with that
/// session's address, or with none where none is present by the time
/// its answer must leave ([`below::present`]). Its start says how
/// the asking hold stood and what was said typed ([`stood`]). One that
/// names a room beside this one ([`begins`]) is placed there by the
/// same start, which asks it of that room through the link reaching
/// it, saying which cell asked and declaring the agent fence, under
/// the name its asker gave it, if any, so an ask again under that
/// name joins it, as one does a lane begun here; it is
/// kept as no sprout of the hold here, since that room's sweep knows
/// nothing of this one's holds, and answered once a session of it is
/// present there, or refused naming it, ended by nothing
/// ([`beside::present`]).
pub(super) async fn sprout<S: Store>(
    shared: &Shared<S>,
    client: (i32, Option<u64>),
    asked: &Sprouting,
) -> Result<Started, String> {
    let taken_up = tokio::time::Instant::now();
    let words = asked.words.join(" ");
    let words = words.trim();
    if words.is_empty() {
        return Err("a sprout of no words starts nothing: say what the lane is for".to_owned());
    }
    if words.len() > WORDS_MOST {
        return Err(format!(
            "a sprout's words may be {WORDS_MOST} bytes at most, so nothing was started"
        ));
    }
    // Told to the lane in a command it runs, so held to a cell's name.
    let from = asked.from.as_deref();
    let from = from.map(crate::sprout::origin_cell).transpose()?;
    // Read once: what finds the asker's hold is what says how it stood.
    let record = own::asker_record(&shared.held, client, &shared.processes)?;
    let hold = record.id.clone();
    let session = asking_in(shared, &hold)?;
    let begins = begins(shared, &hold, asked)?;
    let fence = fenced_as(shared, &hold, matches!(begins, Begins::Beside { .. }))?;
    let own = matches!(begins, Begins::Own);
    let (on, folder, zone) = named(shared, &hold, &session.address, begins);
    let beside = on != shared.machine;
    let mut first = first_words(&session.address, from, words);
    if own {
        first = format!("{first} {}", crate::sprout::NO_REPOSITORY);
    }
    let needs = std::iter::once(Need::Machine(on));
    let start = Start {
        work: Work {
            needs: needs.chain(asked.needs.iter().cloned()).collect(),
            prefers: Vec::new(),
            tolerates: Vec::new(),
            may_wait: false,
            lasts: None,
            fence: Some(DeclaredFence {
                kind: fence,
                from: FenceFrom::Spawn,
            }),
        },
        folder,
        strict: true,
        asked: stood(
            shared,
            (&record, &session.address),
            &first,
            client,
            asked.typed.clone(),
        ),
        command: command(first, beside, asked.model.as_ref()),
        may_cost: false,
        carries: false,
        none_joined: false.into(),
        once: asked.once.clone(),
        title: None,
        owner: None,
        zone,
        made_by: beside.then(|| Maker::Cell(session.address.clone())),
        starter: None,
    };
    // Asked as the node, vouched for as the session the kernel named, as
    // a carry carried on is, since no client of the node's socket asks.
    let mut node = shared.clone();
    node.client = None;
    node.client_started = None;
    node.vouched = Some(Arc::new(Vouched {
        by: By::Agent(fence.into()),
        charged: Some(session.id.clone()),
        unfenced: None,
        sprouted_from: Some(hold.clone()),
    }));
    match node.started(start, 0).await {
        Ok(Response::Started(started)) => {
            said!(
                "{} in {hold} sprouted {} on {}",
                session.address,
                started.held,
                started.machine
            );
            if started.machine == shared.machine {
                keep_off_thread(&shared.runs.journal, &started.held, &hold).await;
                return Ok(below::present(shared, &session.address, started, taken_up).await);
            }
            beside::present(shared, &session.address, started).await
        }
        Ok(_) => Err("its start answered with no session".to_owned()),
        Err(why) => {
            said!("{} in {hold} sprouted nothing: {why}", session.address);
            Err(why)
        }
    }
}

/// The one session the node lists as running in `hold` here, by an
/// address, which is the cell a sprout from it counts toward; or why
/// there is none to count it toward.
pub(super) fn asking_in<S: Store>(shared: &Shared<S>, hold: &str) -> Result<Session, String> {
    listed_in(shared, hold).map_err(|several| {
        if several {
            format!(
                "more than one session is listed in {hold}, so whose sprout it is can't be told"
            )
        } else {
            format!("no session is listed in {hold}, so no cell is there to sprout")
        }
    })
}

/// That one session; or whether the node lists several there, where
/// it lists none or more than one.
pub(super) fn listed_in<S: Store>(shared: &Shared<S>, hold: &str) -> Result<Session, bool> {
    let sessions = shared.lock().state.sessions();
    let mut asking = sessions.into_iter().filter(|one| {
        one.machine == shared.machine
            && one.held.as_deref() == Some(hold)
            && one.state != State::Ended
            && forage::is_address(&one.address)
    });
    match (asking.next(), asking.next()) {
        (Some(one), None) => Ok(one),
        (None, _) => Err(false),
        (Some(_), Some(_)) => Err(true),
    }
}

/// Where the lane that `begins` so starts, as its start names it: the
/// machine, the folder and the zone. Said in the node's log with who
/// asked, where and when, never the words, which are the work's. A
/// lane with no repository is named a folder of its own by an id made
/// here, from home, as the person's own sprout names it: its start
/// makes that folder, or begins in its sessions' home where another
/// account runs them.
fn named<S: Store>(
    shared: &Shared<S>,
    hold: &str,
    address: &str,
    begins: Begins,
) -> (String, Option<PathBuf>, Option<PathBuf>) {
    match begins {
        Begins::Here(folder) => {
            said!("{address} in {hold} sprouts a lane in {}", folder.display());
            (shared.machine.clone(), Some(folder), None)
        }
        Begins::Own => {
            said!("{address} in {hold} sprouts a lane with no repository");
            let named = crate::sprout::own_folder(&crate::sprout::sprout_id());
            (shared.machine.clone(), Some(named), None)
        }
        Begins::Beside { room, zone } => {
            said!(
                "{address} in {hold} sprouts a lane on {room}, in a tree cut there for {}",
                zone.display()
            );
            (room, None, Some(zone))
        }
    }
}

/// Whether `asked` is the word that asks for no repository
/// ([`crate::sprout::NONE`]), in any case and nothing more, where the
/// hold's tree `tree` holds nothing so named. A folder so named there,
/// a link or a file, is meant before the word, as the person's own
/// sprout means one, and is judged as any folder named
/// ([`folder_within`]); so is a path that only ends in the word, and
/// the word where what the tree holds by that name can't be told.
fn asks_none(tree: &Path, asked: Option<&Path>) -> bool {
    let word = asked.and_then(Path::to_str);
    word.is_some_and(|word| word.eq_ignore_ascii_case(crate::sprout::NONE))
        && asked.is_some_and(|word| {
            fs::symlink_metadata(tree.join(word))
                .is_err_and(|error| error.kind() == io::ErrorKind::NotFound)
        })
}

/// The folder a sprout from a hold whose tree is `tree` begins in, as
/// `asked` names it from the tree or whole, or the tree where it names
/// none: each found as the disk has it, every link followed, so a link
/// within the tree can't lead out of it. One that isn't a folder, or
/// isn't the tree or within it, is refused.
fn folder_within(tree: &Path, asked: Option<&Path>) -> Result<PathBuf, String> {
    let tree = fs::canonicalize(tree)
        .map_err(|error| format!("its hold's tree {} isn't there: {error}", tree.display()))?;
    let Some(asked) = asked else {
        return Ok(tree);
    };
    let named = tree.join(asked);
    let found = fs::canonicalize(&named)
        .map_err(|error| format!("{} isn't there: {error}", named.display()))?;
    if !found.is_dir() {
        return Err(format!("{} isn't a folder", found.display()));
    }
    if !found.starts_with(&tree) {
        return Err(format!(
            "{} isn't within its hold's tree, {}",
            found.display(),
            tree.display()
        ));
    }
    Ok(found)
}

/// The folder the node keeps each held sprout's parent in, beside its
/// book of starts, itself beside the `journal` of its runs: a file named
/// by the sprout's id, holding the id of the hold it sprouted from on a
/// line. The folder is the node's own as the book is, and nowhere a held
/// program is told to write, as the folder of held sessions is, so what
/// it says is the node's word alone. A file is kept for as long as its
/// sprout is held, however many starts the book has let go of since.
fn kept_by(journal: &Path) -> PathBuf {
    super::super::starts::beside(journal).with_extension("sprouted")
}

/// Held by whichever of this node's threads reads or writes what is kept
/// of sprouts ([`kept_by`]), so a sweep never takes away what a sprout
/// asked just then is still writing. It holds the faults the log was
/// told of ([`Faults`]).
static KEEPING: Mutex<Faults> = Mutex::new(Faults {
    met: BTreeSet::new(),
    before: BTreeSet::new(),
});

/// Each fault in keeping, reading or taking away what is kept of sprouts
/// that the log was told of and that stood at the last sweep, so one
/// that lasts is said once, and again only once it has passed and come
/// back. Each is named by what failed and on what, so one fault never
/// hides another. A sweep keeps only those it met, so what is held is
/// bounded by what is wrong now.
struct Faults {
    /// Those met since the sweep under way began, or since the last one
    /// ended.
    met: BTreeSet<String>,
    /// Those met before the sweep under way began.
    before: BTreeSet<String>,
}

impl Faults {
    /// Whether the log is yet to be told of `fault`, which stands now.
    fn is_new(&mut self, fault: String) -> bool {
        let known = self.before.contains(&fault);
        self.met.insert(fault) && !known
    }

    /// A sweep begins, which meets again each fault that still stands.
    fn sweep_begins(&mut self) {
        self.before = std::mem::take(&mut self.met);
    }

    /// A sweep ends, letting go of each fault it didn't meet.
    fn sweep_ends(&mut self) {
        self.before.clear();
    }
}

/// [`KEEPING`], held: a thread that ended holding it left it whole.
fn keeping() -> MutexGuard<'static, Faults> {
    KEEPING.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Whether `keeps` is a folder of this node's own to keep in: one its
/// account owns, that no other may write in, and no link to another, so
/// what is read and taken away there is only what the node put there.
///
/// # Errors
///
/// Where it isn't, saying why.
fn its_own(keeps: &Path) -> Result<(), String> {
    use std::os::unix::fs::MetadataExt as _;
    let meta = fs::symlink_metadata(keeps).map_err(|error| error.to_string())?;
    let node = rustix::process::geteuid().as_raw();
    if !meta.is_dir() {
        Err("it is no folder, or is a link to one".to_owned())
    } else if meta.uid() != node {
        Err(format!(
            "it is uid {}'s, not this node's, {node}",
            meta.uid()
        ))
    } else if meta.mode() & 0o022 != 0 {
        Err(format!(
            "its mode, {:o}, lets others than this node write in it",
            meta.mode() & 0o7777
        ))
    } else {
        Ok(())
    }
}

/// Takes away what is at `path` in the node's own folder, a folder and
/// all in it too, following no link. Nothing there is nothing to take.
fn take_away(path: &Path) -> io::Result<()> {
    match fs::symlink_metadata(path) {
        Ok(meta) if meta.is_dir() => fs::remove_dir_all(path),
        Ok(_) => fs::remove_file(path),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error),
    }
}

/// Whether `name` is gone from `keeps`, taken away if it was there
/// ([`take_away`]). Where it can't be, the log says so, once by `faults`.
fn taken(faults: &mut Faults, keeps: &Path, name: &std::ffi::OsStr) -> bool {
    match take_away(&keeps.join(name)) {
        Ok(()) => true,
        Err(error) => {
            let name = name.to_string_lossy();
            if faults.is_new(format!("take {name}")) {
                said!(
                    "{name:?}, kept beside the book of starts, couldn't be taken away, so \
                     each sweep tries again: {error}"
                );
            }
            false
        }
    }
}

/// Keeps in `keeps` ([`kept_by`]) that the hold `child` sprouted from
/// `parent`, written whole or not at all, so a sweep never reads half an
/// id as a hold that is gone. What it writes is made new each time,
/// never written through, so a link, a pipe or a folder left where it
/// goes is never written to: a sweep takes such a thing away before it
/// keeps ([`kept_in`]), and what couldn't be finished is taken away.
/// Nothing is kept in a folder that isn't the node's own ([`its_own`]).
fn keep(keeps: &Path, child: &str, parent: &str) -> io::Result<()> {
    use std::io::Write as _;
    use std::os::unix::fs::{DirBuilderExt as _, OpenOptionsExt as _};
    if !(is_an_id(child) && is_an_id(parent)) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "a hold's id is letters and digits alone",
        ));
    }
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(keeps)?;
    its_own(keeps).map_err(|why| {
        io::Error::other(format!(
            "{} isn't a folder of this node's own: {why}",
            keeps.display()
        ))
    })?;
    let part = keeps.join(format!(".{child}.part"));
    let written = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(&part)
        .and_then(|mut file| file.write_all(format!("{parent}\n").as_bytes()))
        .and_then(|()| fs::rename(&part, keeps.join(child)));
    if written.is_err() {
        // Left where nothing reads it, so it is taken away, or the next
        // sweep takes it.
        let _ = take_away(&part);
    }
    written
}

/// Keeps that `child` sprouted from `parent` ([`keep`]), saying in the
/// log where it can't be: once, by `faults`, until it is kept.
fn keep_or_say(faults: &mut Faults, keeps: &Path, child: &str, parent: &str) {
    if let Err(error) = keep(keeps, child, parent)
        && faults.is_new(format!("keep {child}"))
    {
        said!(
            "only the book of starts names {parent} as the hold {child} sprouted from yet, \
             as it couldn't be kept beside the book: {error}; each sweep tries again while \
             the book names it"
        );
    }
}

/// Keeps, off the node's thread, that the hold `child` sprouted from
/// `parent` ([`keep`]), as it is sprouted. Where it can't be, the log
/// says so, and each sweep tries again for as long as the book of starts
/// names it ([`family`]).
async fn keep_off_thread(journal: &Path, child: &str, parent: &str) {
    let keeps = kept_by(journal);
    let (sprout, from) = (child.to_owned(), parent.to_owned());
    let kept = tokio::task::spawn_blocking(move || {
        keep_or_say(&mut keeping(), &keeps, &sprout, &from);
    })
    .await;
    if let Err(error) = kept {
        said!(
            "only the book of starts names {parent} as the hold {child} sprouted from yet, \
             as keeping it beside the book stopped: {error}"
        );
    }
}

/// What one thing in the folder of what is kept of sprouts says.
enum Said {
    /// That the hold it is named for sprouted from this one.
    Sprout(String),
    /// Nothing: its name or what it holds is no id, or it is no plain
    /// file.
    Nothing,
    /// Nothing that could be told, since it couldn't be looked at.
    Unread(io::Error),
}

/// What `path`, named `name` in the folder of what is kept of sprouts,
/// says. Only what was looked at and found wanting says nothing, what
/// it holds being no id among it, bytes that are no words too: one that
/// couldn't be looked at, as where the node is out of open files, may
/// be a sprout's only word of its parent, and says why it couldn't. It
/// is opened following no link and read only where it is a plain file,
/// so nothing left there makes the sweep wait on a pipe.
fn said_by(path: &Path, name: &str) -> Said {
    use rustix::fs::{Mode, OFlags};
    use std::io::Read as _;
    // An id, with room to spare.
    const SAID_MOST: u64 = 256;
    match fs::symlink_metadata(path) {
        Ok(meta) if !meta.is_file() || !is_an_id(name) => return Said::Nothing,
        Ok(_) => {}
        Err(error) => return Said::Unread(error),
    }
    let flags =
        OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::NOCTTY | OFlags::CLOEXEC;
    let file = match rustix::fs::open(path, flags, Mode::empty()) {
        Ok(file) => fs::File::from(file),
        // A link put there since it was looked at.
        Err(rustix::io::Errno::LOOP) => return Said::Nothing,
        Err(error) => return Said::Unread(error.into()),
    };
    match file.metadata() {
        Ok(meta) if !meta.is_file() => return Said::Nothing,
        Ok(_) => {}
        Err(error) => return Said::Unread(error),
    }
    let mut said = Vec::new();
    if let Err(error) = file.take(SAID_MOST).read_to_end(&mut said) {
        return Said::Unread(error);
    }
    match std::str::from_utf8(&said).map(str::trim) {
        Ok(parent) if is_an_id(parent) => Said::Sprout(parent.to_owned()),
        _ => Said::Nothing,
    }
}

/// Each sprout a file in `keeps` names ([`kept_by`]), with the hold it
/// sprouted from. Anything else there that was looked at says nothing
/// and is taken away, the folder being the node's own: a name or a line
/// that is no id, a link, a folder, anything but a plain file, and what
/// a write that never finished left. What couldn't be looked at is left
/// as it is and said in the log, once by `faults`, as is a folder that
/// isn't the node's own ([`its_own`]) or can't be read, where nothing
/// is read or taken away.
fn kept_in(keeps: &Path, faults: &mut Faults) -> BTreeMap<String, String> {
    let unread = |why: String, faults: &mut Faults| {
        if faults.is_new("read".to_owned()) {
            said!(
                "what is kept of sprouts in {} isn't read, so only the book of starts \
                 names a sprout's parent: {why}",
                keeps.display()
            );
        }
        BTreeMap::new()
    };
    if matches!(fs::symlink_metadata(keeps), Err(error) if error.kind() == io::ErrorKind::NotFound)
    {
        // Nothing was ever kept there.
        return BTreeMap::new();
    }
    if let Err(why) = its_own(keeps) {
        return unread(
            format!("it isn't a folder of this node's own: {why}"),
            faults,
        );
    }
    let entries = match fs::read_dir(keeps) {
        Ok(entries) => entries,
        Err(error) => return unread(error.to_string(), faults),
    };
    let mut kept = BTreeMap::new();
    for entry in entries.filter_map(Result::ok) {
        let name = entry.file_name().to_string_lossy().into_owned();
        match said_by(&entry.path(), &name) {
            Said::Sprout(parent) => {
                kept.insert(name, parent);
            }
            // By the name it has, which may be no words, not as shown.
            Said::Nothing => {
                if taken(faults, keeps, &entry.file_name()) {
                    said!(
                        "took away {name:?}, kept beside the book of starts, which names no \
                         sprout"
                    );
                }
            }
            Said::Unread(error) => {
                if faults.is_new(format!("look {name}")) {
                    said!(
                        "{name:?}, kept beside the book of starts, couldn't be looked at, so \
                         it is left as it is: {error}"
                    );
                }
            }
        }
    }
    kept
}

/// Why the hold `id` in `dir`, which wasn't read as held, isn't known
/// to be gone, where it isn't: its record is a file that is there and
/// can't be read, as where the node is out of open files, or reads now
/// and is held at a second look, as one a fault that has passed kept
/// from the first, or is longer than a record is read, as one a
/// holder that runs may have written. `again` is that look, taken
/// once a sweep. What is there and is no plain file is no record, so
/// a folder, a link, a pipe or a socket left there keeps nothing
/// standing: it is looked at by its name first, which takes no open
/// file and says what is there on any kernel. The record is then
/// opened without waiting and through no link, and none of it is read
/// here, so nothing put at its name since holds up the sweep (rounds
/// 000093, 000098): the second look reads it, as far as a record
/// goes, with this one's file closed.
fn may_stand(dir: &Path, id: &str, again: &mut Option<BTreeSet<String>>) -> Option<String> {
    use rustix::fs::{Mode, OFlags};
    use rustix::io::Errno;
    let record = dir.join(format!("{id}.json"));
    match fs::symlink_metadata(&record) {
        Ok(meta) if meta.is_file() => {}
        Ok(_) => return None,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return None,
        Err(error) => return Some(format!("its record couldn't be looked at: {error}")),
    }
    let flags =
        OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::NOCTTY | OFlags::CLOEXEC;
    let looked = match rustix::fs::open(&record, flags, Mode::empty()) {
        Ok(file) => fs::File::from(file).metadata(),
        // Gone, or a link put there, since it was looked at.
        Err(Errno::NOENT | Errno::LOOP) => return None,
        Err(error) => {
            let error = io::Error::from(error);
            return Some(format!("its record is there and couldn't be read: {error}"));
        }
    };
    match looked {
        Ok(meta) if !meta.is_file() => return None,
        Ok(meta) if meta.len() > crate::hold::RECORD_MOST => {
            return Some("its record is longer than is read".to_owned());
        }
        Ok(_) => {}
        Err(error) => return Some(format!("its record couldn't be looked at: {error}")),
    }
    again
        .get_or_insert_with(|| {
            crate::hold::held(dir)
                .into_iter()
                .map(|one| one.id)
                .collect()
        })
        .contains(id)
        .then(|| "it is read as held at a second look".to_owned())
}

/// Each sprout held in `folder` with the hold it sprouted from, as the
/// book of `starts` and the files in `keeps` ([`kept_by`]) say between
/// them, the folder holding `held` and the book read here, with what is
/// kept held, so a sprout kept a moment ago is in the book as it is
/// read. The book's newest start of a hold on `machine` is believed
/// first, so one it no longer keeps as a sprout isn't one, whatever was
/// kept of it before, and one it names another parent of has that one;
/// a hold the book has let go of is a sprout of the hold its file names.
/// A sprout the book names is kept here if it isn't yet, as one sprouted
/// before the node kept any is, or one whose file couldn't be written; a
/// file whose hold left nothing, or that the book overrules, is taken
/// away, the log saying which the book overruled. A held sprout whose
/// parent isn't read as held and may stand all the same ([`may_stand`])
/// is left out, so it ends with nothing, the log saying so.
fn family(
    keeps: &Path,
    folder: &Path,
    (starts, machine): (&super::super::starts::Starts, &str),
    held: &BTreeSet<String>,
) -> BTreeMap<String, String> {
    let mut faults = keeping();
    faults.sweep_begins();
    let booked = starts.sprouted(machine);
    let mut sprouted = kept_in(keeps, &mut faults);
    sprouted.retain(|child, _| {
        let overruled =
            !booked.contains_key(child) && starts.landed_on(child).as_deref() == Some(machine);
        let stale = overruled || left_nothing(folder, child);
        if stale && taken(&mut faults, keeps, child.as_ref()) && overruled {
            said!("{child} is kept as a sprout no more: the book's newest start of it is none");
        }
        !stale
    });
    for (child, parent) in &booked {
        if held.contains(child) && sprouted.get(child) != Some(parent) {
            keep_or_say(&mut faults, keeps, child, parent);
        }
    }
    sprouted.extend(booked);
    let mut again = None;
    sprouted.retain(|child, parent| {
        // Only a held sprout ends, so only its parent is looked at.
        if held.contains(&*parent) || !held.contains(child) {
            return true;
        }
        let Some(why) = may_stand(folder, parent, &mut again) else {
            return true;
        };
        if faults.is_new(format!("parent {parent}")) {
            said!(
                "{child} isn't ended though {parent}, the hold it sprouted from, wasn't read \
                 as held: {why}"
            );
        }
        false
    });
    faults.sweep_ends();
    sprouted
}

/// Takes away what is kept in `keeps` of each hold in `ended`, which
/// left nothing, as [`family`] would at the next sweep: with what is
/// kept held, and only in a folder of the node's own ([`its_own`]).
fn forget(keeps: &Path, ended: &[String]) {
    let mut faults = keeping();
    if ended.is_empty() || its_own(keeps).is_err() {
        return;
    }
    for id in ended {
        taken(&mut faults, keeps, id.as_ref());
    }
}

/// Whether the hold `id` left neither its record nor its socket in `dir`,
/// so nothing of it is there for a file kept of it to speak of. Where
/// either can't be looked for, it isn't known to have left nothing.
fn left_nothing(dir: &Path, id: &str) -> bool {
    let gone = |path: PathBuf| matches!(path.try_exists(), Ok(false));
    gone(dir.join(format!("{id}.json"))) && gone(crate::hold::socket(dir, id))
}

/// Each hold in `held` that ends as one whose sprout it was is gone, by
/// the holds `sprouted` names as sprouted below another: one below a hold
/// that isn't held, and every one below one that ends, however deep, so a
/// family ends in one sweep. Ending the asker, its quest or its
/// orchestration ends the asker's hold, so this one rule ends all three's
/// sprouts.
fn orphans(sprouted: &BTreeMap<String, String>, held: &BTreeSet<String>) -> Vec<String> {
    let mut ending = BTreeSet::new();
    loop {
        let more: Vec<String> = sprouted
            .iter()
            .filter(|(child, _)| held.contains(*child) && !ending.contains(*child))
            .filter(|(_, parent)| !held.contains(*parent) || ending.contains(*parent))
            .map(|(child, _)| child.clone())
            .collect();
        if more.is_empty() {
            return ending.into_iter().collect();
        }
        ending.extend(more);
    }
}

/// Ends, off the node's thread, each hold here sprouted below one that is
/// gone ([`orphans`]), as what is held changes and each minute after, so
/// one missed while another sweep ran ends at the next. `sweeping` keeps
/// to one sweep at a time. A sprout's parent is the one the book of
/// starts names, or else the one the node kept beside that book while
/// it did ([`family`]), which outlasts the book's line. Neither naming a
/// sprout here, nothing more is looked at, and a held folder that can't
/// be read ends nothing, since every hold would read as gone.
pub(in crate::node) fn end_orphans<S: Store>(shared: &Shared<S>, sweeping: &Arc<AtomicBool>) {
    if sweeping.swap(true, Ordering::AcqRel) {
        return;
    }
    let (starts, machine) = (Arc::clone(&shared.starts), shared.machine.clone());
    let keeps = kept_by(&shared.runs.journal);
    let (folder, sweeping) = (shared.held.clone(), Sweeping(Arc::clone(sweeping)));
    tokio::task::spawn_blocking(move || {
        // Let go however the sweep ends, a panic too, so sweeps go on.
        let _sweeping = sweeping;
        // A folder that is there and can't be read may keep some.
        let none_kept = match fs::read_dir(&keeps) {
            Ok(mut kept) => kept.next().is_none(),
            Err(error) => error.kind() == io::ErrorKind::NotFound,
        };
        // The book is read here, as the sweep looks, and nothing of it
        // is copied on the node's thread.
        let none_booked = starts.sprouted(&machine).is_empty();
        if (none_kept && none_booked) || fs::read_dir(&folder).is_err() {
            return;
        }
        let held = crate::hold::held(&folder)
            .into_iter()
            .map(|one| one.id)
            .collect();
        let sprouted = family(&keeps, &folder, (&starts, &machine), &held);
        let mut ended = orphans(&sprouted, &held);
        ended.retain(|id| {
            match crate::hold::end::end(&folder, id, crate::hold::end::GRACE) {
                Ok(ending) => said!("ended {id}, sprouted below a hold now gone: {ending:?}"),
                Err(error) => {
                    said!("{id}, sprouted below a hold now gone, didn't end: {error}");
                }
            }
            left_nothing(&folder, id)
        });
        forget(&keeps, &ended);
    });
}

/// A sweep under way, which lets the next begin once it is dropped.
struct Sweeping(Arc<AtomicBool>);

impl Drop for Sweeping {
    fn drop(&mut self) {
        self.0.store(false, Ordering::Release);
    }
}

#[cfg(test)]
pub(super) mod tests;
