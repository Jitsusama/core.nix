//! The reading back, once a link, of the lines this machine's own
//! sessions said before the link's reach, for the machine that made
//! this one: how far back and how many at a keep, where a reading
//! stands, its slices, and what it leaves to other machines.

use crate::link::messages::sent::held_back::HELD_FOR;
use crate::link::messages::sent::leaves::Leaves;
use crate::link::tally::Counted;
use crate::link::{
    End, heard_over_a_link, millis, names, now, said_by_a_node, said_by_the_node_of,
};
use crate::store::{Reading, Store};
use crate::{mesh, store};
use serde_json::Value;
use std::collections::{BTreeSet, VecDeque};
use std::io;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;
use tokio::io::AsyncWrite;

/// How far back a machine reads the lines its own sessions said for
/// the machine that made it, once a link that tells that one each
/// ([`End::read_its_own_back`]), from the mark an earlier link
/// kept: a day. A line held back longer than
/// [`HELD_FOR`] before its link ended is in no record kept for the
/// next, and before any later link's reach. A day and no longer,
/// since an older line reaching a session through that machine alone
/// is a question whose use is gone, and a week of a busy machine's
/// lines is a burst at the one node every machine's link ends at. One that
/// kept no mark reads back [`HELD_FOR`] before its link's reach and no
/// further ([`Back::Hour`]). The end that hears a worker keeps what it
/// reads back from further than that before its own reach, but wakes nobody
/// for it ([`End::brings_none_so_old`]).
pub(in crate::link) const READ_BACK: Duration = Duration::from_secs(24 * 60 * 60);

/// How many of those lines a reading sends at once, the oldest
/// first, as it begins and then as many at each keep
/// ([`End::read_on`]): a busy room's own sessions said twelve
/// thousand lines in a day, counted on one on 7 December 2026, and
/// a day sent as one burst by each room as it took a build was half
/// a million frames in a minute at the one node every room's link
/// ends at. So many a keep is a busy room's day in an hour.
const READ_BACK_A_KEEP: usize = 200;

/// Where a link stands with reading back, for the machine that made
/// this one, the lines this machine's own sessions said before the
/// link's reach ([`End::read_its_own_back`]), and with marking that
/// machine as sent each ([`End::mark_told_whole`]).
#[derive(Debug, Clone, Copy, Default)]
pub(in crate::link) enum ReadBack {
    /// Not yet read: this end has yet to tell the other each line, or
    /// a send of the reading failed, which ends the link.
    #[default]
    Owed,
    /// None is read on this link: the other end isn't read as the
    /// machine that made this one.
    Never,
    /// Being read, a slice a keep, or read whole and not yet
    /// marked so ([`DayRead`]).
    Reading,
    /// Read whole and marked since, at each keep, and whether the
    /// last mark was `kept`: one that wasn't is said once.
    Marked {
        /// Whether the last mark was kept.
        kept: bool,
    },
}

/// A reading back of this machine's own sessions' lines that a link
/// is amid ([`End::read_its_own_back`]): what is left to send, what
/// it found and sent, and each slice sent that isn't marked yet.
#[derive(Debug, Default)]
pub(in crate::link) struct DayRead {
    /// The lines still to go, the oldest first.
    pub(in crate::link) left: VecDeque<String>,
    /// How many lines the reading found.
    pub(in crate::link) read: usize,
    /// How many of them were sent.
    pub(in crate::link) sent: usize,
    /// How many messages of that time couldn't be read.
    pub(in crate::link) unread: usize,
    /// How far back it might reach.
    pub(in crate::link) back: Back,
    /// What of that time was left to other machines.
    pub(in crate::link) elsewhere: Elsewhere,
    /// The names, each in lower case, that sessions held through the
    /// other end answered to as a Have of its let them go, until the
    /// reading is made ([`End::let_go_unnamed`]): what those said is
    /// that machine's to send as well.
    pub(in crate::link) let_go: BTreeSet<String>,
    /// Whether the last of them went, so no slice is left to send.
    pub(in crate::link) whole: bool,
    /// Whether a mark of a slice couldn't be kept, which is said
    /// once.
    pub(in crate::link) unkept: bool,
    /// Each slice sent and not yet marked, the oldest first.
    pub(in crate::link) slices: VecDeque<Slice>,
    /// Whether a slice went since the last keep: one goes a keep,
    /// however many catch-ups come between.
    pub(in crate::link) went: bool,
    /// How many frames of the other end's have come, as the task
    /// reading them counts each it reads whole ([`read_frames`]).
    ///
    /// [`read_frames`]: crate::link::frames::read_and_sent::read_frames
    pub(in crate::link) came: Arc<AtomicU64>,
    /// How many had come as a keep last asked.
    pub(in crate::link) asked: u64,
}

