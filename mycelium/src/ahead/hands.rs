//! The hands of a pass: the five steps taken in their order over a
//! [`Road`], once, and once more whole where only a whole pass can
//! stand next.

use super::{Asked, Named, Outcome, Packed, Road, refusals};
use crate::wire::BulkPart;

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
    // Whether the pass is new to the landing, so bound to it, and
    // whether the harness has yet to keep it as landed.
    let (pass, parts, no_scratch, (bound, unkept)) = match packed {
        Packed::Not(why) => return Taken::Ended(Outcome::Not(why)),
        // The harness's word that a pass stands is of what it kept,
        // and a landing takes away a pass no lay named for long: so
        // the landing is asked all the same, and only its answer
        // says the pass stands. No part crosses, and its file is
        // bound again only where it names the trees anew.
        Packed::Stands { pass, renamed } => (pass, 0, false, (renamed, false)),
        Packed::Pass {
            pass,
            parts,
            no_scratch,
        } => (pass, parts, no_scratch, (true, true)),
    };
    if bound && let Err(why) = road.bind(of) {
        return Taken::Ended(Outcome::Failed(why));
    }
    if parts > 0
        && !no_scratch
        && let Err(why) = sent(road, of, pass)
    {
        return Taken::Ended(Outcome::Failed(why));
    }
    let laid = match road.lay(of) {
        Ok(laid) => laid,
        Err(why) => return Taken::Ended(Outcome::Failed(why)),
    };
    if no_scratch {
        // It holds nothing of the scratch, so none of it stands
        // there, whatever the landing laid of its trees.
        return Taken::Ended(Outcome::Not(refusals::NO_SCRATCH.to_owned()));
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
    if laid.no_scratch {
        // The landing's word of what it laid stands over the
        // harness's of what it packed.
        return Taken::Ended(Outcome::Not(refusals::NO_SCRATCH.to_owned()));
    }
    if unkept && let Err(said) = road.keep(of, pass) {
        let why = refusals::unkept(road.here(), of, pass, &said);
        return Taken::Ended(Outcome::Failed(why));
    }
    Taken::Ended(Outcome::Stands(pass))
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
            // The ahead file that names the parts crosses after its
            // bind is answered: a landing that doesn't hold it yet
            // is sent the pass again, for as long as still parts
            // are waited on.
            if !refusals::uncrossed(&refused) || !road.wait(false) {
                return Err(refused);
            }
            fares = road.send(of, pass)?;
            before = None;
            continue;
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
