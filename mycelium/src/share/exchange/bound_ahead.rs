//! A session's ahead file crossing between two workers the same
//! machine made, over their own link, on a mark of its own.
//!
//! A session's scratch is sent to the machine it will land on before
//! any carry of it is ordered, in parts a bulk stream brings. That
//! machine takes a part only where it holds the file that names it:
//! the session's ahead file, `<session>.ahead.json`, in the own
//! folder, of the hypha's handover, of the machine the session
//! leaves. Until this the file crossed only by the machine that
//! made both, so no scratch went ahead while that machine was out
//! of reach.
//!
//! The node of the machine the session leaves binds the file to one
//! worker ([`Places::bind_ahead`]): it writes beside it the mark
//! `<session>.ahead.bound`, a line each for the session, the worker
//! it is bound to and the hash of the file as it stands, and keeps
//! in memory that it did. Its link to that worker then says the
//! file, and sends it when asked, only under the hash the mark
//! holds as it is read then, and only while the mark names that
//! worker: no gift is made, so no other file of the handover and
//! nothing of the hypha's record leaves by it. A mark this node
//! didn't write itself since it began binds nothing: the handover
//! is a session's to write, and a mark alone would let a session
//! send its own file to a machine of its choosing. The mark leaves
//! with what it binds ([`Places::unbind_ahead`]): once its ahead
//! file stands no more, once the hypha is given to that worker, as
//! a carry gives it, which says the whole folder, and once the
//! hypha is shared here no longer.
//!
//! The worker it is bound to opens nothing new for it. It takes the
//! file from the link whose other end is the machine that folder
//! names, and only where it takes that machine's own writing of the
//! hypha already, by a word its own node made: the kept word of the
//! machine that made both that the other writes the hypha, or the
//! hypha held on that machine's own word
//! ([`Places::hold_for_a_pass`]). It never reads the mark. Where the
//! handover is marked as taken for a carry, the file crosses with
//! the rest of it, as before this. What the other end said of a
//! session's ahead file before such a word stood is kept on the
//! link, one entry a session, and heard at a whole look after.
//! That it took the file it says back, and the machine the session
//! leaves reads it as landed by that ([`Places::ahead_landed`]).

mod landed;

#[cfg(test)]
pub(super) use landed::begun_again;

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};

use super::{
    Exchange, HANDOVER, MOST_NAMED, OnNoWord, Places, STARTED_LARGEST, Say, State, beside_record,
    handover_of, is_quest, piece_len, read_short, sibling_name,
};
use crate::carry::through::short_host;
use crate::declared::quoted;
use crate::share::pieces::is_hash;
use crate::share::tree::content;

/// What a session's ahead file's name ends with, after its
/// session's id.
pub const AHEAD: &str = ".ahead.json";

/// What the mark that binds a session's ahead file to one worker
/// ends with, after its session's id.
pub const BOUND: &str = ".ahead.bound";

/// The most an ahead file holds and still crosses on its mark, in
/// bytes: one byte under 256 KiB. It names a pass's parts, a line
/// each, and is asked whole.
pub const AHEAD_LARGEST: u64 = (256 << 10) - 1;

/// The longest name a session's ahead file is bound or kept under,
/// in bytes: what a file's name holds beside [`AHEAD`].
const SESSION_LONGEST: usize = 255 - AHEAD.len();

/// The sessions whose ahead file one node bound since it began, by
/// its state folder, the worker each is bound to and the hypha.
type Bindings = BTreeMap<PathBuf, BTreeMap<String, Bound>>;

/// What one node bound to one worker.
#[derive(Default)]
struct Bound {
    /// The sessions bound, by their hypha: [`MOST_NAMED`] in all at
    /// most ([`Places::bind_ahead`]).
    hyphae: BTreeMap<String, BTreeSet<String>>,
    /// Those of them bound since the link to that worker last looked
    /// at their hypha ([`Exchange::ahead_bound_since`]).
    unsaid: BTreeMap<String, BTreeSet<String>>,
    /// Whether a session was bound since the link to that worker
    /// last asked ([`Exchange::ahead_bound_anew`]).
    anew: bool,
    /// The hash under which that worker said, since a session's
    /// last bind, that it holds its ahead file, by hypha and session
    /// ([`Exchange::hears_landed`]).
    landed: BTreeMap<String, BTreeMap<String, String>>,
}

