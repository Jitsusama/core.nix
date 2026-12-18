//! Where and how a session a boot ended begins again: its folder,
//! and the tree its machine cut it, where its line keeps one.
//!
//! On a machine that cuts trees a start carrying a zone goes within
//! words that cut a tree and enter it before its command runs
//! ([`super::cut`]), so its session runs in the tree's zone while
//! its hold's folder is where its launcher began, on an agents' machine the
//! worker's home. A line kept that folder alone, so a boot's return
//! began pi's resume there: pi found the session's log under another
//! folder and asked, of a terminal nobody was at, whether to fork
//! it. The node now keeps the tree of each hold it cuts one for
//! with the lines of its holds ([`Kept::say_tree`]), the line keeps
//! it, and the start that brings the session back goes within the
//! cut by the kept name, so the cut takes up the tree that stands
//! and pi resumes in it.
//!
//! The tree is written before the holder starts, `<id>.tree` in the
//! folder the lines are kept in, opened and judged as a line's
//! folder is, and read from nowhere else. Until 10 December 2026 it
//! lay beside the hold, in a folder a fenced command of the node's
//! own account can write on a machine where a session writes its
//! own files there: a tree laid there for any hold was believed
//! after a boot. It goes at the look that finds its hold lying here
//! no longer, [`UNHELD_SPARED`] or more after it was written
//! ([`Kept::trees_gone`]): the line carries the tree by then, or no
//! line was ever kept to begin.
//!
//! The kept name is given to a program run as the session's account,
//! so it is believed only of a line no other account could have
//! written, in the shape a node makes one, with a zone a cut may be
//! given; any other line with a tree begins its session nowhere,
//! since anywhere but its tree pi would ask whether to fork it. The
//! name rides the node's own clone that asks the start, matched by
//! its command word for word ([`TreeKept`]): no client's ask can
//! name a tree. A line whose hold was marked as begun with no tree
//! ([`crate::hold::stood`]) begins as it always did.
//!
//! A start's answer says the tree kept so ([`Shared::tree_said`]),
//! and a sprout's, which waits for a session of its start, says none
//! where the hold was marked as begun with none by then
//! ([`Shared::entered`]).
//!
//! A start is answered as started once its holder holds, and words
//! that can cut no tree run no command and end their hold: the line
//! then reads as begun, with no session there. The node can't see a
//! cut fail, so a look [`UNENTERED`] on judges it by the session's
//! presence ([`Shared::tree_unentered`]). One written here before
//! the begin and none since, with no hold here resuming it, says
//! its command never ran: the line is marked as waiting, with why,
//! and is asked again on the wait a refusal that may pass rides
//! ([`super::begins_again`]). One written since says it ran, and
//! what became of it after is its person's: a session quit is
//! begun by no look. Where none is here the look says once that it
//! can't tell, and asks nothing.

use std::io::{self, Read as _, Write as _};
use std::path::{Component, Path, PathBuf};
use std::sync::PoisonError;
use std::time::Duration;

use rustix::fs::{AtFlags, Mode, OFlags};

use super::comes_back::{Again, Kept, Line};
use super::{Shared, begins_again, cut};
use crate::carry::easing;
use crate::hold;
use crate::record::{Session, State};
use crate::store::Store;
use crate::wire::{CutTree, Started};

/// The tree the runs of a hold are cut, as its node gave it to the
/// program that cuts one: by the name the node made for the hold's
/// first start, or kept from the hold its session stood in before,
/// and what it is cut of, as a start's answer says one.
pub(super) use crate::wire::CutTree as Tree;

/// The most bytes read of what is kept of a tree: a name and a zone
/// of plain parts, with room to spare.
const TREE_MOST: u64 = 8 << 10;

/// How long a tree kept for a hold that doesn't lie here is left:
/// far longer than a holder is given to hold, since a tree is kept
/// before its holder starts.
const UNHELD_SPARED: Duration = Duration::from_secs(600);

/// The name the tree of the hold `id` is kept under.
fn file(id: &str) -> String {
    format!("{id}.tree")
}

