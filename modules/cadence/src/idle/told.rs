//! What idle.rs keeps from one tick to the next of what it said: the
//! spells told, the steps woken to, and what each orchestrator last
//! heard of a session, with how long that stands and what ends it.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Deserializer, Serialize};

use super::Quiet;
use super::tell::plain;

/// A step a session was asked to take up: the spell it was asked in, when,
/// and the step, so it isn't asked of the same step twice.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Woken {
    pub since: i64,
    pub at: i64,
    /// The step, or empty when it was woken to its quest, naming none.
    #[serde(default)]
    pub next: String,
    /// When it was last woken to its quest, so one going back and forth
    /// between a step and none is woken to its quest at most once in
    /// `IDLE_FOR`, and its orchestrator hears of it in time.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to_quest: Option<i64>,
}

impl Woken {
    /// Whether it asked the session of `next`, a step starting at `starts`:
    /// a wake before the step's start, as one before this read starts
    /// gave, didn't ask it of the step.
    #[must_use]
    pub fn asked_of(&self, next: &str, starts: Option<i64>) -> bool {
        self.next == next && starts.is_none_or(|starts| self.at >= starts)
    }
}

/// How long what an orchestrator heard of a session stands, in seconds:
/// a day. Past it the same is told again, so one that worked hours on
/// the step it was heard of and then stalled on it, or one woken to its
/// quest spell after spell, still ends at someone.
pub const HEARD_FOR: i64 = 24 * 3600;

/// How long the ticks may see a session under way after it was heard
/// of, in seconds, and it still have only answered: two minutes. Two
/// ticks running that both find it under way are a stretch this long
/// or longer, so the session worked, and its next idleness is news
/// whatever step it names. The ticks come five minutes apart by the
/// timer, and each reads its clock in whole seconds as it starts, late
/// by seconds or by minutes under load: held to the five minutes
/// itself, two ticks 299 s apart left a session that had worked unsaid
/// for the rest of the day. Two this close are one run by hand on
/// another's heels, or a tick minutes late before one on time. A step's
/// name alone can't show work: one that works hours on the step it was
/// heard of, a spared helper that takes its next piece naming none, and
/// one naming no step that is given a piece would each sit unsaid for
/// the rest of the day.
pub const ANSWERS_WITHIN: i64 = 2 * 60;

/// The most of serde's words a note says of why idle.json can't be
/// read, in characters: it quotes what it met, however long that is.
const WHY_AT_MOST: usize = 200;

/// How far apart two ticks that both see a session under way may be, in
/// seconds, and be one stretch: thirteen minutes, two ticks and three
/// minutes' lateness, so one tick that never ran breaks none though
/// the next starts late. Past it cadence wasn't looking, and what it
/// saw at either end says nothing of between.
pub(super) const ONE_STRETCH: i64 = 13 * 60;

/// How long what is kept of a session stays once no presence of it is
/// read, in seconds, however its unread ticks were spaced: a day. Two
/// ticks running drop it far sooner, but on a machine awake for one
/// tick at a time, or one whose ticks run fifteen minutes apart under
/// load, each unread tick is a first of its own, and a session long
/// gone was kept for good. The day is a day by the clock, not of
/// ticks that ran: two looks that both miss a session, a day or more
/// apart with the machine asleep between, end it.
pub(super) const MISSED_AT_MOST: i64 = 24 * 3600;

/// What one tick couldn't look at, so it counts no session unread by
/// it: the presence folder whole, or the presences of some sessions.
#[derive(Debug, Default)]
pub struct Blind {
    /// Why the presence folder couldn't be listed, where it couldn't.
    pub folder: Option<String>,
    /// The sessions whose own presence file was there and couldn't be
    /// read.
    pub sessions: BTreeSet<String>,
}

/// Why what is kept of a session no presence is read of is dropped.
const TWICE_UNREAD: &str = "its presence was read at neither of two ticks";
const A_DAY_UNREAD: &str = "no presence of it was read for a day";

