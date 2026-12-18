//! The holds a session stood in before the one it stands in now.
//!
//! A window keeps the id of the hold it joined. A boot ends that
//! hold, the session comes back in another, and the line kept of
//! the old hold is taken away: from then nothing said which hold a
//! window's old id led to, and a join by it found nothing. On 10
//! December 2026 the person's buffers on another machine could not
//! be opened after his laptop booted, each naming a hold the boot
//! had ended.
//!
//! An old hold's id names one session for good, and the session's
//! row says the hold it stands in now. So the node keeps only that
//! the hold held the session: one file, `<id>.back`, in the folder
//! the lines are kept in, opened and judged as a line's folder is
//! ([`Kept::say_back`]). It is written before a line is taken away
//! where its session may be here again
//! ([`Shared::held_here_before`]): where the session stands in a
//! newer hold, whichever boot kept the line, and where the look
//! lets go a line an earlier boot left. So a row may say a hold no
//! boot ended: one that ended while its session went on in
//! another. The session's
//! row then says the ids, newest first and at most [`BEFORE_MOST`],
//! for as long as it says a hold ([`on_row`]), from what the node
//! read of the files as it started and at each look, and wrote
//! since ([`Book`]).
//!
//! A file stays while a line here names its session or a hold here
//! resumes it, so it outlasts the line's taking away, a node
//! started again and later boots. The look that keeps the lines
//! takes away one whose session has neither, one that reads as
//! nothing and the oldest past the bound, each [`SPARED`] or more
//! after it was written ([`Shared::before_swept`]). That look reads
//! the folder and the holds as they lie, never what the node
//! remembers of its sessions, so a node that has judged none yet
//! removes none for it.
//!
//! Knowing an old id grants nothing: the row names a hold, and a
//! join of that hold meets the judge every join meets. A starter's
//! end asked by an old id is led by the same file to the hold its
//! session stands in now ([`Kept::held_last`]), and meets there the
//! judge a starter's end meets ([`Shared::end_start`]). The same
//! file leads the other way for the cell that started a lane: once
//! this node has begun that cell's session again, the hold it asks
//! from is held to be the one its session came back in from the
//! hold the lane was sprouted from ([`Shared::came_back_from`]).
//! And it leads from the lane's own hold, where the node began the
//! lane's session again too, back to the hold the cell sprouted
//! ([`Shared::sprouted_whence`]).
//!
//! What is kept is the node's own word, and is held to that where
//! another account could write here. Nothing is kept from a line
//! that another account could have written; a file is believed
//! only where it and the folder it is opened in are the node's
//! account's own, with no bit that lets a group or another write
//! them ([`own_alone`]); and where the node comes to keep a hold that
//! a file already names another session for, or that doesn't read
//! or isn't its own, its word is laid over that file and the log
//! says so. None of this tells one writer under the node's own
//! account from another.

use std::collections::{HashMap, HashSet};
use std::io::{self, Read as _, Write as _};
use std::os::fd::{AsFd, OwnedFd};
use std::sync::{Mutex, PoisonError};
use std::time::Duration;

use rustix::fs::{AtFlags, Mode, OFlags};
use serde::{Deserialize, Serialize};

use super::Shared;
use super::comes_back::{Kept, Line};
use crate::carry::easing;
use crate::hold;
use crate::record::Session;
use crate::store::Store;

/// The most holds a row says its session stood in before: a window
/// outlives a few boots, and the oldest past this is dropped.
pub(super) const BEFORE_MOST: usize = 8;

/// The most bytes read of what is kept of one hold: a session's id
/// and a time, with room to spare.
const BACK_MOST: u64 = 1 << 10;

/// The most such files a look reads; the rest are left as they lie.
const BACKS_MOST: usize = 1024;

/// How long a file is left after it was written whatever its
/// session has here: its new hold may have no line yet, and a
/// folder that can't be listed for a minute reads as empty.
const SPARED: Duration = Duration::from_secs(600);

/// What is kept of a hold a session stood in before a boot.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Back {
    /// The session the hold held.
    session: String,
    /// When the node kept this, which orders a session's holds.
    when: String,
}

