//! The quests a worker machine keeps that nothing ever shared, which
//! its node shares itself as its link to the machine that made it
//! looks.
//!
//! A quest a session makes on a worker machine reaches the machine
//! that made that one only once the worker's node names it shared,
//! and a session's harness asks the node for that
//! ([`Places::offer_for_a_session`]) as a quest is made and as a
//! session already on one starts. A quest neither ask named, or one
//! whose ask the node never answered, would stay on the worker for
//! good. So the node walks its own quests' folder on each link to
//! its maker, where the record of that maker was laid as the
//! machine was made: once what the maker shares was heard on the
//! link, and again each [`WALK_AGAIN`] while that link stands. It
//! shares each quest there that was never shared
//! ([`Places::never_shared`]) and hasn't ended, the newest first,
//! judged as a session's ask is: [`MOST_A_WALK`] shared a walk at
//! most and [`MOST_JUDGED_A_WALK`] judged.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io;
use std::time::{Duration, Instant};

use super::{Exchange, How, MOST_BEGUN, Places, is_quest};

/// How long a link that stands waits between two walks of the
/// quests' folder: a quest made between two of them and asked for
/// by no harness is shared at the next, at the cost of one listing
/// of one folder of this machine's own.
pub(super) const WALK_AGAIN: Duration = Duration::from_secs(600);

/// The most quests one walk shares. The look that follows reads
/// each one shared whole, so a worker holding many never shared, as
/// one first taking this build may, reads no more than these at one
/// look. A walk that stops for these begins the next at the newest
/// again, those it shared having left the list.
pub(super) const MOST_A_WALK: usize = 8;

/// The most quests one walk judges as a session's ask is judged:
/// those it shares and those refused. A worker keeping many whose
/// share is refused, as one whose README can't be read is, judges
/// no more than these at one look, and a walk that stops for them
/// has the next begin past the last quest it came to, so each is
/// come to in its turn. One left for having ended is not judged:
/// it costs its README read, and that of each quest above it.
pub(super) const MOST_JUDGED_A_WALK: usize = 16;

/// The most quests a link names in one line or one kind of line,
/// those past them said by a count or as more.
const MOST_NAMED_A_LINE: usize = 8;

/// How many walks a link forgets what it said after, so what stands
/// for long is said again: an hour of them at the least, as
/// [`WALK_AGAIN`] is ten minutes. A link made anew has said
/// nothing.
const SAID_AGAIN: u32 = 6;

/// What a link keeps of its walks.
#[derive(Debug, Default)]
pub(super) struct Walks {
    /// When the next walk is due: none before the link's first
    /// walk.
    pub(super) again: Option<Instant>,
    /// When the first walk is due though nothing was heard of what
    /// the other end shares: none before the link's first look.
    pub(super) first: Option<Instant>,
    /// How many walks this link has made.
    made: u32,
    /// What this link said since it last forgot.
    said: Said,
    /// The last quest the walk before came to, where it stopped for
    /// having judged its most: the next begins past it.
    past: Option<String>,
}

/// What a link said of its walks, forgotten each [`SAID_AGAIN`].
#[derive(Debug, Default)]
struct Said {
    /// The quests said unshared, each by its own line.
    unshared: BTreeSet<String>,
    /// Whether it said more went unshared than those.
    more: bool,
    /// Whether it said a walk that could share nothing.
    untold: bool,
    /// Whether it said which quests a walk left for having ended.
    left: bool,
}

impl Places {
    /// The quests kept here that nothing kept says were ever shared
    /// from this machine, the newest id first, so a quest a session
    /// works now goes before those long made: each name in
    /// the quests' folder shaped as a quest's id whose record is a
    /// folder, a link to one never followed, and of which this
    /// machine keeps no ledger, no mark of a person's stop and no
    /// line of a share once stopped ([`Ledgers::never_shared`]).
    ///
    /// # Errors
    ///
    /// When the quests' folder can't be listed, or what is kept of
    /// one quest can't be looked for ([`Untold`]): not knowing is
    /// not never shared, so no quest is answered.
    ///
    /// [`Ledgers::never_shared`]: crate::share::ledger::Ledgers::never_shared
    pub(super) fn never_shared(&self) -> Result<Vec<String>, Untold> {
        let entries = match fs::read_dir(&self.quests) {
            Ok(entries) => entries,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(error) => return Err(Untold::Unlisted(error)),
        };
        let ledgers = self.ledgers();
        let mut found = Vec::new();
        for entry in entries {
            let entry = entry.map_err(Untold::Unlisted)?;
            let name = entry.file_name();
            let Some(id) = name.to_str().filter(|name| is_quest(name)) else {
                continue;
            };
            // As the entry itself, not followed: a link laid among
            // the quests is no quest made here.
            let folder = entry.file_type().map_err(Untold::Unlisted)?.is_dir();
            let never = || ledgers.never_shared(id);
            if folder && never().map_err(|error| Untold::Unlooked(id.to_owned(), error))? {
                found.push(id.to_owned());
            }
        }
        // An id opens with the day its quest was made.
        found.sort_unstable_by(|one, other| other.cmp(one));
        Ok(found)
    }
}

