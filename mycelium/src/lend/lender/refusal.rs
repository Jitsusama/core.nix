//! A lender's refusal, as it is said to the borrower, and the words by
//! which a refusal of the asking machine itself is known from one of a
//! single request.

use crate::unlike::Kind as Unlike;

/// A refusal, as it is said to the borrower.
#[derive(Debug)]
pub(super) struct Refusal {
    pub(super) status: u16,
    pub(super) why: String,
    /// Whether another lender may lend what this one refused: a budget
    /// asked that this one wasn't handed, or an upstream this one can't
    /// reach. A lend handed here goes to the machine that handed it
    /// only then ([`super::answer_handed`]).
    pub(super) elsewhere: bool,
    /// The difference it is between a machine lent to and one made
    /// for the person, which holds its own keys, where it is one
    /// ([`crate::unlike`]): none of a fault of this machine's, nor of
    /// a request no upstream would take.
    pub(super) unlike: Option<Unlike>,
}

impl Refusal {
    /// The refusal, counted as the difference `kind` where it is said
    /// to its borrower.
    pub(super) fn unlike(self, kind: Unlike) -> Self {
        Self {
            unlike: Some(kind),
            ..self
        }
    }
}

pub(super) fn refused(status: u16, why: impl Into<String>) -> Refusal {
    Refusal {
        status,
        why: why.into(),
        elsewhere: false,
        unlike: None,
    }
}

/// A refusal another lender may lend past, as [`Refusal::elsewhere`] says.
pub(super) fn refused_elsewhere(status: u16, why: impl Into<String>) -> Refusal {
    Refusal {
        elsewhere: true,
        ..refused(status, why)
    }
}

/// A count's refusal, which another lender may lend past where the
/// counts themselves couldn't be kept.
pub(super) fn faulted(refusal: Refusal) -> Refusal {
    Refusal {
        elsewhere: refusal.status == 503,
        ..refusal
    }
}

/// How the words a machine cut off is refused with end, after its name.
pub(super) const CUT_OFF: &str = "is cut off from this machine's lend";

/// What every machine is refused with where the cuts can't be read.
pub(super) const CUTS_UNREAD: &str = "this machine's lend cuts can't be read, so it lends nothing";

/// How the words a machine no lend names is refused with begin, before
/// its name.
pub(super) const LENDS_NOTHING_TO: &str = "this machine lends nothing to ";

/// Why `machine` is lent and handed nothing by the lend that names it
/// whole, where no make booked its name: its link's word alone doesn't
/// say which machine asks. The lend's refusal and the hand's say it
/// alike, and it begins as the refusal of a machine no lend names
/// does, so a borrower on any build knows it for a refusal of its
/// machine ([`refuses_its_machine`]).
pub(super) fn name_only_said(machine: &str) -> String {
    format!(
        "{LENDS_NOTHING_TO}{machine} by the lend that names it whole, as its link only said \
         that name: no make of this machine's booked it for the way its link came by"
    )
}

/// How the words a machine more than one lend names whole, or whose
/// longest prefix more than one says ([`super::Written::names`]), is refused
/// with end.
pub(super) const LENT_BY_NONE: &str = ", so it is lent by none";

/// Whether a lender's refusal, by its `status` and its words `why`, is
/// one it makes of the machine that asked, whatever that asks: it cut
/// the machine off ([`super::Lender::cut_off_why`]), lends it nothing
/// ([`allowed`]), or the machine has had its day, the only 429 a
/// lender says itself. So a machine refused so tells that refusal from
/// one of a single request's shape, or a failure, and asks no other
/// machine to lend past it.
///
/// [`allowed`]: super::allowed::allowed
#[must_use]
pub fn refuses_its_machine(status: u16, why: &str) -> bool {
    match status {
        429 => true,
        403 => {
            why.ends_with(CUT_OFF)
                || why == CUTS_UNREAD
                || why.starts_with(LENDS_NOTHING_TO)
                || why.ends_with(LENT_BY_NONE)
        }
        _ => false,
    }
}