/// Whether what `open` is opened on is this node's account's own,
/// with no bit that lets its group or any other write it: what a
/// line's file and folder are asked by their names, asked here of
/// what was opened, whatever its name is given to meanwhile.
///
/// What it gives: on a machine whose sessions run as another
/// account than its node's, as an agents' machine's do, no session says
/// which session an old hold's id leads to by a file it wrote. Where both
/// run as one account, as on the person's own machine, it tells nothing
/// apart.
fn own_alone(open: &impl AsFd) -> bool {
    let own = rustix::process::geteuid().as_raw();
    rustix::fs::fstat(open).is_ok_and(|found| found.st_uid == own && found.st_mode & 0o022 == 0)
}

/// The name what is kept of the hold `id` lies under.
fn file(id: &str) -> String {
    format!("{id}.back")
}

impl Kept {
    /// Keeps that the hold `id` held `session`, with the lines, for
    /// a look or a node started later to read back: over nothing,
    /// through no link, in the folder as a line's write opens and
    /// judges it, its owner's alone to read and write. One kept
    /// already that is the node's own and names `session` stands as
    /// it is. Any other found there is taken away and this laid in
    /// its place, and what it named is answered: a hold's id names
    /// one session, and which is the node's to say. One that can't
    /// be written whole is taken away.
    ///
    /// What it gives: a window that kept a hold's id from before a
    /// boot can be led to the hold its session stands in now, and
    /// to no other by a file laid there ahead of the node.
    ///
    /// # Errors
    ///
    /// When `id` is none a hold could have, or the folder or the
    /// file can't be written, so nothing says what the hold held.
    pub(super) fn say_back(&self, id: &str, session: &str) -> io::Result<Option<Laid>> {
        if !hold::is_an_id(id) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "a hold's id names what it held",
            ));
        }
        let back = Back {
            session: session.to_owned(),
            when: jiff::Timestamp::now().to_string(),
        };
        let said = serde_json::to_vec(&back)?;
        let folder = self.made_open()?;
        let flags =
            OFlags::WRONLY | OFlags::CREATE | OFlags::EXCL | OFlags::NOFOLLOW | OFlags::CLOEXEC;
        let lay = || rustix::fs::openat(&folder, file(id), flags, Mode::from_raw_mode(0o600));
        let (made, over) = match lay() {
            Ok(made) => (made, None),
            Err(rustix::io::Errno::EXIST) => {
                let there = Self::back(&folder, id);
                if there.as_ref().is_some_and(|there| there.session == session) {
                    return Ok(None);
                }
                rustix::fs::unlinkat(&folder, file(id), AtFlags::empty())?;
                (lay()?, Some(Laid(there.map(|there| there.session))))
            }
            Err(error) => return Err(error.into()),
        };
        let written = std::fs::File::from(made).write_all(&said);
        if written.is_err() {
            let _ = rustix::fs::unlinkat(&folder, file(id), AtFlags::empty());
        }
        written.map(|()| over)
    }

    /// What is kept in `folder` of the hold `id`, where a plain
    /// file of at most [`BACK_MOST`] bytes there reads as it, and
    /// it and `folder` are the node's alone to write
    /// ([`own_alone`]): judged as they stand opened, so what is
    /// judged is what is read.
    fn back(folder: &OwnedFd, id: &str) -> Option<Back> {
        let flags = OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::CLOEXEC;
        let kept = rustix::fs::openat(folder, file(id), flags, Mode::empty()).ok()?;
        let kept = std::fs::File::from(kept);
        let about = kept.metadata().ok()?;
        if !about.is_file() || about.len() > BACK_MOST {
            return None;
        }
        if !own_alone(&kept) || !own_alone(folder) {
            return None;
        }
        let mut said = Vec::new();
        kept.take(BACK_MOST).read_to_end(&mut said).ok()?;
        serde_json::from_slice(&said).ok()
    }

    /// The session this node kept the hold `id` as having held, by
    /// its own word alone ([`Self::back`]): the one it held last,
    /// where its program took up more than one. None for an id no
    /// hold could have, and where nothing is kept of it.
    pub(super) fn held_last(&self, id: &str) -> Option<String> {
        if !hold::is_an_id(id) {
            return None;
        }
        let folder = self.there().ok().flatten()?;
        Self::back(&folder, id).map(|back| back.session)
    }

    /// Each hold the folder keeps as one a session stood in, at
    /// most [`BACKS_MOST`]: its id, what is kept of it where that
    /// reads and is the node's alone to write ([`Self::back`]),
    /// and whether it was written [`SPARED`] ago or longer.
    /// None where the folder isn't there or can't be listed.
    fn backs(&self) -> Vec<(String, Option<Back>, bool)> {
        let Ok(Some(folder)) = self.there() else {
            return Vec::new();
        };
        let Ok(entries) = rustix::fs::Dir::read_from(&folder) else {
            return Vec::new();
        };
        let mut all = Vec::new();
        for entry in entries.filter_map(Result::ok) {
            if all.len() == BACKS_MOST {
                break;
            }
            let name = entry.file_name().to_str().ok();
            let id = name.and_then(|name| name.strip_suffix(".back"));
            let Some(id) = id.filter(|id| hold::is_an_id(id)) else {
                continue;
            };
            let old = rustix::fs::statat(&folder, file(id), AtFlags::SYMLINK_NOFOLLOW)
                .ok()
                .and_then(|about| u64::try_from(about.st_mtime).ok())
                .and_then(|at| {
                    let written = std::time::UNIX_EPOCH + Duration::from_secs(at);
                    written.elapsed().ok()
                })
                .is_some_and(|age| age >= SPARED);
            all.push((id.to_owned(), Self::back(&folder, id), old));
        }
        all
    }

    /// Takes away what is kept of each hold of `ids`.
    fn unsay_backs(&self, ids: &[String]) {
        let Ok(Some(folder)) = self.there() else {
            return;
        };
        for id in ids.iter().filter(|id| hold::is_an_id(id)) {
            let _ = rustix::fs::unlinkat(&folder, file(id), AtFlags::empty());
        }
    }
}