/// How far back a reading may reach, as its log says.
#[derive(Debug, Clone, Copy, Default)]
pub(in crate::link) enum Back {
    /// A day, from the mark an earlier link kept ([`READ_BACK`]).
    #[default]
    Day,
    /// An hour before the link's reach, where no mark is kept
    /// ([`HELD_FOR`]).
    Hour,
}

impl Back {
    /// How the log says it.
    const fn said(self) -> &'static str {
        match self {
            Self::Day => "a day",
            Self::Hour => "an hour",
        }
    }
}

/// What a reading left to other machines of the lines of its time
/// ([`said_elsewhere_alone`]).
#[derive(Debug, Clone, Copy)]
pub(in crate::link) enum Elsewhere {
    /// How many lines it left out as a session's of another
    /// machine.
    Left(usize),
    /// None could be left out so, the presences held not all read.
    Untold,
}

impl Default for Elsewhere {
    fn default() -> Self {
        Self::Left(0)
    }
}

/// A slice of a reading, sent ([`End::read_on`]).
#[derive(Debug, Clone, Copy)]
pub(in crate::link) struct Slice {
    /// When its last line was sent by its session, or nothing for
    /// the slice that ends the reading: the other end is then sent
    /// each line until the last word heard from it.
    pub(in crate::link) until: Option<i64>,
    /// How many keeps came since it was sent.
    pub(in crate::link) keeps: u8,
}

impl DayRead {
    /// What a reading that is whole says it left out, and why:
    /// what couldn't be read, then what was left to other machines
    /// or why nothing was.
    fn left_out(&self) -> String {
        let unread = match self.unread {
            0 => String::new(),
            unread => format!("; {unread} more of that time couldn't be read and are left out"),
        };
        let elsewhere = match self.elsewhere {
            Elsewhere::Untold => "; none of that time was left to another machine, since the \
                                  presences held here weren't all read"
                .to_owned(),
            Elsewhere::Left(0) => String::new(),
            Elsewhere::Left(elsewhere) => format!(
                "; {elsewhere} more of that time were said by sessions of other machines, as \
                 the presences held here say, and are left to those machines"
            ),
        };
        unread + &elsewhere
    }

    /// Whether a frame of the other end's came since this was last
    /// asked, as each keep asks. It goes by when a frame came and
    /// not by when the link's loop took it, which may be minutes
    /// behind a quest it shares: a frame that waited since before a
    /// slice went says nothing of an end heard since (council
    /// 000109, F56). The count is the reader's own, of frames read
    /// whole: one kept here of frames taken and waiting took in a
    /// read error waiting to end the link, and fell as older facts
    /// were dropped untaken (council 000110, F1 and F5).
    pub(super) fn heard_since(&mut self) -> bool {
        let came = self.came.load(Ordering::Relaxed);
        came > std::mem::replace(&mut self.asked, came)
    }

    /// Counts a keep past each slice sent, and answers the newest of
    /// those two keeps had passed before this one, where the other
    /// end was `heard_since` the keep before: how far that end is
    /// marked as sent now, where any is. A line written is no line
    /// arrived (council 000106, F1), so a slice waits as a catch-up
    /// does to be trusted ([`Hearing::linked_until`]), and a keep
    /// with the other end unheard marks nothing.
    ///
    /// [`Hearing::linked_until`]: crate::link::Hearing::linked_until
    pub(in crate::link) fn stood(&mut self, heard_since: bool) -> Option<Slice> {
        let mut stood = None;
        while heard_since && self.slices.front().is_some_and(|slice| slice.keeps >= 2) {
            stood = self.slices.pop_front();
        }
        for slice in &mut self.slices {
            slice.keeps = slice.keeps.saturating_add(1);
        }
        stood
    }
}

