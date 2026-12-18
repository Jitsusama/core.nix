//! A far session's file given a new time, which says its session
//! still stands, is not opened again for it: neither one this store
//! gave the time nor one another process did.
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
//! time. The keep, of which machine carries the session, asks what
//! is kept, where that stands at the file's stamp, in the place of
//! reading the file, as the watch does of whose process each file
//! names where it reads every presence ([`Folders::facts_of`]).
//!
//! What is kept moves by its times alone. A file replaced as it was
//! given the time, or written then to another length, mode or count
//! of names, is found at another stamp by the watch, which moves
//! the generation as for any change, and is read by the next look.
//! A file whose stamp before is not the kept one, as one another
//! program wrote since the last look or one no look has read, and
//! one given its time while a look is under way, which may keep what
//! it read before over this, are told as a write of the store's own
//! is ([`Folders::wrote`]) and read by the next look, as every file
//! given a time was before. Not told apart: a file written in place
//! to the very length between the store's two looks at its stamp,
//! which reads as kept until its stamp next moves, as two writes
//! within one tick do ([`Stamp`]).
//!
//! # A Time Another Process Gave
//!
//! The end of a link another machine dialled is a process apart
//! with a store of its own, and keeps the sessions its machine
//! carries here: on a worker machine of 533 presences such ends
//! gave 508 files a time in one minute, and the node, whose watch
//! heard each as a write, opened a copy to read 1,050 times for
//! them, of 1,501 opens in all.
//!
//! What tells a time given from a write is the system's word of
//! it, tried on a Linux 7.3 with `futimens`: a file given both its
//! times is told as one whose standing changed (`IN_ATTRIB`), one
//! given its written time alone as one written (`IN_MODIFY`), and
//! a write in place always as one written. So a keep gives both
//! times ([`Folder::touch`]), and the store's watch, which asks to
//! be told of a file's standing as no other watch of the node's
//! does ([`watcher`](super::moved::watcher)), finds on that word
//! whether what is kept of the record holds still
//! ([`Folders::vouches`]): it does where the stamp found is the
//! stamp it stood at before at another written time, with nothing
//! else of it moved, and the watch has heard nothing of the file
//! since that stamp that no look has read. The file then stands as
//! read at the stamp found, kept beside what was read
//! ([`Shared::vouches`](super::super::reading::Shared::vouches)):
//! no generation moves, nothing is named, and a look that finds it
//! there opens nothing ([`Folders::read_at`]). What is kept stays
//! at the stamp it was read at, so a look under way beside the
//! watch keeps nothing over it. A keep by an end built before this
//! gives the written time alone and is read as a write is, as is
//! every keep where no watch stands, since only the word tells.
//! Known wrong: a Mac's store asks its watch for changes alone, as
//! before, since only a Linux's word was tried, so a file an end
//! apart kept there stands on no word and is read back as it was
//! before this.
//!
//! Who reads the time: this machine's sessions, by a look of their
//! own at the file where they judge one they can't read, and the
//! store where it writes a file again and gives it back the time
//! it bore. None learns it from the store's readers being told,
//! which say that a presence changed and never its time, so a
//! session kept again after its time stood long is found so as
//! soon as its file bears the time. Nothing of the mesh reads when
//! a presence was last read. A lease is kept by no time given its
//! file, and its folder's watch takes no word of one so.
//!
//! A stamp is looked at when the word is heard, not when the time
//! was given, so a file given a time and then written in place to
//! the very length, both before the first word is heard, is found
//! as one given a time alone. The write's own word follows, and a
//! file standing on a word of its time that is then told made,
//! written, renamed or gone stands so no longer and moves the
//! generation whatever its stamp
//! ([`Shared::altered`](super::super::reading::Shared::altered)).
//! A watch that may have missed a word lets go of every file so
//! standing, and the listing after it reads each. The same write
//! made before the time was given is heard first, and its file is
//! then not at the stamp the watch last saw it with, so it is read.
//! The store's readers are told of a record once a stamp, and only
//! by a word that may be of what it holds ([`once`](super::once)):
//! of a time given they are asked nothing and keep the stamp told
//! before, so the keep is told to none and a write after it finds
//! its stamp new and is told.