/// What the node's word of a hold was laid over
/// ([`Kept::say_back`]): the session a file found there named, or
/// none where that file didn't read or wasn't the node's alone to
/// write.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct Laid(Option<String>);

/// What `backs` say, sorted: by session, the holds it stood in
/// before, newest first and at most [`BEFORE_MOST`], of the
/// sessions `here` says are this machine's to hold still; and the
/// holds whose file is to go, being written long enough ago and of
/// a session not here, past that bound, or read as nothing.
fn sorted(
    backs: Vec<(String, Option<Back>, bool)>,
    here: impl Fn(&str) -> bool,
) -> (HashMap<String, Vec<String>>, Vec<String>) {
    let mut by: HashMap<String, Vec<(Option<jiff::Timestamp>, String, bool)>> = HashMap::new();
    let mut gone = Vec::new();
    for (id, back, old) in backs {
        match back {
            Some(back) => {
                let when = back.when.parse::<jiff::Timestamp>().ok();
                by.entry(back.session).or_default().push((when, id, old));
            }
            None if old => gone.push(id),
            None => {}
        }
    }
    let mut kept = HashMap::new();
    for (session, mut holds) in by {
        // Newest first; one whose time can't be read is the oldest.
        holds.sort_by(|one, other| other.0.cmp(&one.0).then_with(|| one.1.cmp(&other.1)));
        let stays = here(&session);
        let mut ids = Vec::new();
        for (at, (_, id, old)) in holds.into_iter().enumerate() {
            if stays && at < BEFORE_MOST {
                ids.push(id);
            } else if old {
                gone.push(id);
            } else if at < BEFORE_MOST {
                ids.push(id);
            }
        }
        if !ids.is_empty() {
            kept.insert(session, ids);
        }
    }
    (kept, gone)
}

/// The holds each session of this machine stood in before, by
/// session, newest first, as its row says them: what the node read
/// of the files and what it wrote since.
#[derive(Debug, Default)]
pub(super) struct Book(Mutex<HashMap<String, Vec<String>>>);

impl Book {
    /// What each session's row says now.
    pub(super) fn all(&self) -> HashMap<String, Vec<String>> {
        let says = self.0.lock();
        says.unwrap_or_else(PoisonError::into_inner).clone()
    }

