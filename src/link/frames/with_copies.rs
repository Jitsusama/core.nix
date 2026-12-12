//! The frames an end lets cross its link with the machine that keeps
//! copies: which end of such a link this is, what that machine said
//! that is let go, and why it is asked nothing.

use crate::link::copies;
use crate::link::frames::kinds::Frame;
use crate::link::starts::Asked;
use crate::link::{End, NO_QUEST_ASKED, tally};
use crate::store::Store;

impl<S: Store> End<S> {
    /// Which end of a link with the machine that keeps copies this
    /// is, where the other end is that machine: the end that
    /// dialled it by the dial held to a file of keys
    /// ([`Homed::keeps_copies`]), or the end it dialled, at a node
    /// told its name, let in by a key whose line says so
    /// ([`copies::dials_in_as`]). Every door of such a link asks
    /// here.
    ///
    /// [`Homed::keeps_copies`]: crate::link::Homed::keeps_copies
    pub(in crate::link) const fn copies(&self) -> Option<copies::Side> {
        copies::Side::of(self.homed.keeps_copies(), self.record)
    }

    /// Whether `frame` is let go as one the machine that keeps
    /// copies said that doesn't cross its link at this end
    /// ([`copies::crosses`]), or as an answer no ask of this end's
    /// is out for ([`Self::answers_no_view_asked`]). The first let
    /// go is said in the log with its kind, and the rest are
    /// counted for the link's end.
    pub(in crate::link) fn lets_go_of_copies(&mut self, frame: &Frame) -> bool {
        let Some(side) = self.copies() else {
            return false;
        };
        let let_go =
            !copies::crosses(frame, side, copies::Way::Heard) || self.answers_no_view_asked(frame);
        if let_go {
            self.let_go.heard(&self.other, side, tally::kind(frame));
        }
        let_go
    }

    /// Whether `frame` is an answer the machine that keeps copies
    /// said that is not taken: one to an ask this end has none out
    /// for, which it never sent or has had answered, or one of
    /// another shape than a quest's open view is answered in
    /// ([`copies::answers_a_view`]). This end sends that machine
    /// no ask but for a quest's open view
    /// ([`Self::asks_nothing_of_copies`]), so an ask out is one.
    /// The asker of one answered in another shape is told so here,
    /// and waits no longer.
    fn answers_no_view_asked(&mut self, frame: &Frame) -> bool {
        let Frame::Started { ask, reply } = frame else {
            return false;
        };
        if !self.asks.contains_key(ask) {
            return true;
        }
        if copies::answers_a_view(reply) {
            return false;
        }
        self.carrying_back.answered(*ask);
        if let Some(answer) = self.asks.remove(ask) {
            // The asker may have given up; then nobody hears it.
            let _ = answer.send(Err(copies::no_view_answered(&self.other)));
        }
        true
    }

    /// Why the other end is not asked `asked`, where it is the
    /// machine that keeps copies. No ask crosses the link this
    /// node dialled it by, and none but for a quest's open view
    /// the link it dialled in by ([`copies`]), so one framed for
    /// it would be held back at the writer and its asker left to
    /// wait for an answer that can't come. The asker is answered
    /// here instead, in these words, which end as a refusal of a
    /// quest's ask written at this end does (the first of
    /// [`NO_QUEST_ASKED`]): by them this machine's node knows that
    /// machine was asked nothing, and counts it as not asked.
    pub(in crate::link) fn asks_nothing_of_copies(&self, asked: &Asked) -> Option<String> {
        let [asked_none, _] = NO_QUEST_ASKED;
        let open = matches!(asked, Asked::Hypha { document: Some(view), .. } if view == "open");
        match self.copies()? {
            copies::Side::Dialled => Some(format!(
                "{} is the machine that keeps copies of the quests this machine shares, and \
                 is asked nothing: its link carries each end's hello, what each says of its \
                 machine and what each says of a quest, and no more, {asked_none}",
                self.other
            )),
            copies::Side::DialledIn if open => None,
            copies::Side::DialledIn => Some(copies::asked_its_view_alone(&self.other, asked_none)),
        }
    }
}
