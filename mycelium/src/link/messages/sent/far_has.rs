//! The ids a link judges and sends no more, and the forgetting of
//! those no catch-up reads again.
//!
//! A link notes each id the other end said it has, each it sent
//! there and each it heard from there, and each it judged as none
//! of its own to send: one that stays on this machine, and one that
//! is the other end's by another way. A line whose id is noted is
//! judged no more and sent no more. What a link noted was let go of
//! by nothing until the link ended: some forty bytes an id, about
//! twenty-five thousand a day on a busy machine.
//!
//! A catch-up reads no line sent over a week before it ([`REACH`]),
//! so an id so old is forgotten ([`FarHas::forget`]). A link's
//! catch-ups read from its reach, a week before it began at the
//! most, so a link that stands for hours notes little that is so
//! old before it ends. What this bounds is a link that stands for
//! days: it noted without end, and lets go now of what was sent
//! over a week before. It bounds what is noted and nothing else: the
//! ids of lines set aside past their hour are kept apart, and are
//! let go of only as all set aside are judged again. And it bounds
//! ids stamped as they were sent: one an end stamped ahead is kept
//! until a week past its stamp.
//!
//! The week is counted on the link's own clock ([`FarHas::clock`]):
//! what the wall clock read as the link began, and how long the link
//! has stood since. The wall clock is read no more after that, so
//! one that jumps or is set back while the link stands moves
//! neither the reading nor the forgetting: a wall clock that read a
//! month ahead for one catch-up would otherwise have it read nothing
//! and forget everything noted, and one set back would have a
//! catch-up read what a forgetting had taken. A link that began
//! while its machine's clock read wrong counts its week that far
//! off for as long as it stands, as it does its reach.
//!
//! A line whose id is forgotten was sent over a week before by its
//! id's stamp, or its id says no time, and it goes again only as
//! its file changes again: it is judged anew then, and sent
//! where it is this link's to send and the other end can use it.
//! An end that still holds it keeps nothing. One that let it go by
//! its own week takes it as any line new to it: it keeps it and
//! wakes its readers, or, where it hears a worker and the id says
//! the line was sent further back than a worker's link brings any,
//! files it in its day's folder, wakes nobody for it, counts it in
//! its log and tells the name it was signed with, where a session
//! the worker holds still answers to that name and none elsewhere
//! does. What it refuses of any line, as one under its own node's
//! name, it refuses of this one.
//!
//! A minute's keep reads the week only where no catch-up of the
//! link read it in the ten minutes before ([`WEEK_READ_EVERY`]).
//! Between two such readings it reads from an hour before the last
//! ([`NEAR`]), and forgets nothing: a keep that reads the week
//! lists it and looks up each id of it, on every link of a node,
//! to send the few lines no watch told of. So a line a watch missed
//! crosses at the next keep where it was sent in that hour or
//! since, and within ten minutes and a keep where it was sent
//! before. The hour is the wall clock's, as a line's stamp is: one
//! set back further than that since the week was read has a line
//! sent after wait for the next reading of the week.

use crate::link::messages::sent::have::REACH;
use crate::link::messages::sent::held_back::HELD_FOR;
use crate::link::millis;
use crate::store;
use std::collections::{HashMap, HashSet};
use std::time::Duration;
use tokio::time::Instant;

/// How long an id heard from the other end stays noted, however long
/// ago it was sent: this end's own watch tells it of the line it
/// just kept, and that telling looks the id up so the line isn't
/// sent back where it came from. A margin and no bound: a link kept
/// from its beats for longer, as one behind an act of a share that
/// took minutes, forgets the id before the telling comes, and the
/// line goes back to the end it came from as it is told of.
const HEARD_FOR: Duration = Duration::from_secs(10 * 60);

/// How long a reading of the week serves the keeps after it: a
/// keep that comes sooner reads what was sent near that reading
/// ([`NEAR`]). So a line sent long before that no watch told of
/// waits this long and a keep at the most.
const WEEK_READ_EVERY: Duration = Duration::from_secs(10 * 60);

/// How far before the last reading of the week a keep between two
/// of them reads: the hour a line is held back before it is set
/// aside, so what a link still judges by the minute is read by the
/// minute.
const NEAR: Duration = HELD_FOR;

