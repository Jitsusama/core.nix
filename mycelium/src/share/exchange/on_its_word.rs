//! A quest this machine holds on the word of a worker machine
//! beside it, the machine that made both having said nothing of it.
//!
//! A worker machine carries a session of a quest it writes to a
//! worker machine beside it on its own word. The machine the session
//! lands on takes the quest's handover on that word only where it
//! holds nothing of the quest: no ledger of it, no stop of a
//! person's, no record, no scratch, and nothing standing between it
//! and any machine beside it of that quest. A quest it holds any of
//! goes by the word of the machine that made it, as before. It keeps
//! a mark of its own beside the carry's that the quest came so
//! ([`ON_ITS_WORD`]), and holds so many quests on one machine's word
//! and so many on all such words and no more ([`HELD_ON_ONE_WORD`],
//! [`HELD_ON_WORDS`]).
//!
//! The mark is this machine's record of whose word it took, and is
//! read as the word of the machine that made it by nothing: no
//! machine beside is answered for a quest by it, no run is let by
//! it, and what this machine writes of the quest reaches the machine
//! that made it by no road it opens.
//!
//! A person taking the quest back from that machine here takes the
//! mark away ([`Places::take_back`]), and a quest once taken back so
//! is held on that machine's word no more. Three things take it away
//! with no person's word, so the counts never wait on a command. The
//! machine that made this one saying that machine was given the
//! quest takes it ([`lifted_as_given`]): the quest goes by that word
//! from then. And a mark made long ago for a quest none of which is
//! held here any more is a word left behind
//! ([`WORD_STANDS_UNHELD`]): it counts no more, holds the quest to
//! no machine's word, and goes with the handover's mark as the next
//! mark is made, so the quest may come again as any other. And a
//! quest held so for a pass ahead that no carry followed is let go
//! by this machine's node once it has dropped the pass's parts
//! ([`Places::let_go_of_a_pass`]): the mark, the ledger and the
//! ahead file go together, and only where nothing else of the quest
//! stands here.
//!
//! While the mark stands, of a quest that hasn't ended here, this
//! machine's share of the quest stands too, through the word of the
//! machine that made it that it knows the quest
//! ([`Places::holds_live_on_a_word`]): the session carried here
//! writes on, and that word would leave its work shared by no
//! machine with nothing said to it.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::Duration;

use super::{
    AHEAD, BOUND, CARRY, HANDOVER, Places, TAKEN_HOME_FOR, gifts_held_still, handover_of, is_quest,
    sibling_name,
};
use crate::carry::through::short_host;
use crate::declared::quoted;
use crate::share::ledger::{Ledger, clock};

/// The mark, among what stands between this machine and a worker
/// machine beside it of one quest, that this machine holds the quest
/// on that machine's own word.
pub(super) const ON_ITS_WORD: &str = "on-its-word";

/// How many quests a machine holds on the word of one worker machine
/// beside it.
pub const HELD_ON_ONE_WORD: usize = 32;

/// How many quests a machine holds on the words of all the worker
/// machines beside it.
pub const HELD_ON_WORDS: usize = 64;

/// How long a mark stands, from when it was made, for a quest none
/// of which this machine holds: as long as the mark of a carry asked
/// back opens anything ([`TAKEN_HOME_FOR`]), six hours, past the
/// longest a carry runs by reading its steps, so the mark of an
/// arrival whose handover is still crossing is never taken for one
/// left behind.
const WORD_STANDS_UNHELD: Duration = TAKEN_HOME_FOR;

/// The folder of a quest's scratch that this machine's node makes
/// for each run of the harness there, a pass's laying and dropping
/// among them. No share names it.
const TMP: &str = "tmp";

/// The folder of a quest's scratch that the parts of a pass lie in,
/// in a folder for each machine they left.
const BULK: &str = "bulk";

