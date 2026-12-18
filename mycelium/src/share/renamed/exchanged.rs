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
//! What each hello says of it is kept on the disk too
//! ([`Places::hello_read`]), a mark for each machine whose last hello
//! read here said yes, since a rename asked on this machine is asked
//! in a process of its own and is refused for a sharer with none.
//! Only a hello read lays one, and only on a change: a hello that
//! says what the mark does writes nothing. One is taken away by a
//! hello that reads none, and as its machine is let go for good
//! ([`Places::let_go`]). No look reads one.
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

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io;
use std::path::Path;

use super::{Exchange, Made, Places, Say, Told, is_quest, may_be_machine, parent};
use crate::share::ledger::LetGo;
use crate::share::renamed::marks::{Mark, Marks, Standing};
use crate::share::renamed::mentions::{self, Rewritten};
use crate::share::renamed::{renames, shown, twin, unless_gone, was_of};

/// The folder of a state that holds a mark for each machine whose
/// last hello read on a link here said its end reads a rename:
/// `renames-read/<machine>`, an empty file.
const READS: &str = "renames-read";

/// The folders of a state that hold a mark for a machine and a
/// hypha, each `<folder>/<machine>/<id>`: who was given what, what
/// a worker began, what two workers hold between them, what a
/// session asked, and what its sessions were told.
const BY_MACHINE: [&str; 5] = ["given", "begun", "siblings", "asking", "told-changed"];

/// What a link keeps of the hyphae renamed on this machine.
#[derive(Debug, Default)]
pub(super) struct Link {
    /// Whether the other end's hello says it reads a rename.
    reads: bool,
    /// The marks, as this link's last whole look read them.
    marks: Standing,
    /// The ids this link said a rename to.
    said: BTreeSet<String>,
    /// The ids the other end renamed while this machine held both
    /// the id given and the id had: neither is said on this link
    /// until one is gone.
    both: BTreeSet<String>,
    /// What the log was told once on this link, by what it says and
    /// the id it says it of.
    told: BTreeSet<(Once, String)>,
}

/// What the log is told of a rename once a link.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Once {
    /// The other end said one that renames nothing.
    Unshaped,
    /// The other end said one and isn't taken at its word.
    Untaken,
    /// The other end reads no rename.
    Unread,
    /// The marks can't be read.
    Unmarked,
    /// One cut short can't be finished.
    Unfinished,
}

impl Exchange {
    /// Tells this end whether the other's hello says it reads a
    /// rename ([`Say::Renamed`]): one that doesn't is said none, and
    /// is said no hypha renamed here by either of its ids. What it
    /// says is kept on the disk for a rename asked on this machine,
    /// as this file's note says; where it can't be, the log says so.
    pub fn reads_renames(&mut self, reads: bool) {
        self.rest.renamed.reads = reads;
        if let Err(error) = self.places.hello_read(&self.other, reads) {
            said!(
                "what {}'s hello said of reading a rename can't be kept, so a rename asked \
                 here goes by what was kept before: {error}",
                self.other
            );
        }
    }

    /// Whether neither end made the other and no machine made this
    /// one, the other end being no worker: two such machines take
    /// each other at their word of a rename.
    fn beside_a_peer(&self) -> bool {
        let unmade = matches!(self.places.maker(), Ok(None));
        self.made == Made::Neither && !self.worker && !self.sibling() && unmade
    }

    /// Whether the log is told `what` of `id` now, being told it for
    /// the first time on this link.
    fn tells_once(&mut self, what: Once, id: &str) -> bool {
        self.rest.renamed.told.insert((what, id.to_owned()))
    }

    /// Whether something on this machine works inside the record or
    /// the scratch of hypha `id`, as a session that lives on it does.
    fn lived_on(&self, id: &str) -> bool {
        let places = &self.places;
        self.users.inside(&places.record(id)) || self.users.inside(&places.scratch.join(id))
    }