/// The names only sessions of other machines answer to, as `reading`
/// holds them, each in lower case: those a presence held as another
/// machine's answers to, living or ended while its presence is still
/// held, and those of `let_go`, which a session answered to that a
/// Have let go as this link opened; and that no presence of this
/// machine's answers to ([`names`]). A name a session here shares
/// with one elsewhere, as two lanes of one quest do, is none of
/// them: what was said under it may be this machine's own. Nor is
/// one no presence held answers to, as a session swept since or one
/// of another machine's whose end was heard on an earlier link.
fn said_elsewhere_alone(reading: &Reading, let_go: BTreeSet<String>) -> BTreeSet<String> {
    let (mut here, mut elsewhere) = (BTreeSet::new(), let_go);
    for presence in &reading.presences {
        let names = names(&presence.session, &presence.body);
        let names = names.iter().map(|name| name.to_ascii_lowercase());
        if presence.elsewhere.is_some() {
            elsewhere.extend(names);
        } else {
            here.extend(names);
        }
    }
    elsewhere.difference(&here).cloned().collect()
}

impl<S: Store> End<S> {
    /// Reads back, once a link, the lines this machine's own sessions
    /// said before this link's reach, [`READ_BACK`] at most and no
    /// further than a link last marked the other end as sent each
    /// ([`Self::mark_told_whole`]), or, where none marked it,
    /// [`HELD_FOR`] before that reach and no further, and sends
    /// those it isn't known to
    /// hold, [`READ_BACK_A_KEEP`] behind the first catch-up after
    /// this end comes to tell the machine that made it each line,
    /// and as many behind each keep's catch-up after
    /// ([`Self::read_on`]). An earlier link that held such a line back kept it for
    /// the next an hour from its sending ([`HELD_FOR`]), and a link
    /// reaches back ten minutes before the last word the last one
    /// heard: on 7 December 2026 rooms held their own lines back
    /// from their home for hours, as one that no person worked at,
    /// and what was older than the hour as those links ended reached
    /// home by no link after.
    ///
    /// A machine that kept no mark is on its first link under a
    /// build that reads back, and a day read then is a day of what
    /// its home mostly holds or has let go: on 8 December 2026 a
    /// room of nine seats said 9,147 lines so over three quarters
    /// of an hour, and its home handed on as fresh, a day late,
    /// each it held no longer. What a link may hold back is an
    /// hour, and what came after the link's reach goes by its
    /// catch-up, so that reading reaches an hour before the reach:
    /// no line goes by it that a link's own record couldn't have
    /// brought. A mark kept says what the other end was sent, so
    /// what was said since is read however old, the day at most.
    /// That first reading lays its mark where it starts, before a
    /// line of it goes, and the log says once a mark that couldn't
    /// be kept: a link that falls before any slice of it is stood
    /// past leaves the next to read it again from there, where an
    /// hour before the next link's reach starts later and left the
    /// oldest of the first to no link (council 000124).
    ///
    /// Only the machine that made this one is read back for, which
    /// holds every machine's sessions, and only one this end reads
    /// as that for itself, by the record laid as this machine was
    /// made, over a link a pinned key proved, as a take is weighed
    /// ([`Self::unread_as_its_maker`]): any end a pinned key lets in
    /// can say it made this machine, and that word alone buys no day
    /// of what this machine's sessions said (council 000106, F17).
    /// The log says why of one that said so and isn't read so. A
    /// machine a person works at is told what a link holds and no
    /// more.
    ///
    /// A line a session of another machine said is no line of this
    /// machine's own, and is left to that machine, where the
    /// presences held can tell it ([`Self::its_own_between`]).
    ///
    /// Each goes as a frame of its own, as a catch-up's do, and the
    /// log says how many were read and went, how many messages of
    /// that time couldn't be read and so are left out, and how many
    /// were left to other machines, once the last went; a reading
    /// of more than one slice says as it begins
    /// how many it is of. The other end keeps each as any line of
    /// this machine's and sends it on where it can be used: a
    /// session the line never reached takes it late, by as long
    /// ago as it was said. Not so one sent over 70 minutes before
    /// that end's own reach, as most of a reading from a mark a
    /// day old are: it files each, told to nobody
    /// ([`Self::brings_none_so_old`]), so such a reading leaves the
    /// other end holding the lines and wakes no session there. A send that
    /// fails ends the link, and the next reads on from the last slice
    /// marked.
    pub(in crate::link) async fn read_its_own_back(
        &mut self,
        writing: &mut Counted<impl AsyncWrite + Unpin>,
    ) -> io::Result<()> {
        if !self.whole.told {
            return Ok(());
        }
        match self.whole.read_back {
            ReadBack::Owed => {}
            ReadBack::Reading => return self.read_on(writing).await,
            ReadBack::Never | ReadBack::Marked { .. } => return Ok(()),
        }
        // One no key proved is read back for no more than one that
        // never said the word, and buys no line of the log by it.
        if !(self.homed.made && self.proven) {
            self.whole.read_back = ReadBack::Never;
            return Ok(());
        }
        if let Some(why) = self.unread_as_its_maker() {
            said!(
                "{} reads back none of its own sessions' lines for {}, which says it made \
                 this machine: {why}",
                self.here,
                self.other
            );
            self.whole.read_back = ReadBack::Never;
            return Ok(());
        }
        let day = now() - millis(READ_BACK);
        let told = self.store.told_whole_until(&self.other);
        let hour = self.reach.saturating_sub(millis(HELD_FOR)).max(day);
        self.day.back = told.map_or(Back::Hour, |_| Back::Day);
        let from = told.map_or(hour, |until| until.max(day));
        if told.is_none() {
            // Kept before a line of it goes: a first reading cut
            // short is read again from here, where an hour before
            // the next link's reach starts later (council 000124).
            let laid = self.store.mark_told_whole(&self.other, hour);
            if let Err(error) = &laid {
                said!(
                    "couldn't keep where {}'s first reading for {} starts, so one cut short \
                     starts later on the link after: {error}",
                    self.here,
                    self.other
                );
            }
            self.day.unkept = laid.is_err();
        }
        self.whole.read_back = ReadBack::Reading;
        if from >= self.reach {
            // Nothing is before this link's reach to read: the mark
            // waits on the link as it does past a reading.
            self.day.whole = true;
            self.day.slices.push_back(Slice {
                until: None,
                keeps: 0,
            });
            return Ok(());
        }
        // A reading that fails tells no more of a sender than one
        // that came up short.
        let let_go = std::mem::take(&mut self.day.let_go);
        let elsewhere = (self.reading().await.ok())
            .filter(|reading| reading.whole && !reading.left_out)
            .map(|reading| said_elsewhere_alone(&reading, let_go));
        let told = elsewhere.is_some();
        let elsewhere = elsewhere.unwrap_or_default();
        let (own, unread, left) = self.its_own_between(from, self.reach, &elsewhere);
        self.day.read = own.len();
        self.day.unread = unread;
        self.day.elsewhere = if told {
            Elsewhere::Left(left)
        } else {
            Elsewhere::Untold
        };
        self.day.left = own.into();
        if self.day.read > READ_BACK_A_KEEP {
            said!(
                "{} reads back {} of its own sessions' lines from before this link's reach \
                 for {}, {} back at most, {READ_BACK_A_KEEP} a keep",
                self.here,
                self.day.read,
                self.other,
                self.day.back.said()
            );
        }
        self.read_on(writing).await
    }