/// Why a quest is taken on no word of the machine beside this one
/// that asks ([`Places::takes_on_its_word`]).
#[derive(Debug)]
pub enum OnNoWord {
    /// This machine holds some of the quest already, which this
    /// names, so the quest goes by the word of the machine that made
    /// this one.
    Held(&'static str),
    /// It holds as many quests so as it may, or what it holds
    /// couldn't be read: which, for this machine's log.
    Kept(String),
}

impl OnNoWord {
    /// Why, in words for this machine's log.
    fn said(&self) -> String {
        match self {
            Self::Held(what) => format!("this machine holds {what} already"),
            Self::Kept(why) => why.clone(),
        }
    }
}

impl Places {
    /// Whether this machine holds quest `id` on the own word of
    /// `from`, a worker machine beside it: its mark stands
    /// ([`ON_ITS_WORD`]), a file in folders that are each a folder
    /// and no link, and is no word left behind
    /// ([`Self::left_behind`]). Never where the names can't be a
    /// quest's and a machine's.
    ///
    /// # Errors
    ///
    /// When the mark can't be looked for.
    pub fn held_on_its_word(&self, from: &str, id: &str) -> io::Result<bool> {
        if !is_quest(id) || !sibling_name(from) {
            return Ok(false);
        }
        let pair = self.carry_from(from, id);
        Ok(is_folder(&pair)?
            && is_file(&pair.join(ON_ITS_WORD))?
            && !self.left_behind(id, &pair)?)
    }

    /// Whether this machine holds quest `id`, one that hasn't ended
    /// here, on the own word of a machine beside it
    /// ([`Self::held_on_its_word`]), however long ago that word's
    /// mark was made. Its share of such a quest stands through the
    /// word of the machine that made it that it knows the quest
    /// ([`Exchange::hears_known`]). A quest that ended here is none:
    /// its end is held off for so long and no longer
    /// ([`Self::carried_on_a_word`]).
    ///
    /// [`Exchange::hears_known`]: super::Exchange::hears_known
    pub(super) fn holds_live_on_a_word(&self, id: &str) -> bool {
        // A mark, or the folder of the machines beside, that can't
        // be looked for holds nothing: the share then stops on that
        // word as it did before any mark held it.
        let held = |from: &str| self.held_on_its_word(from, id).unwrap_or(false);
        let beside = folders_in(&self.state.join("siblings")).unwrap_or_default();
        beside.iter().any(|(from, _)| held(from)) && !self.ended(id)
    }

    /// Whether this machine would take quest `id` on the own word of
    /// `from`, a worker machine beside it, the machine that made this
    /// one having said nothing of the two: it holds the quest on
    /// that word already, or it holds nothing of the quest and fewer
    /// quests so than it may. Nothing is written. What a person took
    /// back from `from` here is the caller's to hold against it.
    ///
    /// # Errors
    ///
    /// Why not, for this machine's log alone: said to the machine
    /// that asks, it would tell that machine what this one holds.
    pub fn takes_on_its_word(&self, from: &str, id: &str) -> Result<(), OnNoWord> {
        let unread = |error: io::Error| {
            OnNoWord::Kept(format!(
                "what this machine holds of {id} can't be read: {error}"
            ))
        };
        if !is_quest(id) || !sibling_name(from) {
            return Err(OnNoWord::Kept(format!(
                "{id:?} and {from:?} name no hypha and machine beside this one"
            )));
        }
        if self.held_on_its_word(from, id).map_err(unread)? {
            return Ok(());
        }
        if let Some(what) = self.holds_some_of(id).map_err(unread)? {
            return Err(OnNoWord::Held(what));
        }
        let (one, all) = self.held_on_words(from).map_err(unread)?;
        if one >= HELD_ON_ONE_WORD {
            return Err(OnNoWord::Kept(format!(
                "this machine holds {one} hyphae on {from}'s own word, as many as it holds on \
                 one machine's"
            )));
        }
        if all >= HELD_ON_WORDS {
            return Err(OnNoWord::Kept(format!(
                "this machine holds {all} hyphae on the words of machines beside it, as many \
                 as it holds so"
            )));
        }
        Ok(())
    }