    /// `quests`, those a whole look serves, without each this link
    /// says nothing of for a rename: both ids of a hypha whose moves
    /// are under way or were cut short, both of one the other end
    /// renamed while this machine held both, and the id given a
    /// hypha renamed here where the other end reads no rename, which
    /// the log says once a link. The marks are read here, once a
    /// whole look; what this link kept of a hypha under the id it
    /// had is forgotten as its mark is first read
    /// ([`Self::reads_marks`]), and a rename cut short is finished
    /// where a link may ([`Self::finishes`]). A hypha whose moves
    /// were made since `quests` were listed, by this look or beside
    /// it, is looked at by the id it was given: nothing looks for a
    /// ledger under the id it had, which would lay one anew.
    pub(super) fn unrenamed(&mut self, mut quests: Vec<String>) -> Vec<String> {
        let made_before = self.rest.renamed.marks.done.clone();
        self.reads_marks();
        if self.rest.renamed.marks.is_empty() && self.rest.renamed.both.is_empty() {
            return quests;
        }
        for quest in self.rest.renamed.marks.moving.clone() {
            self.finishes(&quest);
        }
        for quest in std::mem::take(&mut self.rest.renamed.both) {
            self.settles_both(quest);
        }
        for quest in self.rest.renamed.marks.done.difference(&made_before) {
            let was = was_of(quest);
            let listed = was.and_then(|was| quests.iter().position(|id| *id == was));
            let Some(listed) = listed else {
                continue;
            };
            if quests.contains(quest) {
                quests.remove(listed);
            } else {
                quests[listed].clone_from(quest);
            }
        }
        let Link {
            reads, marks, both, ..
        } = &self.rest.renamed;
        let mut hidden = BTreeSet::new();
        for quest in marks.moving.iter().chain(both) {
            hidden.extend(was_of(quest));
            hidden.insert(quest.clone());
        }
        let unread: Vec<String> = if *reads {
            Vec::new()
        } else {
            let served = |quest: &&String| quests.contains(quest);
            marks.done.iter().filter(served).cloned().collect()
        };
        for quest in unread {
            if self.tells_once(Once::Unread, &quest) {
                let was = was_of(&quest).unwrap_or_default();
                said!(
                    "{quest} was renamed from {was} and {}'s end reads no rename, so neither \
                     id is said to it: update {}'s node to share it there again",
                    self.other,
                    self.other
                );
            }
            hidden.insert(quest);
        }
        quests.retain(|id| !hidden.contains(id));
        quests
    }

    /// Reads the marks of the hyphae renamed on this machine, and
    /// forgets what this link heard and said of each under the id it
    /// had, where the mark that its moves are made is new to this
    /// link: one a command renamed here, or another link did. Marks
    /// that can't be read leave the link going by those it last
    /// read, which the log says once.
    fn reads_marks(&mut self) {
        let standing = match Marks::of(&self.places.state).standing() {
            Ok(standing) => standing,
            Err(error) => {
                if self.tells_once(Once::Unmarked, "") {
                    said!(
                        "the marks of the hyphae renamed on this machine can't be read, so \
                         this link goes by them as it last read them: {error}"
                    );
                }
                return;
            }
        };
        let new = standing.done.difference(&self.rest.renamed.marks.done);
        let new: Vec<String> = new.filter_map(|quest| was_of(quest)).collect();
        self.rest.renamed.marks = standing;
        for was in new {
            self.forgets(&was);
            self.told.remove(&was);
            self.above_again = true;
        }
    }

    /// Finishes the rename to `quest` that was cut short here, where
    /// a link may: one asked on this machine that still owes what
    /// its record's files say is finished by asking it again, and
    /// one of a hypha a session lives on waits until none does.
    fn finishes(&mut self, quest: &str) {
        let marks = Marks::of(&self.places.state);
        let (Some(was), Ok(Mark::Moving { mentions: false })) =
            (was_of(quest), marks.stands(quest))
        else {
            return;
        };
        if self.lived_on(&was) {
            return;
        }
        match self.places.renames(&was, quest, false) {
            Ok(made) => {
                self.moved_to(quest, &was);
                if made.is_some() {
                    said!("the rename of {was} to {quest} that was cut short here is finished");
                }
            }
            Err(error) if self.tells_once(Once::Unfinished, quest) => said!(
                "the rename of {was} to {quest} that was cut short here can't be finished, \
                 so neither is shared until it is, tried at each whole look: {error}"
            ),
            Err(_) => {}
        }
    }