/// The most sessions a journal note names, so one note of a machine's
/// whole list stays a line a person reads.
const NAMED_AT_MOST: usize = 8;

/// Whether the tick at `now` is the second running to find what one
/// tick alone may show by a flicker, as a presence unread while it is
/// written or a helper unspared while its quest's holder is between
/// two steps, the first to find it having run at `first`; and the tick
/// the next is counted from. Two ticks running are those that see a
/// session under way as one stretch: `ANSWERS_WITHIN` apart at the
/// least and `ONE_STRETCH` at the most. Two closer are one run by hand
/// on another's heels, so the first still counts; past it, or with the
/// clock set back, cadence wasn't looking between, and this tick is a
/// first of its own. A count of runs alone took a tick by hand a
/// second after the timer's for the second, and two flickers a night
/// apart for one that lasted. A moment kept is whatever idle.json
/// holds, one written by hand among them, so how far apart two are is
/// counted without overflow, here and in `Told::gone`.
pub(super) fn found_twice(first: Option<i64>, now: i64) -> (bool, i64) {
    match first.map(|first| (first, now.saturating_sub(first))) {
        Some((_, apart)) if (ANSWERS_WITHIN..=ONE_STRETCH).contains(&apart) => (true, now),
        Some((first, apart)) if (0..ANSWERS_WITHIN).contains(&apart) => (false, first),
        _ => (false, now),
    }
}

/// What a session's orchestrator last heard of it at two hours idle.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Heard {
    /// The step it was asked of, empty for its quest; none where it was
    /// told of as spared its wake.
    pub step: Option<String>,
    /// Who heard: one that comes under another orchestrator is news to
    /// that one.
    pub by: String,
    /// When, in seconds.
    pub at: i64,
    /// The quest it was on, so idleness on another is news.
    #[serde(default)]
    pub quest: Option<String>,
    /// The stretch the ticks have seen it under way in, the last tick
    /// among them: from the first of them until the last, in seconds;
    /// none once a tick sees it at rest (see `sees`).
    #[serde(default)]
    pub moved: Option<(i64, i64)>,
    /// The background work of its own that ran as it was heard of, job
    /// by job (see `Quiet::jobs`): a loop sleeping until an alarm is no
    /// work done since, so only a job that isn't one of these counts.
    /// Kept as it was heard, whatever a later tick reads: a job begun
    /// beside the loop, or in its place between two ticks, is work,
    /// and the loop read again after a tick that missed it is not.
    #[serde(default)]
    pub standing: BTreeSet<String>,
    /// The first tick to find it spared no longer, while each since
    /// that read a presence of it has: that may be one tick's flicker,
    /// so only a second tick running forgets it (see `found_twice`). A
    /// tick that reads no presence of it says nothing of its spare,
    /// and leaves this, as a tick that never ran would: unspared, then
    /// unread, then unspared inside one stretch is found twice.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unspared: Option<i64>,
    /// The spell a line was last withheld in for it, so the journal
    /// says so once a spell.
    #[serde(default)]
    pub withheld: Option<i64>,
}

/// What counting a line heard did to what its orchestrator had heard
/// before, so a line that couldn't be sent puts that back as it was.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Wrote {
    /// Nothing: the line is one said at each spell, or a wake.
    Nothing,
    /// A record where none stood.
    First,
    /// A record over this one.
    Over(Heard),
}