    /// Keeps that this machine holds quest `id` on the own word of
    /// `from` ([`ON_ITS_WORD`]), for an arrival judged let on that
    /// word, judged again here holding this machine's gifts: marked
    /// already it stands; else only where the quest was never taken
    /// back from `from` here and would still be taken
    /// ([`Self::takes_on_its_word`]). So of arrivals judged at once
    /// no more make a mark than the counts hold.
    ///
    /// # Errors
    ///
    /// When it is kept no more than it was. The machine that asked
    /// is told this, so it says only that the arrival is to be asked
    /// again; the log says why.
    pub(super) fn hold_on_its_word(&self, from: &str, id: &str) -> io::Result<()> {
        let gifts = self.holds_gifts().map_err(|error| match error.kind() {
            io::ErrorKind::WouldBlock => io::Error::new(
                io::ErrorKind::WouldBlock,
                format!(
                    "{}, so this arrival makes no mark of {id} and is refused: ask it again \
                     once that one has ended",
                    gifts_held_still()
                ),
            ),
            _ => error,
        })?;
        let kept = self.marked_on_its_word(from, id);
        drop(gifts);
        kept.map_err(|why| {
            said!(
                "carry: an arrival of {id} that {from} asked was let on {from}'s own word as \
                 it was judged, and isn't as its mark is made: {why}"
            );
            io::Error::other(format!(
                "what let this arrival on {from}'s own word as it was judged stands no more, \
                 so it is refused: ask it again"
            ))
        })
    }

    /// [`Self::hold_on_its_word`], for one that holds this machine's
    /// gifts: why the mark isn't made, for the log. The words left
    /// behind are taken away first ([`Self::lift_left_behind`]), this
    /// quest's own among them, which is then marked anew. The mark
    /// says when it was made.
    fn marked_on_its_word(&self, from: &str, id: &str) -> Result<(), String> {
        let unread = |error: io::Error| format!("what stands of {id} can't be read: {error}");
        self.lift_left_behind().map_err(unread)?;
        if self.held_on_its_word(from, id).map_err(unread)? {
            return Ok(());
        }
        if let Some(at) = self.taken_back(from, id).map_err(unread)? {
            return Err(format!("{id} was taken back from {from} here at {at}"));
        }
        self.takes_on_its_word(from, id).map_err(|why| why.said())?;
        let pair = self.carry_from(from, id);
        let now = format!("{}\n", clock());
        let made = fs::create_dir_all(&pair).and_then(|()| fs::write(pair.join(ON_ITS_WORD), now));
        made.map_err(|error| {
            // A folder left with no mark would read as some of the
            // quest held here, and refuse it for good.
            let _ = fs::remove_dir(&pair);
            format!("its mark can't be written: {error}")
        })
    }

    /// What this machine holds of quest `id`, where it holds any: a
    /// ledger of it or the mark of a person's stop, its record, its
    /// scratch, or anything standing between this machine and a
    /// machine beside it of that quest, a taking back among them,
    /// and no word left behind ([`old_word_alone`]).
    fn holds_some_of(&self, id: &str) -> io::Result<Option<&'static str>> {
        if let Some(what) = self.holds_of_its_own(id)? {
            return Ok(Some(what));
        }
        for (_, machine) in folders_in(&self.state.join("siblings"))? {
            let pair = machine.join(id);
            if stands(&pair)? && !old_word_alone(&pair)? {
                return Ok(Some("a word of that hypha and a machine beside it"));
            }
        }
        Ok(None)
    }

