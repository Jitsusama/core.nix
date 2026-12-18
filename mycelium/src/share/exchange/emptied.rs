//! A worker's copy of a record's file that holds nothing, where
//! this end's holds something: never taken, and let be.
//!
//! A file cut to nothing loses what a deleted one does, and a
//! worker's deletion is taken only of a file that only workers
//! changed ([`super::removed`]). Nor is this end's copy laid
//! over the worker's in answer. A command whose output goes into a
//! file empties it as it begins and holds it open until it ends; a
//! copy that lands over that name meanwhile is renamed into its
//! place, so what the command then writes goes into a file no name
//! reaches. The worker's file stays as its own writer left it, and
//! what is written into it next crosses as any write does.
//!
//! What is written there next is taken as built on this end's
//! copy, which the worker held before it cut its own. That is what
//! a command's output is; but what was written into a file a fault
//! left empty may lack all this end's copy holds. So this end's
//! copy is kept first, in mycelium's own folder of what went at
//! another machine's word, and where it lies is said.
//!
//! So is what stands as a file another machine's sessions write
//! where it stands other than this end holds it
//! ([`super::Ledger::stands_unheld`]). No look says it, so that
//! machine's next copy is laid over it, and its deletion taken of
//! it, as over a copy held: what a hand wrote there would go with
//! no copy of it anywhere. It is kept the same way first, unless
//! it stands empty or only begins the copy laid, which then holds
//! all of it.

use std::collections::BTreeSet;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use super::super::aside::copy_aside;
use super::super::ledger::Seen;
use super::{Deleted, Exchange, Held, Place, Quest, Settled, Shared, write_counted};

/// What a link said of the files its worker held cut to nothing,
/// by quest and file, each thing once a file, and of those it
/// removed that stay here, once a quest.
#[derive(Default)]
pub(super) struct Said {
    /// The quests the log was told a file of stays here though the
    /// worker removed it ([`Exchange::removed_by_worker`]).
    pub(super) stayed: BTreeSet<String>,
    /// Those the log was told this end let be
    /// ([`Exchange::letting_be`]).
    left: BTreeSet<(String, String)>,
    /// Those the quest's sessions were told a write replaced
    /// ([`Exchange::take_over`]).
    replaced: BTreeSet<(String, String)>,
}

impl Exchange {
    /// `settled`, how the other end's copy `body` of file `key` of
    /// quest `id` settles against this end's, unless it is a
    /// worker's cut to nothing ([`Self::cut_to_nothing`]). Then
    /// this end's is kept and no more is done of it
    /// ([`Settled::Keep`]), whatever the copy was built on and
    /// whatever this end's has changed since: nothing is written
    /// here, no copy is laid beside, this end's version doesn't
    /// move, and nothing of it is said back for the worker to take.
    /// The log says so once a link a file.
    pub(super) fn letting_be(
        &mut self,
        (id, key): (&str, &str),
        (quest, shared): (&Quest, &Shared),
        settled: Settled,
        body: Option<&[u8]>,
    ) -> io::Result<Settled> {
        if matches!(settled, Settled::Keep) || !self.cut_to_nothing(quest, shared, body)? {
            return Ok(settled);
        }
        if self.cut_said.left.insert((id.to_owned(), key.to_owned())) {
            said!(
                "left {} of {} as {}, {}, holds it, cut to nothing: this machine's copy \
                 stands, nothing is laid over the worker's, and what it next writes there \
                 crosses as any write does",
                crate::declared::controls_escaped(key),
                crate::declared::controls_escaped(id),
                self.other,
                self.given_how(id),
            );
        }
        Ok(Settled::Keep)
    }

    /// Whether `body`, a worker's copy of the record's file
    /// `shared`, holds nothing where this end's holds something.
    /// A file cut to nothing loses what a deleted one does, and a
    /// worker's deletion is no file to take ([`Self::may_write`]): on
    /// 10 December 2026, 58 of a worker's copies, cut to nothing
    /// there after it had said it held this end's, came home as
    /// its writing once it was given the quest to write. One a
    /// worker hands over for a carry is its own to write as it
    /// likes, and a file this end holds empty or not at all loses
    /// nothing to an empty one.
    fn cut_to_nothing(
        &self,
        quest: &Quest,
        shared: &Shared,
        body: Option<&[u8]>,
    ) -> io::Result<bool> {
        let apart = self.worker || self.sibling();
        let empty = apart && shared.place == Place::Record && body.is_some_and(<[u8]>::is_empty);
        Ok(empty && quest.seen_of(shared)?.is_some_and(|seen| seen.len > 0))
    }

