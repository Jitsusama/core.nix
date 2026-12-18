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
//!    that stands, or that none is due;
//! 2. the node binds the pass to the landing ([`Road::bind`]), which
//!    has the landing hold the hypha, and the landing comes to hold
//!    the file that names the pass ([`Road::held`]), since it takes
//!    a part and lays a pass only under one;
//! 3. the node sends the pass's parts and is asked how each fares
//!    until every one lies there or one is refused ([`Road::send`],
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

pub mod refusals;
mod said;
#[cfg(test)]
mod tests;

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
}

/// A part of a pass as the session's ahead file names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Named {
    /// The part's file, a bare name.
    pub file: String,
    /// How many bytes it holds.
    pub bytes: u64,
    /// Their SHA-256, in lower-case hex.
    pub sha256: String,
}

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
    /// landing, which has the landing hold the hypha.
    ///
    /// # Errors
    ///
    /// The node's refusal, in its words.
    fn bind(&mut self, of: &Asked) -> Result<(), String>;

    /// Whether the landing says it holds the session's ahead file
    /// as it stands here now.
    ///
    /// # Errors
    ///
    /// Where what the landing holds can't be told, why.
    fn held(&mut self, of: &Asked) -> Result<bool, String>;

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

    /// Waits before the next look at what a pass waits for, the
    /// landing to hold its file or its parts to lie there, told
    /// whether the last look found it further on than the one
    /// before. Not so once it has stood still for as long as a pass
    /// waits, or whoever asked the pass has stopped.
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

/// How one taking of a pass ended.
enum Taken {
    /// It ended, as this says.
    Ended(Outcome),
    /// Only a pass that holds the scratch whole can stand next, as
    /// this says in the words that failed the pass.
    WholeNext(String),
}

/// Takes one pass of `of`'s scratch to its end over `road`, and once
/// more, holding the scratch whole, where the harness or the landing
/// says only such a pass can stand next.
pub fn pass(road: &mut impl Road, of: &Asked) -> Outcome {
    match taken(road, of, false) {
        Taken::Ended(outcome) => outcome,
        Taken::WholeNext(_) => match taken(road, of, true) {
            Taken::Ended(outcome) => outcome,
            Taken::WholeNext(why) => Outcome::Failed(why),
        },
    }
}

/// Takes one pass to its end, one that holds the scratch whole where
/// `whole`.
fn taken(road: &mut impl Road, of: &Asked, whole: bool) -> Taken {
    let packed = match road.pack(of, whole) {
        Ok(packed) => packed,
        Err(unpacked) => {
            let why = refusals::unpacked(road.here(), of, &unpacked.why);
            return if unpacked.whole_next {
                Taken::WholeNext(why)
            } else {
                Taken::Ended(Outcome::Failed(why))
            };
        }
    };
    // Whether the harness has yet to keep the pass as landed: one it
    // says stands is kept so already.
    let (pass, parts, bare, unkept) = match packed {
        Packed::Not(why) => return Taken::Ended(Outcome::Not(why)),
        Packed::Stands {
            pass,
            renamed: false,
        } => return Taken::Ended(Outcome::Stands(pass)),
        // Its file names the trees anew, so the landing reads it
        // again, and no part crosses for it.
        Packed::Stands {
            pass,
            renamed: true,
        } => (pass, 0, false, false),
        Packed::Pass { pass, parts, bare } => (pass, parts, bare, true),
    };
    if let Err(why) = bound(road, of, pass) {
        return Taken::Ended(Outcome::Failed(why));
    }
    if parts > 0
        && !bare
        && let Err(why) = sent(road, of, pass)
    {
        return Taken::Ended(Outcome::Failed(why));
    }
    let laid = match road.lay(of) {
        Ok(laid) => laid,
        Err(why) => return Taken::Ended(Outcome::Failed(why)),
    };
    if bare {
        // It holds nothing of the scratch, so none of it stands
        // there, whatever the landing laid of its trees.
        return Taken::Ended(Outcome::Not(refusals::BARE.to_owned()));
    }
    match laid.pass {
        Some(stands) if stands == pass => {}
        Some(stands) => {
            let why = refusals::another_laid(road.here(), of, (pass, stands));
            return Taken::Ended(Outcome::Failed(why));
        }
        None => {
            let said = laid.why.as_deref().unwrap_or("it says nothing of why");
            let why = refusals::unlaid(of, pass, said);
            return if laid.whole_next {
                Taken::WholeNext(why)
            } else {
                Taken::Ended(Outcome::Failed(why))
            };
        }
    }
    if unkept && let Err(said) = road.keep(of, pass) {
        let why = refusals::unkept(road.here(), of, pass, &said);
        return Taken::Ended(Outcome::Failed(why));
    }
    Taken::Ended(Outcome::Stands(pass))
}

/// Has the node bind pass `pass` to the landing and waits for the
/// landing to say it holds the file that names it, since it takes
/// no part and lays no pass before.
///
/// # Errors
///
/// The node's refusal of the bind, in its words; why what the
/// landing holds can't be told; and, in these hands' own, a landing
/// that never came to hold the file for as long as a pass waits.
fn bound(road: &mut impl Road, of: &Asked, pass: u64) -> Result<(), String> {
    road.bind(of)?;
    let mut first = true;
    while !road.held(of)? {
        if !road.wait(first) {
            return Err(refusals::never_held(road.here(), of, pass));
        }
        first = false;
    }
    Ok(())
}

/// Whether each of `fares`, the parts a look found, lies at the
/// landing as `named`, what the ahead file names, says it: part for
/// part the same file and bytes, landed with the same sum.
fn landed_as_named(fares: &[BulkPart], named: &[Named]) -> bool {
    fares.len() == named.len()
        && fares.iter().zip(named).all(|(fared, named)| {
            fared.file == named.file
                && fared.bytes == named.bytes
                && fared.landed.as_deref() == Some(named.sha256.as_str())
        })
}

/// Asks the node to send the parts of pass `pass` and looks at how
/// they fare until each lies at the landing as the session's ahead
/// file, read once they do, names it. A count of parts landed says
/// nothing: a node answers of a pass's number, and a pass numbered
/// again is another's parts.
///
/// # Errors
///
/// The node's refusal of the send or of a look, in its words; the
/// words a part was given up in; where no ahead file stands at the
/// pass by then; and, in these hands' own, parts that lie there
/// other than as the file names them, and parts that stood still
/// for as long as a pass waits on them.
fn sent(road: &mut impl Road, of: &Asked, pass: u64) -> Result<(), String> {
    let mut fares = road.send(of, pass)?;
    // How many bytes the look before found sent: none before the
    // first, which a send just taken counts as further on.
    let mut before = None;
    loop {
        if let Some(refused) = fares.iter().find_map(|part| part.refused.clone()) {
            return Err(refused);
        }
        if fares.iter().all(|part| part.landed.is_some()) {
            let named = road.named(of, pass)?;
            return if landed_as_named(&fares, &named) {
                Ok(())
            } else {
                Err(refusals::another_pass(road.here(), of, pass))
            };
        }
        let now: u64 = fares.iter().map(|part| part.sent).sum();
        let moved = before.is_none_or(|before| now > before);
        before = Some(before.map_or(now, |before: u64| before.max(now)));
        if !road.wait(moved) {
            return Err(refusals::stood_still(road.here(), of, pass));
        }
        fares = road.fared(of, pass)?;
    }
}
