//! The mark an arrival judged let is made on, kept to be made away
//! from where it was judged.

use std::io;
#[cfg(test)]
use std::time::Duration;

use super::Places;

/// A mark an arrival judged let is made on ([`Places::marking`]),
/// kept to be made away from where it was judged.
#[derive(Debug)]
pub struct Marking {
    /// Where the mark is kept.
    places: Places,
    /// The machine the handover is taken from, and the quest.
    pair: (String, String),
    /// When that quest was last taken back from that machine, as
    /// the judging read it.
    judged: Option<jiff::Timestamp>,
    /// Whether the arrival is a session's own.
    own: bool,
    /// Whether it was let on the own word of the machine it comes
    /// from, the machine that made this one having said nothing of
    /// that machine and quest.
    on_its_word: bool,
    /// Whether the quest's handover is marked as taken from that
    /// machine too, as an arrival's is: not for a start that brings
    /// none.
    handover: bool,
    /// How long the thread that judged waits for the gifts.
    #[cfg(test)]
    wait: Duration,
}

impl Marking {
    /// The mark of quest `id`'s handover as taken from `from` in
    /// `places`, for an arrival judged against `judged`, a session's
    /// `own` or a told carry's.
    pub(super) fn of(
        places: &Places,
        (from, id): (&str, &str),
        judged: Option<jiff::Timestamp>,
        own: bool,
    ) -> Self {
        Self {
            places: places.clone(),
            pair: (from.to_owned(), id.to_owned()),
            judged,
            own,
            on_its_word: false,
            handover: true,
            #[cfg(test)]
            wait: super::gifts_wait(),
        }
    }

    /// This mark, for an arrival let on the own word of the machine
    /// it comes from: as it is made, this machine keeps that it
    /// holds the quest on that word, judged again holding its gifts
    /// ([`Places::takes_on_its_word`]).
    #[must_use]
    pub const fn on_its_word(mut self) -> Self {
        self.on_its_word = true;
        self
    }

    /// This mark, for a start let on the own word of the machine it
    /// comes from that brings no handover, as a lane that machine
    /// sprouts here: as it is made, this machine keeps that it holds
    /// the quest on that word ([`Self::on_its_word`]) and marks no
    /// handover as taken, so no file of one crosses by it.
    #[must_use]
    pub const fn on_its_word_alone(mut self) -> Self {
        self.on_its_word = true;
        self.handover = false;
        self
    }

    /// Whether the mark is for a session's own arrival, which a person's
    /// gift mends where it is refused, and not for a told carry,
    /// which is carried again.
    #[must_use]
    pub const fn is_a_sessions_own(&self) -> bool {
        self.own
    }

    /// Makes the mark, holding this machine's gifts and only where
    /// the quest wasn't taken back since it was judged
    /// ([`Places::take_for_a_carry_as_judged`],
    /// [`Places::take_for_a_sessions_own_as_judged`]). It waits for the
    /// gifts as long as a person's word does, so it is for a thread
    /// that may block. One let on the own word of the machine it
    /// comes from keeps that first, by a hold of the gifts of its
    /// own, so a taking back between the two takes that record
    /// away, makes no mark and holds against the next ask. One that
    /// brings no handover keeps that and nothing more
    /// ([`Self::on_its_word_alone`]).
    ///
    /// # Errors
    ///
    /// As those two; and, for one let on that machine's own word,
    /// when it would be let so no more.
    pub fn make(self) -> io::Result<()> {
        #[cfg(test)]
        super::gifts_wait_here(self.wait);
        let (from, id) = &self.pair;
        if self.on_its_word {
            self.places.hold_on_its_word(from, id)?;
        }
        if !self.handover {
            return Ok(());
        }
        (self.places).take_as_judged(from, id, self.judged, self.own)
    }
}