impl Bound {
    /// Whether `session` of hypha `id` is bound.
    fn holds(&self, id: &str, session: &str) -> bool {
        let sessions = self.hyphae.get(id);
        sessions.is_some_and(|sessions| sessions.contains(session))
    }

    /// Lets `session` of hypha `id` go, and the hypha with its last.
    fn forget(&mut self, id: &str, session: &str) {
        for kept in [&mut self.hyphae, &mut self.unsaid] {
            if let Some(sessions) = kept.get_mut(id) {
                sessions.remove(session);
            }
            kept.retain(|_, sessions| !sessions.is_empty());
        }
        self.unheard(id, session);
    }
}

/// What every node of this process bound. It is memory alone: a
/// node begun again binds nothing until its hands bind a pass anew,
/// and the entries are this node's own to make, one a session and
/// [`MOST_NAMED`] a worker at most, so no other machine's word
/// grows them. Only an end of a link between two workers reads it.
static BINDINGS: Mutex<Bindings> = Mutex::new(BTreeMap::new());

fn bindings() -> MutexGuard<'static, Bindings> {
    // A panic while holding the lock leaves the map as it was before
    // it, so carrying on with it is sound.
    BINDINGS.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The session whose ahead file `key` is, where it lies straight
/// under the folder of a handover whose keys open with `folder`.
fn session_of<'a>(key: &'a str, folder: &str) -> Option<&'a str> {
    let session = key.strip_prefix(folder)?.strip_suffix(AHEAD)?;
    (!session.is_empty() && !session.contains('/')).then_some(session)
}

/// Whether `session` can name a session's ahead file: a plain file
/// name of no control character, [`SESSION_LONGEST`] bytes at most.
fn session_name(session: &str) -> bool {
    let named = Path::new(session)
        .file_name()
        .and_then(|name| name.to_str());
    named == Some(session)
        && session.len() <= SESSION_LONGEST
        && !session.chars().any(char::is_control)
}

/// Whether `session`'s ahead file stands in the folder `handover`:
/// a plain file by that name, or a name the disk can't tell of.
fn ahead_stands(handover: &Path, session: &str) -> bool {
    match fs::symlink_metadata(handover.join(format!("{session}{AHEAD}"))) {
        Ok(found) => found.is_file(),
        Err(error) => error.kind() != io::ErrorKind::NotFound,
    }
}

/// Writes the mark that binds `session`'s ahead file in the folder
/// `handover` to the worker `to` under `hash`, whole, over one that
/// stood.
fn lay_mark(handover: &Path, session: &str, to: &str, hash: &str) -> io::Result<()> {
    let mark = handover.join(format!("{session}{BOUND}"));
    let aside = handover.join(format!(".{session}{BOUND}.part"));
    // The handover is the sessions' to write too, so whatever
    // stands at the aside name is taken away and the file made
    // new, never written through.
    let _ = fs::remove_file(&aside);
    let lines = format!("{session}\n{to}\n{hash}\n");
    let made = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&aside);
    let written = made
        .and_then(|mut file| io::Write::write_all(&mut file, lines.as_bytes()))
        .and_then(|()| fs::rename(&aside, &mark));
    if written.is_err() {
        let _ = fs::remove_file(&aside);
    }
    written
}

/// The hash the mark of `session` in the folder `handover` binds to
/// `worker`, read as it stands: opened without waiting and through
/// no link, a plain file of three lines at most [`STARTED_LARGEST`]
/// bytes long. None where it names another session or another
/// machine, or holds no hash.
fn bound_to(handover: &Path, session: &str, worker: &str) -> Option<String> {
    let mark = handover.join(format!("{session}{BOUND}"));
    let read = read_short(&mark, STARTED_LARGEST)?;
    let said = std::str::from_utf8(&read).ok()?;
    let mut lines = said.lines().map(str::trim);
    let (of, to, hash) = (lines.next()?, lines.next()?, lines.next()?);
    (of == session && to == worker && is_hash(hash)).then(|| hash.to_owned())
}