impl Places {
    /// Whether the record of which machine made this one was laid
    /// as the machine was made, so a walk may share with that
    /// maker unasked: one kept on an end's own first word
    /// ([`Self::maker_said_first`]) names none for it, since a
    /// machine beside this one may have said the word first.
    ///
    /// # Errors
    ///
    /// Where the record was kept so, or whether it was can't be
    /// looked for ([`Untold`]).
    fn maker_laid(&self) -> Result<(), Untold> {
        match self.maker_said_first() {
            Ok(false) => Ok(()),
            Ok(true) => Err(Untold::SaidFirst),
            Err(error) => Err(Untold::Unmarked(error)),
        }
    }
}

/// Why a walk shares nothing.
pub(super) enum Untold {
    /// The quests' folder can't be listed.
    Unlisted(io::Error),
    /// What is kept of this quest can't be looked for, as the error
    /// says with the file's name.
    Unlooked(String, io::Error),
    /// The machine kept as having made this one is kept so on its
    /// own first word.
    SaidFirst,
    /// Whether it is kept so can't be looked for.
    Unmarked(io::Error),
}

impl Walks {
    /// Whether a walk is due at `now`, and if so when the next is.
    /// A link's first waits until what the other end shares was
    /// `heard` on it: a record kept here with no ledger, of a quest
    /// the maker shares to this machine, is then taken up as the
    /// maker's, which moves it aside for the maker's copy, before a
    /// walk could share it as this machine's own. A maker that
    /// shares nothing here says nothing, so the first walk waits no
    /// longer than [`WALK_AGAIN`] from the link's first look. Each
    /// [`SAID_AGAIN`] walks, the first among them, begin with
    /// nothing said.
    fn due(&mut self, now: Instant, heard: bool) -> bool {
        let due = match self.again {
            Some(again) => now >= again,
            None => heard || now >= *self.first.get_or_insert(now + WALK_AGAIN),
        };
        if !due {
            return false;
        }
        self.again = Some(now + WALK_AGAIN);
        if self.made.is_multiple_of(SAID_AGAIN) {
            self.said = Said::default();
        }
        self.made = self.made.wrapping_add(1);
        true
    }

    /// Says that the share of quest `id` wasn't made, as `why`
    /// says, once in [`SAID_AGAIN`] walks and for
    /// [`MOST_NAMED_A_LINE`] quests at most, then once that more
    /// went so.
    fn unshared(&mut self, id: &str, why: &Why, maker: &str) {
        if self.said.unshared.contains(id) {
            return;
        }
        if self.said.unshared.len() >= MOST_NAMED_A_LINE {
            if !std::mem::replace(&mut self.said.more, true) {
                said!(
                    "more hyphae kept here and shared by nothing went unshared so than the \
                     {MOST_NAMED_A_LINE} named, none of them named; this is said once an \
                     hour while that link stands"
                );
            }
            return;
        }
        self.said.unshared.insert(id.to_owned());
        match why {
            Why::Refused(why) => said!(
                "{id} is kept here and shared by nothing, and this node's own share of it as \
                 its link to {maker} looked was refused: {why}. A later walk tries it \
                 again; this is said once an hour while that link stands"
            ),
            Why::Failed(error) => said!(
                "{id} is kept here and shared by nothing, and this node's own share of it as \
                 its link to {maker} looked failed: {error}. A later walk tries it again \
                 unless its ledger was kept by then, which shares it; this is said once an \
                 hour while that link stands"
            ),
        }
    }

