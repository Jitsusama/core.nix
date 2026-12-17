//! A cell that may be fed, as the node holds it: where it runs, and
//! what its quest's record says of it and claims.

use super::{Item, Named};

/// A cell that may be fed: its address, its session, and what its quest
/// says of itself.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Claimant {
    /// The quest its session says it works on, which its README, read
    /// under that name, has to bear out.
    pub quest: String,
    /// Its address.
    pub address: String,
    /// Its session's id.
    pub session: String,
    /// Whether it runs on this machine, not ended or out of reach:
    /// only such a cell is fed what its quest claims.
    pub live: bool,
    /// Whether it runs on another machine of the realm, in reach. It
    /// is held for what its quest claims, and is fed none of it, since
    /// no link carries a receptor's word; at a desk it is asked as a
    /// cell here is, by the node's own question, which a link carries.
    pub afar: bool,
    /// The realm its quest's README says it is of.
    pub realm: Option<String>,
    /// The changes its quest claims, as `owner/name#N`.
    pub changes: Vec<String>,
    /// The calendar events its quest claims, by id.
    pub events: Vec<String>,
    /// The sessions its quest lists as active for one that runs on
    /// its machine, by id: by its README and by that machine's own
    /// file beside it.
    pub sessions: Vec<String>,
}

impl Claimant {
    /// Whether it is to be fed `item` in `realm`: a change only by a
    /// change it claims, and an event only by an event, so no claim of
    /// one kind can draw the other.
    pub(super) fn claims(&self, item: &Item, realm: &str) -> bool {
        self.live
            && self.realm.as_deref() == Some(realm)
            && self.sessions.contains(&self.session)
            && self.names(item)
    }

    /// Whether its quest's README names `item`: a change blind to the
    /// case of its letters, as its host holds an owner and a name, so
    /// a claim spelt in another case is still its cell's and never
    /// falls to a desk; an event letter for letter.
    fn names(&self, item: &Item) -> bool {
        let named = item.claim();
        match item.named() {
            Named::Change(..) => self
                .changes
                .iter()
                .any(|claim| claim.eq_ignore_ascii_case(&named)),
            Named::Event(_) => self.events.contains(&named),
        }
    }

    /// Whether its quest's README claims `item` in `realm`, wherever
    /// its cell runs: one on another machine, or unlisted, is fed
    /// nothing, and its quest's claim stands all the same.
    pub(super) fn quest_claims(&self, item: &Item, realm: &str) -> bool {
        self.realm.as_deref() == Some(realm) && self.names(item)
    }

    /// Whether it runs, on this machine or on another in reach: a
    /// desk's feeding goes to each such cell that sits at it.
    pub(super) const fn runs(&self) -> bool {
        self.live || self.afar
    }

    /// Whether it is a desk's cell for `quest` in `realm`, running
    /// or not: on that quest, and listed as active by its
    /// README, which says it is of this realm.
    pub(super) fn sits_at(&self, quest: &str, realm: &str) -> bool {
        self.quest == quest
            && self.realm.as_deref() == Some(realm)
            && self.sessions.contains(&self.session)
    }

    /// Whether it would be a cell of a desk for its own quest in
    /// `realm` ([`Claimant::sits_at`]): listed as active by that
    /// quest's README, which says it is of this realm.
    #[must_use]
    pub fn listed(&self, realm: &str) -> bool {
        self.sits_at(&self.quest, realm)
    }
}