impl Places {
    /// This machine's own folder of hypha `id`'s handover, `machine`
    /// being its name.
    fn own_handover(&self, machine: &str, id: &str) -> PathBuf {
        let folder = short_host(machine);
        self.scratch.join(id).join(HANDOVER).join(folder)
    }

    /// Binds the ahead file of `session`, of hypha `id`, to the
    /// machine `to`, a worker beside this one, `machine`: writes the
    /// mark beside the file, over one that stood, and keeps that
    /// this node bound it, so its link to `to` says the file under
    /// the hash it holds now, at a whole look made next. The file is
    /// the session's to have written whole and closed first. A later
    /// pass binds again, once its file is written. Each mark of the
    /// folder whose ahead file stands no more is taken away first
    /// ([`Self::unbind_ahead`]).
    ///
    /// # Errors
    ///
    /// With nothing written or kept: where the names can't be a
    /// hypha's, a session's and a machine's; where this machine
    /// doesn't share the hypha with its handover named; where the
    /// ahead file is no plain file of one byte to [`AHEAD_LARGEST`];
    /// where [`MOST_NAMED`] other sessions are bound to `to`; and
    /// where the mark can't be written.
    pub fn bind_ahead(&self, machine: &str, id: &str, session: &str, to: &str) -> io::Result<()> {
        let refused = |why: String| io::Error::new(io::ErrorKind::InvalidInput, why);
        if !is_quest(id) || !session_name(session) || !sibling_name(to) {
            return Err(refused(format!(
                "the ahead file of \"{}\" in \"{}\" can't be bound to \"{}\": name a hypha, a \
                 session and a machine beside this one",
                quoted(&session),
                quoted(&id),
                quoted(&to)
            )));
        }
        let ledgers = self.ledgers();
        if !ledgers.shares_surely(id)? || !ledgers.read(id)?.scratch.contains(HANDOVER) {
            return Err(refused(format!(
                "{id} isn't shared here with its handover, so no ahead file of it is bound \
                 to {to}"
            )));
        }
        let handover = self.own_handover(machine, id);
        self.unbind_unheld(machine, id);
        let file = handover.join(format!("{session}{AHEAD}"));
        let read = read_short(&file, AHEAD_LARGEST).filter(|read| !read.is_empty());
        let Some(read) = read else {
            return Err(refused(format!(
                "{} is no plain file of 1 to {AHEAD_LARGEST} bytes, so it is bound to no \
                 machine",
                file.display()
            )));
        };
        let full = |bound: &Bound| {
            let sessions: usize = bound.hyphae.values().map(BTreeSet::len).sum();
            sessions >= MOST_NAMED && !bound.holds(id, session)
        };
        let bound = bindings()
            .get(&self.state)
            .and_then(|each| each.get(to).map(full));
        if bound == Some(true) {
            return Err(refused(format!(
                "this machine has {MOST_NAMED} sessions' ahead files bound to {}, the most it \
                 keeps bound to one worker; ask again once one of them is taken away",
                quoted(&to)
            )));
        }
        lay_mark(&handover, session, to, &content(&read).hash)?;
        let mut all = bindings();
        let each = all.entry(self.state.clone()).or_default();
        // A session is bound to one worker: the mark names one.
        for (_, bound) in each.iter_mut().filter(|(name, _)| name.as_str() != to) {
            bound.forget(id, session);
        }
        let bound = each.entry(to.to_owned()).or_default();
        // The link to that worker looks whole next, since no look of
        // it need have named this hypha or found this mark.
        bound.anew = true;
        // What that worker said it holds is no word of this pass.
        bound.unheard(id, session);
        for kept in [&mut bound.hyphae, &mut bound.unsaid] {
            let sessions = kept.entry(id.to_owned()).or_default();
            sessions.insert(session.to_owned());
        }
        Ok(())
    }

