//! The sessions a boot ended, begun again by the node that held them.
//!
//! A boot ends every hold on a machine. The node keeps a line of each
//! hold where a boot can't take it ([`super::comes_back`]), and until
//! 10 December 2026 nothing read those lines afterwards: each session
//! stayed ended until a hand began it again. So at each look the node
//! reads the lines of an earlier boot and begins their sessions again
//! ([`Shared::begin_kept_again`]), each held, with no window, as pi's
//! bare resume of it in the folder it ran in and the fence it ran in,
//! on the model it ran on where its line keeps one.
//!
//! A line whose cell lives or left is let go and begins nothing: its
//! session was carried from here since its hold began, stands on
//! another machine or runs here already, a hold here resumes it
//! already, or another session stands by its address
//! ([`Shared::lives_or_left`]). A carry ordered
//! before its hold began is one it came back from, and one ordered
//! since counts however long ago, for as long as the record of
//! carries shows it ([`Shared::left_since`]). A look begins every
//! one of the rest, one after another, those that ran before those
//! that were parked and the longest held first, and none while the
//! machine is short of memory ([`Shared::short_of_memory`]), which is
//! read before each, what the look itself began allowed for
//! ([`super::begun_memory`]), and each only once the one begun before
//! it is here or a few seconds on ([`super::begun_paced`]). Until 10
//! December 2026 a look began three, a
//! refusal counting as one, and a laptop that held twenty-eight was
//! reopened by hand first. A parked one is begun as the others are:
//! the holder that would have woken it went with the boot.
//!
//! A session's return is no new seat: the start that begins it
//! tolerates every mark this machine declares to keep new work off
//! itself ([`marks`]). What says the machine could run no session
//! now, as a feed it still lacks, holds every return back at
//! that look and marks no line ([`held_now`]), so the look that
//! finds it gone begins them. So does the machine's own record that
//! this node is told of and that doesn't say what a session there
//! would lack ([`Shared::unsaid`]): a boot empties the folder it is
//! kept in and nothing orders its first write ahead of the node's
//! first look, so a record that isn't there is no word that the
//! machine lacks nothing.
//!
//! What a start came to is kept on its line with the boot it was
//! asked in ([`Again`]). One that began, or was refused for its
//! line or the folder it names ([`lasts`]), is asked no more until
//! the machine next boots, and the log says why once. One refused
//! for anything else, as where no machine takes it now or this node
//! couldn't start what holds it, is asked again while the boot
//! lasts: at the first look that finds what this machine declares
//! or lacks changed, and else after a wait that doubles from a
//! minute to [`WAITS_MOST`] ([`Shared::due`]), paced from this
//! node's memory where its line can't be written. A session that
//! ran in a fence is begun as an agent's start, so its line is
//! passed over, marked in nothing, while the person's stop of
//! agents' starts stands ([`Shared::stop_holds`]). The node says
//! nothing to a session it begins.

use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use super::comes_back::{Again, Kept, Line};
use super::line_kept::keepers_of;
use super::tree_again::{self, TreeKept};
use super::{
    BroughtBack, Shared, Vouched, answered, begun_memory, ended, shown_since, stands, starts,
};
use crate::carry::{easing, kept};
use crate::declared::{Effect, Kind};
use crate::facts;
use crate::hold;
use crate::placement;
use crate::record::{Session, State};
use crate::store::Store;
use crate::wire::{Answer, By, Request, Response};

/// What the log says where a look passes over the sessions that ran
/// in a fence, since the person's stop holds agents' starts, once
/// until a look finds it lifted.
const STOPPED: &str = "no session the boot before this one ended that ran in a fence is begun \
                       again at this look, since the person stopped agents starting sessions, \
                       or whether they did can't be read: each waits for the look that finds \
                       agents' starts resumed";

/// Why a line that keeps a fence looser than strict begins nothing
/// where another account could have written it.
const OPEN: &str = "its line says it ran looser than strictly fenced, and the line or its \
                    folder could be written by another account than this node's, so it is \
                    believed in nothing";

