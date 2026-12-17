//! The end of a session held here that the other machine asks: how
//! one is refused an end weighed as a worker, and the handing of it
//! to this machine's node.

use crate::hold;
use crate::link::{End, Refused, asked_said, starts};
use crate::store::Store;
use crate::wire::Response;

impl<S: Store> End<S> {
    /// How an end numbered `ask`, asked for `by`, is refused an end
    /// weighed as a worker is, if it is. The one end a sibling room
    /// may ask isn't: of a start, for the cell that asked it, of an end
    /// that takes its whole start ([`Self::starts_for_a_sibling`]).
    /// Nor is that end asked by a worker a provider lent, of the
    /// lane it sprouted here ([`Self::sprouts_as_its_worker`]). This
    /// machine's node ends either only where its book let that start
    /// go ahead as relayed from the asker ([`Self::end_start`]).
    pub(in crate::link) fn end_refused(&self, ask: u64, by: &hold::end::Asker) -> Option<Refused> {
        let a_starters = matches!(by, hold::end::Asker::Starter(_));
        if a_starters && (self.starts_for_a_sibling() || self.lent()) {
            return None;
        }
        Some(self.refused(ask, "ends nothing for"))
    }

    /// Ends the session held here as `held` for good, as the other end
    /// asks for `by`, away from the link's own work, since the session has
    /// a grace to save what it holds: only when the other end is proven
    /// to be its machine, as for a carry, and only for the person. What
    /// it sprouted ends with it, as where the person ends it at its own
    /// node ([`crate::node::end_with_its_sprouts`]).
    pub(in crate::link) fn end(&self, ask: u64, held: String, by: &hold::end::Asker) {
        match by {
            hold::end::Asker::Starter(cell) => return self.end_start(ask, held, cell, None),
            hold::end::Asker::Orphaned(orphaned) => {
                let cell = orphaned.starter.clone();
                return self.end_start(ask, held, &cell, Some(orphaned.clone()));
            }
            hold::end::Asker::Person | hold::end::Asker::Session(_) => {}
        }
        let answering = self.answering.clone();
        let folder = if self.proven {
            self.held
                .clone()
                .ok_or_else(|| format!("{} ends no held sessions over this link", self.here))
        } else {
            Err(format!(
                "{} ends a held session only when asked over a link its key proved, which \
                 this one isn't",
                self.here
            ))
        };
        // A session's end is proved only where both run, by that node's
        // record of orchestrations, so across a link only the person's is.
        let may = folder.and_then(|folder| match by {
            hold::end::Asker::Person => Ok(folder),
            hold::end::Asker::Orphaned(hold::end::Orphaned { ender: address, .. })
            | hold::end::Asker::Session(address)
            | hold::end::Asker::Starter(address) => Err(format!(
                "{} ends a held session over a link only for the person, not for {address}, \
                 whose orchestration is proved only where both run",
                self.here
            )),
        });
        let folder = match may {
            Ok(folder) => folder,
            Err(why) => {
                let (asked, outcome) =
                    (format!("end {held}"), format!(" for {by}, refused: {why}"));
                said!("{}", asked_said(&self.other, &self.here, &asked, &outcome));
                // The link outlives this call, so its loop is there to send it.
                let _ = answering.send((ask, Err(why)));
                return;
            }
        };
        let (asked, outcome) = (format!("end {held}"), format!(", for {by}"));
        said!("{}", asked_said(&self.other, &self.here, &asked, &outcome));
        let here = self.here.clone();
        tokio::spawn(async move {
            let id = held.clone();
            // Only the person's end comes this far, and is kept as theirs.
            let person = hold::end::Asker::Person;
            let ended = tokio::task::spawn_blocking(move || {
                crate::node::end_asked(&folder, &id, &person, false)
            })
            .await;
            let reply = match ended {
                Ok(Ok(ending)) => Ok(Response::Ended {
                    machine: here,
                    held,
                    ending,
                }),
                Ok(Err(error)) => Err(format!("{held} didn't end on {here}: {error}")),
                Err(error) => Err(format!("its end stopped: {error}")),
            };
            // A link that dropped meanwhile has nobody to answer.
            let _ = answering.send((ask, reply));
        });
    }

    /// Hands the end the other end asks of the session held here as
    /// `held`, for `cell`, whose start it is by the other end's book, to
    /// this machine's node, away from the link's own work: only when the
    /// other end is proven to be its machine, by the key its link came
    /// in by or as a sibling room is ([`Self::hears_a_proven_sibling`]),
    /// or is a worker a provider lent, whose sprout it hands its
    /// node as proven ([`Self::answer_sprouted`]), since the node ends
    /// it only where it booked that start as relayed from there.
    fn end_start(&self, ask: u64, held: String, cell: &str, orphaned: Option<hold::end::Orphaned>) {
        let proven = self.proven || self.hears_a_proven_sibling() || self.lent();
        let node = match (proven, self.node.clone()) {
            (true, Some(node)) => Ok(node),
            (true, None) => Err(format!(
                "{} ends no held sessions over this link",
                self.here
            )),
            (false, _) => Err(self.unproved_beside(format!(
                "{} ends a start for its starter only when asked over a link its key \
                 proved, which this one isn't",
                self.here
            ))),
        };
        let answering = self.answering.clone();
        let node = match node {
            Ok(node) => node,
            Err(why) => {
                said!(
                    "{} asked {} to end {held:?} for its starter {cell:?}, refused: {why}",
                    self.other,
                    self.here
                );
                // The link outlives this call, so its loop is there to send it.
                let _ = answering.send((ask, Err(why)));
                return;
            }
        };
        let (from, cell) = (self.other.clone(), cell.to_owned());
        tokio::spawn(async move {
            let reply = starts::end_start(node, from, held, (cell, orphaned)).await;
            // A link that dropped meanwhile has nobody to answer.
            let _ = answering.send((ask, reply));
        });
    }
}
