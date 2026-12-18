//! A session's scratch sent ahead of its carry, a pass at a time: the
//! hands that take one pass from the machine a session runs on to the
//! machine it will land on, and say which pass stands whole there.
//!
//! A carry packs its session's scratch as the session leaves and lays
//! it where the session lands, and a scratch of gigabytes costs that
//! move a minute. So the scratch goes ahead, while its session still
//! runs: its harness packs what changed since the pass before
//! (`pi-carry ahead`), the node sends that pass's parts by the bulk
//! road and the landing lays them, and the carry, once ordered, brings
//! only what changed since the pass that stands whole there. The
//! harness packs and lays, the node binds, sends and asks the lay, and
//! nothing but these hands runs the five steps of a pass in their
//! order:
//!
//! 1. the harness packs a pass ([`Road::pack`]), or says the pass
//!    that stands, which goes straight to step 4 and is never
//!    taken as standing on the harness's word alone, or that none
//!    is due;
//! 2. the node binds the pass to the landing ([`Road::bind`]), which
//!    answers once the landing holds the hypha and the file that
//!    names the pass is bound to it, since it takes a part only
//!    under that file, which crosses to it after the bind;
//! 3. the node sends the pass's parts, again for as long as the
//!    landing says it holds no such file yet, and is asked how each
//!    fares until every one lies there or one is refused
//!    ([`Road::send`],
//!    [`Road::fared`]), a pass of no part aside, and each is held to
//!    what the file names of it as it then stands ([`Road::named`]);
//! 4. the landing lays the pass ([`Road::lay`]);
//! 5. the harness is told the pass stands whole there
//!    ([`Road::keep`]), so the next pass builds on it.
//!
//! A pass ends one of three ways ([`Outcome`]): a pass stands whole
//! at the landing, by its number, which whoever orders the carry
//! lays in its order; none stands and none is due, so the carry
//! brings the scratch whole, as it always has; or a pass was due and
//! didn't come to stand, which says why and fails no carry either.
//! Where the harness or the landing says only a pass that holds the
//! scratch whole can stand next, the pass is taken once more, whole,
//! and once only.
//!
//! The hands ask through a [`Road`], so the steps are proved with no
//! node, no harness and no clock: a node's own road runs the harness
//! in its session's fence and asks itself the rest.

mod hands;
pub mod printed;
pub mod quiet;
pub mod refusals;
mod said;
#[cfg(test)]
mod tests;

pub use hands::pass;
pub use said::{Packed, Unpacked, kept, packed};

use crate::wire::BulkPart;

/// Whose scratch a pass is of, and where it goes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Asked {
    /// The hypha whose scratch it is, by its id.
    pub quest: String,
    /// The session that works in it, by its id.
    pub session: String,
    /// The machine the session will land on, by name.
    pub to: String,
}

/// What came of a pass.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    /// The pass of this number stands whole at the landing.
    Stands(u64),
    /// None stands there and none is due, and why: the carry brings
    /// the scratch whole.
    Not(String),
    /// One was due and didn't come to stand whole, and why, in words
    /// that name a machine first and end on a way.
    Failed(String),
}

/// What the landing says came of a pass asked laid.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Laid {
    /// The pass that stands laid there, whole; none where none was
    /// laid.
    pub pass: Option<u64>,
    /// Whether only a pass that holds the scratch whole can be laid
    /// next.
    pub whole_next: bool,
    /// Why none was laid, in the landing's words.
    pub why: Option<String>,
    /// Whether the pass laid holds nothing of the scratch: its
    /// session's trees alone.
    pub no_scratch: bool,
}

/// A part of a pass as the session's ahead file names it: its
/// file, how many bytes it holds and their SHA-256, as the bulk
/// road reads a file that names parts.
pub use crate::bulk::done::Named;

/// What the hands of a pass ask, each of the machine the session
/// runs on unless it says otherwise.
pub trait Road {
    /// The machine the session runs on, as its refusals name it.
    fn here(&self) -> &str;

    /// Has the session's harness pack a pass for the landing, one
    /// that holds the scratch whole where `whole`, and says what it
    /// answered.
    ///
    /// # Errors
    ///
    /// Where no pass was packed though one was due, why, and whether
    /// only a whole one can be.
    fn pack(&mut self, of: &Asked, whole: bool) -> Result<Packed, Unpacked>;

    /// Has the node bind the pass the ahead file stands at to the
    /// landing, answered once the landing holds the hypha and that
    /// file as it stands here now.
    ///
    /// # Errors
    ///
    /// The node's refusal, in its words.
    fn bind(&mut self, of: &Asked) -> Result<(), String>;

    /// The parts the session's ahead file names for pass `pass`, as
    /// it stands here now, in its order.
    ///
    /// # Errors
    ///
    /// Where no ahead file of the session stands at that pass.
    fn named(&mut self, of: &Asked, pass: u64) -> Result<Vec<Named>, String>;

    /// Asks the node to send the parts of pass `pass` to the landing,
    /// and says each part it read of the ahead file.
    ///
    /// # Errors
    ///
    /// The node's refusal, in its words.
    fn send(&mut self, of: &Asked, pass: u64) -> Result<Vec<BulkPart>, String>;

    /// How each part of that send fares now.
    ///
    /// # Errors
    ///
    /// The node's refusal, in its words.
    fn fared(&mut self, of: &Asked, pass: u64) -> Result<Vec<BulkPart>, String>;

    /// Waits before the next look at whether a pass's parts lie at
    /// the landing, told whether the last look found them further
    /// on than the one before. Not so once it has stood still for
    /// as long as a pass waits, or whoever asked the pass has
    /// stopped.
    fn wait(&mut self, moved: bool) -> bool;

    /// Has the node ask the landing to lay the pass whose parts lie
    /// there, and says what the landing answered.
    ///
    /// # Errors
    ///
    /// The node's refusal or the landing's, in its words.
    fn lay(&mut self, of: &Asked) -> Result<Laid, String>;

    /// Tells the session's harness that pass `pass` stands whole at
    /// the landing, so the next pass builds on it.
    ///
    /// # Errors
    ///
    /// Why the harness kept none.
    fn keep(&mut self, of: &Asked, pass: u64) -> Result<(), String>;
}