    /// What this machine holds of quest `id` itself, where it holds
    /// any: a ledger of it or the mark of a person's stop, its
    /// record or its scratch.
    pub(super) fn holds_of_its_own(&self, id: &str) -> io::Result<Option<&'static str>> {
        let ledgers = self.ledgers();
        if ledgers.shares_surely(id)? || ledgers.unshared(id) {
            return Ok(Some("a ledger of that hypha, or a person's stop of it"));
        }
        if stands(&self.record(id))? {
            return Ok(Some("that hypha's record"));
        }
        if stands(&self.scratch.join(id))? {
            return Ok(Some("that hypha's scratch"));
        }
        Ok(None)
    }

    /// Whether `pair`, what stands between this machine and a
    /// machine beside it of quest `id`, is a word left behind: the
    /// mark of that machine's own word made long ago, alone there
    /// but for the handover's ([`old_word_alone`]), of a quest this
    /// machine holds nothing of itself. It is read as lifted
    /// wherever a mark is read, and is taken away as the next mark
    /// is made ([`Self::lift_left_behind`]). Never where `id` can't
    /// be a quest's.
    fn left_behind(&self, id: &str, pair: &Path) -> io::Result<bool> {
        Ok(is_quest(id) && old_word_alone(pair)? && self.holds_of_its_own(id)?.is_none())
    }

    /// Takes away each word left behind ([`Self::left_behind`]), for
    /// one that holds this machine's gifts: its mark and the
    /// handover's, then the folders that held them where they hold
    /// nothing more, so nothing stands of that quest and machine and
    /// the quest may come again on a word. The log says each.
    fn lift_left_behind(&self) -> io::Result<()> {
        for (machine, folder) in folders_in(&self.state.join("siblings"))? {
            for (quest, pair) in folders_in(&folder)? {
                if !self.left_behind(&quest, &pair)? {
                    continue;
                }
                for mark in [ON_ITS_WORD, CARRY] {
                    match fs::remove_file(pair.join(mark)) {
                        Err(error) if !gone(&error) => return Err(named(&pair, &error)),
                        _ => {}
                    }
                }
                // Refused where another word came to stand there
                // meanwhile, and let be.
                let _ = fs::remove_dir(&pair);
                said!(
                    "carry: {quest} is held on {machine}'s own word no more: its mark was \
                     made more than six hours ago and none of the hypha is held here"
                );
            }
            let _ = fs::remove_dir(&folder);
        }
        Ok(())
    }

    /// How many quests this machine holds on `from`'s own word, and
    /// how many on the words of all the machines beside it, counted
    /// no further than [`HELD_ON_WORDS`] in all. A word left behind
    /// is none of them ([`Self::left_behind`]).
    fn held_on_words(&self, from: &str) -> io::Result<(usize, usize)> {
        let (mut one, mut all) = (0, 0);
        for (machine, folder) in folders_in(&self.state.join("siblings"))? {
            for (quest, pair) in folders_in(&folder)? {
                if !is_file(&pair.join(ON_ITS_WORD))? || self.left_behind(&quest, &pair)? {
                    continue;
                }
                all += 1;
                one += usize::from(machine == from);
                if all >= HELD_ON_WORDS {
                    return Ok((one, all));
                }
            }
        }
        Ok((one, all))
    }

    /// Lets go of quest `id` where this machine holds it on the own
    /// word of `from` for a pass ahead and nothing more
    /// ([`Self::hold_for_a_pass`]), answering whether it did: not
    /// where it keeps no mark of that word. This machine's node asks
    /// it once it has dropped the parts of a pass no session
    /// followed, and keeps a pass laid and a pass dropped of one
    /// quest and machine apart. The quest's ledger is ended first
    /// and held on to the last, so no file's going is said to any
    /// machine and nothing takes the quest up meanwhile. Then each
    /// ahead file and bound mark in `from`'s own folder of the
    /// handover goes with the folders left empty, and the mark
    /// last: one cut short is asked again and carries on. No taking
    /// back is written, so the quest comes on `from`'s word again as
    /// any other. It holds the quest's ledger and this machine's
    /// gifts, so it is for a thread that may block.
    ///
    /// # Errors
    ///
    /// Why not, for this machine's log alone: what else this machine
    /// holds of the quest ([`Self::more_than_a_pass`]), which leaves
    /// all of it as it was, or what couldn't be read or taken away.
    pub fn let_go_of_a_pass(&self, from: &str, id: &str) -> Result<bool, String> {
        if !is_quest(id) || !sibling_name(from) {
            return Err(format!(
                "\"{}\" and \"{}\" name no hypha and machine beside this one",
                quoted(&id),
                quoted(&from)
            ));
        }
        let unread = |error: io::Error| {
            format!("what this machine keeps of {id} for {from} couldn't be read: {error}")
        };
        let untaken = |error: io::Error| {
            format!(
                "what this machine keeps of {id} for a pass of {from}'s couldn't all be taken \
                 away, so it is asked again: {error}"
            )
        };
        let ledgers = self.ledgers();
        // The ledger before the gifts, as a link holds the two.
        let held = ledgers.hold(id).map_err(unread)?;
        let _gifts = self.holds_gifts().map_err(|error| error.to_string())?;
        let pair = self.carry_from(from, id);
        let mark = pair.join(ON_ITS_WORD);
        if !is_folder(&pair).map_err(unread)? || !is_file(&mark).map_err(unread)? {
            return Ok(false);
        }
        let shared = ledgers.shares_surely(id).map_err(unread)?;
        let ledger = shared.then_some(&held.ledger);
        if let Some(what) = self.more_than_a_pass(from, id, ledger).map_err(unread)? {
            return Err(format!(
                "{id} is held on {from}'s own word still: this machine holds {what}"
            ));
        }
        ledgers.end_held_still(id, &held).map_err(untaken)?;
        self.take_ahead_away(from, id).map_err(untaken)?;
        fs::remove_file(&mark).map_err(untaken)?;
        let _ = fs::remove_dir(&pair);
        if let Some(beside) = pair.parent() {
            let _ = fs::remove_dir(beside);
        }
        said!(
            "carry: {id} is held on {from}'s own word no more: the pass ahead it was held \
             for was dropped, and nothing else of the hypha is held here"
        );
        Ok(true)
    }

    /// What this machine holds of quest `id` past what a pass ahead
    /// from `from` laid, where it holds any, `ledger` being the
    /// quest's where it is shared here: another word between the two
    /// machines of it, as a carry's mark, a word of the machine that
    /// made this one or a taking back; a word of it and another
    /// machine beside; a gift of it this machine made; its record; a
    /// ledger of more than `from`'s own folder of the handover
    /// ([`pass_alone`]); or a scratch of more than the ahead files
    /// and bound marks in that folder and the folders a pass's
    /// laying left empty ([`Self::scratch_of_a_pass`]).
    fn more_than_a_pass(
        &self,
        from: &str,
        id: &str,
        ledger: Option<&Ledger>,
    ) -> io::Result<Option<&'static str>> {
        let pair = self.carry_from(from, id);
        if !holds_only(&pair, |name, _| name == ON_ITS_WORD)? {
            return Ok(Some("another word of that hypha and machine"));
        }
        for (machine, folder) in folders_in(&self.state.join("siblings"))? {
            if machine != from && stands(&folder.join(id))? {
                return Ok(Some("a word of that hypha and another machine beside it"));
            }
        }
        for (_, worker) in folders_in(&self.state.join("given"))? {
            if stands(&worker.join(id))? {
                return Ok(Some("a gift of that hypha to a machine it made"));
            }
        }
        if stands(&self.record(id))? {
            return Ok(Some("that hypha's record"));
        }
        if ledger.is_some_and(|ledger| !pass_alone(ledger, from)) {
            return Ok(Some(
                "more of that hypha in its ledger than a pass's ahead files",
            ));
        }
        if !self.scratch_of_a_pass(from, id)? {
            return Ok(Some(
                "more in that hypha's scratch than a pass's ahead files",
            ));
        }
        Ok(None)
    }

    /// Whether quest `id`'s scratch on this machine holds nothing
    /// but what a pass ahead from `from` leaves once its parts are
    /// dropped: in the handover `from`'s own folder alone, and in
    /// that only plain files that are a session's ahead file or a
    /// bound mark; and beside the handover only the folders the
    /// laying of a pass leaves, each holding nothing
    /// ([`left_empty`]). So where there is no scratch.
    fn scratch_of_a_pass(&self, from: &str, id: &str) -> io::Result<bool> {
        let scratch = self.scratch.join(id);
        let handover = scratch.join(HANDOVER);
        let theirs = short_host(from);
        let ahead = |name: &str| name.ends_with(AHEAD) || name.ends_with(BOUND);
        let left = |name: &str, folder: bool| folder && [HANDOVER, TMP, BULK].contains(&name);
        Ok(holds_only(&scratch, left)?
            && holds_only(&handover, |name, folder| folder && name == theirs)?
            && holds_only(&handover.join(theirs), |name, folder| {
                !folder && ahead(name)
            })?
            && left_empty(&scratch)?)
    }

    /// Takes away each ahead file and bound mark in `from`'s own
    /// folder of quest `id`'s handover on this machine, then that
    /// folder, the handover, the folders a pass's laying left
    /// ([`left_empty`]) and the quest's scratch, each only where
    /// it holds nothing: a file laid there since it was judged
    /// ([`Self::scratch_of_a_pass`]) stays, and its folder with it.
    fn take_ahead_away(&self, from: &str, id: &str) -> io::Result<()> {
        let scratch = self.scratch.join(id);
        let handover = scratch.join(HANDOVER);
        let theirs = handover.join(short_host(from));
        let names = match fs::read_dir(&theirs) {
            Ok(names) => names.collect::<Result<Vec<_>, _>>(),
            Err(error) if gone(&error) => Ok(Vec::new()),
            Err(error) => Err(error),
        };
        for entry in names.map_err(|error| named(&theirs, &error))? {
            let name = entry.file_name();
            let ahead = |name: &str| name.ends_with(AHEAD) || name.ends_with(BOUND);
            if !name.to_str().is_some_and(ahead) {
                continue;
            }
            match fs::remove_file(entry.path()) {
                Err(error) if !gone(&error) => return Err(named(&theirs, &error)),
                _ => {}
            }
        }
        let bulk = scratch.join(BULK);
        let machines = folders_in(&bulk)?.into_iter().map(|(_, folder)| folder);
        let left = [theirs, handover, scratch.join(TMP)].into_iter();
        for folder in left.chain(machines).chain([bulk, scratch]) {
            match fs::remove_dir(&folder) {
                Err(error) if !gone(&error) => return Err(named(&folder, &error)),
                _ => {}
            }
        }
        Ok(())
    }
}