impl Heard {
    /// Notes what the tick at `now` sees of its session, whose presences
    /// read are `copies`, one at the least, and says why it stands no
    /// longer, if it doesn't. A session read twice, as one a host left
    /// a presence of beside the one running, is judged by its running
    /// presences alone, so the one left behind neither keeps this
    /// standing nor ends a stretch of work. One spared no longer is
    /// forgotten only at the second tick running that finds it so: a
    /// quest's holder between two steps unspares its helpers for a
    /// tick. A session no presence is read of is `Told::gone`'s to
    /// judge, with all else kept of it.
    pub(super) fn watched(&mut self, copies: &[&Quiet], now: i64) -> Option<&'static str> {
        let running: Vec<&Quiet> = copies.iter().copied().filter(|s| s.running).collect();
        let live: &[&Quiet] = if running.is_empty() { copies } else { &running };
        self.sees(live, now);
        let lapses: Vec<(bool, &str)> = live.iter().filter_map(|s| self.lapse(s)).collect();
        let lapse = lapses
            .iter()
            .find(|(flickers, _)| !flickers)
            .or_else(|| lapses.first());
        match lapse {
            None => {
                self.unspared = None;
                None
            }
            Some((true, why)) => {
                let (twice, first) = found_twice(self.unspared, now);
                self.unspared = Some(first);
                twice.then_some(*why)
            }
            Some((false, why)) => Some(*why),
        }
    }

    /// Notes what the tick at `now` sees of its session's presences
    /// `live`: under way, in a run or with background work of its own
    /// begun since it was heard of, which lengthens the stretch the
    /// tick before saw it in or begins one; or at rest, which ends it.
    /// So only work a tick finds still under way a tick later counts: a
    /// run that answers and ends between two ticks, however many of them
    /// a day brings, never does. A presence's last turn isn't asked: it
    /// is one model call, seconds long, of however many a run made since
    /// the tick before, and a job is no turn at all. A tick whose clock
    /// reads before the last one's begins a stretch of its own, and one
    /// that reads no presence never comes here (`super::watch`), so it
    /// leaves what the last saw.
    fn sees(&mut self, live: &[&Quiet], now: i64) {
        let begun = |s: &Quiet| s.jobs.iter().any(|job| !self.standing.contains(job));
        let under_way = live.iter().any(|s| s.running && (s.busy || begun(s)));
        self.moved = under_way.then(|| match self.moved {
            Some((from, till)) if (0..=ONE_STRETCH).contains(&(now - till)) => (from, now),
            _ => (now, now),
        });
    }

    /// Why it stands no longer for `s` as it is seen now, and whether
    /// that may be one tick's flicker: none while `s` is on the quest it
    /// was heard of on, seen under way since for no longer than an
    /// answer takes, and spared still, or naming no other step than the
    /// one heard of. One that waits on an answer names none, and keeps
    /// what was heard of it.
    fn lapse(&self, s: &Quiet) -> Option<(bool, &'static str)> {
        let worked = self
            .moved
            .is_some_and(|(from, till)| till - from >= ANSWERS_WITHIN);
        if self.quest != s.quest {
            return Some((false, "it is on another hypha"));
        }
        if worked {
            return Some((false, "two ticks running found it under way"));
        }
        match &self.step {
            None if !s.spared => Some((true, "two ticks running found it spared no longer")),
            Some(step) if s.named().is_some_and(|named| named != step) => {
                Some((false, "it names another step"))
            }
            _ => None,
        }
    }
}

/// Reads what each orchestrator heard, leaving out an entry of another
/// shape than this one reads, as a later cadence's is once it is
/// rolled back, and all of it where it is no list by session: the
/// spells, wakes and turns beside it are still read, where one such
/// entry once emptied them all.
fn heard<'de, D: Deserializer<'de>>(from: D) -> Result<BTreeMap<String, Heard>, D::Error> {
    let read = serde_json::Value::deserialize(from)?;
    let entries = read.as_object().into_iter().flatten();
    Ok(entries
        .filter_map(|(session, heard)| Some((session.clone(), Heard::deserialize(heard).ok()?)))
        .collect())
}

