//! What a node's log is told of a mission that is not kept.
//!
//! A session's presence may say a `mission`, and one that is not in
//! its shape leaves its session listed with none: the judging says
//! nothing ([`crate::mesh::mission`]). The node that lists the
//! session says why in its log, once of a session and a way its
//! mission failed, since a presence is written thousands of times in
//! its session's life and judged again at each. What was said is the
//! node's own ([`Told`]), kept beside what its last judgement made of
//! each presence and for as long as the store holds that presence: a
//! session's place goes as its presence does, so a node that runs
//! for weeks is told of the session that fails today. One that comes
//! back failing is told of anew, though no sooner than
//! [`ANEW_AFTER`] from the last line said of it, so a presence that
//! leaves and returns at every reading buys no line at each: for
//! that long and no longer the node keeps the id of a session that
//! left and the ways it was told, apart from the sessions it holds
//! and bounded as they are.
//!
//! A session's id is its writer's to pick, and so is how many ids it
//! writes under, so the lines themselves are paced, whatever sessions
//! they are of: [`WHYS_MOST`] in any [`ANEW_AFTER`], the rest held
//! back, counted in a line of their own and said as that pace lets
//! them be, the one held back longest first, so among the sessions
//! that hold a place no id picked to sort before another's keeps its
//! line from it. A session that went unsaid for want of a place has
//! no such turn: a place that frees goes to whichever unsaid session
//! the reading holds first, so ids picked to sort first can keep that
//! session's line from it still, through the [`TOLD_MOST`] places.
//! Each of these bounds is said in RETRIES.md too.

use std::collections::{BTreeMap, HashSet, VecDeque};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use tokio::time::Instant;

use super::KeptSession;
use crate::mesh::mission;
use crate::store::{Presence, Reading};

/// The most sessions a node's log is told of at once ([`Told`]).
const TOLD_MOST: usize = 1024;

/// How long from the last line said of a session before one whose
/// presence went and came back is told of anew, and from the log
/// being told that it is full before a table that had room and
/// filled again says so anew. Ten minutes, the pace a link's log says
/// again what it goes on being owed. It is counted on the clock the
/// node's judgements read, which a case drives.
///
/// It is as well how long a session told of may be lacked by readings
/// that are whole and left a presence's file out before it is let go
/// as one whose presence went ([`Table::keeps`]): a file caught as it
/// is written again reads at the next reading or the one after its
/// session writes it next, half a minute on, and one let go so had
/// its last line ten minutes ago or more, so it is told anew when its
/// file reads just as one that left and came back is.
const ANEW_AFTER: Duration = Duration::from_secs(10 * 60);

/// The most lines saying why a mission is not kept that a node's log
/// is told in any [`ANEW_AFTER`], whatever sessions they are of. A
/// machine of five hundred sessions, every one failing, is told of
/// each as its node starts with none held back, and no session that
/// stands asks for a second line of a way; past that a writer of many
/// ids buys no more lines than this, where each id bought one.
const WHYS_MOST: usize = 512;

/// What a node's log was told of missions that are not kept: each
/// session told of whose presence the node holds still, by its id,
/// with the words of each way its mission failed. The log is told
/// once of a session and a way: the same session failing the same way
/// again says nothing more, and failing another way says that way
/// once. A node started again tells each once more.
///
/// It keeps [`TOLD_MOST`] sessions and no more, each with as many
/// ways as a mission has words for. While it holds that many, a
/// session not yet told of is neither kept nor told, the log saying
/// once that it is so: a session let go for another would be told
/// again at the next look while its mission still failed, and with
/// more failing than are kept every look would fill the log. A
/// session leaves it as the store lets its presence go
/// ([`Told::looks`]), so it has room again and the next that fails
/// is told; and the log says that it is full again only once it has
/// had room and filled, and no sooner than [`ANEW_AFTER`] from when
/// it last said so, so sessions that take turns leaving a full table
/// buy no line at each turn.
///
/// A session that left is kept apart for [`ANEW_AFTER`] from the last
/// line said of it, [`TOLD_MOST`] of them at the most, and takes no
/// place of a session held: one that comes back within that time
/// takes up what it was told and says nothing of a way it was told,
/// and one that comes back later is told anew. Past that many, those
/// told longest ago are forgotten first, being the nearest to their
/// line anew.
///
/// The log is told [`WHYS_MOST`] whys in any [`ANEW_AFTER`] and no
/// more. One past them is held back: its session takes its place as
/// any does, the way kept as owed, and the log is told how many were
/// held back, once in [`ANEW_AFTER`], each holding counted in one such line.
/// A why held back is said at the first judgement at which it may be,
/// where its session's presence stands then and fails that way still;
/// of a session that left first, the count is all the log holds. Of
/// more whys held back than may be said, the one held back longest is
/// said first, and of two held back at once the one whose session's
/// id sorts first ([`Table::turn`]): a why waits for those held back
/// before it and for no other, whatever is written after it under
/// whatever ids.
#[derive(Debug, Default)]
pub(super) struct Told(Mutex<Table>);