    /// Takes away the mark that binds the ahead file of `session`,
    /// of hypha `id`, in the own folder of this machine, `machine`,
    /// of the hypha's handover, and lets go that this node bound it:
    /// the mark leaves with what it binds. Nothing where the names
    /// can't be a hypha's and a session's, or no mark stands.
    ///
    /// # Errors
    ///
    /// Where the mark stands and can't be taken away: the node lets
    /// it go all the same, so it binds nothing.
    pub fn unbind_ahead(&self, machine: &str, id: &str, session: &str) -> io::Result<()> {
        if !is_quest(id) || !session_name(session) {
            return Ok(());
        }
        if let Some(each) = bindings().get_mut(&self.state) {
            for bound in each.values_mut() {
                bound.forget(id, session);
            }
            each.retain(|_, bound| bound.anew || !bound.hyphae.is_empty());
        }
        let mark = self
            .own_handover(machine, id)
            .join(format!("{session}{BOUND}"));
        match fs::remove_file(mark) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
            _ => Ok(()),
        }
    }

    /// Takes away each mark in the own folder of this machine,
    /// `machine`, of hypha `id`'s handover whose ahead file stands
    /// no more ([`Self::unbind_ahead`]), so no folder of them grows
    /// where many sessions leave. One that can't be taken away is
    /// tried at the next.
    fn unbind_unheld(&self, machine: &str, id: &str) {
        let handover = self.own_handover(machine, id);
        let names = fs::read_dir(&handover).into_iter().flatten().flatten();
        for name in names.filter_map(|entry| entry.file_name().into_string().ok()) {
            let session = name.strip_suffix(BOUND);
            let unheld = session.filter(|session| !ahead_stands(&handover, session));
            if let Some(session) = unheld {
                let _ = self.unbind_ahead(machine, id, session);
            }
        }
    }

    /// Whether this machine takes, or comes to take by this, the
    /// ahead file a session on `from`, a worker beside it, binds to
    /// it of hypha `id`: its handover is marked as taken from `from`
    /// for a carry, it holds the hypha on `from`'s own word, or it
    /// shares the hypha and keeps the word of the machine that made
    /// it that `from` writes it; and else, where it holds nothing of
    /// the hypha, it comes to hold it on `from`'s own word here, by
    /// the judging and the mark a lane `from` sprouts here is let on
    /// ([`super::Marking::on_its_word_alone`]), inside the same
    /// counts. The mark is made holding this machine's gifts, so
    /// this is for a thread that may block.
    ///
    /// # Errors
    ///
    /// Why not, for this machine's log alone: told to `from`, it
    /// would say what this machine holds.
    pub fn hold_for_a_pass(&self, from: &str, id: &str) -> Result<(), String> {
        if !is_quest(id) || !sibling_name(from) {
            return Err(format!(
                "\"{}\" and \"{}\" name no hypha and machine beside this one",
                quoted(&id),
                quoted(&from)
            ));
        }
        let unread = |error: io::Error| {
            format!("what this machine keeps of {id} for {from} couldn't be read: {error}")
        };
        let carried = self.takes_carry(from, id).map_err(unread)?;
        if carried || self.held_on_its_word(from, id).map_err(unread)? {
            return Ok(());
        }
        let writes = self.beside_given(from).map_err(unread)?.get(id) == Some(&true);
        if writes && self.ledgers().shares_surely(id).map_err(unread)? {
            return Ok(());
        }
        if self.maker().map_err(unread)?.is_none() {
            return Err("this machine keeps no machine as the one that made it".to_owned());
        }
        if let Some(at) = self.taken_back(from, id).map_err(unread)? {
            return Err(format!("{id} was taken back from {from} here at {at}"));
        }
        match self.takes_on_its_word(from, id) {
            Ok(()) => {}
            Err(OnNoWord::Held(what)) => return Err(format!("this machine holds {what} already")),
            Err(OnNoWord::Kept(why)) => return Err(why),
        }
        let marking = self.marking(from, id, None, true).on_its_word_alone();
        marking.make().map_err(|error| error.to_string())
    }
}