/// Reads moments kept by session, leaving out an entry that is no whole
/// number of seconds, and all of them where they are no list by
/// session: what they count is the cheapest thing kept to lose, one
/// tick more before a session gone is dropped, and read strictly, a
/// later cadence's shape of them, once it is rolled back, emptied the
/// spells, wakes and hearings beside them.
fn seconds<'de, D: Deserializer<'de>>(from: D) -> Result<BTreeMap<String, i64>, D::Error> {
    let read = serde_json::Value::deserialize(from)?;
    let entries = read.as_object().into_iter().flatten();
    Ok(entries
        .filter_map(|(session, at)| Some((session.clone(), at.as_i64()?)))
        .collect())
}

/// Reads a stretch of ticks that couldn't list the presence folder, or
/// couldn't read a kept session's presence, or none where it is of
/// another shape than two whole numbers of seconds: lost, the journal
/// is told once more of what it was told of, where read strictly it
/// emptied all that is kept beside it.
fn stretch<'de, D: Deserializer<'de>>(from: D) -> Result<Option<(i64, i64)>, D::Error> {
    let read = serde_json::Value::deserialize(from)?;
    Ok(<(i64, i64)>::deserialize(read).ok())
}

/// Reads the sessions a line named, or none where they are of another
/// shape than a list of names: lost, each is named once more and none
/// called new (see `cant_read`), where read strictly they emptied all
/// that is kept beside them.
fn names<'de, D: Deserializer<'de>>(from: D) -> Result<BTreeSet<String>, D::Error> {
    let read = serde_json::Value::deserialize(from)?;
    Ok(BTreeSet::deserialize(read).unwrap_or_default())
}

/// The spells already told and steps already woken to, by session, so
/// each is done once.
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct Told {
    #[serde(default)]
    pub spells: BTreeMap<String, i64>,
    #[serde(default)]
    pub woken: BTreeMap<String, Woken>,
    /// The end of the last turn each session's presence named, so a spell
    /// read once it names none begins no earlier: on 19 November a host
    /// restart left 04TNWT's presence naming no turn, and the spell it was
    /// woken in the day before, which its turns since had ended, was read
    /// as 16 h 28 min idle.
    #[serde(default)]
    pub turns: BTreeMap<String, i64>,
    /// What each session's orchestrator last heard of it, so a session
    /// that takes turns without moving its step, or stays spared, is told
    /// of once, not at each spell those turns begin. Forgotten once the
    /// session is seen naming another step, on another quest, spared no
    /// longer or having worked (`watch`), and standing a day at most.
    #[serde(default, deserialize_with = "heard")]
    pub heard: BTreeMap<String, Heard>,
    /// The sessions kept above that the last tick read no presence of,
    /// each with the first tick that read none: a presence being
    /// written reads as none for a tick, so what is kept of a session
    /// is dropped only at the second tick running (see `gone`).
    #[serde(
        default,
        deserialize_with = "seconds",
        skip_serializing_if = "BTreeMap::is_empty"
    )]
    pub unread: BTreeMap<String, i64>,
    /// The first tick of all to read no presence of each session kept
    /// above, until one is read of it again, or the last since that
    /// couldn't list the presence folder, and so couldn't look:
    /// `unread` begins its count anew past a stretch, so it can't say
    /// how long a session has been missed, and this bounds that at
    /// `MISSED_AT_MOST`.
    #[serde(
        default,
        deserialize_with = "seconds",
        skip_serializing_if = "BTreeMap::is_empty"
    )]
    pub missed: BTreeMap<String, i64>,
    /// While the ticks can't list the presence folder: the first of
    /// them, and the last to tell the journal so, in seconds; none once
    /// one lists it. So each such stretch is said as it begins, and
    /// once a day it lasts, whatever was counted before it.
    #[serde(
        default,
        deserialize_with = "stretch",
        skip_serializing_if = "Option::is_none"
    )]
    pub unlisted: Option<(i64, i64)>,
    /// While any session kept above has a presence that is there and
    /// can't be read: the first tick to find one so, and the last to
    /// tell the journal of the stretch as begun or as a day older, in
    /// seconds; none once a tick that listed the folder finds none.
    /// Said as `unlisted` is, as it begins and once a day it lasts (see
    /// `cant_read`). A line between those, of a session not yet said,
    /// leaves the second moment as it found it: moved by each, a
    /// session a day put the daily line off for good.
    #[serde(
        default,
        deserialize_with = "stretch",
        skip_serializing_if = "Option::is_none"
    )]
    pub unreadable: Option<(i64, i64)>,
    /// The sessions that stretch's lines spoke of, from the one that
    /// began it or its last daily one on, so one whose presence goes
    /// unreadable beside them is said at that tick and once, not at
    /// the stretch's next day: one file unreadable for good kept the
    /// stretch open, and a whole mesh that stopped reading inside it
    /// was said a day late. Emptied with the stretch and begun anew at
    /// each daily line, so it holds a day's names at most; one said
    /// and kept no longer stays in it till then, so a presence that
    /// comes and goes is said once a day, not at each tick it goes.
    #[serde(
        default,
        deserialize_with = "names",
        skip_serializing_if = "BTreeSet::is_empty"
    )]
    pub unreadable_said: BTreeSet<String>,
    /// What this tick couldn't look at, given by whoever listed the
    /// presences, and taken by `gone`: none, where nothing says so.
    #[serde(skip)]
    pub blind: Blind,
    /// How the journal's line opens at a tick that found its machine
    /// too busy, given by whoever read the machine's load (see
    /// `here::Load::holds`) and taken by `asks::wakes`, which then
    /// holds every ask but one of a session idle two hours: none where
    /// the machine is under its bound, or its load unread.
    #[serde(skip)]
    pub loaded: Option<String>,
    /// Whether what was read of the last tick's file left out something
    /// it held, so its bytes are set aside before this tick writes over
    /// them (see `kept`).
    #[serde(skip)]
    pub lost: bool,
    /// What this tick did that no line says, for the journal: each
    /// record forgotten with why, and each line withheld, once a spell.
    #[serde(skip)]
    pub notes: Vec<String>,
}

