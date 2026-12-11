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
//! ([`Kept::say_back`]). It is written before a line an earlier
//! boot left is taken away where its session may be here again
//! ([`Shared::held_here_before`]): where the session stands in a
//! newer hold, and where the look lets its line go. The session's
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
//! join of that hold meets the judge every join meets.

use std::collections::{HashMap, HashSet};
use std::io::{self, Read as _, Write as _};
use std::os::fd::OwnedFd;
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

/// The name what is kept of the hold `id` lies under.
fn file(id: &str) -> String {
    format!("{id}.back")
}

impl Kept {
    /// Keeps that the hold `id` held `session`, with the lines, for
    /// a look or a node started later to read back: over nothing,
    /// through no link, in the folder as a line's write opens and
    /// judges it, its owner's alone to read and write. One kept
    /// already stands as it is: a hold's id names one session. One
    /// that can't be written whole is taken away.
    ///
    /// What it gives: a window that kept a hold's id from before a
    /// boot can be led to the hold its session stands in now.
    ///
    /// # Errors
    ///
    /// When `id` is none a hold could have, or the folder or the
    /// file can't be written, so nothing says what the hold held.
    pub(super) fn say_back(&self, id: &str, session: &str) -> io::Result<()> {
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
        let made = match rustix::fs::openat(&folder, file(id), flags, Mode::from_raw_mode(0o600)) {
            Ok(made) => made,
            Err(rustix::io::Errno::EXIST) => return Ok(()),
            Err(error) => return Err(error.into()),
        };
        let written = std::fs::File::from(made).write_all(&said);
        if written.is_err() {
            let _ = rustix::fs::unlinkat(&folder, file(id), AtFlags::empty());
        }
        written
    }

    /// What is kept in `folder` of the hold `id`, where a plain
    /// file of at most [`BACK_MOST`] bytes there reads as it.
    fn back(folder: &OwnedFd, id: &str) -> Option<Back> {
        let flags = OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::CLOEXEC;
        let kept = rustix::fs::openat(folder, file(id), flags, Mode::empty()).ok()?;
        let kept = std::fs::File::from(kept);
        let about = kept.metadata().ok()?;
        if !about.is_file() || about.len() > BACK_MOST {
            return None;
        }
        let mut said = Vec::new();
        kept.take(BACK_MOST).read_to_end(&mut said).ok()?;
        serde_json::from_slice(&said).ok()
    }

    /// Each hold the folder keeps as one a session stood in, at
    /// most [`BACKS_MOST`]: its id, what is kept of it where that
    /// reads, and whether it was written [`SPARED`] ago or longer.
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
/// in a hold now, that hold never among them; none of any other.
pub(super) fn on_row(
    book: &HashMap<String, Vec<String>>,
    session: &Session,
    machine: &str,
) -> Vec<String> {
    let (true, Some(held)) = (session.machine == machine, session.held.as_deref()) else {
        return Vec::new();
    };
    let ids = book.get(easing::id(session)).map(Vec::as_slice);
    let ids = ids.unwrap_or_default().iter();
    ids.filter(|id| id.as_str() != held).cloned().collect()
}

impl<S: Store> Shared<S> {
    /// Keeps that the hold of `line`, one an earlier boot left, held
    /// its session, before that line is taken away: so a node ended
    /// between the two leaves the line, and the look after does
    /// both again. Where it can't be kept the log says so once, and
    /// the line is taken away all the same: a session is never held
    /// back for a window.
    ///
    /// What it gives: the session's row says the hold a boot ended
    /// it in for as long as it stands in a hold here.
    pub(super) fn held_here_before(&self, kept: &Kept, line: &Line) {
        match kept.say_back(&line.id, &line.session) {
            Ok(()) => self.held_before.add(&line.session, &line.id),
            Err(error) => {
                let unkept = format!(
                    "the hold {} can't be kept as one {} stood in before: {error}; a window \
                     that kept its id is led nowhere by it",
                    line.id,
                    line.session.escape_debug()
                );
                if self.unreadable.first(&unkept) {
                    said!("{unkept}");
                }
            }
        }
    }

    /// Takes away `line`, one an earlier boot left whose session
    /// stands in the hold `newer` here since, keeping first that
    /// its hold held it ([`Self::held_here_before`]).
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

    /// Reads the files into the book as the node starts, taking
    /// none away: before its first judgement of its sessions, so a
    /// row says them from the node's first answer.
    pub(super) fn before_read(&self) {
        let (says, _) = sorted(self.kept_holds().backs(), |_| true);
        self.held_before.read(says);
    }
}