/// What an end keeps of the ahead files the other end, a worker
/// beside it, said it holds: of each session the newest it said, and
/// whether this end asked for it. One entry a session, and
/// [`MOST_NAMED`] at most, since the names are that worker's to
/// choose and this end's memory isn't: a session said past that is
/// kept nowhere, and its file crosses as its next mark has it said.
#[derive(Debug, Default)]
pub(super) struct Heard(BTreeMap<(String, String), (State, bool)>);

impl Heard {
    /// Keeps `state` as the newest said of `session`'s ahead file,
    /// of hypha `id`, `asked` or yet to be.
    ///
    /// None is kept past what bounds this end's memory of them, about
    /// 1.2 KiB an entry: one whose names can't be a hypha's and a
    /// session's, that holds no hash, or whose version names more
    /// than eight machines or 512 bytes of them.
    fn keep(&mut self, id: &str, session: &str, state: State, asked: bool) {
        let file = (id.to_owned(), session.to_owned());
        let named = is_quest(id) && session_name(session);
        let hashed = state.hash.as_deref().is_some_and(is_hash);
        let machines = state.version.machines();
        let (count, bytes) = machines.fold((0, 0), |(count, bytes), name| {
            (count + 1, bytes + name.len())
        });
        let small = named && hashed && count <= 8 && bytes <= 512;
        if small && (self.0.len() < MOST_NAMED || self.0.contains_key(&file)) {
            self.0.insert(file, (state, asked));
        }
    }

    /// Whether this end asked for `session`'s ahead file, of hypha
    /// `id`, under the hash `state` holds.
    fn asked(&self, id: &str, session: &str, state: Option<&State>) -> bool {
        let kept = self.0.get(&(id.to_owned(), session.to_owned()));
        kept.is_some_and(|(said, asked)| {
            *asked && state.is_none_or(|state| state.hash == said.hash)
        })
    }
}

impl Exchange {
    /// What `read` says of what this node bound to the other end:
    /// none where that end is no worker beside this one, asked
    /// before anything else so no other link waits on what the
    /// nodes of this process bound, or where nothing is bound to it.
    fn of_bound<T>(&self, read: impl FnOnce(&mut Bound) -> T) -> Option<T> {
        if !self.sibling() {
            return None;
        }
        let mut all = bindings();
        let each = all.get_mut(&self.places.state)?;
        each.get_mut(&self.other).map(read)
    }

    /// The hyphae this node bound a session's ahead file of to the
    /// other end, a worker beside this one ([`Places::bind_ahead`]):
    /// each is looked at on this link as one given is, and nothing
    /// of it is said but those files.
    pub(super) fn named_ahead(&self) -> Vec<String> {
        let named = |bound: &mut Bound| bound.hyphae.keys().cloned().collect();
        self.of_bound(named).unwrap_or_default()
    }

    /// Whether this node bound a session's ahead file of hypha `id`
    /// to the other end, a worker beside this one.
    pub(super) fn names_ahead(&self, id: &str) -> bool {
        let names = |bound: &mut Bound| bound.hyphae.contains_key(id);
        self.of_bound(names).unwrap_or(false)
    }

    /// Whether this node bound a session's ahead file to the other
    /// end, a worker beside this one, since this was last asked: the
    /// look that asks is then whole, since no look of this link need
    /// have named that hypha or found that mark. It is asked of that
    /// one link, so no other of this machine looks whole for it.
    pub(super) fn ahead_bound_anew(&self) -> bool {
        let anew = |bound: &mut Bound| std::mem::take(&mut bound.anew);
        self.of_bound(anew).unwrap_or(false)
    }

    /// Lets go, at a whole look, what this node bound to the other
    /// end, a worker beside this one, that binds no more
    /// ([`Places::unbind_ahead`]): each session whose ahead file
    /// stands no longer, and every session of a hypha this machine
    /// gave that end since, as a carry's share does, which says its
    /// whole folder of the handover, or shares no longer. So what
    /// is kept of passes made over days doesn't grow. A mark that
    /// can't be taken away binds nothing, and is tried again as its
    /// folder is next bound in.
    fn unbind_spent(&self) {
        let sessions = |bound: &mut Bound| bound.hyphae.clone();
        let ledgers = self.places.ledgers();
        for (id, sessions) in self.of_bound(sessions).unwrap_or_default() {
            let spent = self.places.given(&self.other, &id) || !ledgers.shares(&id);
            let handover = self.places.own_handover(&self.machine, &id);
            for session in sessions {
                if spent || !ahead_stands(&handover, &session) {
                    let _ = self.places.unbind_ahead(&self.machine, &id, &session);
                }
            }
        }
    }

