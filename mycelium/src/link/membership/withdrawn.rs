//! The look a link that stands takes for an end admitted no longer,
//! which `../membership.rs` keeps apart from itself for its length.

use std::time::Duration;

use super::Membership;

/// How often a link that stands looks whether its other end's machine
/// is admitted no longer.
const WITHDRAWN_LOOKED: Duration = Duration::from_secs(2);

/// Why the end `membership` admitted is admitted no longer, once it
/// isn't: looked at every [`WITHDRAWN_LOOKED`], by the link that
/// stands, which then leaves as any link that ends does.
pub(crate) async fn withdrawn(membership: &impl Membership) -> String {
    loop {
        tokio::time::sleep(WITHDRAWN_LOOKED).await;
        if let Some(why) = membership.withdrawn() {
            return why;
        }
    }
}