    /// Sends the next slice of the reading this link is amid
    /// ([`Self::read_its_own_back`]): the oldest [`READ_BACK_A_KEEP`]
    /// of the lines left that the other end isn't known to hold. A
    /// day goes so over an hour of keeps and never as one burst at
    /// the node every room's link ends at: the first slice as the
    /// reading begins, and one behind each keep's catch-up after,
    /// none behind a catch-up a `Have` or a watch that overflowed
    /// started between two keeps (council 000110). Each slice is kept as
    /// sent until the link has stood past it
    /// ([`Self::mark_told_whole`]), and the last says what the
    /// reading came to.
    async fn read_on(&mut self, writing: &mut Counted<impl AsyncWrite + Unpin>) -> io::Result<()> {
        if self.day.whole || self.day.went {
            return Ok(());
        }
        self.day.went = true;
        let (mut slice, mut until) = (Vec::new(), None);
        while slice.len() < READ_BACK_A_KEEP {
            let Some(id) = self.day.left.pop_front() else {
                break;
            };
            until = store::folders::sent_at(&id).or(until);
            if !self.has.contains(&id) {
                slice.push(id);
            }
        }
        self.send_messages(slice.clone(), writing, true).await?;
        self.day.sent += slice.iter().filter(|id| self.has.contains(id)).count();
        self.day.whole = self.day.left.is_empty();
        let until = until.filter(|_| !self.day.whole);
        if self.day.whole || until.is_some() {
            self.day.slices.push_back(Slice { until, keeps: 0 });
        }
        if self.day.whole {
            let left_out = self.day.left_out();
            said!(
                "{} read back {} of its own sessions' lines from before this link's reach, {} \
                 back at most, and sent {} the {} of them it isn't known to hold{left_out}",
                self.here,
                self.day.read,
                self.day.back.said(),
                self.other,
                self.day.sent
            );
        }
        Ok(())
    }