/// When the stretch a line is said of began, where one is due at
/// `now`: `kept` is its first tick and the last to say it, or none
/// where it begins at this one. No line is due within a day of the
/// last, and a moment kept ahead of `now`, as a clock set back leaves,
/// begins the stretch at this tick.
fn due_since(kept: Option<(i64, i64)>, now: i64) -> Option<i64> {
    match kept {
        Some((_, said)) if (0..MISSED_AT_MOST).contains(&now.saturating_sub(said)) => None,
        Some((since, _)) if since <= now => Some(since),
        _ => Some(now),
    }
}

/// `names` as a note says them: the first `NAMED_AT_MOST`, and a count
/// of the rest.
fn named(names: &[&str]) -> String {
    let more = names.len().saturating_sub(NAMED_AT_MOST);
    let said = names[..names.len() - more].join(", ");
    if more > 0 {
        format!("{said} and {more} more")
    } else {
        said
    }
}

impl Told {
    /// What the last tick kept, read from its file's `bytes`. A file
    /// that can't be read as this keeps nothing, so each session is
    /// asked and told of anew, and a hearing of a shape this doesn't
    /// read is left out (see `heard`), so its session is told of
    /// again: either is noted for the journal, where it once passed
    /// unsaid, and marks what was read as having `lost` something, so
    /// the bytes are set aside by whoever read them. Why is said in
    /// serde's words, their first `WHY_AT_MOST` characters.
    pub(super) fn kept(bytes: &[u8]) -> Self {
        let forgot = |why: String| Self {
            notes: vec![format!(
                "cadence: idle.json can't be read ({}), so each spell told, each wake \
                 and each hearing it kept is forgotten, and each may be said again.",
                why.chars().take(WHY_AT_MOST).collect::<String>()
            )],
            lost: true,
            ..Self::default()
        };
        let read: serde_json::Value = match serde_json::from_slice(bytes) {
            Ok(read) => read,
            Err(err) => return forgot(err.to_string()),
        };
        let hearings = read
            .get("heard")
            .map_or(0, |heard| heard.as_object().map_or(1, serde_json::Map::len));
        let mut told: Self = match serde_json::from_value(read) {
            Ok(told) => told,
            Err(err) => return forgot(err.to_string()),
        };
        let lost = hearings.saturating_sub(told.heard.len());
        if lost > 0 {
            told.lost = true;
            told.notes.push(format!(
                "cadence: idle.json kept {hearings} of what orchestrators heard, and {lost} \
                 couldn't be read, so each of those is forgotten and may be told again."
            ));
        }
        told
    }