    /// Has the rows say `kept`, what the files say now.
    fn read(&self, kept: HashMap<String, Vec<String>>) {
        let says = self.0.lock();
        *says.unwrap_or_else(PoisonError::into_inner) = kept;
    }

    /// Has the row of `session` say the hold `id` first, the newest
    /// it stood in before, within the bound.
    fn add(&self, session: &str, id: &str) {
        let says = self.0.lock();
        let mut says = says.unwrap_or_else(PoisonError::into_inner);
        let ids = says.entry(session.to_owned()).or_default();
        if !ids.iter().any(|one| one == id) {
            ids.insert(0, id.to_owned());
            ids.truncate(BEFORE_MOST);
        }
    }
}

/// The holds the row of `session` says it stood in before, by
/// `book`: those of a session of `machine`, this one, that stands
/// in a hold now, that hold never among them, and none of one that
/// stands in none; of a session of another machine, what its row
/// already says, as a link carried it from that machine's node.
pub(super) fn on_row(
    book: &HashMap<String, Vec<String>>,
    session: &Session,
    machine: &str,
) -> Vec<String> {
    if session.machine != machine {
        // Its own machine's node's word, as its link carried it.
        return session.held_before.clone();
    }
    let Some(held) = session.held.as_deref() else {
        return Vec::new();
    };
    let ids = book.get(easing::id(session)).map(Vec::as_slice);
    let ids = ids.unwrap_or_default().iter();
    ids.filter(|id| id.as_str() != held).cloned().collect()
}

impl<S: Store> Shared<S> {
    /// Keeps that the hold of `line` held its session, before that
    /// line is taken away: so a node ended between the two leaves
    /// the line, and the look after does both again. Nothing is
    /// kept from a line another account could have written
    /// ([`Kept::own`]). Where it isn't kept, or the node's word was
    /// laid over another's, the log says so once, and the line is
    /// taken away all the same: a session is never held back for a
    /// window.
    ///
    /// What it gives: the session's row says the hold it stood in
    /// before for as long as it stands in a hold here.
    pub(super) fn held_here_before(&self, kept: &Kept, line: &Line) {
        let (id, session) = (&line.id, line.session.escape_debug());
        let nowhere = "a window that kept its id is led nowhere by it";
        let said = if kept.own(id) {
            match kept.say_back(id, &line.session) {
                Ok(over) => {
                    self.held_before.add(&line.session, id);
                    let Some(Laid(named)) = over else {
                        return;
                    };
                    let named = named.map_or_else(
                        || "read as nothing or wasn't this node's alone to write".to_owned(),
                        |other| {
                            let other = other.escape_debug();
                            format!("named {other} as the session that stood in it")
                        },
                    );
                    format!(
                        "what was kept of the hold {id} {named}, and this node keeps that \
                         {session} stood in it: its own word is laid over it"
                    )
                }
                Err(error) => format!(
                    "the hold {id} can't be kept as one {session} stood in before: {error}; \
                     {nowhere}"
                ),
            }
        } else {
            format!(
                "the line kept of the hold {id} isn't this node's account's alone to write, \
                 so it isn't kept as one {session} stood in before; {nowhere}"
            )
        };
        if self.unreadable.first(&said) {
            said!("{said}");
        }
    }

    /// Takes away `line`, whichever boot kept it, whose own hold
    /// lies no more and whose session stands in the hold `newer`
    /// here since, keeping first that its hold held it
    /// ([`Self::held_here_before`]).
    pub(super) fn stands_in_newer(&self, kept: &Kept, line: &Line, newer: &str) {
        self.held_here_before(kept, line);
        let why = format!("its session stands in the hold {newer} since");
        self.forget(kept, line, &why);
    }

