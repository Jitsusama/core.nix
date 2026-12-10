//! Where and how a session a boot ended begins again: its folder,
//! and the tree its machine cut it, where its line keeps one.
//!
//! On a machine that cuts trees a start carrying a zone goes within
//! words that cut a tree and enter it before its command runs
//! ([`super::cut`]), so its session runs in the tree's zone while
//! its hold's folder is where its launcher began, on a room the
//! worker's home. A line kept that folder alone, so a boot's return
//! began pi's resume there: pi found the session's log under another
//! folder and asked, of a terminal nobody was at, whether to fork
//! it. The node now says the tree beside each hold it cuts one for
//! ([`crate::hold::tree`]), the line keeps it, and the start that
//! brings the session back goes within the cut by the kept name, so
//! the cut takes up the tree that stands and pi resumes in it.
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
//! A start is answered as started once its holder holds, and words
//! that can cut no tree run no command: the line then reads as
//! begun, with no session there, and nothing asks it again that
//! boot. The node can't see a cut fail, so a look says it once of a
//! line begun in a tree whose session isn't here [`UNENTERED`] on
//! ([`Shared::tree_unentered`]); it delays and retries nothing.

use std::path::{Component, PathBuf};

use super::comes_back::{Kept, Line};
use super::{Shared, cut, stands};
use crate::carry::easing;
use crate::hold::Tree;
use crate::record::Session;
use crate::store::Store;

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
const UNFIT: &str = "its line says it ran in a tree whose name or zone no node here gives one, \
                     so it is begun in no tree, and nowhere in its place, where pi would ask \
                     whether to fork it";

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
/// nowhere its hold didn't already reach. One that ran in a tree is
/// begun where its hold's program started, as its first start was,
/// and the cut enters the tree from there. A line marked as begun
/// with no tree has none.
///
/// What it gives: a session that ran in a cut tree is begun again
/// in that tree or not at all.
///
/// # Errors
///
/// Why the session begins nowhere, where its line names a tree
/// that isn't believed: `kept` holds the line where another account
/// could have written it, or its name or zone is none a node here
/// gives a cut.
pub(super) fn place(kept: &Kept, line: &Line) -> Result<(PathBuf, Option<Tree>), String> {
    let Some(tree) = line.tree.as_ref().filter(|_| !line.treeless) else {
        let within = |cwd: &&PathBuf| {
            cwd.starts_with(&line.folder)
                && !cwd.components().any(|part| part == Component::ParentDir)
        };
        let folder = (line.cwd.as_ref().filter(within)).map_or_else(|| &line.folder, |cwd| cwd);
        return Ok((folder.clone(), None));
    };
    if !kept.own(&line.id) {
        return Err(OPEN.to_owned());
    }
    if !crate::sprout::is_sprout_id(&tree.name) || !cut::is_a_zone(&tree.zone) {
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

    /// Says once in the log that the session of `line`, a line of a
    /// boot before `boot` that was begun again in `boot` in the tree
    /// it keeps, isn't among `sessions` here [`UNENTERED`] after, as
    /// the look at `now` finds. It reads the line and delays
    /// nothing.
    ///
    /// What it gives: a session that reads as begun and isn't is
    /// named in the log, with that nothing asks it again this boot.
    pub(super) fn tree_unentered(
        &self,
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
        let lately = (again.at.parse::<jiff::Timestamp>())
            .is_ok_and(|at| now.duration_since(at) < UNENTERED);
        let here = (sessions.iter()).any(|one| {
            one.machine == self.machine && stands(one) && easing::id(one) == line.session
        });
        if lately || here {
            return;
        }
        let why = format!(
            "{}, begun again at {} in the tree {} cut for {}, isn't here ten minutes on: its \
             command runs only once that tree is entered, so where it couldn't be cut nothing \
             ran. It isn't asked again before this machine next boots",
            line.session.escape_debug(),
            again.at.escape_debug(),
            tree.name.escape_debug(),
            tree.zone.display().to_string().escape_debug()
        );
        if self.unreadable.first(&why) {
            said!("{why}");
        }
    }
}