/// Whether the folders the laying and the dropping of a pass leave
/// in the quest's scratch at `scratch`, beside its handover, hold
/// nothing: the `tmp` this machine's node makes there, and in
/// `bulk` only machines' folders, none of which holds a part, a
/// pass laid or anything else. So where neither stands.
fn left_empty(scratch: &Path) -> io::Result<bool> {
    let bulk = scratch.join(BULK);
    let nothing = |_: &str, _: bool| false;
    if !holds_only(&scratch.join(TMP), nothing)? || !holds_only(&bulk, |_, folder| folder)? {
        return Ok(false);
    }
    for (_, machine) in folders_in(&bulk)? {
        if !holds_only(&machine, nothing)? {
            return Ok(false);
        }
    }
    Ok(true)
}

/// Whether `ledger`, a quest's on this machine, holds nothing but
/// what a pass ahead from `from` laid: no file outside `from`'s own
/// folder of the handover, no scratch folder shared but the
/// handover, no clone, and no share as a quest above others.
fn pass_alone(ledger: &Ledger, from: &str) -> bool {
    let theirs = handover_of(from);
    !ledger.above
        && ledger.clones.is_empty()
        && ledger.scratch.iter().all(|folder| folder == HANDOVER)
        && ledger.states().keys().all(|key| key.starts_with(&theirs))
}