    /// The lines this machine's own sessions said from `from` to
    /// before `reach` that don't stay here, by id, how many
    /// messages of that time couldn't be read to tell, and how many
    /// were left out as said under a name of `elsewhere`, each in
    /// lower case: one only sessions of other machines answer to.
    ///
    /// A line kept with no word of a link it was heard over is this
    /// machine's own by that alone, and an end of an older build
    /// kept so what its home's and its sibling rooms' sessions
    /// said, reading its machine as no worker: on 8 December 2026 a
    /// day's reading said each of those to its home as the room's
    /// own, 2,895 of one room's day, and its home refused them in
    /// bursts. The sender's own machine sends such a line itself.
    /// One that names no sender goes, and one whose sender nothing
    /// in `elsewhere` names. A line this machine's own node said
    /// under its name goes with them and is counted with them: its
    /// home takes that word where its link held this machine to
    /// its name ([`Self::said_by_its_node`]), and one said while no link
    /// stood, as how a carry was refused may be, is said by no
    /// other reading. Three of the 66 a room read back on 8
    /// December were its own node's, and a home of a build before
    /// that waits two minutes on each for a presence no node holds,
    /// as it did then. A line another machine's node said, which an
    /// end of an older build kept here, is that machine's to send:
    /// it is left out and counted among none.
    fn its_own_between(
        &self,
        from: i64,
        reach: i64,
        elsewhere: &BTreeSet<String>,
    ) -> (Vec<String>, usize, usize) {
        let store = &self.store;
        let (mut own, mut unread, mut left) = (Vec::new(), 0, 0);
        let said_elsewhere = |body: &Value| {
            (body.get("from").and_then(Value::as_str))
                .is_some_and(|from| elsewhere.contains(&from.to_ascii_lowercase()))
        };
        for id in store.message_ids(from) {
            if store::folders::sent_at(&id).is_none_or(|at| at >= reach) {
                continue;
            }
            match store.message(&id) {
                None => unread += 1,
                Some(body) if heard_over_a_link(&body) => {}
                Some(body) if mesh::stays_here(&body, |earlier| store.message(earlier)) => {}
                // One that waits on the judge of what leaves is no
                // line to read back: its mark's landing sends it.
                Some(body) if self.line_leaves(&id, &body) != Leaves::Goes => {}
                Some(body) if said_by_a_node(&body) && !said_by_the_node_of(&body, &self.here) => {}
                Some(body) if said_elsewhere(&body) => left += 1,
                Some(_) => own.push(id),
            }
        }
        (own, unread, left)
    }
}
