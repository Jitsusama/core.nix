//! What one carry goes by among its machine's carries.

/// A name no other carry on this machine goes by, for what one
/// makes to be told from another's: this process, the moment, and
/// how many it has named.
pub(super) fn carrys_name() -> String {
    use std::sync::atomic::{AtomicU64, Ordering};
    static NAMED: AtomicU64 = AtomicU64::new(0);
    format!(
        "{}-{}-{}",
        std::process::id(),
        jiff::Timestamp::now().as_nanosecond(),
        NAMED.fetch_add(1, Ordering::Relaxed)
    )
}