impl Kept {
    /// Keeps `cut` as the tree the runs of the hold `id` are cut,
    /// with the lines, for [`Self::tree_of`] to read back: over
    /// nothing, through no link, in the folder as a line's write
    /// opens and judges it, its owner's alone to read and write.
    /// One that can't be written whole is taken away, so a part of
    /// it never names a tree.
    ///
    /// What it gives: the node knows which tree a hold's session
    /// runs in from before its holder starts, by its own word, kept
    /// where no fenced command writes.
    ///
    /// # Errors
    ///
    /// When `id` is none a hold could have, or the folder or the
    /// file can't be written, so nothing says which tree it is.
    pub(super) fn say_tree(&self, id: &str, cut: &Tree) -> io::Result<()> {
        if !hold::is_an_id(id) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "a hold's id names its tree",
            ));
        }
        let said = serde_json::to_vec(cut)?;
        let folder = self.made_open()?;
        let flags =
            OFlags::WRONLY | OFlags::CREATE | OFlags::EXCL | OFlags::NOFOLLOW | OFlags::CLOEXEC;
        let made = rustix::fs::openat(&folder, file(id), flags, Mode::from_raw_mode(0o600))?;
        let written = std::fs::File::from(made).write_all(&said);
        if written.is_err() {
            let _ = rustix::fs::unlinkat(&folder, file(id), AtFlags::empty());
        }
        written
    }

    /// Takes away what [`Self::say_tree`] kept of the hold `id`, as
    /// where its holder never held.
    pub(super) fn unsay_tree(&self, id: &str) {
        if let (true, Ok(Some(folder))) = (hold::is_an_id(id), self.there()) {
            let _ = rustix::fs::unlinkat(&folder, file(id), AtFlags::empty());
        }
    }

    /// The tree kept of the hold `id` ([`Self::say_tree`]); none
    /// where none was kept, as of a hold cut no tree, or where what
    /// lies there is no plain file of at most [`TREE_MOST`] bytes
    /// that reads as one, or the folder isn't one this node reads
    /// lines from.
    pub(super) fn tree_of(&self, id: &str) -> Option<Tree> {
        let folder = self.there().ok()?.filter(|_| hold::is_an_id(id))?;
        let flags = OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::CLOEXEC;
        let kept = rustix::fs::openat(&folder, file(id), flags, Mode::empty()).ok()?;
        let kept = std::fs::File::from(kept);
        let about = kept.metadata().ok()?;
        if !about.is_file() || about.len() > TREE_MOST {
            return None;
        }
        let mut said = Vec::new();
        kept.take(TREE_MOST).read_to_end(&mut said).ok()?;
        serde_json::from_slice(&said).ok()
    }

    /// Takes away each tree kept of a hold that doesn't lie in
    /// `held` and was written [`UNHELD_SPARED`] ago or longer: its
    /// line carries the tree by then, or it never had a line. A
    /// younger one may be of a start whose holder has yet to hold,
    /// and one whose hold or age can't be looked at is left, as it
    /// may stand.
    pub(super) fn trees_gone(&self, held: &Path) {
        let Ok(Some(folder)) = self.there() else {
            return;
        };
        let Ok(entries) = rustix::fs::Dir::read_from(&folder) else {
            return;
        };
        for entry in entries.filter_map(Result::ok) {
            let name = entry.file_name().to_str().ok();
            let id = name.and_then(|name| name.strip_suffix(".tree"));
            let gone = |id: &&str| hold::is_an_id(id) && matches!(hold::lies(held, id), Ok(false));
            let Some(id) = id.filter(gone) else {
                continue;
            };
            let old = rustix::fs::statat(&folder, file(id), AtFlags::SYMLINK_NOFOLLOW)
                .ok()
                .and_then(|about| u64::try_from(about.st_mtime).ok())
                .and_then(|at| {
                    let written = std::time::UNIX_EPOCH + Duration::from_secs(at);
                    written.elapsed().ok()
                })
                .is_some_and(|age| age >= UNHELD_SPARED);
            if old {
                let _ = rustix::fs::unlinkat(&folder, file(id), AtFlags::empty());
            }
        }
    }
}

/// The tree a start this node asks of itself is cut by name: the one
/// its line kept, for the start whose command is `command` word for
/// word and no other.
pub(super) struct TreeKept {
    /// The start's command, word for word.
    pub command: Vec<String>,
    /// The name the tree it ran in was cut by.
    pub name: String,
}

