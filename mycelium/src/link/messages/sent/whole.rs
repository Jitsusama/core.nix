//! The telling of every word this machine's own sessions said to
//! the machine that made it: whether an end tells them whole, the
//! judging again of what was held back before it did, the marking
//! of that machine as told, and why an end doesn't.

use crate::link::messages::sent::read_back::ReadBack;
use crate::link::tally::Counted;
use crate::link::{End, Here};
use crate::store::Store;
use std::io;
use tokio::io::AsyncWrite;

/// What an end goes by in telling the other every word its own
/// machine's sessions said ([`End::tells_its_own_whole`]).
#[derive(Debug, Clone, Copy, Default)]
pub(in crate::link) struct Whole {
    /// Whether the other end last said a person works at its machine
    /// ([`facts::Attended`]), as its node alone says it: a word untold,
    /// as while that node is slow to answer, moves nothing. The end
    /// that made this machine is told them whole without it.
    ///
    /// [`facts::Attended`]: crate::facts::Attended
    pub(in crate::link) attended: bool,
    /// Whether this end told them whole as it last looked, so what it
    /// held back before is read again once
    /// ([`End::send_its_own_held`]).
    pub(super) told: bool,
    /// Whether this link has read again what it held back, so a
    /// later reading waits for a keep.
    read: bool,
    /// Where this link stands with reading back what this machine's
    /// own sessions said before it ([`End::read_its_own_back`]).
    pub(in crate::link) read_back: ReadBack,
}

impl<S: Store> End<S> {
    /// Whether each word this machine's own sessions said goes to the
    /// other end whatever it is aimed at: this machine declares itself
    /// a worker, where no person reads, and the other end made this
    /// machine or last said a person works at its machine, and isn't
    /// sent to as a worker is ([`Self::sends_to_a_worker`]) or held
    /// by its reach ([`Self::holds_lines_for_a_hold`]), which
    /// neither of itself earns anything. A word one room's session
    /// says to a session of a room beside it crosses the link between
    /// the two, and every other end was kept from it as one it can't
    /// use ([`usable`]): so no machine a person works at held it, and
    /// a question one room put to another showed in no list the
    /// person reads. And the rooms' own link was that word's only
    /// way: on 7 December 2026 three lines one room's session sent a
    /// seat on another lay at their room for forty minutes and more
    /// while that link flapped, its home saying no person worked
    /// there, with nothing said of them anywhere. The machine that
    /// made a room holds every machine's sessions and passes each
    /// word on, so it is sent each whatever it says of a person, and
    /// before it says. Which end made this machine is as the link
    /// holds it ([`Homed::made`]): its hello's word that it releases
    /// this machine, taken as unsaid where the record names another
    /// ([`weighed`]), so the lines go to the end the link already
    /// takes as its maker and to no other. The word still reaches
    /// its peer by the rooms' own link too, with that machine out of
    /// reach or not, and this copy waits for it as any word does.
    /// What this machine heard over a link is its sender's to tell.
    /// The machine that keeps copies is sent no line, whatever it
    /// says of a person there ([`Self::lines_that_cross`]).
    ///
    /// [`usable`]: crate::link::usable
    /// [`Homed::made`]: crate::link::Homed::made
    /// [`weighed`]: crate::link::weighed
    pub(super) const fn tells_its_own_whole(&self) -> bool {
        (self.homed.made || self.whole.attended)
            && matches!(self.homed.here, Here::Worker)
            && !self.sends_to_a_worker()
            && !self.holds_lines_for_a_hold()
            && self.copies().is_none()
    }

    /// Judges again, each by its file, what this link held back before
    /// this end told its own sessions' words whole
    /// ([`Self::tells_its_own_whole`]), once as it comes to: its own
    /// among them go, those the last link held and kept as held too,
    /// as a build before this rule left them, and the rest are held
    /// back again. What a keep set aside past the hour is read with
    /// them: a keep can come before the other end first says a
    /// person works at it, and no later link reaches so far back.
    ///
    /// The other end chooses how often its word moves, and each
    /// reading opens every file held back: council
    /// 20261206T064625345-000038 found an end that says a person
    /// works there and then that none does, over and over, had them
    /// all read at each pair of frames. So the first reading on a
    /// link comes with the word, and a later one `at_a_keep` alone,
    /// a minute apart. The log says each reading, and each stop
    /// that follows one, since nothing else shows which rule an end
    /// is sent by: a word that comes back between keeps is said at
    /// the keep's reading, though each line goes whole from the word
    /// on, so a far end that moves its word can't fill the log.
    pub(in crate::link) async fn send_its_own_held(
        &mut self,
        at_a_keep: bool,
        writing: &mut Counted<impl AsyncWrite + Unpin>,
    ) -> io::Result<()> {
        if !self.tells_its_own_whole() {
            if std::mem::take(&mut self.whole.told) {
                said!(
                    "{} sends {} what its own sessions say as it sends any end, no longer \
                     each line: {}",
                    self.here,
                    self.other,
                    self.why_not_whole()
                );
            }
            return Ok(());
        }
        if self.whole.told || (self.whole.read && !at_a_keep) {
            return Ok(());
        }
        (self.whole.told, self.whole.read) = (true, true);
        self.held_back.judge_aged_again();
        let held = self.held_back.read_again();
        // Its making is said first: it holds as long as the link,
        // where a person comes and goes with the lines going on.
        let since = if self.homed.made {
            format!("{} made this machine", self.other)
        } else {
            "a person works there".to_owned()
        };
        said!(
            "{} sends {} each line its own sessions say, since {since}, and judges again \
             the {} it held back",
            self.here,
            self.other,
            held.iter().filter(|id| !self.has.contains(id)).count()
        );
        self.send_messages(held, writing, true).await
    }