    /// What a whole look of a link between two workers does of
    /// ahead files, and nothing on any other link: lets go what this
    /// node bound to the other end that binds no more
    /// ([`Self::unbind_spent`]), and hears what that end said
    /// before this one took its writing ([`Self::hear_ahead_kept`]),
    /// returning what this end asks for.
    pub(super) fn ahead_looked_whole(&mut self) -> Vec<Say> {
        if !self.sibling() {
            return Vec::new();
        }
        self.unbind_spent();
        self.hear_ahead_kept()
    }

    /// The hash under which this end says `session`'s ahead file, of
    /// hypha `id`, to the other end, a worker beside this one: what
    /// the mark beside it holds as it stands, where this node bound
    /// that session to that end and the mark names it still.
    fn binds(&self, id: &str, session: &str) -> Option<String> {
        let bound = |bound: &mut Bound| bound.holds(id, session);
        let bound = self.of_bound(bound).unwrap_or(false);
        let handover = self.places.own_handover(&self.machine, id);
        bound
            .then(|| bound_to(&handover, session, &self.other))
            .flatten()
    }

    /// Whether file `key` of hypha `id` is a session's ahead file in
    /// this machine's own folder of the handover that this end says
    /// and sends to the other end, a worker beside this one, as
    /// `state`: its mark binds it to that end under that hash
    /// ([`Self::binds`]), or, for an ask, which names no hash, under
    /// any.
    fn says_ahead(&self, id: &str, key: &str, state: Option<&State>) -> bool {
        let ours = handover_of(&self.machine);
        let bound = session_of(key, &ours).and_then(|session| self.binds(id, session));
        bound.is_some_and(|hash| state.is_none_or(|state| state.hash.as_ref() == Some(&hash)))
    }

    /// The keys of the ahead files of hypha `id` this node bound to
    /// the other end, a worker beside this one, since this link last
    /// looked at the hypha: each is said at this look though it and
    /// its mark stand as they did, since it was last said, if ever,
    /// where nothing bound it.
    pub(super) fn ahead_bound_since(&self, id: &str) -> Vec<String> {
        let ours = handover_of(&self.machine);
        let unsaid = |bound: &mut Bound| bound.unsaid.remove(id).unwrap_or_default();
        let unsaid = self.of_bound(unsaid).unwrap_or_default();
        let key = |session: String| format!("{ours}{session}{AHEAD}");
        unsaid.into_iter().map(key).collect()
    }

    /// What of `says` leaves for the other end: all of it where that
    /// is no worker beside this one, and else what a carry's
    /// handover and a hypha's record let leave
    /// ([`Self::said_to_sibling`]), with each session's ahead file
    /// this end binds to it ([`Self::says_ahead`]), each one that
    /// end bound to this which this end took ([`Self::says_landed`])
    /// and each ask for one that end bound to this
    /// ([`Heard::asked`]).
    pub(super) fn said_beside(&self, says: Vec<Say>) -> Vec<Say> {
        if !self.sibling() {
            return says;
        }
        let theirs = handover_of(&self.other);
        let asked = |quest: &str, file: &str| {
            let heard = self.beside.as_deref().map(|beside| &beside.ahead);
            let session = session_of(file, &theirs);
            session.is_some_and(|session| heard.is_some_and(|all| all.asked(quest, session, None)))
        };
        let mut leaves = Vec::new();
        for say in says {
            match say {
                Say::Holds { quest, files } => {
                    let (mut ahead, rest): (BTreeMap<_, _>, BTreeMap<_, _>) =
                        files.into_iter().partition(|(key, state)| {
                            self.says_ahead(&quest, key, Some(state))
                                || self.says_landed(&quest, key, state)
                        });
                    let rest = Say::Holds {
                        quest: quest.clone(),
                        files: rest,
                    };
                    for said in self.said_to_sibling(vec![rest]) {
                        if let Say::Holds { files, .. } = said {
                            ahead.extend(files);
                        }
                    }
                    leaves.extend(beside_record::some_held(quest, ahead));
                }
                Say::File {
                    ref quest,
                    ref file,
                    ref state,
                    body: Some(_),
                    ..
                } if self.says_ahead(quest, file, Some(state)) => leaves.push(say),
                Say::Want {
                    ref quest,
                    ref file,
                    ..
                } if asked(quest, file) => leaves.push(say),
                say => leaves.extend(self.said_to_sibling(vec![say])),
            }
        }
        leaves
    }