/// Whether the folder `path` holds nothing but what `lets` lets,
/// told each name and whether it is a folder, a link being neither a
/// folder nor let: so where nothing stands at `path`, and never
/// where what stands there is no folder.
fn holds_only(path: &Path, lets: impl Fn(&str, bool) -> bool) -> io::Result<bool> {
    if !stands(path)? {
        return Ok(true);
    }
    if !is_folder(path)? {
        return Ok(false);
    }
    for entry in fs::read_dir(path).map_err(|error| named(path, &error))? {
        let entry = entry.map_err(|error| named(path, &error))?;
        let kind = entry.file_type().map_err(|error| named(path, &error))?;
        let plain = kind.is_dir() || kind.is_file();
        let name = entry.file_name();
        if !plain || !name.to_str().is_some_and(|name| lets(name, kind.is_dir())) {
            return Ok(false);
        }
    }
    Ok(true)
}

/// Takes the mark of a machine's own word away from `pair`, what
/// stands between this machine and that one of one quest, where the
/// machine that made this one now says that machine was `given` the
/// quest: the quest goes by that word from here, and is held on the
/// machine's own no more. Then the folder goes where it holds no
/// word: one that holds another is refused, and let be.
pub(super) fn lifted_as_given(pair: &Path, given: bool) {
    if given {
        let _ = fs::remove_file(pair.join(ON_ITS_WORD));
    }
    let _ = fs::remove_dir(pair);
}