    /// Reads what `kept` holds of the holds sessions stood in
    /// before into the book, at a look that read `lines` there, and
    /// takes away each that is to go ([`sorted`]): a session is
    /// this machine's to hold still while a line names it or a hold
    /// lying here resumes it.
    pub(super) fn before_swept(&self, kept: &Kept, lines: &[Line]) {
        let backs = kept.backs();
        if backs.is_empty() {
            return self.held_before.read(HashMap::new());
        }
        let lying = hold::held(&self.held);
        let named: HashSet<&str> = lines.iter().map(|line| line.session.as_str()).collect();
        let here = |session: &str| {
            let resumes = |held: &hold::Held| hold::turn::resumes(&held.command, session);
            named.contains(session) || lying.iter().any(resumes)
        };
        let (says, gone) = sorted(backs, here);
        kept.unsay_backs(&gone);
        self.held_before.read(says);
    }

    /// Whether the session this node itself began again in the hold
    /// `now` stood before in the hold `old`, so that a lane sprouted
    /// from `old` is still its cell's to end, by what this node
    /// alone keeps:
    ///
    /// - nothing lies here as `old`, whose own session would else
    ///   be the one to ask from it;
    /// - what the node wrote of `old` before it took that hold's
    ///   line away names the session it held last
    ///   ([`Kept::held_last`]);
    /// - and the book of starts keeps `now` as this node's own
    ///   return of that very session, after a boot or as a regrow
    ///   asked ([`super::starts::Starts::returned_in`]).
    ///
    /// What a session says of itself is none of these, its address
    /// least of all. A hold a hand, a carry's arrival or a cell's
    /// start began on that session is no return of the node's own,
    /// and a hold nothing is kept of leads nowhere: each is told
    /// apart in the log alone, which says why, so whoever asks
    /// learns nothing of another cell's holds by asking.
    ///
    /// What it gives: a cell its node began again still ends the
    /// lanes it sprouted from the hold it stood in before.
    pub(super) fn came_back_from(&self, old: &str, now: &str) -> bool {
        let stood = self.kept_holds().held_last(old);
        let returned = self.starts.returned_in(now, &self.machine);
        let why = match (&stood, &returned) {
            _ if hold::lies(&self.held, old).unwrap_or(true) => {
                "a hold still lies here as it, or can't be looked for"
            }
            (None, _) => "this node kept no session that it held",
            (_, None) => "the book keeps the asking hold as no return of this node's own",
            (Some(stood), Some(returned)) if stood != returned => {
                "the session it held is not the one this node brought back in the asking hold"
            }
            _ => {
                said!("the session this node began again in {now} stood in {old} before");
                return true;
            }
        };
        said!("the session in {now} isn't held to have stood in {old} before: {why}");
        false
    }

    /// The hold the book says `cell` sprouted the lane held as
    /// `held` on `on` from, where `booked` names who started each
    /// hold: the one that lane's own start keeps, or, of a lane
    /// held here that keeps none, being this node's own return of a
    /// session, the one kept by the start of a hold `cell` sprouted
    /// here that the lane's session stood in before, by the three
    /// things the node alone keeps ([`Self::came_back_from`], asked
    /// of the lane's two holds as it is of its starter's). None of
    /// any other hold, and why is said in the log alone.
    ///
    /// What it gives: a node that starts again begins a lane again
    /// as it does the cell that sprouted it, and that cell still
    /// ends the lane by the hold the node tells it of.
    pub(super) fn sprouted_whence(
        &self,
        booked: &super::starts::Starters,
        on: &str,
        held: &str,
        cell: &str,
    ) -> Option<String> {
        let mut sprouted = self.starts.sprouted(on);
        if let Some(from) = sprouted.remove(held) {
            return Some(from);
        }
        let returned = self.starts.returned_in(held, on);
        let session = returned.filter(|_| on == self.machine)?;
        let kept = self.kept_holds();
        let its = |old: &str| {
            let by = booked.of(on, old);
            by.is_some_and(|by| by.eq_ignore_ascii_case(cell))
                && kept.held_last(old).as_ref() == Some(&session)
        };
        let (old, from) = sprouted.into_iter().find(|(old, _)| its(old))?;
        self.came_back_from(&old, held).then_some(from)
    }

    /// Reads the files into the book as the node starts, taking
    /// none away: before its first judgement of its sessions, so a
    /// row says them from the node's first answer.
    pub(super) fn before_read(&self) {
        let (says, _) = sorted(self.kept_holds().backs(), |_| true);
        self.held_before.read(says);
    }
}
