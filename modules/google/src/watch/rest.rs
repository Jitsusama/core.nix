//! The rest of the unread inbox, which the watch holds only while a
//! cell senses one sort of the mail (../rest.rs): asked for with each
//! look while it is wanted, and let go once nothing says it is.

use jiff::Zoned;

use super::{Looked, Watch, asked};
use crate::api::Refused;
use crate::rest;
use crate::state::{Standing, State};

impl Watch {
    /// Takes it that the rest is wanted at `now`, as what senses the
    /// mail says each round a cell wants a part. Gmail is asked with
    /// the next look and not here, so the ask is answered at once.
    pub fn want_rest(&mut self, now: &Zoned) -> &State {
        self.rest_wanted = Some(now.timestamp().as_millisecond());
        &self.state
    }

    /// Asks Gmail for the rest while it is wanted, each piece once, as
    /// the mail that wants Joel is asked; no longer wanted, it is let
    /// go and Gmail not asked. Gmail failing alone keeps what was held.
    pub(super) fn look_for_rest(&mut self, now: &Zoned) {
        let at = now.timestamp().as_millisecond();
        if !self
            .rest_wanted
            .is_some_and(|wanted| rest::wanted(wanted, at))
        {
            self.rest_wanted = None;
            self.state.rest = None;
            return;
        }
        let was = self.state.rest.take();
        let held = was.as_deref().unwrap_or_default();
        match self.asking(now, |google, token| {
            asked(google, token, &google.rest(token)?, held)
        }) {
            Ok(found) => self.state.rest = Some(found),
            Err(Looked::Refused(Refused::Unreachable(why))) => {
                eprintln!("<4>{why}");
                self.state.rest = was;
            }
            Err(looked) => self.fell(looked, Standing::Unreachable),
        }
    }
}