    /// Writes what the other end sent whole of file `key` of quest
    /// `id` as [`Self::write_whole`] does, keeping this end's copy
    /// first where the write replaces one the worker held cut to
    /// nothing ([`Self::keep_replaced`]): the copy is taken away
    /// again where the write fails, the file being whole in its
    /// place, and where the write is made the log says where the
    /// copy lies and the quest's sessions are told, once a link a
    /// file ([`Self::said_replaced`]). What stands there other than
    /// this end holds another machine's file is kept first the same
    /// way ([`Self::keep_stood`]). Once a file of the record is
    /// written that a worker given the quest to write sent, `held`
    /// keeps whether only workers have changed it
    /// ([`super::Ledger::taken_of_a_worker`]), while it still holds
    /// the file as it was before.
    pub(super) fn take_over(
        &mut self,
        (id, key): (&str, &str),
        (quest, shared): (&Quest, &Shared),
        held: &mut Held,
        body: Option<&[u8]>,
        mode: Option<u32>,
    ) -> io::Result<Option<Seen>> {
        let kept = self.keep_replaced((id, key), (quest, shared), held)?;
        let stood = match kept {
            Some(_) => None,
            None => self.keep_stood((id, key), (quest, shared), held, body)?,
        };
        let written = self.write_whole((id, key), (quest, shared), body, mode);
        if written.is_ok() && shared.place == Place::Record && self.writes(id) {
            held.ledger.taken_of_a_worker(key, &self.machine);
        }
        match (&written, kept) {
            (Ok(_), Some(kept)) => self.said_replaced((id, key), &kept),
            (Err(_), Some(kept)) => {
                let _ = fs::remove_file(kept);
            }
            (_, None) => {}
        }
        let laid = body.is_some_and(|body| !body.is_empty());
        self.stood_kept((id, key), stood.as_deref(), (written.is_ok(), laid));
        written
    }

    /// Takes away file `key` of quest `id` at the other end's word
    /// that it is deleted, as [`write_counted`] does, counting into
    /// `deleted` what went, with what stood there other than this
    /// end holds another machine's file kept first
    /// ([`Self::keep_stood`]).
    pub(super) fn lets_go(
        &self,
        (id, key): (&str, &str),
        (quest, shared): (&Quest, &Shared),
        held: &Held,
        deleted: &mut Deleted,
    ) -> io::Result<()> {
        let stood = self.keep_stood((id, key), (quest, shared), held, None)?;
        let root = self.places.state.join("before-share");
        let keeps = (self.keeps(id, key), root.as_path(), self.mover.as_ref());
        let went = write_counted(((id, key), (quest, shared)), (None, None), keeps, deleted);
        self.stood_kept((id, key), stood.as_deref(), (went.is_ok(), false));
        went.map(|_| ())
    }

