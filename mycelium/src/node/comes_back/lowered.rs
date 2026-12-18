//! The lines kept of a session whose fence its node lowers.
//!
//! A line says the strictest fence its session said, was seen in or
//! was started in, and a boot's return or a regrow begins the
//! session in that fence again. So a lowering of what was seen
//! ([`super::super::fences::lowered`]) lowers each line of that
//! session too, one that stands and one laid aside
//! ([`super::past`]), or the session would come back fenced by a
//! line written before it. Only a line this node's account alone
//! could have written is read or lowered, as any line is believed.

use std::io;

use super::{Kept, Line, Shared, past};
use crate::declared::Kind;
use crate::store::Store;

impl Kept {
    /// Each line kept of `session` that is this node's account's
    /// alone to write, with the kind of file it is kept as: those
    /// that stand, then those laid aside.
    fn of_session(&self, session: &str) -> io::Result<Vec<(Line, &'static str)>> {
        let its = |line: &Line| line.session == session;
        let standing = self.lines()?.into_iter().filter(its);
        let standing = standing.filter(|line| self.own(&line.id));
        let (asides, _) = self.laid_as(past::KIND)?;
        let asides = asides.into_iter().filter(its);
        let asides = asides.filter(|line| self.aside_own(&line.id));
        Ok(standing
            .map(|line| (line, "json"))
            .chain(asides.map(|line| (line, past::KIND)))
            .collect())
    }
}

impl<S: Store> Shared<S> {
    /// The strictest fence the lines kept of `session` say it ran
    /// in, none where no line of it is kept or each says none. A
    /// line that says no fence at all tells nothing here: it is
    /// begun again as strict, and no lowering changes it.
    ///
    /// # Errors
    ///
    /// As [`Kept::lines`].
    pub(in crate::node) fn lines_fence(&self, session: &str) -> io::Result<Kind> {
        let lines = self.kept_holds().of_session(session)?;
        let ran = lines.iter().filter_map(|(line, _)| line.ran);
        Ok(ran.max().unwrap_or(Kind::None))
    }

    /// Lowers each line kept of `session` that says the agent fence
    /// to none, written as a line is.
    ///
    /// # Errors
    ///
    /// As [`Kept::lines`] and [`Kept::keep`]: the lines before the
    /// one that failed are lowered, and the rest say a fence still.
    pub(in crate::node) fn lines_lowered(&self, session: &str) -> io::Result<()> {
        // One keeps lines at a time, a look, a judgement or this.
        let _keeping = self.kept_sessions.keeping();
        let lines = self.kept_holds();
        for (line, kind) in lines.of_session(session)? {
            if line.ran == Some(Kind::Fence) {
                let lowered = Line {
                    ran: Some(Kind::None),
                    ..line
                };
                lines.keep_as(&lowered, kind)?;
            }
        }
        Ok(())
    }
}