    /// Keeps, of a hypha just moved from `was` to `quest` here, that
    /// its moves are made, and forgets what this link heard of it
    /// under the id it had.
    fn moved_to(&mut self, quest: &str, was: &str) {
        self.rest.renamed.marks.moving.remove(quest);
        self.rest.renamed.marks.done.insert(quest.to_owned());
        self.forgets(was);
        self.told.remove(was);
        self.above_again = true;
    }

    /// Looks again at `quest`, which the other end renamed while
    /// this machine held it and the id it had both: kept as held so
    /// while both stand, and taken as renamed once only the id it
    /// had does.
    fn settles_both(&mut self, quest: String) {
        let Some(was) = was_of(&quest) else {
            return;
        };
        match (self.places.stands(&was), self.places.stands(&quest)) {
            (true, true) => {
                self.rest.renamed.both.insert(quest);
            }
            (true, false) => self.takes_rename(&quest, &was),
            (false, _) => {}
        }
    }

    /// The renames this look says ahead of what it shares: one for
    /// each hypha among `shares` that was renamed here, to an end
    /// that takes this end at its word, the end this machine made
    /// or a peer ([`Self::beside_a_peer`]), once a link. An end
    /// that reads none is owed none: no hypha renamed here is among
    /// what a look shares with it ([`Self::unrenamed`]).
    pub(super) fn renames_owed(&mut self, shares: &BTreeMap<String, Told>) -> Vec<Say> {
        let taken = self.made == Made::ByThisEnd || self.beside_a_peer();
        if self.rest.renamed.marks.done.is_empty() || !taken {
            return Vec::new();
        }
        let Link { marks, said, .. } = &mut self.rest.renamed;
        let mut owed = Vec::new();
        for quest in &marks.done {
            let Some(was) = was_of(quest).filter(|_| shares.contains_key(quest)) else {
                continue;
            };
            if said.insert(quest.clone()) {
                let quest = quest.clone();
                owed.push(Say::Renamed { quest, was });
            }
        }
        owed
    }

    /// Takes the other end's word that the hypha `was` goes by
    /// `quest` now. The two ids are held to their shapes before
    /// either names a path: a rename is one from an id under the
    /// older word to the id of its own day and tag under the newer,
    /// and no other. The word is taken only from the end that made
    /// this machine, as this machine's own record says, or from a
    /// peer ([`Self::beside_a_peer`]); a worker's is never taken.
    /// A word of a hypha this machine keeps nothing of under the id
    /// it had is passed over before whose it is is weighed, as that
    /// of a hypha renamed here already is. What it then does is
    /// [`Self::takes_rename`]'s. Nothing here fails the link: what
    /// isn't taken is said in the log, once. Nothing is said back,
    /// whatever came of it, and a rename taken is never said to the
    /// end that said it.
    pub(super) fn hear_renamed(&mut self, quest: &str, was: &str) -> Vec<Say> {
        if !renames(was, quest) {
            if self.tells_once(Once::Unshaped, "") {
                said!(
                    "{} said a rename of {} to {}, and one is taken only from a QEST id to \
                     the HYPH id of its own day and tag, so nothing is renamed",
                    self.other,
                    shown(was),
                    shown(quest)
                );
            }
            return Vec::new();
        }
        if !self.places.stands(was) {
            return Vec::new();
        }
        if self.made != Made::ByTheOther && !self.beside_a_peer() {
            if self.tells_once(Once::Untaken, was) {
                said!(
                    "{} said a rename of {was}, and a rename is taken only from the machine \
                     that made this one or between two machines no machine made, so nothing \
                     is renamed",
                    self.other
                );
            }
            return Vec::new();
        }
        self.rest.renamed.said.insert(quest.to_owned());
        self.takes_rename(quest, was);
        Vec::new()
    }