    /// What of `say` this end hears: all of it where the other end
    /// is no worker beside this one, and else what a carry's
    /// handover and a hypha's record let in
    /// ([`Self::heard_of_sibling`]), with a session's ahead file
    /// that end bound to this one, where this end takes that
    /// machine's writing of the hypha ([`Self::ahead_heard`],
    /// [`Self::ahead_sent`]), and an ask for one this end binds to
    /// it ([`Self::says_ahead`]). Of a hypha whose handover is
    /// marked as taken from that end for a carry everything goes
    /// the carry's road, as before this. That an ahead file this
    /// end binds to that one landed there is heard before the rest
    /// ([`Self::hears_landed`]).
    pub(super) fn heard_beside(&mut self, say: Say) -> Option<Say> {
        if !self.sibling() {
            return Some(say);
        }
        let say = self.hears_landed(say)?;
        match say {
            Say::Holds { quest, files } if !self.takes_carry(&quest) => {
                let theirs = handover_of(&self.other);
                let none = files.is_empty();
                let (ahead, rest): (BTreeMap<_, _>, BTreeMap<_, _>) =
                    files.into_iter().partition(|(key, state)| {
                        state.hash.is_some() && session_of(key, &theirs).is_some()
                    });
                // A word of ahead files alone is all heard here: with
                // nothing left of it, the rest of the road hears none.
                let heard = if rest.is_empty() && !none {
                    None
                } else {
                    let rest = Say::Holds {
                        quest: quest.clone(),
                        files: rest,
                    };
                    self.heard_of_sibling(rest)
                };
                let mut files = match heard {
                    Some(Say::Holds { files, .. }) => files,
                    _ => BTreeMap::new(),
                };
                files.extend(self.ahead_heard(&quest, ahead));
                beside_record::some_held(quest, files)
            }
            Say::File {
                ref quest,
                ref file,
                ref state,
                body: Some(ref body),
                ..
            } if self.ahead_sent(quest, file, state, body) => Some(say),
            Say::Want {
                ref quest,
                ref file,
                ..
            } if self.says_ahead(quest, file, None) => Some(say),
            say => self.heard_of_sibling(say),
        }
    }

    /// Keeps `ahead`, the sessions' ahead files the other end, a
    /// worker beside this one, says it holds of hypha `id` in its
    /// own folder of the handover, and answers those this end asks
    /// for now: all of them where it takes that machine's writing of
    /// the hypha ([`Self::takes_record_beside`]) and the hypha's
    /// handover has a place here ([`Self::opens_handover`]), and
    /// none otherwise, each kept for the word that may stand later
    /// ([`Self::hear_ahead_kept`]).
    fn ahead_heard(&mut self, id: &str, ahead: BTreeMap<String, State>) -> BTreeMap<String, State> {
        if ahead.is_empty() {
            return ahead;
        }
        let asks = self.takes_record_beside(id) && self.opens_handover(id, &ahead);
        let theirs = handover_of(&self.other);
        let mut asked = BTreeMap::new();
        let Some(beside) = self.beside.as_mut() else {
            return asked;
        };
        for (key, state) in ahead {
            let Some(session) = session_of(&key, &theirs) else {
                continue;
            };
            beside.ahead.keep(id, session, state.clone(), asks);
            // Only one kept is asked for: a body is taken by what
            // was kept of its asking.
            if beside.ahead.asked(id, session, Some(&state)) {
                asked.insert(key, state);
            }
        }
        asked
    }

