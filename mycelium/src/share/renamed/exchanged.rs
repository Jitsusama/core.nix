//! A hypha renamed, as a link says it and hears it, and the moves
//! that give what this machine keeps of the hypha its new id
//! ([`crate::share::renamed`]).
//!
//! A link says a rename ([`Say::Renamed`]) ahead of the first word
//! that names the hypha by the id it was given, and only an end
//! taken at its word hears one: the end that made this machine, or
//! either of two machines no machine made. What a link says and
//! leaves unsaid follows the marks the moves leave
//! ([`crate::share::renamed::marks`]), read where a look is whole:
//! while a hypha's moves are under way neither of its ids is looked
//! at or said, and once they are made the id it was given is said to
//! an end whose hello reads a rename, and to no other.
//!
//! The moves ([`Places::renames`]) are made holding the ledgers of
//! both ids and this machine's gifts, in an order that leaves no
//! ledger beside a record that isn't there: the ledger is set by,
//! the record and the scratch are renamed, each by one rename with
//! nothing inside them opened, then the marks that name the hypha,
//! and the ledger is laid under the new id last. Each move is made
//! only where it is still to make, so the moves cut short at any
//! point are finished by making them again.
//!
//! The id a hypha had finds it still: a hypha named above another by
//! the older id is found by the newer ([`Places::above_of`]), and
//! the older id is never taken up beside the newer
//! ([`Places::twinned`]).

use std::collections::BTreeSet;
use std::io;

use super::{Exchange, Places, Say};
use crate::share::ledger::LetGo;
use crate::share::renamed::Rewritten;
use crate::share::renamed::marks::Mark;

impl Exchange {
    /// Tells this end whether the other's hello says it reads a
    /// rename ([`Say::Renamed`]): one that doesn't is said none, and
    /// is said no hypha renamed here by either of its ids.
    pub fn reads_renames(&mut self, reads: bool) {
        todo!(
            "{} told whether {} reads a rename: {reads}",
            self.machine,
            self.other
        )
    }

    /// Takes the other end's word that the hypha `was` goes by
    /// `quest` now. The two ids are held to their shapes before
    /// either names a path: a rename is one from an id under the
    /// older word to the id of its own day and tag under the newer,
    /// and no other. The word is taken only from the end that made
    /// this machine, as this machine's own record says, or from a
    /// peer ([`Self::beside_a_peer`]); a worker's is never taken.
    /// What it then does is [`Self::takes_rename`]'s. Nothing here
    /// fails the link: what isn't taken is said in the log, once.
    /// Nothing is said back, whatever came of it.
    pub(super) fn hear_renamed(&mut self, quest: &str, was: &str) -> Vec<Say> {
        todo!(
            "{} heard from {} that {was} is {quest}",
            self.machine,
            self.other
        )
    }
}

impl Places {
    /// Whether this machine keeps anything of a hypha under `id`: a
    /// record, a scratch or a ledger. An id that is no hypha's names
    /// none of them, so nothing is looked for under one.
    pub(crate) fn stands(&self, id: &str) -> bool {
        todo!(
            "whether anything of {id} is kept under {}",
            self.state.display()
        )
    }

    /// Lets go of `machines`, which the realm has let go of for
    /// good, in each ledger naming one and of the mark of each
    /// one's hello.
    ///
    /// # Errors
    ///
    /// When the hyphae shared can't be listed.
    pub fn let_go(&self, machines: &BTreeSet<String>) -> io::Result<LetGo> {
        todo!("the ledgers and the marks let go of {machines:?}")
    }

    /// Keeps what a hello of `machine`'s, read on a link here, said
    /// of reading a rename.
    ///
    /// # Errors
    ///
    /// When `machine` is no machine's name, or the mark can't be
    /// laid or taken away.
    pub(crate) fn hello_read(&self, machine: &str, reads: bool) -> io::Result<()> {
        todo!("the mark of {machine}'s hello, which reads a rename: {reads}")
    }

    /// Whether the last hello of `machine`'s read on a link here
    /// said its end reads a rename.
    #[must_use]
    pub(crate) fn reads_renames(&self, machine: &str) -> bool {
        todo!("whether {machine}'s last hello here read a rename")
    }

    /// The id this machine keeps the hypha `id` names under: the
    /// one it was given, where `id` is the one it had and the mark
    /// here says its moves are made, and `id` itself otherwise.
    #[must_use]
    pub(crate) fn goes_by(&self, id: String) -> String {
        todo!("the id {id} is kept under in {}", self.state.display())
    }

    /// How the mark of the hypha given the id `quest` stands here
    /// ([`Marks::stands`]).
    ///
    /// # Errors
    ///
    /// When a mark is there and can't be read.
    pub(crate) fn renaming(&self, quest: &str) -> io::Result<Mark> {
        todo!("how the mark of {quest} stands in {}", self.state.display())
    }

    /// The hypha `readme` names above its own, by the id that one's
    /// record is kept under here: the id it was given where the
    /// README names it by the id it had and only the newer has a
    /// record.
    pub(super) fn above_of(&self, readme: &str) -> Option<String> {
        let read = readme.len();
        todo!(
            "the hypha {read} bytes of a README name above, as {} keeps it",
            self.state.display()
        )
    }

    /// Gives what this machine keeps of the hypha `was` the id
    /// `quest`: its record, its scratch, its ledger and each mark
    /// that names it, as this file's note says the moves are made.
    /// With `mentions`, what the record's files say of `was` is
    /// rewritten first ([`mentions::rewrite`]), as on the machine
    /// the rename was asked on, and how much was is answered: none
    /// where the rename is marked as made already, which makes
    /// nothing. Whoever asks has judged that nothing stands under
    /// `quest`: what does is never written over, and fails the move
    /// that would.
    ///
    /// # Errors
    ///
    /// When `quest` isn't the id `was` is given, when a ledger or
    /// the gifts can't be held, or when a move fails: the mark of
    /// the moves under way stands then, and making them again
    /// finishes them.
    pub(crate) fn renames(
        &self,
        was: &str,
        quest: &str,
        mentions: bool,
    ) -> io::Result<Option<Rewritten>> {
        todo!(
            "{was} moved to {quest} in {}, rewriting {mentions}",
            self.state.display()
        )
    }
}