    /// Keeps what stands as file `key` of quest `id` where it is
    /// another machine's to write and stands other than this end
    /// holds it ([`super::Ledger::stands_unheld`]), answering where
    /// it is kept ([`Self::kept_aside`]): `body`, that machine's
    /// copy about to be laid over it, or its deletion about to be
    /// taken of it, would take away bytes said to no machine, as
    /// what a hand wrote there is. Nothing is kept of a file that
    /// stands empty, of one that only begins `body`, which holds
    /// all of it, or of one that goes kept as it is
    /// ([`Self::keeps`]).
    ///
    /// # Errors
    ///
    /// When what stands can't be read or kept, so that nothing
    /// takes the place of bytes that aren't kept.
    fn keep_stood(
        &self,
        (id, key): (&str, &str),
        (quest, shared): (&Quest, &Shared),
        held: &Held,
        body: Option<&[u8]>,
    ) -> io::Result<Option<PathBuf>> {
        let goes_kept = body.is_none_or(<[u8]>::is_empty) && self.keeps(id, key);
        if goes_kept || !held.ledger.stands_unheld((quest, shared), &self.machine) {
            return Ok(None);
        }
        let Some(file) = quest.unlinked(shared)? else {
            return Ok(None);
        };
        let stood = match fs::read(&file) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
            stood => stood?,
        };
        if stood.is_empty() || body.is_some_and(|body| body.starts_with(&stood)) {
            return Ok(None);
        }
        self.kept_aside((id, key), &file).map(Some)
    }

    /// Ends the keeping of what stood as file `key` of quest `id`,
    /// kept as `kept` ([`Self::keep_stood`]): where the write was
    /// `made` the log says where the copy lies, and whether the
    /// other end's copy was `laid` over what stood or what stood
    /// was taken away at its word; where it failed the copy is
    /// taken away again, the file being whole in its place. The
    /// quest's sessions are told nothing: a machine stopped dead
    /// leaves many such files at once, each a copy older than the
    /// one laid.
    fn stood_kept(&self, (id, key): (&str, &str), kept: Option<&Path>, (made, laid): (bool, bool)) {
        let Some(kept) = kept else {
            return;
        };
        if !made {
            let _ = fs::remove_file(kept);
            return;
        }
        let other = &self.other;
        let how = if laid {
            format!("{other}'s copy was laid over it")
        } else {
            format!("it was taken away at {other}'s word")
        };
        said!(
            "kept what stood here as {} of {} under {} before {how}: the file is another \
             machine's to write, and what stood was not what this machine's ledger holds \
             of it",
            crate::declared::controls_escaped(key),
            crate::declared::controls_escaped(id),
            kept.display(),
        );
    }

    /// Keeps this end's copy of file `key` of quest `id` where what
    /// is about to be written over it is a worker's, written into a
    /// file that worker held cut to nothing from this very copy
    /// ([`super::Ledger::holds_cut`]), answering where it is kept
    /// ([`Self::kept_aside`]). A worker's write into a file it
    /// never held cut keeps nothing, as any change does.
    ///
    /// # Errors
    ///
    /// When the copy can't be made, so that nothing is written over
    /// a copy that isn't kept.
    fn keep_replaced(
        &self,
        (id, key): (&str, &str),
        (quest, shared): (&Quest, &Shared),
        held: &Held,
    ) -> io::Result<Option<PathBuf>> {
        let apart = self.worker || self.sibling();
        if !(apart && held.ledger.holds_cut(&self.other, key)) {
            return Ok(None);
        }
        let Some(file) = quest.unlinked(shared)? else {
            return Ok(None);
        };
        self.kept_aside((id, key), &file).map(Some)
    }

    /// Copies `file`, this end's file `key` of quest `id`, into
    /// mycelium's folder of what went at another machine's word,
    /// under the quest and the second, at its place and path, as a
    /// file cut to nothing at that word is, and holds what is kept
    /// of the quest to the same size, the oldest going first.
    /// Answers where the copy is.
    ///
    /// # Errors
    ///
    /// When the copy can't be made.
    fn kept_aside(&self, (id, key): (&str, &str), file: &Path) -> io::Result<PathBuf> {
        let root = self.places.state.join("before-share");
        let mut lot = Deleted::default();
        let under = lot.kept_under(&root, id).join(key);
        let kept = copy_aside(file, &under, &root).map_err(|error| {
            let (file, under) = (file.display(), under.display());
            io::Error::new(
                error.kind(),
                format!("{file} can't be kept as {under}: {error}"),
            )
        })?;
        lot.kept = 1;
        lot.hold_kept(id);
        Ok(kept)
    }

    /// Says in the log that this end's copy of file `key` of quest
    /// `id` is kept as `kept`, a worker's write into a file it held
    /// cut to nothing having taken its place, and tells the quest's
    /// sessions so once a link a file: the one that wrote into an
    /// empty file believing it whole is the one that can put back
    /// what is missing.
    fn said_replaced(&mut self, (id, key): (&str, &str), kept: &Path) {
        let (other, here) = (self.other.clone(), self.machine.clone());
        let kept = kept.display();
        said!(
            "kept this machine's copy of {} of {} under {kept} before {other}'s took its \
             place: {other}, {}, wrote into a file it held cut to nothing, so what it \
             wrote may lack what that copy holds",
            crate::declared::controls_escaped(key),
            crate::declared::controls_escaped(id),
            self.given_how(id),
        );
        let file = (id.to_owned(), key.to_owned());
        if self.cut_said.replaced.insert(file) {
            self.tell(
                id,
                &format!(
                    "{key} of {id} was written on {other} into a file that stood empty \
                     there, and {other}'s copy took the place of {here}'s. What {here} held \
                     is kept on {here} under {kept}, where a session on {here} can read it: \
                     if what was written was meant to add to the file, what is missing is \
                     in that copy."
                ),
            );
        }
    }
}
