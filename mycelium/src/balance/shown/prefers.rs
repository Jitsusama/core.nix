//! The sentences `prefers not`: each taint a machine declares that
//! only prefers not, by a key other than the cordon's
//! ([`Load::prefers_not`]), said as a cordon is with the key named,
//! since placement keeps the same work off the machine for it.

use std::fmt::Write as _;

use super::{Load, named, why_kept};

/// A sentence for each taint each of `machines` prefers not by: the
/// key, the machine and why. The key and the why are bounded and
/// cleaned again, as a cordon's why is, since a row may be one
/// another build kept; a key is a machine's own word, so it is said
/// bare, in no marks it could close, and a why that draws nothing is
/// no reason, so none is said.
pub(super) fn said(machines: &[Load]) -> impl Iterator<Item = (&'static str, String)> {
    machines.iter().flat_map(|one| {
        let off = named(&one.machine);
        one.prefers_not.iter().map(move |taint| {
            let (key, why) = (why_kept(&taint.key), why_kept(&taint.why));
            let mut said = format!(
                "new work that doesn't tolerate {key} is kept off {off} while another machine \
                 fits as well"
            );
            if !why.is_empty() {
                let _ = write!(said, ", since {why}");
            }
            ("prefers not", said)
        })
    })
}