/// Why a line naming a tree no node here could have named begins
/// nothing.
const UNFIT: &str = "its line says it ran in a tree whose name, or what it was cut of, no node \
                     here gives one, so it is begun in no tree, and nowhere in its place, where \
                     pi would ask whether to fork it";

/// Why a line naming a tree that another account could have written
/// begins nothing.
const OPEN: &str = "its line says it ran in a tree, and the line or its folder could be \
                    written by another account than this node's, so it is begun in no tree \
                    it names, and nowhere in its place";

/// How long after a line was begun again in a tree a look says its
/// session isn't here: past the minutes a cold cut takes and the
/// minute a program quitting unasked is started again in.
const UNENTERED: jiff::SignedDuration = jiff::SignedDuration::from_mins(10);

/// The folder the session of `line` is begun in and, where it ran
/// in a tree its machine cut, that tree. The folder is the one it
/// said it ran in, where that is the folder its hold's program
/// started in or lies within it, and otherwise that folder: what a
/// session says of its folder is its own word, and a start here is
/// held to no folder but the one it names, so a session is begun
/// nowhere its hold didn't already reach. Where sessions run
/// `apart`, as an account of their own, that account is what holds
/// a start and its folder is only where its program begins, which
/// a launcher may move: a carry's arrival is held in that account's
/// home and stands in a tree its harness cut, which no line keeps.
/// So there a line no other account could have written
/// ([`Kept::own`]), keeping no tree and no mark, is begun in the
/// folder its session said, whole and with no step upward, wherever
/// that lies: at its hold's, pi would find its log under another
/// folder and ask whether to fork it. One that ran in a tree is
/// begun where its hold's program started, as its first start was,
/// and the cut enters the tree from there. A line marked as begun
/// with no tree has none.
///
/// What it gives: a session that ran in a cut tree is begun again
/// in that tree or not at all, and one a launcher moved is begun
/// where it stood.
///
/// # Errors
///
/// Why the session begins nowhere, where its line names a tree
/// that isn't believed: `kept` holds the line where another account
/// could have written it, or its name, or what it is cut of, is
/// none a node here gives a cut.
pub(super) fn place(
    kept: &Kept,
    line: &Line,
    apart: bool,
) -> Result<(PathBuf, Option<Tree>), String> {
    let Some(tree) = line.tree.as_ref().filter(|_| !line.treeless) else {
        let moved = apart && !line.treeless && kept.own(&line.id);
        let within = |cwd: &&PathBuf| {
            (cwd.starts_with(&line.folder) || (moved && cwd.is_absolute()))
                && !cwd.components().any(|part| part == Component::ParentDir)
        };
        let folder = (line.cwd.as_ref().filter(within)).map_or_else(|| &line.folder, |cwd| cwd);
        return Ok((folder.clone(), None));
    };
    if !kept.own(&line.id) {
        return Err(OPEN.to_owned());
    }
    let as_cut = tree.asked().and_then(|asked| cut::of::of(&asked));
    let as_cut = as_cut.map(|of| of.named(tree.name.clone()));
    if !crate::sprout::is_sprout_id(&tree.name) || as_cut.as_ref() != Some(tree) {
        return Err(UNFIT.to_owned());
    }
    Ok((line.folder.clone(), Some(tree.clone())))
}

/// What `machine` refuses a start that resumes a session in the
/// tree `name` where it cuts none now: begun where its launcher
/// stands, pi would ask whether to fork the session.
fn uncut(machine: &str, name: &str) -> String {
    format!(
        "{machine} cuts no tree for a start now, so one that resumes a session in the tree \
         {name} begins nowhere: where its launcher stands pi would ask whether to fork it"
    )
}