    /// Says, once in [`SAID_AGAIN`] walks, that a walk shared
    /// nothing, as `untold` says: it couldn't tell what was never
    /// shared, of the quests' folder of `places` or of one quest's
    /// kept files, or its record of `maker` is no laid one.
    fn untold(&mut self, untold: &Untold, places: &Places, maker: &str) {
        if std::mem::replace(&mut self.said.untold, true) {
            return;
        }
        match untold {
            Untold::SaidFirst => said!(
                "this node shares no hypha made here that nothing shared as its link to \
                 {maker} looks, since its record that {maker} made this machine was kept on \
                 {maker}'s own first word: a hand that knows its maker writes that machine's \
                 name to made-by in this machine's state where it isn't the name there, and \
                 then removes the mark said-made-by beside it, with the node stopped"
            ),
            Untold::Unmarked(error) => said!(
                "this node shares no hypha made here that nothing shared as its link to \
                 {maker} looks, since whether its record that {maker} made this machine was \
                 kept on {maker}'s own first word can't be looked for ({error}): it looks \
                 again at its next walk"
            ),
            Untold::Unlisted(error) => said!(
                "this node can't list its hyphae's folder, {}, so a hypha made here that \
                 nothing shared stays unshared until it can: {error}",
                places.quests.display()
            ),
            Untold::Unlooked(quest, error) => said!(
                "this node can't tell whether {quest} was shared here before, so no hypha \
                 made here that nothing shared is shared until it can: {error}"
            ),
        }
    }

    /// Says, once in [`SAID_AGAIN`] walks, the quests a walk left
    /// unshared for having ended: the `first` of them by name, and
    /// how many of the `count` it came to are more than those.
    fn left(&mut self, first: &[String], count: usize) {
        if count == 0 || std::mem::replace(&mut self.said.left, true) {
            return;
        }
        let more = match count - first.len() {
            0 => String::new(),
            more => format!(", and {more} more that this walk came to"),
        };
        said!(
            "this node leaves unshared what is kept here, shared by nothing and said ended \
             by its own README or that of a hypha above it: {}{more}",
            first.join(", ")
        );
    }
}

/// What one walk has done so far.
#[derive(Default)]
struct Walk {
    /// The quests it came to, each once.
    came: BTreeSet<String>,
    /// Those of them it left for having ended, or for lying under
    /// one that did.
    left: BTreeSet<String>,
    /// The first [`MOST_NAMED_A_LINE`] of those, as it came to them.
    first_left: Vec<String>,
    /// Of each quest above one it came to that is kept as shared
    /// once and is shared no longer, whether its README says it
    /// ended.
    stopped: BTreeMap<String, bool>,
    /// How many it shared.
    shared: usize,
    /// How many it judged as a session's ask is: those shared among
    /// them.
    judged: usize,
}

impl Walk {
    /// Whether the walk has shared or judged its most.
    fn full(&self) -> bool {
        self.shared == MOST_A_WALK || self.judged == MOST_JUDGED_A_WALK
    }

    /// Leaves `quest` unshared, as one that ended or lies under one.
    fn leaves(&mut self, quest: &str) {
        self.came.insert(quest.to_owned());
        if self.left.insert(quest.to_owned()) && self.first_left.len() < MOST_NAMED_A_LINE {
            self.first_left.push(quest.to_owned());
        }
    }
}

impl Exchange {
    /// Shares the quests kept here that were never shared
    /// ([`Places::never_shared`]), where the other end made this
    /// machine and a walk is due ([`Walks::due`]): each as a
    /// session's ask shares one ([`Places::offer_for_a_session`]), a
    /// quest above it that was never shared either before it.
    ///
    /// One whose README says it ended is left unshared, and each
    /// under it with it: a look stops the share of a quest ended
    /// here that the other end doesn't name, as it names none it
    /// never heard of, so its share would be kept and ended at every
    /// walk, and a quest is shared only under one that is. So is
    /// each under a quest that ended and whose share stopped since.
    ///
    /// A walk shares [`MOST_A_WALK`] at most and judges
    /// [`MOST_JUDGED_A_WALK`]. One that stops for having shared its
    /// most begins the next at the newest again, since those it
    /// shared have left the list; one that stops for having judged
    /// its most has the next begin past the last quest it came to,
    /// so those refused keep no other from its turn while the link
    /// stands. A walk that can't tell what was never shared shares
    /// nothing, nor does one whose record of its maker was kept on
    /// that maker's own first word ([`Places::maker_laid`]).
    pub(super) fn shares_made_here(&mut self) {
        let heard = self.theirs.is_some();
        if !self.made_by_the_other() || !self.made_here.due(Instant::now(), heard) {
            return;
        }
        let laid = self.places.maker_laid();
        let found = match laid.and_then(|()| self.places.never_shared()) {
            Ok(found) => found,
            Err(untold) => {
                self.made_here.untold(&untold, &self.places, &self.other);
                return;
            }
        };
        let never: BTreeSet<&String> = found.iter().collect();
        let past = self.made_here.past.take();
        let from = found.partition_point(|id| past.as_ref().is_some_and(|past| id >= past));
        let mut walk = Walk::default();
        let mut last = None;
        for id in &found[from..] {
            let (above, _) = self
                .places
                .above_named(id, |at| self.places.session_named_above(at));
            let mut kept = above.iter().filter(|one| !never.contains(one));
            let whole = if kept.any(|one| self.ended_unshared(one, &mut walk)) {
                walk.leaves(id);
                true
            } else {
                let first = above.iter().rev().filter(|one| never.contains(one));
                self.shares_under(first.chain([id]), &mut walk)
            };
            // A walk passes one quest at the least, so none whose
            // quests above fill a walk keeps the rest from theirs.
            if whole || last.is_none() {
                last = Some(id);
            }
            if !whole {
                break;
            }
        }
        self.made_here.left(&walk.first_left, walk.left.len());
        let judged_most = walk.judged == MOST_JUDGED_A_WALK && walk.shared < MOST_A_WALK;
        let more = last.is_some_and(|last| found.last() != Some(last));
        self.made_here.past = last.filter(|_| judged_most && more).cloned();
    }