    /// Renames what this machine keeps of the hypha `was` to
    /// `quest`, at a word of the other end's already taken
    /// ([`Self::hear_renamed`]). Nothing here under `was` is nothing
    /// to rename. Where something stands under `quest` too neither
    /// is moved, and neither is said on this link until one is gone:
    /// two hyphae are never merged. Otherwise the moves are marked
    /// as under way, so neither id is said on any link until they
    /// are made, and made at once unless a session lives on the
    /// hypha here, whose folders a rename would take: then they wait
    /// for a whole look that finds none ([`Self::finishes`]). Moves
    /// that fail are tried again so too.
    fn takes_rename(&mut self, quest: &str, was: &str) {
        if !self.places.stands(was) {
            return;
        }
        let other = self.other.clone();
        if self.places.stands(quest) {
            if self.rest.renamed.both.insert(quest.to_owned()) {
                said!(
                    "{other} renamed {was} to {quest} and this machine holds both, so neither \
                     is moved, or shared on this link, until one is gone: two hyphae are never \
                     merged"
                );
            }
            return;
        }
        let begun = Marks::of(&self.places.state).begin(quest, false);
        self.rest.renamed.marks.moving.insert(quest.to_owned());
        match begun {
            Ok(Mark::Moving { mentions: false }) => {}
            // One asked on this machine too, which is finished by
            // asking it again, or one whose moves are marked made.
            Ok(_) => return,
            Err(error) => {
                said!(
                    "{other} renamed {was} to {quest}, which can't be marked as under way \
                     here, so nothing is moved and neither is said on this link: {error}"
                );
                return;
            }
        }
        if self.lived_on(was) {
            said!(
                "{other} renamed {was} to {quest} while a session lives on it here, so it is \
                 shared on no link, and is moved once none does"
            );
            return;
        }
        match self.places.renames(was, quest, false) {
            Ok(made) => {
                self.moved_to(quest, was);
                if made.is_none() {
                    return;
                }
                said!(
                    "{quest} was {was} here until {other} renamed it: its record, scratch, \
                     ledger and marks are under {quest} now"
                );
            }
            Err(error) => said!(
                "{other} renamed {was} to {quest}, and the moves that rename it here were \
                 cut short, so neither is shared until a whole look finishes them: {error}"
            ),
        }
    }

    /// Forgets what this link heard and kept of hypha `id`, which it
    /// shares no longer under that id: one stopped, or one renamed.
    pub(super) fn forgets(&mut self, id: &str) {
        self.unsaid.remove(id);
        if let Some(keeper) = self.untaken.keeper.as_mut() {
            keeper.late.remove(id);
        }
        self.too_large.remove(id);
        self.handed.remove(id);
        self.spent_owed.remove(id);
        self.spent_told.remove(id);
        self.sent_here.remove(id);
        self.by_name.remove(id);
        self.looked_at.remove(id);
        self.held_back.remove(id);
        self.refused.remove(id);
        self.refused_holds.remove(id);
        self.ungiven_holds.remove(id);
        self.untaken.read_holds.remove(id);
        self.untaken.mark.waited.remove(id);
        self.owed.retain(|say| say.quest() != Some(id));
        self.to_want.remove(id);
        self.wanted.retain(|(quest, _), _| quest != id);
        self.unanswered.retain(|(quest, _)| quest != id);
        self.forgets_places(id);
        self.untrue.retain(|(quest, _), _| quest != id);
        self.no_body.unasked.retain(|(quest, _), _| quest != id);
        self.told_untrue.retain(|(quest, _)| quest != id);
        self.beside_as.retain(|(quest, _), _| quest != id);
        self.apart_beside.remove(id);
        self.unseen_said.remove(id);
        self.readme_ended.remove(id);
        self.stands_over.retain(|(quest, _), _| quest != id);
        self.settled.forget(id);
        self.held_journeys.remove(id);
        self.rest.awaited.forget(id);
        self.watch.forget(id);
    }
}