/// Why a line whose session is no plain id begins nothing.
const UNNAMED: &str = "its line names no session by an id's letters alone, so no start of it \
                       would be pi's bare resume";

/// Why a line whose model is no one model's plain name begins
/// nothing, after that model.
const UNMODELLED: &str = "which is no one model's plain name, so no start of it would be pi's \
                          bare resume";

/// The seconds a line refused for a cause that may pass waits to be
/// asked again after its first such refusal, where nothing this
/// machine declares or lacks changes first: a look comes each
/// minute, so the next look but one at the soonest.
pub(super) const WAITS_FIRST: i64 = 60;

/// The most seconds such a line waits, sixteen minutes, which the
/// wait doubles to and stays at for as long as the boot lasts: no
/// count ends the asking, since a count would make a cause that
/// passes late a lasting one. Sixteen, since a seat freed is then
/// taken within a quarter of an hour, and a line refused a whole
/// day costs ninety asks of this machine's own node and nothing
/// far.
const WAITS_MOST: i64 = 16 * 60;

/// The most characters of a refusal a line keeps and the log says.
/// A refusal says back paths and words another machine or its
/// asker wrote, which nothing here holds short.
const WHY_MOST: usize = 240;

/// Why a line is let go: in a few words read cold, which name
/// nothing, then whole, as the log says it.
pub(super) type Gone = (&'static str, String);

/// What asking a line's session to begin again came to.
pub(super) enum Came {
    /// It began, as its start was answered.
    Began(Box<crate::wire::Started>),
    /// Nothing began, for a cause that may pass while this boot
    /// lasts.
    Waits(String),
    /// Nothing began, and nothing would at another ask in this boot.
    Ended(String),
}

/// The keys of the marks `here`, this machine, declares to keep new
/// work off itself, which a session's return tolerates: it stood
/// here when the boot took it, so it is no new seat. Never what its
/// machine's own record says a session would lack, declared under that
/// key or not, since that says the session could not run now. With
/// them, the key its work disk lays to take no new work
/// ([`placement::a_return_tolerates`]). A session brought back after
/// its carry failed tolerates the same ([`Shared::back_start`]).
pub(super) fn marks(here: &facts::Machine) -> Vec<String> {
    let declared = here.declared.iter().flat_map(|declared| &declared.taints);
    declared
        .map(|taint| taint.key.clone())
        .filter(|key| !key.starts_with(placement::LACKS))
        .chain(placement::a_return_tolerates(here))
        .collect()
}

/// Why `here`, this machine, could run no session now, where it
/// couldn't: the first of what refuses a start there that a return
/// doesn't tolerate ([`marks`]), as a feed it lacks, and a
/// count of the rest. What it lacks is one cause however many
/// things that is, since the words of the first count the others.
fn held_now(here: &facts::Machine) -> Option<String> {
    let tolerated = marks(here);
    let mut lacked = false;
    let refusing: Vec<_> = (placement::taints(here).into_iter())
        .filter(|taint| taint.effect == Effect::Never && !tolerated.contains(&taint.key))
        .filter(|taint| {
            !taint.key.starts_with(placement::LACKS) || !std::mem::replace(&mut lacked, true)
        })
        .collect();
    let first = cut(&refusing.first()?.why);
    Some(match refusing.len() - 1 {
        0 => first,
        more => format!("{first}, and {more} more besides"),
    })
}

/// What `here`, this machine, declares and lacks, as one word: the
/// same for the same declaration and the same lacks, so a look tells
/// by it whether either changed since a refusal.
pub(super) fn state_of(here: &facts::Machine) -> String {
    let declared = serde_json::to_string(&here.declared).unwrap_or_default();
    let lacks = here.room.as_ref().and_then(|room| room.lacks.as_ref());
    let said = format!("{declared} {lacks:?}");
    // FNV-1a, which is the same in every build of the node.
    let word = said.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |word, byte| {
        (word ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
    });
    format!("{word:016x}")
}

/// Whether `why`, what a start asked of this node was refused with,
/// lasts as long as this boot: `machine`, this one, has no `folder`,
/// the one its line names, which no later ask mends. Any other
/// refusal may pass while the boot lasts: no machine takes it now,
/// the hour's limits on agents' starts hold it, a start of it is
/// still going, or this node couldn't start what holds it.
fn lasts(why: &str, machine: &str, folder: &Path) -> bool {
    hold::start::lacks_folder(why, machine, folder)
}

/// `why` as a line keeps it and the log says it: whole where it is
/// at most [`WHY_MOST`] characters, and else its opening with how
/// many more there were.
fn cut(why: &str) -> String {
    let all = why.chars().count();
    if all <= WHY_MOST {
        return why.to_owned();
    }
    let opening: String = why.chars().take(WHY_MOST).collect();
    format!("{opening} (and {} more characters)", all - WHY_MOST)
}

/// What paces the node's beginning of sessions again: one look at a
/// time; each line that began or was refused for good asked once by
/// this run of the node, whether or not that could be kept on it;
/// and a waiting line whose mark couldn't be kept, by what is
/// remembered of it here.
#[derive(Debug, Default)]
pub(super) struct Pace {
    /// Whether a look is beginning sessions now.
    looking: AtomicBool,
    /// The holds whose lines this run of the node asked of and asks
    /// no more.
    pub(super) asked: Mutex<HashSet<String>>,
    /// What this run last asked of each hold whose line waits and
    /// couldn't be written then, which paces it in the line's place.
    pub(super) unkept: Mutex<HashMap<String, Again>>,
    /// Whether the log was told the person's stop holds the returns
    /// of fenced sessions since a look last found it didn't.
    pub(super) stopped: AtomicBool,
    /// Whether the log was told the machine is short of memory since
    /// a look last found it wasn't.
    pub(super) short: AtomicBool,
    /// Why the log was last told this machine could run no session,
    /// none since a look found it could.
    pub(super) held: Mutex<Option<String>>,
    /// The sessions the log was told two lines keep.
    pub(super) twice: Mutex<HashSet<String>>,
}

/// Lets the next look begin sessions once this one is over, however
/// it ends.
struct Looking(Arc<Pace>);

impl Drop for Looking {
    fn drop(&mut self) {
        self.0.looking.store(false, Ordering::Release);
    }
}

impl<S: Store> Shared<S> {
    /// Begins again the sessions the boot before this one ended, as
    /// this file opens by saying, on a task of its own beside the
    /// node's loop; nothing where this node was started to begin
    /// none ([`Self::begins_none`]), or the look before is still
    /// beginning its own.
    pub(super) fn begin_kept_again(&self) {
        let never = self.begins_none();
        self.first_look_ended(never);
        if never || self.begun_again.looking.swap(true, Ordering::AcqRel) {
            return;
        }
        let looking = Looking(self.begun_again.clone());
        let Ok(runtime) = tokio::runtime::Handle::try_current() else {
            return;
        };
        let node = self.clone();
        drop(runtime.spawn(async move {
            let _looking = looking;
            node.begin_again().await;
            node.returns_read(false);
            node.first_look_ended(true);
        }));
    }

    /// One look's beginning of sessions again. Nothing is read or
    /// asked at a look that can't tell this boot's id, list the
    /// lines, or read which sessions were carried from here.
    async fn begin_again(&self) {
        let Some(boot) = crate::store::folders::boot_id() else {
            return;
        };
        let kept = self.kept_holds();
        let Ok(lines) = kept.lines() else {
            return;
        };
        let asked = |line: &Line| {
            let asked = self.begun_again.asked.lock();
            let asked = asked.unwrap_or_else(PoisonError::into_inner);
            asked.contains(&line.id)
        };
        let ended: Vec<Line> = (lines.into_iter())
            .filter(|line| line.boot != boot)
            // A line this run couldn't write reads as it last asked it.
            .map(|line| self.as_asked(line))
            .collect();
        // Read only where a line waits on a cause that may pass.
        let waits = |line: &Line| line.again.as_ref().is_some_and(|again| again.waits > 0);
        let state = (ended.iter().any(waits)).then(|| state_of(&self.measure()));
        let now = jiff::Timestamp::now();
        let mut due: Vec<Line> = (ended.iter())
            .filter(|line| !asked(line))
            .filter(|line| Self::due(line, &boot, state.as_deref(), now))
            .cloned()
            .collect();
        if due.is_empty() {
            return;
        }
        let Ok(left_since) = self.left_since() else {
            return;
        };
        // The fewest times refused first, so a line that waits on a
        // cause that may pass never keeps one not yet asked from
        // its turn.
        let refused = |line: &Line| {
            let asked = line.again.as_ref().filter(|again| again.boot == boot);
            asked.map_or(0, |again| again.waits)
        };
        due.sort_by(|one, other| {
            (refused(one), one.parked, &one.since, &one.id).cmp(&(
                refused(other),
                other.parked,
                &other.since,
                &other.id,
            ))
        });
        let mut began = Vec::new();
        let mut before: Option<String> = None;
        for line in due {
            let waited = before.take();
            let due = |one: &Line| Self::due(one, &boot, state.as_deref(), jiff::Timestamp::now());
            let Some(line) = self.paced(&kept, waited.as_deref(), line, due).await else {
                continue;
            };
            let sessions = self.lock().state.sessions();
            let left = Self::left(&line, &left_since);
            // Its line stands where the hold that resumes it has none.
            let Ok(resumed) = self.taken_over(&kept, &boot, &line, left, &sessions) else {
                continue;
            };
            if let Some(why) = self.lives_or_left(&line, left, resumed.as_deref(), &sessions) {
                self.let_go(&kept, &line, why);
                continue;
            }
            if self.kept_twice(&kept, &line, &ended) || self.stop_holds(&line) {
                continue;
            }
            if let Some(coming) = self.short_of_memory(&began, &sessions) {
                if !self.begun_again.short.swap(true, Ordering::AcqRel) {
                    said!("{}", begun_memory::says(coming));
                }
                break;
            }
            self.begun_again.short.store(false, Ordering::Release);
            let here = self.measure();
            if self.holds_back(self.unsaid(&here).or_else(|| held_now(&here))) {
                break;
            }
            let came = self.begin(&kept, &line, &here).await;
            if matches!(came, Came::Began(_)) {
                began.push(line.session.clone());
                before = Some(line.session.clone());
            }
            self.keep_asked(&kept, line, (&boot, state_of(&here)), came);
        }
    }

    /// Whether `line`, which a boot before `boot` left, is asked at
    /// this look, at `now`: one not yet asked in `boot`; and one
    /// refused in it for a cause that may pass, where `state`, what
    /// this machine declares and lacks now, isn't what it was at
    /// that refusal, or the wait since it is over. The wait is
    /// [`WAITS_FIRST`] after the first such refusal and doubles with
    /// each to [`WAITS_MOST`], as the line keeps them, so a node
    /// started again in the same boot takes the pace up from there.
    fn due(line: &Line, boot: &str, state: Option<&str>, now: jiff::Timestamp) -> bool {
        let Some(again) = line.again.as_ref().filter(|again| again.boot == boot) else {
            return true;
        };
        if again.waits == 0 {
            return false;
        }
        if again.state.as_deref() != state {
            return true;
        }
        let Ok(at) = again.at.parse::<jiff::Timestamp>() else {
            return true;
        };
        let doubled = again.waits.saturating_sub(1).min(4);
        let wait = (WAITS_FIRST << doubled).min(WAITS_MOST);
        now.as_second().saturating_sub(at.as_second()) >= wait
    }

    /// Why this machine's own record doesn't say what a session started
    /// there would lack, where this node is told of that record, which
    /// another account keeps: it isn't
    /// there, as after a boot until its keeper first writes it; it
    /// can't be read as one; or nobody kept it within two minutes,
    /// as where its keeper stopped. Each reads elsewhere as a room
    /// that lacks nothing ([`facts::Sources::told_fault`]), which a
    /// session begun there would find untrue. The record is read
    /// here after `here`, this machine as just measured, so one
    /// first written between the two that says another lack than
    /// `here` holds doesn't say it to this look either. A node told
    /// of no record asks nothing here: its room is its own login's
    /// to say.
    fn unsaid(&self, here: &facts::Machine) -> Option<String> {
        let told = self.queue_record.as_ref()?;
        let at = told.file.display();
        let now = jiff::Timestamp::now().as_second();
        let fault = match crate::room::told(&told.file, now) {
            Ok(Some(said)) => {
                let measured = here.room.as_ref().and_then(|room| room.lacks.as_ref());
                if said.lacks.as_ref() == measured {
                    return None;
                }
                format!("{at} says otherwise of it than this look measured a moment before")
            }
            Ok(None) => format!("{at} wasn't kept within two minutes of now"),
            Err(fault) => fault,
        };
        Some(cut(&format!(
            "its own record doesn't say what a session there would lack, since {fault}"
        )))
    }

    /// Whether `line` is passed over at this look: its session ran
    /// in a fence, so its return is an agent's start
    /// ([`Self::begin`]), and the person has stopped agents' starts,
    /// or whether they have can't be read. Asked then it would be
    /// refused, and the refusal kept in the book of starts at each
    /// ask, so it is asked nothing and its line is marked in
    /// nothing, the log saying so once until a look finds the stop
    /// lifted. A session that ran in no fence is begun as the
    /// person's own start, which no stop holds.
    fn stop_holds(&self, line: &Line) -> bool {
        if line.ran == Some(Kind::None) {
            return false;
        }
        let stopped = self.starts.stopped();
        if !stopped {
            self.begun_again.stopped.store(false, Ordering::Release);
        } else if !self.begun_again.stopped.swap(true, Ordering::AcqRel) {
            said!("{STOPPED}");
        }
        stopped
    }

    /// Whether this look begins no more, since `held` says why this
    /// machine could run no session now ([`held_now`]), or why its
    /// own record doesn't say whether it could ([`Self::unsaid`]). The log is
    /// told once for each cause, and no line is marked, so each
    /// waits for the look that finds the cause gone.
    fn holds_back(&self, held: Option<String>) -> bool {
        let said = self.begun_again.held.lock();
        let mut said = said.unwrap_or_else(PoisonError::into_inner);
        if let Some(why) = held.as_ref().filter(|_| *said != held) {
            said!(
                "no session the boot before this one ended is begun again at this look, \
                 since this machine would run none now: {why}; each waits for the look \
                 that finds it so no longer"
            );
        }
        let holds = held.is_some();
        *said = held;
        holds
    }

    /// Why the session of `line` is begun nowhere again, where its
    /// cell lives or left: it `left`, carried from here
    /// ([`Self::left`]); or one of `sessions` is it, or stands by its
    /// address, running here or standing on another machine. A
    /// session of this machine counts only where it runs, since a
    /// park of an earlier boot still stands in what its presence
    /// says and nothing holds it. Or the hold `resumed` here resumes
    /// it already, whose own line is kept by then
    /// ([`Self::taken_over`]).
    ///
    /// What it gives: a session a window was opened on after a boot
    /// is begun by nothing beside that window.
    pub(super) fn lives_or_left(
        &self,
        line: &Line,
        left: bool,
        resumed: Option<&str>,
        sessions: &[Session],
    ) -> Option<Gone> {
        if left {
            let moved = "it was moved to another machine";
            return Some((moved, "it was carried from here".to_owned()));
        }
        if let Some(held) = resumed {
            let whole = format!("the hold {} here resumes it already", held.escape_debug());
            return Some(("a hold on its machine runs it already", whole));
        }
        let lives = |one: &&Session| {
            if one.machine == self.machine {
                matches!(one.state, State::Busy | State::Idle)
            } else {
                stands(one)
            }
        };
        let on = |one: &Session| {
            if one.machine == self.machine {
                "here".to_owned()
            } else {
                format!("on {}", one.machine.escape_debug())
            }
        };
        let mut living = sessions.iter().filter(lives);
        if let Some(one) = living.clone().find(|one| easing::id(one) == line.session) {
            return Some(("it runs already", format!("it runs {} already", on(one))));
        }
        living
            .find(|one| one.address.eq_ignore_ascii_case(&line.address))
            .map(|one| {
                let whole = format!(
                    "another session, {}, stands by its address {} {}",
                    easing::id(one).escape_debug(),
                    line.address.escape_debug(),
                    on(one)
                );
                ("another session has taken its address", whole)
            })
    }

    /// Whether the session of `line` left this machine by a carry and
    /// didn't come back to the hold the line is of: `since` holds
    /// when its newest carry from here was ordered
    /// ([`Self::left_since`]), and that wasn't before the hold began.
    /// A carry ordered before it is one the session came back from,
    /// since it stood in the hold after. One whose hold's beginning
    /// can't be read is held to have left: a session begun twice is
    /// worse than one a hand must begin.
    pub(super) fn left(line: &Line, since: &HashMap<String, jiff::Timestamp>) -> bool {
        let Some(carried) = since.get(&line.session) else {
            return false;
        };
        let began = line.since.parse::<jiff::Timestamp>().ok();
        began.is_none_or(|began| *carried >= began)
    }

    /// When the newest carry of each session carried from here was
    /// ordered, of every carry the record of carries shows, however
    /// long ago. Which sessions are away is elsewhere read of the
    /// last hour alone ([`Self::carried_away`]), to tell a fresh end
    /// from a carry; a kept line outlives that hour, and a machine
    /// down for longer after a carry would begin here a session that
    /// runs where it went. Each carry is judged as that reading
    /// judges one ([`ended::carried`]): one refused, come back from
    /// or failed before any start was asked is none. A carry older
    /// than the record shows is none either.
    ///
    /// # Errors
    ///
    /// Where the carries can't be read, saying so.
    pub(super) fn left_since(&self) -> Result<HashMap<String, jiff::Timestamp>, String> {
        let carries = kept::read(&self.carries, shown_since())
            .map_err(|error| format!("{}: {error}", self.carries_unread()))?;
        let runs_on = self.runs_on();
        let judge = |carry: &kept::Kept| {
            let mut seen = self.handed(carry);
            seen.runs_on = runs_on.get(carry.said("session")).cloned();
            kept::standing(carry, &seen)
        };
        let mut newest = HashMap::new();
        for carry in &carries {
            // Judged as of its own ordering, so its age rules it out of
            // nothing.
            let ordered = carry.at.as_millisecond();
            if ended::carried(std::slice::from_ref(carry), judge, ordered).is_empty() {
                continue;
            }
            let at = newest
                .entry(carry.said("session").to_owned())
                .or_insert(carry.at);
            *at = (*at).max(carry.at);
        }
        Ok(newest)
    }

    /// Whether another line among `ended`, those an earlier boot
    /// left, keeps the session of `line` as its own. A line's session
    /// is what the session in its hold said of itself, so two holds
    /// saying one id are one session and one that took its name, and
    /// nothing here tells which: neither is begun until one line
    /// stands alone, which the log says once for the session. But
    /// where one took the other over ([`taker_of`]), that tells
    /// which: the one taken goes ([`Self::taken_by_newer`]) and
    /// counts for nothing against any.
    fn kept_twice(&self, kept: &Kept, line: &Line, ended: &[Line]) -> bool {
        if self.taken_by_newer(kept, line, ended) {
            return true;
        }
        let holds = keepers_of(kept, &line.session, ended);
        if holds.len() < 2 {
            return false;
        }
        let told = self.begun_again.twice.lock();
        let mut told = told.unwrap_or_else(PoisonError::into_inner);
        if told.insert(line.session.clone()) {
            said!(
                "{}, which the boot before this one ended, isn't begun again while the lines \
                 of the holds {} each keep it as theirs: one session stood in one of them, \
                 and nothing here tells which",
                line.session.escape_debug(),
                holds.join(" and ")
            );
        }
        true
    }

    /// Asks this node for the start that begins the session of `line`
    /// again on `here`, this machine as it is now, and answers what
    /// came of it. The start tolerates every mark this machine
    /// declares to keep new work off itself ([`marks`]), since a
    /// return is no new seat. The start is pi's bare resume of the session
    /// ([`Self::reopening`]), in the folder its line says it ran in,
    /// within the tree its line keeps where it keeps one
    /// ([`tree_again::place`]), and declaring the fence its line says it ran in, strict where
    /// it says none. It is asked as an agent in that fence whose
    /// starts count toward the session itself, and as the person
    /// where the line says it ran in no fence, since only the
    /// person's start runs in none. A line saying anything looser
    /// than strict is believed only where no other account could
    /// have written it ([`Kept::own`]), as is the maker it keeps,
    /// which the start names ([`Line::maker`]). It is booked as the
    /// node's own bringing back ([`BroughtBack`]), with the starter
    /// it keeps; a gone folder is made again ([`super::made_again`]).
    pub(super) async fn begin(&self, kept: &Kept, line: &Line, here: &facts::Machine) -> Came {
        let (ran, own) = (line.ran.unwrap_or(Kind::Strict), kept.own(&line.id));
        if ran != Kind::Strict && !own {
            return Came::Ended(OPEN.to_owned());
        }
        let (pairs, _) = line.flags.as_chunks::<2>();
        let model = pairs.iter().find(|pair| pair[0] == "--model");
        let (folder, tree) = match tree_again::place(kept, line) {
            Ok(place) => place,
            Err(why) => return Came::Ended(why),
        };
        let mut start = self.reopening(&line.session, ran, Some(folder.clone()));
        (start.unattended, start.made_by) = (line.unattended.into(), line.maker(own));
        start.zone = tree.as_ref().and_then(crate::wire::CutTree::asked);
        start.work.tolerates = marks(here);
        if starts::reopens(&start.command) != Some(line.session.as_str()) {
            return Came::Ended(UNNAMED.to_owned());
        }
        start.command.extend(model.into_iter().flatten().cloned());
        if let (Some(model), None) = (model, starts::reopens(&start.command)) {
            let model = model[1].escape_debug();
            return Came::Ended(format!("its line keeps the model {model}, {UNMODELLED}"));
        }
        super::made_again::made(kept, line, &folder);
        let (by, charged) = match ran {
            Kind::None => (By::Person, None),
            fenced => (By::Agent(fenced), Some(line.session.clone())),
        };
        let mut asking = self.clone();
        asking.client = None;
        asking.client_started = None;
        asking.vouched = Some(Arc::new(Vouched {
            by,
            charged,
            unfenced: None,
            sprouted_from: None,
        }));
        asking.brings_back = Some(Arc::new(BroughtBack {
            command: start.command.clone(),
            session: line.session.clone(),
            starter: line.starter.clone().filter(|_| own),
            paced: std::sync::OnceLock::new(),
        }));
        let command = start.command.clone();
        asking.tree_kept = tree.map(|tree| {
            Arc::new(TreeKept {
                command,
                name: tree.name,
            })
        });
        let why = match answered(&asking, Ok(Request::Start(start))).await {
            Answer::Ok(Response::Started(started)) => return self.began(line, &folder, *started),
            Answer::Ok(other) => return Came::Ended(format!("its start was answered {other:?}")),
            Answer::Err(why) => why,
            Answer::Refused(refused) => refused.why,
        };
        if lasts(&why, &self.machine, &folder) {
            Came::Ended(why)
        } else {
            Came::Waits(why)
        }
    }

    /// Keeps on `line` that its session was asked to begin again in
    /// `boot`, with this machine's `state` then ([`state_of`]) and
    /// why nothing began where `came` says so, never more of a
    /// refusal than [`cut`] keeps, and says in the log what came of
    /// it: once for a session and a cause, so a line refused again
    /// for the cause it keeps says nothing. A line that began, or
    /// was refused for good, is asked no more by this run of the
    /// node whether or not that could be kept; one that waits on a
    /// cause that may pass is asked again by what its line keeps
    /// ([`Self::due`]), and where that couldn't be kept by what this
    /// run remembers of it, so a disk that refuses one write costs
    /// no session its return.
    fn keep_asked(&self, kept: &Kept, line: Line, (boot, state): (&str, String), came: Came) {
        let session = line.session.escape_debug().to_string();
        let before = line.again.as_ref().filter(|again| again.boot == boot);
        let (why, waits) = match came {
            Came::Began(began) => {
                said!(
                    "began {session} again as the hold {}: the boot before this one \
                     ended it in the hold {}",
                    began.held,
                    line.id
                );
                (None, 0)
            }
            Came::Ended(why) => {
                let why = cut(&why);
                said!(
                    "{session}, which the boot before this one ended in the hold {}, isn't \
                     begun again, and isn't asked again before this machine next boots: {why}",
                    line.id
                );
                (Some(why), 0)
            }
            Came::Waits(why) => {
                let why = cut(&why);
                if before.and_then(|again| again.why.as_ref()) != Some(&why) {
                    said!(
                        "{session}, which the boot before this one ended in the hold {}, \
                         isn't begun again yet, and is asked again while this boot lasts: \
                         {why}",
                        line.id
                    );
                }
                let waited = before.map_or(0, |again| again.waits);
                (Some(why), waited.saturating_add(1))
            }
        };
        let again = Again {
            boot: boot.to_owned(),
            at: jiff::Timestamp::now().to_string(),
            why,
            waits,
            state: (waits > 0).then_some(state),
        };
        let id = line.id.clone();
        let asked = Line {
            again: Some(again.clone()),
            ..line
        };
        self.returns_asked(&asked, boot);
        let unkept = kept.keep(&asked).err();
        if let Some(error) = &unkept {
            said!(
                "that {session} was asked to begin again can't be kept on its line, so a node \
                 started again before this machine next boots asks it once more: {error}"
            );
        }
        let paced = self.begun_again.unkept.lock();
        let mut paced = paced.unwrap_or_else(PoisonError::into_inner);
        if waits > 0 && unkept.is_some() {
            paced.insert(id, again);
            return;
        }
        paced.remove(&id);
        if waits == 0 {
            let asked = self.begun_again.asked.lock();
            asked.unwrap_or_else(PoisonError::into_inner).insert(id);
        }
    }

    /// Takes `line` away, the log saying `why` its session is begun
    /// nowhere again, and its row saying so in its few words
    /// ([`super::returning`]); one that can't be taken away is said
    /// once.
    fn let_go(&self, kept: &Kept, line: &Line, (short, why): Gone) {
        let session = line.session.escape_debug();
        self.held_here_before(kept, line);
        match kept.take_away(&line.id) {
            Ok(()) => {
                said!(
                    "{session}, which the boot before this one ended in the hold {}, isn't \
                     begun again and its line is let go: {why}",
                    line.id
                );
                self.returns_let_go(line, short, &why);
            }
            Err(error) => {
                let unkept = format!(
                    "the line of the hold {}, whose session isn't begun again, can't be taken \
                     away: {error}",
                    line.id
                );
                if self.unreadable.first(&unkept) {
                    said!("{unkept}");
                }
            }
        }
    }
}