/// Whether `pair` holds the mark of a machine's own word, made
/// longer ago than such a mark stands for a quest none of which is
/// held ([`WORD_STANDS_UNHELD`]), and nothing else but the mark of
/// the handover as taken: no word of the machine that made this
/// one, no taking back, no carry asked back. A mark that says no
/// time, as one a build before this made, is never old; nor is one
/// that says a time ahead of this machine's clock.
fn old_word_alone(pair: &Path) -> io::Result<bool> {
    let mark = pair.join(ON_ITS_WORD);
    if !is_folder(pair)? || !is_file(&mark)? {
        return Ok(false);
    }
    let said = match fs::read_to_string(mark) {
        Ok(said) => said,
        Err(error) if gone(&error) => return Ok(false),
        Err(error) => return Err(named(pair, &error)),
    };
    let old = said
        .trim()
        .parse::<u128>()
        .is_ok_and(|made| clock().saturating_sub(made) > WORD_STANDS_UNHELD.as_nanos());
    if !old {
        return Ok(false);
    }
    for entry in fs::read_dir(pair).map_err(|error| named(pair, &error))? {
        let name = entry.map_err(|error| named(pair, &error))?.file_name();
        if name != ON_ITS_WORD && name != CARRY {
            return Ok(false);
        }
    }
    Ok(true)
}

/// Whether anything stands at `path`, a link to nothing among it.
fn stands(path: &Path) -> io::Result<bool> {
    match fs::symlink_metadata(path) {
        Ok(_) => Ok(true),
        Err(error) if gone(&error) => Ok(false),
        Err(error) => Err(named(path, &error)),
    }
}

/// Whether `path` is a folder, and no link to one.
fn is_folder(path: &Path) -> io::Result<bool> {
    match fs::symlink_metadata(path) {
        Ok(found) => Ok(found.is_dir()),
        Err(error) if gone(&error) => Ok(false),
        Err(error) => Err(named(path, &error)),
    }
}

/// Whether `path` is a file, and no link to one.
fn is_file(path: &Path) -> io::Result<bool> {
    match fs::symlink_metadata(path) {
        Ok(found) => Ok(found.is_file()),
        Err(error) if gone(&error) => Ok(false),
        Err(error) => Err(named(path, &error)),
    }
}

/// The folders in `path`, each with its name, links and names that
/// are no text left out; none where `path` isn't there.
fn folders_in(path: &Path) -> io::Result<Vec<(String, PathBuf)>> {
    let entries = match fs::read_dir(path) {
        Ok(entries) => entries,
        Err(error) if gone(&error) => return Ok(Vec::new()),
        Err(error) => return Err(named(path, &error)),
    };
    let mut folders = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|error| named(path, &error))?;
        let kind = entry.file_type().map_err(|error| named(path, &error))?;
        if let (true, Ok(name)) = (kind.is_dir(), entry.file_name().into_string()) {
            folders.push((name, entry.path()));
        }
    }
    Ok(folders)
}

/// Whether `error` says nothing is there.
fn gone(error: &io::Error) -> bool {
    let kind = error.kind();
    kind == io::ErrorKind::NotFound || kind == io::ErrorKind::NotADirectory
}

/// `error`, naming the last of `path` it came of.
fn named(path: &Path, error: &io::Error) -> io::Error {
    let name = path.file_name().map(|name| name.to_string_lossy());
    io::Error::new(
        error.kind(),
        format!("{}: {error}", name.unwrap_or_default()),
    )
}

#[cfg(test)]
mod tests {
    mod lifted;
}