    /// Whether hypha `id`'s handover has a place on this machine for
    /// `files`, which the other end, a worker beside this one, holds
    /// of it: the hypha is shared here, taken up as that end's word
    /// of its record takes it up where it wasn't, with its handover
    /// among the folders of its scratch it shares. Where that fails
    /// the hypha is refused as one whose taking up fails is, the log
    /// saying why, and the files wait for a whole look.
    fn opens_handover(&mut self, id: &str, files: &BTreeMap<String, State>) -> bool {
        let folders = BTreeSet::from([HANDOVER.to_owned()]);
        let taken = self.take_up(id, &BTreeMap::new());
        match taken.and_then(|taken| self.share_scratch(id, &folders).map(|()| taken)) {
            Ok(taken) => taken,
            Err(error) => {
                self.refuse_holding(id, &error, files.clone());
                false
            }
        }
    }

    /// Whether `body`, sent by the other end, a worker beside this
    /// one, as file `key` of hypha `id` under `state`, is a
    /// session's ahead file this end takes on its mark: one in that
    /// end's own folder of the handover, which this end asked for
    /// under that hash ([`Heard::asked`]), of a hypha it takes that
    /// machine's writing of still, no longer than [`AHEAD_LARGEST`],
    /// and within what the hypha's handover may hold here
    /// ([`Self::past_with`]). Any other is the rest of the road's to
    /// hear, which takes none it didn't ask for.
    fn ahead_sent(&self, id: &str, key: &str, state: &State, body: &str) -> bool {
        let theirs = handover_of(&self.other);
        let Some(session) = session_of(key, &theirs) else {
            return false;
        };
        let heard = self.beside.as_deref().map(|beside| &beside.ahead);
        let asked = heard.is_some_and(|all| all.asked(id, session, Some(state)));
        let len = piece_len(body);
        let file = (id.to_owned(), key.to_owned());
        asked
            && !self.takes_carry(id)
            && self.takes_record_beside(id)
            && len <= AHEAD_LARGEST
            && self.past_with(&file, len).is_none()
    }

    /// Hears, at a whole look, each session's ahead file the other
    /// end, a worker beside this one, said before this end took that
    /// machine's writing of its hypha ([`Self::ahead_heard`]), where
    /// it takes it now, returning what this end asks for: that end
    /// says nothing twice, and the word may be made after it spoke.
    /// One of a hypha whose handover is marked as taken for a carry
    /// since is kept no more: the carry's gift has it said again
    /// with the rest.
    fn hear_ahead_kept(&mut self) -> Vec<Say> {
        let waits = |beside: &super::Beside| -> BTreeSet<String> {
            let unasked = beside.ahead.0.iter().filter(|(_, (_, asked))| !asked);
            unasked.map(|((id, _), _)| id.clone()).collect()
        };
        let waits = self.beside.as_deref().map(waits).unwrap_or_default();
        let theirs = handover_of(&self.other);
        let mut says = Vec::new();
        for id in waits {
            let carried = self.takes_carry(&id);
            if !carried && !self.takes_record_beside(&id) {
                continue;
            }
            let mut files = BTreeMap::new();
            if let Some(beside) = self.beside.as_mut() {
                let of = |file: &(String, String), asked: bool| file.0 == id && !asked;
                let kept = beside.ahead.0.iter();
                let kept = kept.filter(|(file, (_, asked))| of(file, *asked));
                files.extend(kept.map(|((_, session), (state, _))| {
                    (format!("{theirs}{session}{AHEAD}"), state.clone())
                }));
                if carried {
                    beside.ahead.0.retain(|file, (_, asked)| !of(file, *asked));
                }
            }
            if carried {
                continue;
            }
            let files = self.ahead_heard(&id, files);
            if files.is_empty() {
                continue;
            }
            let holds = Say::Holds {
                quest: id.clone(),
                files: files.clone(),
            };
            match self.answer(holds) {
                Ok(asked) => says.extend(asked),
                Err(error) => self.refuse_holding(&id, &error, files),
            }
        }
        says
    }
}
