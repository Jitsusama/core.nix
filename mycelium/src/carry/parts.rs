//! The parts of a carried session's scratch, sent by the bulk road.
//!
//! A scratch past one archive is packed in parts its session's done
//! file names, and the share carries none of them: the carry asks
//! its machine's node to send them ([`asked`]), once the machine
//! carried to holds the done file that names them, since that
//! machine takes a part only under one. It waits for no part. The
//! node sends by itself, the session is started ahead of its parts,
//! and its harness lays them once all have come, so nothing of a
//! part fails a carry: what the node says of them once the sessions
//! run is said beside how many do ([`Sends::said`]), and what was
//! never sent is said in the log as well, with where it stays.

use std::fmt::Write as _;

use super::refusal::one_line;
use super::{Arrived, Done, Hands, plural};
use crate::wire::BulkPart;

/// The sends a carry asked of its machine's node.
#[derive(Default)]
pub(super) struct Sends<'a> {
    /// Each session whose send the node took.
    taken: Vec<&'a Arrived>,
    /// What is said of each session whose parts no send goes for.
    unsent: Vec<String>,
}

/// Asks the node of `here` to send `to` the scratch parts of each of
/// `arrived`, the sessions the carry started there, whose done file
/// names any ([`Hands::parts_named`]): once `to` says it holds each
/// such done file, waited for on the carry's own wait, which begins
/// afresh once it was drawn on. Nothing is asked where none names a
/// part. A session whose done file `to` never said it holds has no
/// send asked, since its parts would be refused, and one whose send
/// the node takes none of has none: each is said in the log, with
/// where its parts stay, and kept to be said with the answer.
pub(super) fn asked<'a>(
    hands: &mut impl Hands,
    (quest, here, to): (&str, &str, &str),
    arrived: &'a [Arrived],
) -> Sends<'a> {
    let mut sends = Sends::default();
    let named: Vec<&Arrived> = (arrived.iter())
        .filter(|one| hands.parts_named(&one.session) > 0)
        .collect();
    if named.is_empty() {
        return sends;
    }
    let done: Vec<Done> = (named.iter())
        .map(|one| Done {
            session: one.session.clone(),
            started_before: None,
        })
        .collect();
    let mut waited = false;
    let owed = loop {
        // A look that can't tell what is held finds each owed.
        let each = || done.iter().map(|one| one.session.clone()).collect();
        let owed = hands.done_owed(quest, to, &done).unwrap_or_else(|_| each());
        if owed.is_empty() || !hands.wait() {
            break owed;
        }
        waited = true;
    };
    if waited {
        hands.wait_afresh();
    }
    for one in named {
        let unsent = if owed.contains(&one.session) {
            Some(format!(
                "{to} never said it holds the done file that names them"
            ))
        } else {
            let sent = hands.bulk_send(quest, &one.session, to);
            sent.err().map(|why| one_line(&why))
        };
        let Some(why) = unsent else {
            sends.taken.push(one);
            continue;
        };
        let unsent = format!(
            "the parts of {}'s scratch weren't sent to {to} and stay on {here}: {why}",
            one.address
        );
        hands.note(&unsent);
        sends.unsent.push(unsent);
    }
    sends
}

impl Sends<'_> {
    /// What the answer says after how many sessions run on `to`, each
    /// clause led by `; `: of each send taken, how its parts fare at
    /// one look now ([`Hands::bulk_fared`]), and of each session
    /// whose parts weren't sent, that. Nothing where no session's
    /// done file names a part. A part the look finds refused is said
    /// in the log as well, since nothing sends it again.
    pub(super) fn said(
        self,
        hands: &mut impl Hands,
        (quest, here, to): (&str, &str, &str),
    ) -> String {
        let mut said = String::new();
        for one in self.taken {
            let (fared, stays) = match hands.bulk_fared(quest, &one.session, to) {
                Ok(parts) => fared_said(&parts, &one.address, here, to),
                Err(why) => (
                    format!(
                        "how the parts of {}'s scratch fare can't be told: {}",
                        one.address,
                        one_line(&why)
                    ),
                    true,
                ),
            };
            if stays {
                hands.note(&fared);
            }
            let _ = write!(said, "; {fared}");
        }
        for unsent in self.unsent {
            let _ = write!(said, "; {unsent}");
        }
        said
    }
}

/// What is said of `parts`, the parts of the scratch of the session
/// that goes by `address`, as a look found them faring on their way
/// from `here` to `to`, and whether any stays on `here` for good:
/// that each landed; or how many did, with the words the first one
/// refused was refused in, which ends its send; or how many did,
/// and that the node goes on sending.
fn fared_said(parts: &[BulkPart], address: &str, here: &str, to: &str) -> (String, bool) {
    let all = plural(parts.len(), "part");
    let landed = parts.iter().filter(|part| part.landed.is_some()).count();
    if landed == parts.len() {
        return (
            format!("the {all} of {address}'s scratch landed on {to}"),
            false,
        );
    }
    let some = format!("{landed} of the {all} of {address}'s scratch landed on {to}");
    match parts.iter().find_map(|part| part.refused.as_deref()) {
        Some(why) => (
            format!("{some}, and the rest stays on {here}: {}", one_line(why)),
            true,
        ),
        None => (
            format!("{some}, and {here}'s node goes on sending the rest"),
            false,
        ),
    }
}