/// What [`Told`] keeps.
#[derive(Debug, Default)]
struct Table {
    /// What the log was told of each session whose presence the store
    /// holds, by its id.
    of: BTreeMap<String, Said>,
    /// The same of each session whose presence went less than
    /// [`ANEW_AFTER`] from the last line said of it.
    gone: BTreeMap<String, Said>,
    /// Whether a session's mission went unsaid for want of room, with
    /// none made since: every session is looked at again at each
    /// judgement until there is room for it.
    unsaid: bool,
    /// Whether the log was told that no other session's is said, with
    /// no room made since.
    full: bool,
    /// When the log was last told so.
    full_at: Option<Instant>,
    /// When each why the log was told in the last [`ANEW_AFTER`] was
    /// said, the oldest first: [`WHYS_MOST`] at the most.
    whys: VecDeque<Instant>,
    /// How many whys were held back since the log was last told that
    /// some are.
    held: usize,
    /// When the log was last told so.
    held_at: Option<Instant>,
    /// Whether a why was held back, or found owed still, since every
    /// session was last looked at: every one is looked at again at
    /// the first judgement at which a why may be said.
    owed: bool,
}

/// What the log was told of one session.
#[derive(Debug)]
struct Said {
    /// The words of each way its mission failed that the log was told.
    ways: Vec<&'static str>,
    /// The words of each way it failed that was held back and is owed
    /// the log still, with when it was held back.
    owed: Vec<(&'static str, Instant)>,
    /// When the last of the first was said, or where none was, when
    /// the first of the second was held back.
    last: Instant,
    /// Since when whole readings that left a presence's file out have
    /// lacked its presence, while it is held: none once a reading
    /// holds it.
    lacked: Option<Instant>,
}

/// What the log is to be told of a mission that is not kept.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Says {
    /// Nothing: it was told already, its session is past those kept,
    /// or its line is held back.
    Nothing,
    /// Why this one is not kept, in the judging's words.
    Why(&'static str),
    /// That as many sessions as are kept were told of, and no other is.
    Full,
}

impl Told {
    /// Takes in a judgement of the sessions: `reading`, every presence
    /// the node's store read for it, and `judged`, for each of those
    /// in their order, what the judgement made of it, with the session
    /// that is where it is one, and whether it made it again.
    ///
    /// First each session told of whose presence the reading holds no
    /// more is let go, since its session ended or its presence was
    /// dropped, as [`Table::keeps`] says: at once where the reading
    /// is whole and left no presence's file out, and where it left
    /// one out, only once such readings have lacked that session for
    /// [`ANEW_AFTER`]. Then the log is told of each presence that says
    /// a mission its session is listed without, as [`Told`] says.
    /// Only a session made again is looked at, since one that stands
    /// was looked at when it was made; but for a judgement that began
    /// with a session's mission unsaid for want of room, which looks
    /// at every one, so a session that went unsaid is told as soon as
    /// there is room, and for one at which a why held back may be
    /// said. Those looked at are told of in the reading's order, but
    /// each whose why was held back before the rest, the longest held
    /// back first ([`Table::turn`]). Last the log is told how many
    /// whys were held back, where it is due that.
    pub(super) fn looks(&self, reading: &Reading, judged: &[(Arc<KeptSession>, bool)]) {
        let now = Instant::now();
        let mut told = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let unsaid = told.unsaid;
        if !told.of.is_empty() {
            let held: HashSet<&str> = (reading.presences.iter())
                .map(|presence| presence.session.as_str())
                .collect();
            told.keeps(|session| held.contains(session), reading, now);
        }
        told.forgets(now);
        let every = unsaid || (told.owed && told.may_say(now));
        if every {
            // Each why owed still is found so again by this look.
            told.owed = false;
        }
        let looked = |(made, again): &(Arc<KeptSession>, bool)| {
            let listed = made.session.as_ref();
            (*again || every) && listed.is_some_and(|session| session.mission.is_none())
        };
        let mut due: Vec<&Presence> = (reading.presences.iter().zip(judged))
            .filter_map(|(presence, made)| looked(made).then_some(presence))
            .collect();
        // This sort keeps the reading's order among those of one turn.
        due.sort_by_cached_key(|presence| told.turn(presence));
        for presence in due {
            told.tells(presence, now);
        }
        told.tells_held(now);
    }
}

impl Table {
    /// Gives back the place of each session told of whose presence
    /// the store holds no more, as `reading`, made at `now`, shows
    /// it, `held` saying whether it holds a session's: keeping what
    /// each was told apart ([`Self::forgets`]), and knowing it has
    /// room where it then keeps fewer than [`TOLD_MOST`].
    ///
    /// A reading that came up short says nothing of a presence it
    /// lacks, so it lets none go. A whole one that left no presence's
    /// file out lacks only what the store let go, and lets each it
    /// lacks go at once. A whole one that read a file still there as
    /// no presence, as one being written again as it was read, can't
    /// say whose file that was, a reading saying only that there was
    /// one: a session it lacks may stand as it did, and is held as
    /// told of. But a file that never reads, as one cut short that
    /// its writer left, has every reading leave a file out for as
    /// long as it stays, so a session such readings have lacked for
    /// [`ANEW_AFTER`] is let go as one whose presence went, which no
    /// file being written again is taken for.
    ///
    /// That age is this table's alone. What notes a session's end
    /// (`ended::every`) is told of the same readings and gives them
    /// none: it notes and tells no end while a file is left out,
    /// however long that file stays, since what reads an end purges
    /// its session's tree, where a session let go here that stands
    /// costs one line said anew.
    fn keeps(&mut self, held: impl Fn(&str) -> bool, reading: &Reading, now: Instant) {
        let mut left = Vec::new();
        for (session, said) in &mut self.of {
            if held(session) {
                said.lacked = None;
            } else if reading.whole {
                let since = *said.lacked.get_or_insert(now);
                if !reading.left_out || now.saturating_duration_since(since) >= ANEW_AFTER {
                    left.push(session.clone());
                }
            }
        }
        for session in left {
            if let Some(mut said) = self.of.remove(&session) {
                said.lacked = None;
                self.gone.insert(session, said);
            }
        }
        if self.of.len() < TOLD_MOST {
            self.unsaid = false;
            self.full = false;
        }
    }