    /// The sessions kept here that the tick at `now`, which read
    /// `sessions`, is the second running to read no presence of (see
    /// `found_twice`), or that none has been read of for
    /// `MISSED_AT_MOST`, each with why: what is kept of each is its
    /// caller's to drop. One read again, or dropped, is counted unread
    /// no longer.
    ///
    /// A tick that couldn't list the presence folder (`blind`, which
    /// this takes) counts none unread: such a folder reads as every
    /// session gone, and two such ticks forgot each spell, wake and
    /// hearing, so every idle session was asked anew once the folder
    /// read again. It leaves each count as it found it, as a tick that
    /// never ran does, and says so to the journal (see `cant_list`).
    /// Nor does it bring the day's end: it couldn't look, so the day a
    /// session may go unread begins anew at it. Counted on through such
    /// ticks, a folder unlistable for a day dropped every record at one
    /// of them, the same forgetting a day late. A folder that lists and
    /// holds no presence is a look like any other, and two running
    /// drop what is kept: taken for one that couldn't be listed, as any
    /// tick that read no session once was, one such tick a day on a
    /// machine of one session began every day anew, so nothing kept
    /// there was ever dropped, and each wrote the journal that the
    /// folder might be unreadable. A session whose own presence file is
    /// there and can't be read is left as it was found too, its day
    /// not begun anew, while the file stays so: the tick looked, and
    /// couldn't see that one, which the journal is told (see
    /// `cant_read`). And the day's end takes only a session a
    /// tick that could look had missed before: begun at a tick that
    /// couldn't, with no tick for a day after, it took one at the first
    /// tick back to read others and not it, which one presence being
    /// written is enough for. That earlier miss stands `ANSWERS_WITHIN`
    /// or more before this tick, or the two are one look (see
    /// `found_twice`): a tick on the first tick back's heels took it by
    /// the same one presence being written. The journal is told too
    /// whose wake is dropped, since a session asked twice of one step
    /// otherwise shows two asks and nothing between them.
    pub(super) fn gone(&mut self, sessions: &[Quiet], now: i64) -> BTreeMap<String, &'static str> {
        let blind = std::mem::take(&mut self.blind);
        let seen: BTreeSet<&str> = sessions.iter().map(|s| s.session.as_str()).collect();
        let unseen: BTreeSet<String> = self
            .spells
            .keys()
            .chain(self.woken.keys())
            .chain(self.turns.keys())
            .chain(self.heard.keys())
            .filter(|session| !seen.contains(session.as_str()))
            .cloned()
            .collect();
        let kept = unseen.len();
        let mut gone = BTreeMap::new();
        let (mut unread, mut missed) = (BTreeMap::new(), BTreeMap::new());
        let mut held = Vec::new();
        for session in unseen {
            let before = self.missed.get(&session).copied();
            let counted = self.unread.get(&session).copied();
            if blind.folder.is_some() {
                unread.extend(counted.map(|from| (session.clone(), from)));
                missed.insert(session, now);
            } else if blind.sessions.contains(&session) {
                unread.extend(counted.map(|from| (session.clone(), from)));
                missed.extend(before.map(|first| (session.clone(), first)));
                held.push(session);
            } else {
                let first = before.filter(|first| *first <= now).unwrap_or(now);
                let (twice, from) = found_twice(counted, now);
                if twice {
                    gone.insert(session, TWICE_UNREAD);
                } else if counted.is_some_and(|at| now.saturating_sub(at) >= ANSWERS_WITHIN)
                    && now.saturating_sub(first) >= MISSED_AT_MOST
                {
                    gone.insert(session, A_DAY_UNREAD);
                } else {
                    unread.insert(session.clone(), from);
                    missed.insert(session, first);
                }
            }
        }
        self.unread = unread;
        self.missed = missed;
        self.cant_list(blind.folder.as_deref(), kept, now);
        if blind.folder.is_none() {
            self.cant_read(&held, now);
        }
        let asked: Vec<&str> = gone
            .keys()
            .filter(|session| self.woken.contains_key(*session))
            .map(|session| plain(session))
            .collect();
        if !asked.is_empty() {
            let names = named(&asked);
            self.notes.push(format!(
                "cadence: the wake of each of these is forgotten, its presence unread: \
                 {names}. One read again is asked anew."
            ));
        }
        gone
    }

    /// Keeps whether the tick at `now` could list the presence folder,
    /// `why` it couldn't where it couldn't, and tells the journal of a
    /// stretch of ticks that can't as it begins and once a day it
    /// lasts, where any of `kept` sessions is kept through it. Told
    /// only at the first such tick to find a session it hadn't yet
    /// missed, a folder lost just after every session kept had gone
    /// unread once was never said, nor was a second stretch.
    fn cant_list(&mut self, why: Option<&str>, kept: usize, now: i64) {
        let Some(why) = why else {
            self.unlisted = None;
            return;
        };
        if kept == 0 {
            return;
        }
        let why: String = why.chars().take(WHY_AT_MOST).collect();
        let Some(since) = due_since(self.unlisted, now) else {
            return;
        };
        self.unlisted = Some((since, now));
        self.notes.push(if since == now {
            format!(
                "cadence: the presence folder can't be listed ({why}), so this tick counts \
                 none of the {kept} kept in idle.json unread. Each is kept while it can't \
                 be listed, and its day unread begins anew once it can."
            )
        } else {
            format!(
                "cadence: the presence folder still can't be listed ({why}), {} h after \
                 the first tick that couldn't, so none of the {kept} kept in idle.json \
                 is counted unread.",
                now.saturating_sub(since) / 3600
            )
        });
    }

    /// Keeps whether the tick at `now`, which listed the presence
    /// folder, found the presence of any of `held`, sessions kept here,
    /// there and unreadable, and tells the journal of a stretch of such
    /// ticks as it begins, once a day it lasts and at any tick that
    /// finds one the last line didn't speak of, naming those first. Held
    /// and never said, a mesh whose every presence stopped reading went
    /// quiet, where a tick that read none once said so, and one file
    /// unreadable for good kept its session's wake with no line to
    /// find it by. A tick that couldn't list the folder leaves the
    /// stretch as it found it, and never calls this. A stretch kept
    /// with no session said, as a list of another shape leaves it (see
    /// `names`), is said plainly at its first tick: nothing kept says
    /// which of them a line spoke of, so none is called new.
    fn cant_read(&mut self, held: &[String], now: i64) {
        if held.is_empty() {
            self.unreadable = None;
            self.unreadable_said.clear();
            return;
        }
        let (fresh, said): (Vec<&String>, Vec<&String>) = held
            .iter()
            .partition(|session| !self.unreadable_said.contains(*session));
        let nameless = self.unreadable.is_some() && self.unreadable_said.is_empty();
        let (since, last) = match (due_since(self.unreadable, now), self.unreadable) {
            (Some(since), _) => (since, None),
            (None, Some((since, last))) if !fresh.is_empty() => (since.min(now), Some(last)),
            (None, _) => return,
        };
        let count = held.len();
        let each: Vec<&str> = fresh
            .iter()
            .chain(&said)
            .map(|session| plain(session.as_str()))
            .collect();
        let names = named(&each);
        let whom = if fresh.is_empty() || since == now || nameless {
            format!("({names})")
        } else {
            format!(
                "({names}; {} of them not said before, named first)",
                fresh.len()
            )
        };
        self.unreadable = Some((since, last.unwrap_or(now)));
        if last.is_none() {
            self.unreadable_said.clear();
        }
        self.unreadable_said.extend(held.iter().cloned());
        self.notes.push(if since == now {
            format!(
                "cadence: a presence that is there can't be read for {count} kept in \
                 idle.json {whom}, so what is kept of each is left as found while its \
                 file stays unreadable."
            )
        } else {
            format!(
                "cadence: a presence still can't be read for {count} kept in idle.json \
                 {whom}, {} h after the first tick that couldn't read one, so what is \
                 kept of each is still left as found.",
                now.saturating_sub(since) / 3600
            )
        });
    }

    /// Whether `by` has heard already, within `HEARD_FOR` of `now`, what
    /// a line on `s` would say: that it was asked of `step`, or, naming
    /// none to wake it to, that it is spared its wake. One naming no step
    /// and not spared is heard of at each spell, as it always was.
    pub(super) fn has_heard(&self, s: &Quiet, step: Option<&str>, by: &str, now: i64) -> bool {
        (step.is_some() || s.spared)
            && self.heard.get(&s.session).is_some_and(|heard| {
                heard.step.as_deref() == step
                    && heard.quest == s.quest
                    && heard.by.eq_ignore_ascii_case(by)
                    && (0..HEARD_FOR).contains(&(now - heard.at))
            })
    }

    /// Counts `by` as having heard it at `now` (see `has_heard`), and
    /// says what that did to what was heard before. One naming no step
    /// and not spared writes nothing, so what was heard of the step it
    /// named before it waited on an answer still stands.
    pub(super) fn hears(&mut self, s: &Quiet, step: Option<&str>, by: &str, now: i64) -> Wrote {
        if step.is_none() && !s.spared {
            return Wrote::Nothing;
        }
        let heard = Heard {
            step: step.map(str::to_owned),
            by: by.to_owned(),
            at: now,
            quest: s.quest.clone(),
            moved: None,
            standing: s.jobs.clone(),
            unspared: None,
            withheld: None,
        };
        self.heard
            .insert(s.session.clone(), heard)
            .map_or(Wrote::First, Wrote::Over)
    }

    /// Notes for the journal, once a spell, that `by` isn't told again
    /// of `s`, idle since `since`, with `clock` writing a moment: a line
    /// withheld is otherwise nowhere to be read.
    pub(super) fn withholds(
        &mut self,
        s: &Quiet,
        since: i64,
        by: &str,
        clock: &impl Fn(i64) -> String,
    ) {
        let Some(heard) = self.heard.get_mut(&s.session) else {
            return;
        };
        if heard.withheld.replace(since) != Some(since) {
            self.notes.push(format!(
                "cadence: {by} isn't told again that {} sits idle, since {}: it heard so at \
                 {}, and hears again once two ticks running find it under way, or a day \
                 after it heard.",
                plain(&s.address),
                clock(since),
                clock(heard.at),
                by = plain(by),
            ));
        }
    }

    /// What a wake says of when `by` hears of `s` idle on `step`: at two
    /// hours, or, having heard of it on this step already, once it has
    /// worked since or a day after it did, so no wake promises a line its
    /// spell won't bring, or denies one work would.
    pub(super) fn promise(&self, s: &Quiet, step: &str, by: &str, now: i64) -> String {
        if self.has_heard(s, Some(step), by, now) {
            format!(
                "{by} heard of it idle on this, and hears again once it has worked since, or \
                 a day after it did."
            )
        } else {
            format!("{by} hears of it at two hours idle.")
        }
    }
}
