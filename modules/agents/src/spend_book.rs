//! Spend-watch's books as a sum over cells reads them
//! (`spend_spans.rs`): the collection, the cells it is trusted to have
//! left out for having spent nothing, why it is trusted of none where
//! it is, and whom it names each cell by, its own quest or pi's id for
//! its session (`cell_spend.rs`'s `Who`). A cell's own page reads the
//! same rules there, so a sum and the pages of the cells under it never
//! say different things of one cell.

use std::collections::{HashMap, HashSet};

use serde_json::Value;

use crate::cell_spend::{self, Untrusted, Who};
use crate::realm::Realm;

/// Spend-watch's books of spans, and the cells they are trusted to
/// have left out for having spent nothing.
pub struct Book<'a> {
    /// The collection, none while the screen is shared.
    pub(crate) spend: Option<&'a Value>,
    /// Those cells, by pi's id for each.
    quiet: HashSet<&'a str>,
    /// Why it is trusted of none, where it is of none: the cause of a
    /// cell it leaves out being unread on its watch's own machine.
    pub(crate) untrusted: Option<Untrusted>,
    /// The machine its watch runs on, where the node names one: a cell
    /// it leaves out elsewhere is unread whatever the book earns.
    pub(crate) here: Option<&'a str>,
    /// The cells whose address an earlier id held, by pi's id for each,
    /// with when that id began, and the moment its spans are weighed
    /// against.
    resumed: HashMap<&'a str, i64>,
    now_ms: i64,
    /// The cells on their own quest, by pi's id for each, with that
    /// quest: the book by quest names each by it.
    own: HashMap<&'a str, &'a str>,
}

impl<'a> Book<'a> {
    /// The book in `spend` with no cell trusted to have spent nothing,
    /// and no cause said of that.
    #[must_use]
    pub fn bare(spend: Option<&'a Value>) -> Self {
        Self::trusting(spend, HashSet::new())
    }

    /// The book in `spend` trusted to have left `quiet` out for having
    /// spent nothing.
    #[must_use]
    pub fn trusting(spend: Option<&'a Value>, quiet: HashSet<&'a str>) -> Self {
        Self {
            spend,
            quiet,
            untrusted: None,
            here: None,
            resumed: HashMap::new(),
            now_ms: 0,
            own: HashMap::new(),
        }
    }

    /// The book in `spend` for `realm`, trusted of the cells a cell's
    /// own page takes as having spent nothing (`cell_spend.rs`'s
    /// `quiet`), which is of none where the collection earns no trust.
    #[must_use]
    pub fn of(realm: &Realm<'a>, spend: Option<&'a Value>) -> Self {
        let here = realm.inputs.measured.here();
        Self {
            untrusted: cell_spend::untrusted(realm),
            here: here.and_then(|machine| machine["name"].as_str()),
            resumed: cell_spend::resumed_in(realm),
            now_ms: realm.now_ms,
            own: cell_spend::own_in(realm),
            ..Self::trusting(spend, cell_spend::quiet(realm))
        }
    }
}

impl<'a> Book<'a> {
    /// Whom the books name the cell by whose session pi calls
    /// `session`.
    #[must_use]
    pub fn who<'b>(&'b self, session: &'b str) -> Who<'b> {
        Who {
            id: session,
            quest: self.own.get(session).copied(),
        }
    }

    /// What the books say that cell spent over `span`, in dollars, and
    /// whether that is an estimate: its own quest's figure where the
    /// book by quest names it, else its session's.
    #[must_use]
    pub fn figure(&self, session: &str, span: &str) -> Option<(f64, bool)> {
        let said = self.who(session).over(self.spend?, span);
        Some((
            said.get("dollars")?.as_f64()?,
            said.get("estimated")?.as_bool()?,
        ))
    }

    /// Whether the books say nothing of that cell over `span`, as its
    /// own page reads them (`cell_spend.rs`'s `unread`): the one state
    /// in which its own harness speaks for it.
    #[must_use]
    pub fn unread(&self, session: &str, span: &str) -> bool {
        let quiet = self.quiet.contains(session);
        cell_spend::unread(self.spend, self.who(session), quiet, span)
    }

    /// Whether that cell, which no book of `watch`'s names, is read as
    /// having spent nothing (`cell_spend.rs`'s `nothing`).
    #[must_use]
    pub fn nothing(&self, watch: &Value, session: &str) -> bool {
        cell_spend::nothing(watch, self.who(session), self.quiet.contains(session))
    }

    /// The quest that cell is read by, where it is by one
    /// (`cell_spend.rs`'s `Who::by_quest`). Sessions of one quest share
    /// its address and its figure, which a sum counts once.
    #[must_use]
    pub fn quest(&self, session: &str) -> Option<&'a str> {
        let by_quest = |watch| self.who(session).by_quest(watch);
        let own = self.own.get(session).copied();
        own.filter(|_| self.spend.is_some_and(by_quest))
    }

    /// Whether what the books say that cell spent over `span` is short
    /// of what its address did: it is read by its session's id, an
    /// earlier id held the address, and this one began inside the span.
    #[must_use]
    pub fn short(&self, session: &str, span: &str) -> bool {
        let began = self.resumed.get(session);
        let inside = began.is_some_and(|at| cell_spend::inside(*at, self.now_ms, span));
        inside && self.quest(session).is_none()
    }
}

#[cfg(test)]
impl<'a> Book<'a> {
    /// A book that names none of `cells` and is trusted to have left
    /// each out, `nothing` being a collection whose cut by session is
    /// empty: a case's page whose cells are all read and spent nothing.
    pub(crate) fn unspent(nothing: &'a Value, cells: &[crate::survey::Cell<'a>]) -> Self {
        Self::trusting(
            Some(nothing),
            cells.iter().map(|cell| cell.session).collect(),
        )
    }
}
