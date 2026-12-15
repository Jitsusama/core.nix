//! A worker's copy of a record's file that holds nothing, where
//! this end's holds something: never taken, and let be.
//!
//! A file cut to nothing loses what a deleted one does, and a
//! worker's deletion is never taken. Nor is this end's copy laid
//! over the worker's in answer. A command whose output goes into a
//! file empties it as it begins and holds it open until it ends; a
//! copy that lands over that name meanwhile is renamed into its
//! place, so what the command then writes goes into a file no name
//! reaches. The worker's file stays as its own writer left it, and
//! what is written into it next crosses as any write does.

use std::io;

use super::{Exchange, Place, Quest, Settled, Shared};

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
        if self.left_cut.insert((id.to_owned(), key.to_owned())) {
            said!(
                "left {} of {} as {}, {}, holds it, cut to nothing: this machine's copy \
                 stands, nothing is laid over the worker's, and what it next writes there \
                 is taken",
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
    /// worker's deletion is never taken ([`Self::may_write`]): on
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
        let empty =
            self.worker && shared.place == Place::Record && body.is_some_and(<[u8]>::is_empty);
        Ok(empty && quest.seen_of(shared)?.is_some_and(|seen| seen.len > 0))
    }
}