use std::collections::BTreeMap;
use std::io;
use std::sync::{Arc, PoisonError};
use std::time::SystemTime;

use super::super::folder::{Folder, Stamp};
use super::{Facts, Folders, Kept, read_facts, read_in, safe, write_presence};

impl Folders {
    /// What the last look kept of the presence `file` in `presence`,
    /// where that stands at the file's stamp, as read at it or on a
    /// watch's word of its time, and so says what a read of the file
    /// would; none where nothing is kept so.
    fn kept_at(&self, presence: &Folder, file: &str) -> Option<Kept> {
        presence.stamp(file).ok().flatten().and_then(|stamp| {
            let kept = self.kept.lock().unwrap_or_else(PoisonError::into_inner);
            let holds = |one: &&Kept| self.stands_as(file, one.stamp, stamp);
            kept.get(file).filter(holds).cloned()
        })
    }

    /// Whether the presence `file`, read at the stamp `read`, holds
    /// at `stamp` what it was read to: found at the stamp it was read
    /// at, or at the one it stands at as read then on a watch's word
    /// of its time.
    fn stands_as(&self, file: &str, read: Stamp, stamp: Stamp) -> bool {
        read == stamp || self.reading.stands_at(file, read) == stamp
    }

    /// Whether the presence `file`, which the store's watch heard
    /// given new times and finds at `now`, stands as what is kept of
    /// it was read, kept so from here
    /// ([`Shared::vouches`](super::super::reading::Shared::vouches));
    /// one nothing is kept of doesn't.
    pub(super) fn vouches(&self, file: &str, now: Stamp) -> bool {
        let read = || {
            let kept = self.kept.lock().unwrap_or_else(PoisonError::into_inner);
            kept.get(file).map(|one| one.stamp)
        };
        self.reading.vouches(file, now, read)
    }

    /// The stamp a look weighs what is `kept` of the presence `name`
    /// by, having found its file at `stamp`: the one it was read at,
    /// where the file stands at `stamp` as read then on a watch's
    /// word of its time, and `stamp` where it doesn't.
    pub(super) fn read_at(&self, kept: &BTreeMap<String, Kept>, name: &str, stamp: Stamp) -> Stamp {
        let read = kept.get(name).map(|one| one.stamp);
        let holds = |read: &Stamp| self.stands_as(name, *read, stamp);
        read.filter(holds).unwrap_or(stamp)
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
    /// as the store's watch asks of each file where it reads them
    /// all, to learn whose process it names: by what is kept of the
    /// file, where that stands ([`Self::kept_at`]), and by reading
    /// it where none does.
    pub(super) fn facts_of(&self, presence: &Folder, file: &str) -> Option<Arc<Facts>> {
        match self.kept_at(presence, file) {
            Some(kept) => kept.facts,
            None => read_in::<Facts>(presence, file).map(Arc::new),
        }
    }

    /// Moves what is kept of the presence `file` from the stamp `was`
    /// to that stamp at the times of `now`, and answers the stamp it
    /// is kept at then; none, with nothing moved, where the file
    /// isn't kept at `was` or a look is under way. One that stood at
    /// `was` on a watch's word of its time stands at the new stamp
    /// on that word, what is kept of it left at the stamp it was
    /// read at.
    fn kept_on(&self, file: &str, was: Stamp, now: &Stamp) -> Option<Stamp> {
        let moved = self.looks.at_rest(|| {
            let mut kept = self.kept.lock().unwrap_or_else(PoisonError::into_inner);
            let on = was.at_times_of(now);
            let read = kept.get(file).map(|one| one.stamp);
            let stands = if read == Some(was) {
                if let Some(one) = Arc::make_mut(&mut *kept).get_mut(file) {
                    one.stamp = on;
                }
                true
            } else {
                read.is_some_and(|read| self.reading.vouched_on(file, read, was, on))
            };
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