impl<S: Store> Shared<S> {
    /// What the line of `hold` keeps of its tree, given the line
    /// `before` of the same session there, if any: the tree that
    /// line kept, else the one this node kept as it started the
    /// hold ([`Kept::tree_of`]), and whether the hold was marked as
    /// begun with no tree ([`hold::stood`]) at this look or one
    /// before.
    pub(super) fn tree_kept_of(
        &self,
        hold: &hold::Held,
        before: Option<&Line>,
    ) -> (Option<Tree>, bool) {
        let tree = (before.and_then(|line| line.tree.clone()))
            .or_else(|| self.kept_holds().tree_of(&hold.id));
        let marked = || {
            hold::stood::stood(&self.held, &hold.id)
                .symlink_metadata()
                .is_ok()
        };
        (tree, before.is_some_and(|line| line.treeless) || marked())
    }

    /// The tree the answer of the start that began the hold `held`
    /// says: the one kept with the lines of this node's holds
    /// ([`Kept::tree_of`]), by the name its cut is given, so a tree
    /// that couldn't be kept, which no line will name, is said by
    /// none, as is that of a hold whose runs are cut none.
    pub(super) fn tree_said(&self, held: &str) -> Option<CutTree> {
        self.kept_holds().tree_of(held)
    }

    /// `started`, as a sprout is answered it once a session of it is
    /// proved present: saying no tree where its hold here is marked
    /// as begun with none ([`hold::stood`]), as the words that cut
    /// one have it marked where the cut fails, since its session
    /// then stands where its launcher was asked to begin it. One
    /// started on another machine is as that machine's node answered
    /// its start, before its cut ran: nothing here reads that
    /// machine's mark.
    pub(super) fn entered(&self, mut started: Started) -> Started {
        let mark = hold::stood::stood(&self.held, &started.held);
        if started.machine == self.machine && mark.symlink_metadata().is_ok() {
            started.tree = None;
        }
        started
    }

    /// The name the tree of a start of `command` on `machine` is
    /// cut by, where this is the node's own ask to begin a session
    /// again in the tree its line kept: none for every other start,
    /// whose tree is named afresh. Such a start begins in that tree
    /// or nowhere, so where the machine `cuts` none for it now it is
    /// refused ([`uncut`]), which its asker asks again as any
    /// refusal that may pass.
    pub(super) fn tree_named(
        &self,
        command: &[String],
        cuts: bool,
        machine: &str,
    ) -> Result<Option<&str>, String> {
        let kept = (self.tree_kept.as_deref()).filter(|kept| kept.command == command);
        match kept {
            Some(kept) if !cuts => Err(uncut(machine, &kept.name)),
            kept => Ok(kept.map(|kept| kept.name.as_str())),
        }
    }

    /// Judges `line`, a line of a boot before `boot` that was begun
    /// again in `boot` in the tree it keeps and whose session
    /// doesn't run here [`UNENTERED`] after, as the look at `now`
    /// finds among `sessions`. Where each presence of it here was
    /// written before that begin and no hold here resumes it, its
    /// command never ran: the line is marked in `kept` as asked
    /// again ([`Self::asks_uncut`]). Where one was written since,
    /// it ran, and nothing is marked or said. Where none is here,
    /// or a time can't be read, the log says once that nothing
    /// here tells whether it ran, and that it isn't asked again.
    /// A line this run couldn't mark on its disk is left to what
    /// the run remembers of it.
    ///
    /// What it gives: a session whose tree couldn't be cut at one
    /// look comes back at a later one, and a session its person
    /// ended is begun by none.
    pub(super) fn tree_unentered(
        &self,
        kept: &Kept,
        line: &Line,
        boot: &str,
        sessions: &[Session],
        now: jiff::Timestamp,
    ) {
        let begun = (line.again.as_ref())
            .filter(|again| again.boot == boot && again.why.is_none() && !line.treeless);
        let Some((tree, again)) = line.tree.as_ref().zip(begun) else {
            return;
        };
        let at = again.at.parse::<jiff::Timestamp>().ok();
        if at.is_some_and(|at| now.duration_since(at) < UNENTERED) {
            return;
        }
        // A row the node made of the line itself is no presence's
        // word of when its session was last here.
        let own = |one: &&Session| {
            one.machine == self.machine
                && easing::id(one) == line.session
                && crate::carry::session_id(one).is_some()
        };
        let lives = |one: &Session| matches!(one.state, State::Busy | State::Idle);
        let paced = self.begun_again.unkept.lock();
        let paced = (paced.unwrap_or_else(PoisonError::into_inner)).contains_key(&line.id);
        if paced || sessions.iter().filter(own).any(lives) {
            return;
        }
        // When its machine last wrote each presence of it here.
        let written: Vec<_> = (sessions.iter().filter(own))
            .map(|one| one.at.parse::<jiff::Timestamp>().ok())
            .collect();
        let since = match at {
            Some(at) if !written.is_empty() && written.iter().all(Option::is_some) => {
                Some(written.iter().flatten().any(|written| *written >= at))
            }
            _ => None,
        };
        match since {
            Some(true) => {}
            Some(false) => {
                let resumes = |held: &hold::Held| hold::turn::resumes(&held.command, &line.session);
                if !hold::held(&self.held).iter().any(resumes) {
                    self.asks_uncut(kept, line, tree, (boot, now));
                }
            }
            None => {
                let unknown = format!(
                    "{}, begun again at {} in the tree {} cut for {}, isn't here ten minutes \
                     on, and no presence of it here says whether it ran since: its command \
                     runs only once that tree is entered, so where it couldn't be cut nothing \
                     ran. It isn't asked again before this machine next boots",
                    line.session.escape_debug(),
                    again.at.escape_debug(),
                    tree.name.escape_debug(),
                    tree.cut_of().escape_debug()
                );
                if self.unreadable.first(&unknown) {
                    said!("{unknown}");
                }
            }
        }
    }

