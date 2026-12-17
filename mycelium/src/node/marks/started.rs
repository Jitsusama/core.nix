//! A start's mark: what the node keeps of each sprout it began on
//! this machine for an asker it saw was the person's own login, so
//! the session that start made can ask whether the first words it
//! was handed are such a start's.
//!
//! A start hands its session its first words in a variable, and any
//! process of the person's account starts a pi handed words that say
//! the person sprouted it. The mark is laid on what the node itself
//! saw: which login asked the sprout, which surface it proved, and
//! the words it handed on, by their sum. It is laid before the start
//! is asked, so a session quick to ask finds it, and taken back
//! where the start began nothing on this machine: a start a link
//! takes to another machine bears none.

use super::super::{FIRST_TEXT, Processes, asker};
use super::Marks;
use crate::sprout::Seed;
use crate::wire::marked::SteerMark;
use crate::wire::{Answer, By, Response, Sprout};

/// Why a sprout is refused that says its words were typed, where
/// the node can't see the person's own login ask it. It says no
/// more of what asks, so it stays one line whatever asks.
const UNSEEN: &str = "`typed_here` says the person typed a sprout's words where it was \
                      asked, which only the person's own login says, and the node can't see \
                      that login ask this one, so nothing was started: leave `typed_here` \
                      out";

/// Why a sprout of a link alone is refused that says its words were
/// typed.
const OF_A_LINK: &str = "`typed_here` says the person typed a sprout's words where it was \
                         asked, and this sprout is of a link alone, which is no words of \
                         theirs, so nothing was started: leave `typed_here` out";

/// Why an agent's sprout is refused that says its words were typed.
const AN_AGENTS: &str = "`typed_here` says the person typed a sprout's words where it was \
                         asked, which only the person's own login says, and an agent asks \
                         this one, so nothing was started: leave `typed_here` out";

/// Why `sprout` is refused before who asks is read, where it says
/// its words were typed and is of a link alone.
pub(in crate::node) fn of_a_link(sprout: &Sprout) -> Option<&'static str> {
    let a_link = || matches!(Seed::of(&sprout.words), Seed::Link(_));
    (sprout.typed_here && a_link()).then_some(OF_A_LINK)
}

/// What the node saw of who asks a sprout, with whether the sprout
/// says its words were typed where it was asked.
pub(in crate::node) struct Login {
    /// Whether the sprout says so.
    typed_here: bool,
    /// That the node sees the person's own login ask it, or why a
    /// sprout that says its words were typed is refused.
    seen: Result<(), &'static str>,
}

impl Login {
    /// Reads it of `sprout`: its asker judged `by` the person, and
    /// the process `client` at its connection told so by
    /// `processes`.
    pub(in crate::node) fn of(
        sprout: &Sprout,
        by: By,
        client: Option<i32>,
        processes: &Processes,
    ) -> Self {
        let seen = match by {
            By::Agent(_) => Err(AN_AGENTS),
            By::Person => asker::persons_own(client, processes, "").map_err(|_| UNSEEN),
        };
        Self {
            typed_here: sprout.typed_here,
            seen,
        }
    }

    /// What the sprout is refused with, where it says its words
    /// were typed and the node doesn't see the person's own login
    /// ask it.
    pub(in crate::node) fn refused(&self) -> Option<Answer> {
        let why = self.seen.err().filter(|_| self.typed_here)?;
        Some(Answer::Err(why.to_owned()))
    }
}

/// A mark laid for a start that is yet to be asked.
pub(in crate::node) struct Laid(u64);

impl Marks {
    /// Lays the mark of the start whose `command` hands its session
    /// its first words, for a sprout whose asker was seen as `login`
    /// says, bearing the `surface` the node proved asks it. None is
    /// laid for an asker not seen as the person's login, as a
    /// feeding's never is, which the node asks itself as an agent;
    /// nor of a command that hands no first words.
    pub(in crate::node) fn start_laid(
        &self,
        login: &Login,
        surface: Option<String>,
        command: &[String],
    ) -> Option<Laid> {
        login.seen.ok()?;
        let first = command
            .iter()
            .find_map(|word| word.strip_prefix(FIRST_TEXT))?;
        let mark = SteerMark {
            surface,
            at: jiff::Timestamp::now().as_millisecond(),
            typed: login.typed_here,
        };
        let sum = crate::steer::sum(first.as_bytes());
        Some(Laid(self.started(&sum, mark)))
    }

    /// Keeps `laid` where `reply` says its start began on `here`,
    /// this machine, and takes it back of any other: one refused,
    /// one that failed, and one a link took elsewhere, whose session
    /// asks another node.
    pub(in crate::node) fn start_asked(
        &self,
        laid: Option<Laid>,
        reply: &Result<Response, String>,
        here: &str,
    ) {
        let began = matches!(reply, Ok(Response::Started(started)) if started.machine == here);
        if let (Some(Laid(nth)), false) = (laid, began) {
            self.unstarted(nth);
        }
    }
}
