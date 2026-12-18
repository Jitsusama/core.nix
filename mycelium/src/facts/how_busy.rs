//! How busy this machine's processors are as it is measured: the
//! count its use is made from, kept between measures, and which
//! machine measured says it at all.

use super::{Sources, here};
use crate::busy;

/// The count processor use is measured from, kept between measures.
static SAMPLER: std::sync::Mutex<Option<busy::Sampler>> = std::sync::Mutex::new(None);

/// How busy this machine's processors were over the last stretch, where
/// its system counts it.
pub(super) fn busy_now() -> Option<f64> {
    let ticks = here::ticks()?;
    // A measure that panicked holding the count left it whole, since a
    // take writes it at once, so its count is still good to read on.
    let mut sampler = SAMPLER
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    sampler
        .get_or_insert_with(busy::Sampler::default)
        .take(std::time::Instant::now(), ticks)
}

/// How busy the machine measured from `sources` is, as `count` says, where
/// they say it is counted.
pub(super) fn busy_of(sources: &Sources, count: impl FnOnce() -> Option<f64>) -> Option<f64> {
    if sources.busy { count() } else { None }
}