    /// Marks `line` in `kept` as asked again in `boot`: its session,
    /// begun again in `tree`, never ran
    /// ([`Self::asks_once_more`]).
    fn asks_uncut(
        &self,
        kept: &Kept,
        line: &Line,
        tree: &Tree,
        (boot, now): (&str, jiff::Timestamp),
    ) {
        let why = format!(
            "its tree {} wasn't entered: ten minutes after it was begun again it isn't \
             here, no hold here resumes it and its presence here was last written before \
             that, so its command never ran",
            tree.name.escape_debug()
        );
        self.asks_once_more(kept, line, why, (boot, now));
    }

    /// Marks `line` in `kept` as asked again in `boot`, for `why`:
    /// its session was begun again and never ran. The mark is a
    /// refusal that may pass, as [`begins_again`] keeps one: why,
    /// the time `now`, this machine's state, and one wait more
    /// than the line has been so marked before (`uncut`), since a
    /// begin between two marks keeps no count of its own. The look
    /// that finds that wait over asks it again, and this run asks
    /// it once more though it asked it before. Where the mark
    /// can't be written the run paces the line by what it
    /// remembers, as it does a refusal it couldn't keep. The log
    /// says the mark once for a session and a why while this node
    /// runs.
    pub(super) fn asks_once_more(
        &self,
        kept: &Kept,
        line: &Line,
        why: String,
        (boot, now): (&str, jiff::Timestamp),
    ) {
        let session = line.session.escape_debug();
        let told = format!(
            "{session}, which the boot before this one ended in the hold {}, isn't begun \
             again yet, and is asked again while this boot lasts: {why}",
            line.id
        );
        if self.unreadable.first(&told) {
            said!("{told}");
        }
        let uncut = line.uncut.unwrap_or(0).saturating_add(1);
        let again = Again {
            boot: boot.to_owned(),
            at: now.to_string(),
            why: Some(why),
            waits: uncut,
            state: Some(begins_again::state_of(&self.measure())),
        };
        let marked = Line {
            again: Some(again.clone()),
            uncut: Some(uncut),
            ..line.clone()
        };
        let unkept = kept.keep(&marked).err();
        if let Some(error) = &unkept {
            let lost = format!(
                "that {session} is asked again can't be kept on its line, so a node started \
                 again before this machine next boots doesn't ask it: {error}"
            );
            if self.unreadable.first(&lost) {
                said!("{lost}");
            }
        }
        let asked = self.begun_again.asked.lock();
        asked
            .unwrap_or_else(PoisonError::into_inner)
            .remove(&line.id);
        let paced = self.begun_again.unkept.lock();
        let mut paced = paced.unwrap_or_else(PoisonError::into_inner);
        if unkept.is_some() {
            paced.insert(line.id.clone(), again);
        } else {
            paced.remove(&line.id);
        }
    }
}