    /// Forgets each session that left whose last line is
    /// [`ANEW_AFTER`] old at `now`, and of more than [`TOLD_MOST`] of
    /// them those told longest ago, the first by its id where two were
    /// told at once.
    fn forgets(&mut self, now: Instant) {
        self.gone
            .retain(|_, said| now.saturating_duration_since(said.last) < ANEW_AFTER);
        let over = self.gone.len().saturating_sub(TOLD_MOST);
        if over > 0 {
            let mut oldest: Vec<(Instant, String)> = (self.gone.iter())
                .map(|(session, said)| (said.last, session.clone()))
                .collect();
            oldest.sort();
            for (_, session) in oldest.into_iter().take(over) {
                self.gone.remove(&session);
            }
        }
    }

    /// When a judgement tells of `presence` among those it looks at:
    /// one owed the way its mission fails now, a why held back,
    /// before every one that is not, the one owed it longest first
    /// and of two owed it as long the one whose session's id sorts
    /// first; and each that is owed none at one turn, after them.
    ///
    /// A reading holds its presences by ids or by files' names, which
    /// their writers pick, and the pace's lines go to those told of
    /// first. In the reading's order alone, a writer of more ids than
    /// the pace has lines, each sorting before a session that stands,
    /// would have every line of every [`ANEW_AFTER`] and that
    /// session's why would wait for good. In this order it waits only
    /// for the whys held back before it, which are no more than the
    /// sessions kept hold: [`TOLD_MOST`] held and as many that left,
    /// each owed as many ways as a mission has words for.
    ///
    /// That wait is bounded and may be long. A way stays owed from
    /// when it was held back for as long as its session is kept,
    /// whether or not its mission fails that way still, and a mission
    /// fails in 37 ways. So a writer that turns each of the 1,023
    /// other sessions held through every way while the pace is spent
    /// has 37,851 whys held back before a session's that fails after
    /// them, 74 times the [`WHYS_MOST`] of an [`ANEW_AFTER`]: some
    /// twelve hours.
    fn turn<'read>(&self, presence: &'read Presence) -> (bool, Option<(Instant, &'read str)>) {
        let session = presence.session.as_str();
        let said = (self.of.get(session)).or_else(|| self.gone.get(session));
        let owed = said.filter(|said| !said.owed.is_empty()).and_then(|said| {
            let fault = mission::read(presence.body.get("mission")?).err()?;
            let (_, since) = said.owed.iter().find(|(way, _)| *way == fault)?;
            Some((*since, session))
        });
        (owed.is_none(), owed)
    }

    /// What the log is to be told at `now` of `presence`, whose
    /// session is listed with no mission: nothing where it says none,
    /// and where it says one that is not kept, what [`Told`] says,
    /// which is kept as told. The mission is judged again here for the
    /// way it failed, and not at all where its session is past those
    /// kept. A session is listed by that same judging, so one listed
    /// with none that says a mission fails here as it did there: a
    /// mission that reads is no case of its own, and is read as one
    /// that says none is. A session that left and is back takes up
    /// what it was told where that is kept still, and only once its
    /// mission is read as one not kept, so none takes a place that
    /// fails in no way. A way the log may not be told yet
    /// ([`Self::may_say`]) is kept as owed from `now` and counted
    /// once as held back, and is said at the first look at its
    /// session at which it may be. What is counted is that holding,
    /// kept for as long as its session is: a session forgotten
    /// ([`Self::forgets`]) and back is held anew and counted again.
    fn says(&mut self, presence: &Presence, now: Instant) -> Says {
        let said = presence.body.get("mission");
        let place = self.of.contains_key(&presence.session) || self.of.len() < TOLD_MOST;
        if said.is_some() && !place {
            return self.says_full(now);
        }
        let Some(fault) = said.and_then(|said| mission::read(said).err()) else {
            return Says::Nothing;
        };
        let may_say = self.may_say(now);
        let back = self.gone.remove(&presence.session);
        let told = (self.of.entry(presence.session.clone())).or_insert_with(|| {
            back.unwrap_or(Said {
                ways: Vec::new(),
                owed: Vec::new(),
                last: now,
                lacked: None,
            })
        });
        if told.ways.contains(&fault) {
            return Says::Nothing;
        }
        if !may_say {
            if !told.owed.iter().any(|(owed, _)| *owed == fault) {
                told.owed.push((fault, now));
                self.held += 1;
            }
            self.owed = true;
            return Says::Nothing;
        }
        told.owed.retain(|(owed, _)| *owed != fault);
        told.ways.push(fault);
        told.last = now;
        self.whys.push_back(now);
        Says::Why(fault)
    }

    /// Whether the log may be told a why at `now`: fewer than
    /// [`WHYS_MOST`] were said in the [`ANEW_AFTER`] before it.
    fn may_say(&mut self, now: Instant) -> bool {
        let old = |said: &Instant| now.saturating_duration_since(*said) >= ANEW_AFTER;
        while self.whys.front().is_some_and(old) {
            self.whys.pop_front();
        }
        self.whys.len() < WHYS_MOST
    }

    /// Tells the log at `now` that whys are held back and how many
    /// were that no such line counted before, where any were and
    /// [`ANEW_AFTER`] has passed since the last such line, if there
    /// was one: so each holding back is counted in one line, said
    /// at the judgement that held it back or at the first one
    /// [`ANEW_AFTER`] or more from the last such line. It is the last
    /// line of its judgement, after each why said there, and no order
    /// is given past that: a why counted in a line that waited may be
    /// said at a judgement before that line. The count is of holdings
    /// and not of sessions and ways: a session and a way held anew
    /// ([`Self::says`]) are counted again, and a holding that waits
    /// for its line as its node stops is counted in none.
    fn tells_held(&mut self, now: Instant) {
        let waited =
            (self.held_at).is_none_or(|at| now.saturating_duration_since(at) >= ANEW_AFTER);
        if self.held == 0 || !waited {
            return;
        }
        let held = std::mem::take(&mut self.held);
        self.held_at = Some(now);
        said!(
            "this node says no more than {WHYS_MOST} lines in ten minutes of a mission \
             that is not kept, so it held {held} back, counted in no line before this one \
             since this node started: each is said once it may be, where its session's \
             presence still says that mission then"
        );
    }

    /// What the log is to be told at `now` of a session that goes
    /// unsaid for want of room: that the table is full, where it was
    /// not told so since it last had room and [`ANEW_AFTER`] has
    /// passed since it was last told so at all, and else nothing. A
    /// line held back so is said at the first judgement past that
    /// time that finds a session unsaid still.
    fn says_full(&mut self, now: Instant) -> Says {
        self.unsaid = true;
        let waited =
            (self.full_at).is_none_or(|at| now.saturating_duration_since(at) >= ANEW_AFTER);
        if self.full || !waited {
            return Says::Nothing;
        }
        self.full = true;
        self.full_at = Some(now);
        Says::Full
    }

    /// Tells the log what [`Self::says`] says at `now` of `presence`.
    /// The session is named as the log names one where a presence is
    /// kept, by its id, and the way in the judging's own words:
    /// nothing the mission held is said.
    fn tells(&mut self, presence: &Presence, now: Instant) {
        let session = &presence.session;
        match self.says(presence, now) {
            Says::Nothing => {}
            Says::Why(fault) => said!(
                "the presence of {session} says a mission that is not kept, so its session \
                 is listed with none: {fault}"
            ),
            Says::Full => said!(
                "{TOLD_MOST} sessions' presences say a mission that is not kept, as many as \
                 this node keeps to say each once, so it says no other session's until one \
                 of those presences goes"
            ),
        }
    }
}