/// The ids a link judges and sends no more.
#[derive(Debug)]
pub(in crate::link) struct FarHas {
    /// Every id noted and not forgotten.
    noted: HashSet<String>,
    /// The ids heard from the other end that a forgetting could take
    /// before [`HEARD_FOR`] is over, each with when it was last
    /// heard, in milliseconds of the link's clock.
    heard: HashMap<String, i64>,
    /// When the link began: by the wall clock, in milliseconds, and
    /// by the runtime's clock, which only runs on.
    began: (i64, Instant),
    /// When a catch-up last read the week, and what the wall clock
    /// read then, in milliseconds: none before the first.
    week_read: Option<(Instant, i64)>,
    /// Whether the catch-up to come is a minute's keep's
    /// ([`Self::keeps`]).
    keeps: bool,
}

impl FarHas {
    /// What a link that begins at `now`, by the wall clock, has
    /// noted: nothing.
    pub(in crate::link) fn since(now: i64) -> Self {
        Self {
            noted: HashSet::new(),
            heard: HashMap::new(),
            began: (now, Instant::now()),
            week_read: None,
            keeps: false,
        }
    }

    /// The link's clock, in milliseconds: what the wall clock read
    /// as the link began and how long the link has stood since, the
    /// time the week and the ten minutes are counted by. Where the
    /// runtime's clock stands still while its machine sleeps, this
    /// one is behind by as long as it slept, which forgets later and
    /// reads further back, and loses nothing.
    fn clock(&self) -> i64 {
        let (began, at) = self.began;
        began.saturating_add(millis(at.elapsed()))
    }

    /// Whether `id` is noted.
    pub(in crate::link) fn contains(&self, id: &str) -> bool {
        self.noted.contains(id)
    }

    /// Notes `id`.
    pub(in crate::link) fn insert(&mut self, id: String) {
        self.noted.insert(id);
    }

    /// Notes each of `ids`.
    pub(in crate::link) fn extend(&mut self, ids: impl IntoIterator<Item = String>) {
        self.noted.extend(ids);
    }

    /// Notes `id` as heard from the other end now, and keeps it
    /// from being forgotten for [`HEARD_FOR`] where a forgetting
    /// could take it sooner: where it says no time, or will have
    /// been sent over a week before by then.
    pub(in crate::link) fn heard(&mut self, id: &str) {
        self.noted.insert(id.to_owned());
        let now = self.clock();
        let lasts = now.saturating_add(millis(HEARD_FOR)) - millis(REACH);
        if store::folders::sent_at(id).is_none_or(|sent| sent < lasts) {
            self.heard.insert(id.to_owned(), now);
        }
    }

    /// The earliest a catch-up reads now: a week before it, by the
    /// link's clock ([`Self::clock`]).
    pub(in crate::link) fn reads_from(&self) -> i64 {
        self.clock() - millis(REACH)
    }

    /// Notes that the catch-up to come is a minute's keep's, which
    /// reads the week only where none read it lately
    /// ([`Self::reads_near`]). Any other reads it: one that answers
    /// a Have, and one a watch that may have missed anything asks.
    pub(in crate::link) const fn keeps(&mut self) {
        self.keeps = true;
    }

    /// From when the catch-up that begins as the wall clock reads
    /// `now` reads, where it reads less than the week: a keep's,
    /// within [`WEEK_READ_EVERY`] of a catch-up that read the week,
    /// reads from [`NEAR`] before that one. None where it reads the
    /// week, which is noted as read now.
    pub(in crate::link) fn reads_near(&mut self, now: i64) -> Option<i64> {
        let keeps = std::mem::take(&mut self.keeps);
        let near = (self.week_read)
            .filter(|(at, _)| keeps && at.elapsed() < WEEK_READ_EVERY)
            .map(|(_, read)| read.saturating_sub(millis(NEAR)));
        if near.is_none() {
            self.week_read = Some((Instant::now(), now));
        }
        near
    }

    /// Forgets each id sent before `week`, the earliest the
    /// catch-up before it read, and each that says no time, which no
    /// catch-up reads. Two are kept: one set `aside` past its hour,
    /// which is judged again however old it is and let go of where
    /// it is noted, and one heard within [`HEARD_FOR`]. A line that
    /// changes again once its id is forgotten is judged anew, and
    /// sent again where it is this link's to send and the other end
    /// can use it.
    pub(in crate::link) fn forget(&mut self, week: i64, aside: impl Fn(&str) -> bool) {
        let since = self.clock().saturating_sub(millis(HEARD_FOR));
        self.heard.retain(|_, at| *at >= since);
        let heard = &self.heard;
        self.noted.retain(|id| {
            store::folders::sent_at(id).is_some_and(|sent| sent >= week)
                || heard.contains_key(id)
                || aside(id)
        });
    }
}