    /// Whether `above`, a quest above one never shared of which
    /// something is kept here, is shared no longer and has a README
    /// that says it ended, read once a walk: no share of it stands
    /// for long ([`Self::shares_made_here`]), so none of a quest
    /// under it is asked.
    fn ended_unshared(&self, above: &str, walk: &mut Walk) -> bool {
        if let Some(ended) = walk.stopped.get(above) {
            return *ended;
        }
        let ended = !self.places.ledgers().shares(above) && self.places.ended_by_readme(above).0;
        walk.stopped.insert(above.to_owned(), ended);
        ended
    }

    /// Shares each of `chain`, a quest never shared with those above
    /// it that never were, the topmost first, until `walk` is full;
    /// and answers whether it came to them all. Under one that
    /// ended, the rest are left with it.
    fn shares_under<'a>(
        &mut self,
        chain: impl Iterator<Item = &'a String>,
        walk: &mut Walk,
    ) -> bool {
        let mut ended = false;
        for one in chain {
            if ended || walk.left.contains(one) {
                ended = true;
                walk.leaves(one);
                continue;
            }
            if walk.came.contains(one) {
                continue;
            }
            if walk.full() {
                return false;
            }
            walk.came.insert(one.clone());
            match self.shares_one_made_here(one) {
                Tried::Ended => {
                    ended = true;
                    walk.leaves(one);
                }
                Tried::Shared => {
                    walk.shared += 1;
                    walk.judged += 1;
                }
                Tried::Judged => walk.judged += 1,
            }
        }
        true
    }

    /// Shares quest `id`, one never shared, as a session's ask
    /// would, unless its README says it ended, as a look reads it
    /// ([`Places::ended_by_readme`]); and says what came of it.
    fn shares_one_made_here(&mut self, id: &str) -> Tried {
        if self.places.ended_by_readme(id).0 {
            return Tried::Ended;
        }
        let maker = &self.other;
        let why = match self.places.offer_for_a_session(id, maker) {
            Ok(Ok(stands)) if stands.how() == How::Now => {
                said!(
                    "this node shared {id}, a hypha made here that nothing had shared, as its \
                     link to {maker} looked: {maker} takes it up where it holds no hypha of \
                     that id and fewer than {MOST_BEGUN} hyphae this machine began stand there"
                );
                return Tried::Shared;
            }
            // A session's ask shared it since the folder was listed.
            Ok(Ok(_)) => return Tried::Judged,
            Ok(Err(why)) => Why::Refused(why),
            Err(error) => Why::Failed(error),
        };
        self.made_here.unshared(id, &why, maker);
        Tried::Judged
    }
}

/// Why a walk's share of one quest wasn't made.
enum Why {
    /// The judging a session's ask goes through refused it, in these
    /// words.
    Refused(String),
    /// A file of this machine's own failed it, where its ledger may
    /// stand kept by then.
    Failed(io::Error),
}

/// What came of one quest at a walk.
enum Tried {
    /// It is shared now.
    Shared,
    /// It was judged and not shared by this: refused, failed, or
    /// shared already.
    Judged,
    /// Its README says it ended, so it is left unshared.
    Ended,
}
