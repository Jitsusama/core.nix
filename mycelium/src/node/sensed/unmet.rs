//! What the sessions of this machine want and are refused, counted
//! for whoever asks what may be sensed here ([`crate::sense::unmet`]).
//!
//! The tray holds which sense of which session stands refused, and
//! whether its unit is shut to it; the session's presence holds what
//! the sense said. The two are read together as the ask is answered,
//! and nothing is kept of the reading: a sense its session says no
//! longer, or one since taken, is counted no more.
//!
//! A strictly fenced session's words are said to nobody, so each
//! session is read with the strictest fence its presence claims and it
//! was ever seen in, and one neither tells is read as strictly fenced.

use std::collections::BTreeMap;

use serde_json::Value;

use super::super::sensing::{Fence, fenced};
use super::record::Stands;
use super::{Shared, Tray};
use crate::declared::Kind;
use crate::sense::{KIND, Open, Refusal};
use crate::store::Store;

impl Tray {
    /// Each sense that stands refused, by the session its cell is kept
    /// by and the id its want goes by, with whether its unit is shut to
    /// that cell.
    fn refused(&self) -> BTreeMap<(String, String), bool> {
        let held = self.lock();
        (held.records.iter())
            .filter_map(|(sense, record)| match &record.stands {
                Stands::Refused(refused) => Some((sense.clone(), refused.shut)),
                Stands::Taken(_) => None,
            })
            .collect()
    }
}

impl<S: Store + Clone + Send + Sync + 'static> Shared<S> {
    /// What the sessions standing on this machine want and are refused
    /// as things stand, under the table `open`, each sense read once
    /// from its session's presence; none where nothing is counted.
    pub(super) fn unmet(&self, open: &Open) -> Option<Value> {
        let mut refused = self.sensing.tray.refused();
        if refused.is_empty() {
            return None;
        }
        let standing = self.standing();
        let mut said = Vec::new();
        for presence in &standing {
            let session = presence.session.as_str();
            let seen = self.fences.strictest(session).ok();
            let strict = !matches!(
                fenced(&presence.body, None, seen),
                Fence::Unshown(kind) if kind < Kind::Strict
            );
            let wants = presence.body["wanting"].as_array();
            for want in wants.into_iter().flatten() {
                let read = (want["kind"].as_str() == Some(KIND))
                    .then(|| want["id"].as_str().zip(want["said"].as_str()))
                    .flatten();
                let Some((id, sense)) = read else { continue };
                if let Some(shut) = refused.remove(&(session.to_owned(), id.to_owned())) {
                    said.push(Refusal {
                        session,
                        said: sense,
                        shut,
                        strict,
                    });
                }
            }
        }
        crate::sense::unmet(said, open)
    }
}