/// Moves what lies at `from` to `to` by one rename, opening nothing
/// inside it. Nothing at `from` moves nothing, as where it was moved
/// before.
///
/// # Errors
///
/// When something lies at `to` already, which is never written
/// over, or the rename fails.
fn moved(from: &Path, to: &Path) -> io::Result<()> {
    match fs::symlink_metadata(from) {
        Ok(_) => {}
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(error),
    }
    if fs::symlink_metadata(to).is_ok() {
        return Err(io::Error::new(
            io::ErrorKind::AlreadyExists,
            format!(
                "{} is there already, and nothing is moved over it from {}",
                to.display(),
                from.display()
            ),
        ));
    }
    fs::rename(from, to)
}

impl Places {
    /// Whether this machine keeps anything of a hypha under `id`: a
    /// record, a scratch or a ledger. An id that is no hypha's names
    /// none of them, so nothing is looked for under one.
    pub(crate) fn stands(&self, id: &str) -> bool {
        let lies = |path: &Path| fs::symlink_metadata(path).is_ok();
        is_quest(id)
            && (lies(&self.record(id))
                || lies(&self.scratch.join(id))
                || lies(&self.ledgers().lies(id)))
    }

    /// Keeps what a hello of `machine`'s, read on a link here, said
    /// of reading a rename: its mark is laid where it `reads` one
    /// and taken away where it doesn't, so a machine put back to an
    /// older build loses its mark at its next link. A hello that
    /// says what the mark does writes nothing, as nearly every one
    /// of the links a node begins does.
    ///
    /// # Errors
    ///
    /// When `machine` is no machine's name, or the mark can't be
    /// laid or taken away.
    pub(crate) fn hello_read(&self, machine: &str, reads: bool) -> io::Result<()> {
        if !may_be_machine(machine) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!("{} is no machine's name", shown(machine)),
            ));
        }
        if self.reads_renames(machine) == reads {
            return Ok(());
        }
        let folder = self.state.join(READS);
        if reads {
            fs::create_dir_all(&folder)?;
            fs::write(folder.join(machine), "")
        } else {
            unless_gone(fs::remove_file(folder.join(machine)))
        }
    }

    /// Lets go of `machines`, which the realm has let go of for
    /// good: in each ledger naming one ([`Ledgers::let_go`], whose
    /// answer this is), and of the mark of each one's hello, so the
    /// marks don't outgrow the machines made. A mark that can't be
    /// taken away is said in the log and fails nothing: it is one
    /// empty file, of a machine no rename is refused for.
    ///
    /// # Errors
    ///
    /// When the hyphae shared can't be listed.
    ///
    /// [`Ledgers::let_go`]: crate::share::ledger::Ledgers::let_go
    pub fn let_go(&self, machines: &BTreeSet<String>) -> io::Result<LetGo> {
        for machine in machines {
            if let Err(error) = self.hello_read(machine, false) {
                said!(
                    "the mark of {machine}'s hello couldn't be taken away as {machine} was let \
                     go, so it is kept: {error}"
                );
            }
        }
        self.ledgers().let_go(machines)
    }

    /// Whether the last hello of `machine`'s read on a link here
    /// said its end reads a rename: its mark stands. A name that is
    /// no machine's has none, so no name leads out of the folder.
    #[must_use]
    pub(crate) fn reads_renames(&self, machine: &str) -> bool {
        let mark = self.state.join(READS).join(machine);
        may_be_machine(machine) && fs::symlink_metadata(mark).is_ok()
    }

    /// The id this machine keeps the hypha `id` names under: the
    /// one it was given, where `id` is the one it had and the mark
    /// here says its moves are made, and `id` itself otherwise.
    #[must_use]
    pub(crate) fn goes_by(&self, id: String) -> String {
        match twin(&id) {
            Some(quest) if matches!(self.renaming(&quest), Ok(Mark::Done)) => quest,
            _ => id,
        }
    }

    /// How the mark of the hypha given the id `quest` stands here
    /// ([`Marks::stands`]).
    ///
    /// # Errors
    ///
    /// When a mark is there and can't be read.
    pub(crate) fn renaming(&self, quest: &str) -> io::Result<Mark> {
        Marks::of(&self.state).stands(quest)
    }

    /// Whether `id` is the other id of a hypha this machine keeps or
    /// is renaming, so that nothing is taken up under it beside that
    /// one: the id a hypha renamed here had, either id of one whose
    /// moves are under way, and an id with no record here whose
    /// other id, older or newer, has one.
    pub(super) fn twinned(&self, id: &str) -> bool {
        let (quest, other) = match (twin(id), was_of(id)) {
            (Some(quest), _) => (quest.clone(), quest),
            (None, Some(was)) => (id.to_owned(), was),
            (None, None) => return false,
        };
        let marked = match Marks::of(&self.state).stands(&quest) {
            Ok(Mark::Moving { .. }) => true,
            Ok(Mark::Done) => id != quest,
            Ok(Mark::None) | Err(_) => false,
        };
        marked || (self.record(&other).exists() && !self.record(id).exists())
    }

    /// Whether this machine keeps a record of hypha `id`, under that
    /// id or as the other id of one it keeps ([`Self::twinned`]).
    pub(super) fn recorded(&self, id: &str) -> bool {
        self.record(id).exists() || self.twinned(id)
    }

    /// The hypha `readme` names above its own, by the id that one's
    /// record is kept under here: the id it was given where the
    /// README names it by the id it had and only the newer has a
    /// record.
    pub(super) fn above_of(&self, readme: &str) -> Option<String> {
        parent(readme).map(|named| self.named_here(named))
    }

    /// The id the record of the hypha a README names as `named` is
    /// kept under here ([`Self::above_of`]): asked of the disk each
    /// time, since a record comes and goes under a README that
    /// stands as it was read.
    pub(super) fn named_here(&self, named: String) -> String {
        let given = twin(&named)
            .filter(|given| !self.record(&named).exists() && self.record(given).exists());
        given.unwrap_or(named)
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
        if !renames(was, quest) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!("{} is not renamed to {}", shown(was), shown(quest)),
            ));
        }
        let ledgers = self.ledgers();
        let held_as_was = ledgers.hold(was)?;
        let held = ledgers.hold(quest)?;
        let _gifts = self.holds_gifts()?;
        let marks = Marks::of(&self.state);
        let owes = match marks.begin(quest, mentions)? {
            Mark::Done => return Ok(None),
            Mark::Moving { mentions } => mentions,
            Mark::None => false,
        };
        let mut rewritten = Rewritten::default();
        if owes {
            let records = [was, quest].map(|id| self.record(id));
            if let Some(record) = records.iter().find(|record| record.is_dir()) {
                rewritten = mentions::rewrite(record, &self.home, was, quest)?;
            }
            marks.rewritten(quest)?;
        }
        ledgers.set_by(&held_as_was, quest)?;
        moved(&self.record(was), &self.record(quest))?;
        moved(&self.scratch.join(was), &self.scratch.join(quest))?;
        for folder in BY_MACHINE {
            let machines = match fs::read_dir(self.state.join(folder)) {
                Ok(machines) => machines,
                Err(error) if error.kind() == io::ErrorKind::NotFound => continue,
                Err(error) => return Err(error),
            };
            for machine in machines {
                let machine = machine?.path();
                if machine.is_dir() {
                    moved(&machine.join(was), &machine.join(quest))?;
                }
            }
        }
        held.lay_set_by()?;
        marks.finish(quest)?;
        Ok(Some(rewritten))
    }
}
