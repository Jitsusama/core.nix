//! A start's mark: what the node keeps of each sprout it began on
//! this machine for an asker it saw was the person's own login, so
//! the session that start made can ask whether the first words it
//! was handed are such a start's.
//!
//! A start hands its session its first words in a variable, and any
//! process of the person's account starts a pi handed words that say
//! the person sprouted it. The mark is laid on what the node itself
//! saw: which login asked the sprout, which surface it proved, and
//! the words it handed on, by their sum. That those words were typed
//! is kept of less: a process of the account arranges what tells it
//! as the person's login, so a sprout says so from a session signed
//! in to at the machine's own screen and keys, or as the program
//! the node proves asks for the surface it names, by which a typed
//! steer is vouched, and is refused from anywhere else. That second
//! way holds against habit and mistake alone, not against a process
//! of the account that no fence holds. The mark is laid before the
//! start is asked, so a session quick to ask finds it, and taken back
//! where the start began nothing on this machine: a start a link
//! takes to another machine bears none. Until the start has begun
//! here the mark is in memory alone, so a node that stops meanwhile
//! keeps none of a start it can't say began.

use super::super::asker::surface::OfASprout;
use super::super::{FIRST_TEXT, Processes, asker};
use super::Marks;
use crate::sprout::Seed;
use crate::wire::marked::SteerMark;
use crate::wire::{Answer, By, Response, Sprout};

/// Why a sprout is refused that says its words were typed, where
/// the node can't see the person's own login ask it, or sees it ask
/// from no session signed in to at the machine itself and as no
/// program proved to ask for a surface. It says no more of what
/// asks, so it stays one line whatever asks.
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
    /// That the node sees the person's own login ask it, or why a
    /// sprout that says its words were typed is refused.
    seen: Result<(), &'static str>,
    /// Whether the sprout says its words were typed, or why it is
    /// refused for saying so.
    typed: Result<bool, &'static str>,
}

impl Login {
    /// Reads it of `sprout`: its asker judged `by` the person, and
    /// the process `client` at its connection told so by
    /// `processes`, which tell no asker so on a machine no person
    /// works on. That its words were typed is taken of a login seen
    /// so that asks from a session signed in to at the machine
    /// itself ([`asker::signed_in`]), or that the node proved the
    /// program this machine declares as asking for the `surface`
    /// the sprout names ([`OfASprout::by_the_declared`]), and of no
    /// other.
    pub(in crate::node) fn of(
        sprout: &Sprout,
        by: By,
        (client, processes): (Option<i32>, &Processes),
        surface: Option<&OfASprout>,
    ) -> Self {
        let seen = match by {
            By::Agent(_) => Err(AN_AGENTS),
            By::Person => asker::persons_own(client, processes, "").map_err(|_| UNSEEN),
        };
        let vouched = || {
            asker::signed_in(client, processes) || surface.is_some_and(OfASprout::by_the_declared)
        };
        let typed = match seen {
            _ if !sprout.typed_here => Ok(false),
            Ok(()) if vouched() => Ok(true),
            Ok(()) => Err(UNSEEN),
            Err(why) => Err(why),
        };
        Self { seen, typed }
    }

    /// What the sprout is refused with, where it says its words
    /// were typed and the node doesn't see the person's own login
    /// ask it in either such way.
    pub(in crate::node) fn refused(&self) -> Option<Answer> {
        Some(Answer::Err(self.typed.err()?.to_owned()))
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
            typed: login.typed == Ok(true),
        };
        let sum = crate::steer::sum(first.as_bytes());
        Some(Laid(self.started(&sum, mark)))
    }

    /// Keeps `laid` where `reply` says its start began on `here`,
    /// this machine, written to the node's file before the sprout
    /// is answered, and takes it back of any other: one refused,
    /// one that failed, and one a link took elsewhere, whose session
    /// asks another node.
    pub(in crate::node) async fn start_asked(
        &self,
        laid: Option<Laid>,
        reply: &Result<Response, String>,
        here: &str,
    ) {
        let began = matches!(reply, Ok(Response::Started(started)) if started.machine == here);
        match laid {
            Some(Laid(nth)) if began => self.began(nth).await,
            Some(Laid(nth)) => self.unstarted(nth),
            None => {}
        }
    }
}
