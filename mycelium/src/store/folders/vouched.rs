//! A far session's file given a new time by this store, which says
//! its session still stands, is not opened again for it.
//!
//! Each end of a link says each minute that every session it carried
//! here still stands, by giving its file the time now: this machine's
//! sessions read that time to tell a copy a link vouches for from
//! one none does. A far word that goes unwritten is vouched for the
//! same way ([`lagged`](super::lagged)). A new time moves the file's
//! stamp and no byte of it. The keep read each file to learn which
//! machine carried its session; the look after it, finding the
//! stamp moved, opened each to read what it had kept already; and
//! the store's watch, told of a file given a time as of one
//! written, opened each to learn whose process it names: an idle
//! node on a worker machine of 473 presences opened one 78 times a
//! second so.
//!
//! So the store looks at the file's stamp before it gives it the
//! time and after. Where the stamp before is the one the last look
//! kept the file at, what is kept of it is moved to that stamp at
//! the times found after ([`Stamp::at_times_of`]), and the next look
//! finds the file as kept and opens nothing. The stamp is kept as
//! seen before the store's watch is heard on it
//! ([`Shared::retimed`](super::super::reading::Shared::retimed)), so
//! the watch's word of the new time moves no generation. A keep then
//! names nothing and moves nothing, since no reading holds a file's
//! time. The keep, of which machine carries the session, and the
//! watch, of whose process the file names, each ask what is kept,
//! where that stands at the file's stamp, in the place of reading
//! the file ([`Folders::facts_of`]).
//!
//! What is kept moves by its times alone. A file replaced as it was
//! given the time, or written then to another length, mode or count
//! of names, is found at another stamp by the next look and by the
//! watch, which moves the generation as for any change, and is read.
//! A file whose stamp before is not the kept one, as one another
//! program wrote since the last look or one no look has read, and
//! one given its time while a look is under way, which may keep what
//! it read before over this, are told as a write of the store's own
//! is ([`Folders::wrote`]) and read by the next look, as every file
//! given a time was before. Not told apart: a file written in place
//! to the very length between the store's two looks at its stamp,
//! which reads as kept until its stamp next moves, as two writes
//! within one tick do ([`Stamp`]).

use std::io;
use std::sync::{Arc, PoisonError};
use std::time::SystemTime;

use super::super::folder::{Folder, Stamp};
use super::{Facts, Folders, Kept, read_facts, read_in, safe, write_presence};

impl Folders {
    /// What the last look kept of the presence `file` in `presence`,
    /// where that stands at the file's stamp and so says what a read
    /// of the file would; none where nothing is kept so.
    fn kept_at(&self, presence: &Folder, file: &str) -> Option<Kept> {
        presence.stamp(file).ok().flatten().and_then(|stamp| {
            let kept = self.kept.lock().unwrap_or_else(PoisonError::into_inner);
            kept.get(file).filter(|one| one.stamp == stamp).cloned()
        })
    }

    /// Whether `machine` carries here the session whose presence is
    /// `file` in `presence`: by what is kept of the file, where that
    /// stands ([`Self::kept_at`]), and by reading it where none does.
    fn carries(&self, presence: &Folder, file: &str, machine: &str) -> bool {
        let carried = |facts: &Facts| facts.machine.as_deref() == Some(machine);
        match self.kept_at(presence, file) {
            Some(kept) => kept.facts.as_deref().is_some_and(carried),
            None => read_facts(presence, file).is_some_and(|(facts, _)| carried(&facts)),
        }
    }

    /// What the presence `file` in `presence` says of its session,
    /// as the store's watch asks of a file it was told was written,
    /// to learn whose process it names: by what is kept of the file,
    /// where that stands ([`Self::kept_at`]), and by reading it
    /// where none does. A file given a time is told of as one
    /// written is, and names no process it didn't name before.
    pub(super) fn facts_of(&self, presence: &Folder, file: &str) -> Option<Arc<Facts>> {
        match self.kept_at(presence, file) {
            Some(kept) => kept.facts,
            None => read_in::<Facts>(presence, file).map(Arc::new),
        }
    }

    /// Moves what is kept of the presence `file` from the stamp `was`
    /// to that stamp at the times of `now`, and answers the stamp it
    /// is kept at then; none, with nothing moved, where the file
    /// isn't kept at `was` or a look is under way.
    fn kept_on(&self, file: &str, was: Stamp, now: &Stamp) -> Option<Stamp> {
        let moved = self.looks.at_rest(|| {
            let mut kept = self.kept.lock().unwrap_or_else(PoisonError::into_inner);
            let on = was.at_times_of(now);
            let stands = kept.get(file).is_some_and(|one| one.stamp == was);
            if stands && let Some(one) = Arc::make_mut(&mut *kept).get_mut(file) {
                one.stamp = on;
            }
            stands.then_some(on)
        });
        moved.flatten()
    }

    /// Gives the presence `file` in `presence` the time `at`, and
    /// answers whether what is kept of the file stands for it still,
    /// moved to its new time, so that no look opens it for this; or
    /// why it couldn't be given the time. Where it answers that
    /// nothing kept stands so, the file is the caller's to tell of
    /// ([`Self::wrote`]).
    pub(super) fn retimes(
        &self,
        presence: &Folder,
        file: &str,
        at: SystemTime,
    ) -> io::Result<bool> {
        let was = presence.stamp(file).ok().flatten();
        self.reading.retimed(file, || {
            let retimed = presence.touch(file, at);
            let now = presence.stamp(file).ok().flatten();
            let on = match (&retimed, was, now) {
                (Ok(()), Some(was), Some(now)) => self.kept_on(file, was, &now),
                _ => None,
            };
            (retimed.map(|()| on.is_some()), on)
        })
    }

    /// Says again that `session`, which `machine` carries here, still
    /// stands, as [`Store::keep_presence`](super::super::Store) asks:
    /// its file is given the time now, and told of only where what
    /// is kept of it doesn't stand for it still ([`Self::retimes`]).
    pub(super) fn keeps(&self, session: &str, machine: &str) -> io::Result<()> {
        let file = format!("{}.json", safe(session)?);
        let presence = self.folder("presence")?;
        if !self.carries(&presence, &file, machine) {
            return Ok(());
        }
        // A file that has lacked its machine's last word for as long
        // as one may is written with it, which vouches for it as well.
        let stands = match self.owed(&presence, &file) {
            Some(owed) => write_presence(&presence, &file, &owed).map(|()| {
                self.written(&file);
                false
            }),
            None => self.retimes(&presence, &file, SystemTime::now()),
        };
        if !matches!(stands, Ok(true)) {
            self.wrote(&file);
        }
        stands.map(|_| ())
    }
}