    /// Marks the machine that made this one as sent every line this
    /// machine's own sessions said until the last word heard from
    /// it, at a keep, where this link tells it each and has read its
    /// own back: the link after reads back no further
    /// ([`Self::read_its_own_back`]). Amid a reading it marks that
    /// machine as sent each until the last line of the newest slice
    /// the link has stood past, so the link after reads on from
    /// there and a link that falls amid a day sends none of it
    /// twice but the slices not yet stood past.
    ///
    /// A line written is no line arrived, and a reading goes out as
    /// a link opens, when one that flaps is likeliest to drop
    /// (council 000106, F1): so a slice is marked only once two
    /// keeps have passed it, at a keep at which a frame of the
    /// other end's had arrived since the keep before, when the link
    /// has stood a minute past it as [`Hearing::linked_until`] asks
    /// of a catch-up ([`DayRead::stood`]). That is asked of the
    /// frames counted in and not of the clock: a frame taken moves
    /// the last word heard before any keep reads it, so the two
    /// times never told one keep from the next (council 000108,
    /// F27) ([`DayRead::heard_since`]). A
    /// link that ends before leaves the mark where it was, and the
    /// next reads again what the other end then keeps once. Once
    /// the slice that ends the reading is stood past, each keep
    /// marks the last word heard: a line said since is within the
    /// next link's reach, which starts ten minutes before it. The
    /// log says the first such mark of a link, and once a mark that
    /// couldn't be kept.
    ///
    /// [`Hearing::linked_until`]: crate::link::Hearing::linked_until
    /// [`DayRead::stood`]: crate::link::messages::sent::read_back::DayRead::stood
    /// [`DayRead::heard_since`]: crate::link::messages::sent::read_back::DayRead::heard_since
    pub(in crate::link) fn mark_told_whole(&mut self) {
        let heard_since = self.day.heard_since();
        if !self.whole.told {
            return;
        }
        let (until, first, unkept) = match self.whole.read_back {
            ReadBack::Owed | ReadBack::Never => return,
            ReadBack::Marked { kept } => (None, false, !kept),
            ReadBack::Reading => match self.day.stood(heard_since) {
                None => return,
                Some(slice) => (slice.until, slice.until.is_none(), self.day.unkept),
            },
        };
        // A slice amid a reading is marked where its last line was
        // sent; the reading whole, and each keep after, the last
        // word heard.
        let whole = until.is_none();
        let marked = (self.store).mark_told_whole(&self.other, until.unwrap_or(self.hearing.heard));
        match &marked {
            Ok(()) if first => said!(
                "{} marks {} as sent each line its own sessions said until the last word it \
                 heard: the link after this reads back no further",
                self.here,
                self.other
            ),
            Err(error) if !unkept => said!(
                "couldn't keep that {} was sent each line this machine's sessions said: {error}",
                self.other
            ),
            _ => {}
        }
        if whole {
            self.whole.read_back = ReadBack::Marked {
                kept: marked.is_ok(),
            };
        } else {
            self.day.unkept = marked.is_err();
        }
    }

    /// Why this end doesn't tell its own sessions' words whole
    /// ([`Self::tells_its_own_whole`]), for the log: the first is
    /// said only of an end that didn't make this machine, since one
    /// that did is told them whoever works there.
    fn why_not_whole(&self) -> String {
        if !self.homed.made && !self.whole.attended {
            format!("{} says no person works there", self.other)
        } else if self.sends_to_a_worker() {
            format!("{} is sent to as a worker", self.other)
        } else if self.holds_lines_for_a_hold() {
            format!("{} is held by its reach", self.other)
        } else {
            format!("{} doesn't say it is a worker", self.here)
        }
    }
}
