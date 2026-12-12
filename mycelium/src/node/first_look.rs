//! Whether this boot's first look at the sessions the boot before
//! it ended is over.
//!
//! A node begins those sessions again at its looks
//! ([`super::begins_again`]), and each one's row says how its return
//! stands and who begins it ([`super::returning`]). A shell that
//! brings its person's sessions back begins the ones its node
//! won't, and a session its node keeps no line of says nothing of
//! a return at all: on 11 December 2026 such a shell could not tell
//! a session its node would never begin from one the node had not
//! read yet, and waited by a clock. So this machine's own record
//! says `first_look_over` ([`Shared::first_look_over`]): `false`
//! until the first look of this boot ends, however it ends, and
//! the rows were judged again after it; then `true` for as long as
//! the boot lasts. A node started to begin none looks at nothing,
//! and says it once its rows say each return.
//!
//! A node started again in the same boot says it once its own rows
//! do, without waiting its own first look out: the first to say it
//! keeps this boot's id in a file beside the lines of its holds,
//! under a name no hold's line, tree or mark of an earlier hold
//! has, so every reader of that folder passes it over, as each
//! build before it does. Where that file can't be kept, such a node
//! says it after its own first look.
//!
//! It is this machine's word for one that watches its node here,
//! laid on the record the daemon interface holds of it and on no
//! fact a link carries.

use std::io::{self, Read as _, Write as _};
use std::sync::atomic::{AtomicBool, Ordering};

use rustix::fs::{AtFlags, Mode, OFlags};
use rustix::io::Errno;

use super::{JUDGED_WITHIN, Shared};
use crate::store::Store;

/// The file in the folder of the kept lines that holds the id of
/// the boot whose first look ended: no hold's id, and with none of
/// the endings a file of a hold is kept under there.
const KEPT: &str = "first-look";

/// The name [`KEPT`] is written under before it takes that name.
const WRITING: &str = ".first-look.new";

/// The most bytes read of [`KEPT`]: a boot's id is far shorter.
const MOST: u64 = 256;

/// Whether this boot's first look is over, as this run of the node
/// knows it.
#[derive(Debug, Default)]
pub(super) struct Mark {
    /// Whether it is over and the rows were judged again since.
    over: AtomicBool,
    /// Whether that judgement is awaited now.
    ending: AtomicBool,
}

impl<S: Store> Shared<S> {
    /// Whether this boot's first look at the sessions the boot
    /// before it ended is over, and every row was judged again
    /// since: so each session a line is kept of says its return,
    /// and one that says none is one this node begins nowhere.
    ///
    /// What it gives: one that brings sessions back on this machine
    /// tells a session its node will never begin from one the node
    /// has not come to yet, and counts no seconds to do it.
    pub(super) fn first_look_over(&self) -> bool {
        self.returns.first_look.over.load(Ordering::Acquire)
    }

    /// Notes that this boot's first look is over, where `ended`
    /// says this run's own look just ended or will never be made,
    /// or a run of the node before this one kept that it was
    /// ([`KEPT`]): once the sessions are judged again, so the rows
    /// say each return first, the machine's record says so, the
    /// watches of the machines are told, and the boot's id is kept
    /// for a node started again. Nothing where it is noted already
    /// or being noted, where neither holds, or where no judgement
    /// ends in time: the look after asks again.
    pub(super) fn first_look_ended(&self, ended: bool) {
        let mark = &self.returns.first_look;
        if mark.over.load(Ordering::Acquire) || !(ended || self.first_look_kept()) {
            return;
        }
        let Ok(runtime) = tokio::runtime::Handle::try_current() else {
            return;
        };
        if mark.ending.swap(true, Ordering::AcqRel) {
            return;
        }
        let node = self.clone();
        drop(runtime.spawn(async move {
            if node.judged_anew(JUDGED_WITHIN).await {
                node.returns.first_look.over.store(true, Ordering::Release);
                node.keep_first_look();
                node.said.machines_moved();
            }
            node.returns
                .first_look
                .ending
                .store(false, Ordering::Release);
        }));
    }

    /// Whether a run of the node kept that this boot's first look
    /// is over: [`KEPT`] is a plain file, read never through a
    /// link, that holds this boot's id and nothing else. Not where
    /// this boot's id or the folder can't be read.
    fn first_look_kept(&self) -> bool {
        let Some(boot) = crate::store::folders::boot_id() else {
            return false;
        };
        let Ok(Some(folder)) = self.kept_holds().there() else {
            return false;
        };
        let flags = OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::CLOEXEC;
        let Ok(file) = rustix::fs::openat(&folder, KEPT, flags, Mode::empty()) else {
            return false;
        };
        let file = std::fs::File::from(file);
        if !file.metadata().is_ok_and(|about| about.is_file()) {
            return false;
        }
        let mut said = String::new();
        file.take(MOST).read_to_string(&mut said).is_ok() && said.trim() == boot
    }

    /// Keeps that this boot's first look is over, for a node
    /// started again in it, and says in the log where that can't be
    /// kept. Nothing is kept where the folder of the kept lines
    /// isn't there, which is made with its first line: a node that
    /// keeps no line has a first look that ends at once.
    fn keep_first_look(&self) {
        let kept = self.kept_holds();
        let written = || -> io::Result<()> {
            let Some(boot) = crate::store::folders::boot_id() else {
                return Ok(());
            };
            let Some(folder) = kept.there()? else {
                return Ok(());
            };
            // One left under that name goes first, never followed.
            match rustix::fs::unlinkat(&folder, WRITING, AtFlags::empty()) {
                Ok(()) | Err(Errno::NOENT) => {}
                Err(error) => return Err(error.into()),
            }
            let flags =
                OFlags::WRONLY | OFlags::CREATE | OFlags::EXCL | OFlags::NOFOLLOW | OFlags::CLOEXEC;
            let file = rustix::fs::openat(&folder, WRITING, flags, Mode::from_raw_mode(0o600))?;
            let mut file = std::fs::File::from(file);
            file.write_all(format!("{boot}\n").as_bytes())?;
            file.sync_all()?;
            Ok(rustix::fs::renameat(&folder, WRITING, &folder, KEPT)?)
        };
        if let Err(error) = written() {
            said!(
                "that this boot's first look at the sessions the boot before it ended is \
                 over can't be kept in {}, so a node started again before this machine next \
                 boots says so only once its own first look ends: {error}",
                kept.name()
            );
        }
    }
}
