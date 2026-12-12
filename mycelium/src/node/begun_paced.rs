//! The pace of a look's own starts.
//!
//! After a boot the node begins every session the boot before it
//! ended at one look ([`super::begins_again`]), one after another.
//! Until 11 December 2026 the next was asked the moment the holder
//! of the one before answered, which is before its pi has read a
//! byte of its log: a laptop that held twenty-six would have had
//! twenty-six pis starting inside a few seconds, bounded by memory
//! alone ([`super::begun_memory`]).
//!
//! So a look that began a session waits, before it asks for the
//! next, until that session says it is here, and no longer than
//! [`HERE_WITHIN`]. The event leads and the seconds only cap it: a
//! pi that never says a presence holds no other back for more than
//! those. Nothing is counted and no place in a queue is kept. The
//! wait falls after the holder's answer and after the line is
//! marked as asked, so it lengthens no start's own going, and a
//! node started again while a look waits finds each line begun so
//! far marked so.
//!
//! A look that waits lasts minutes where it lasted moments, and
//! the minute's keeping of the lines ([`super::comes_back`]) goes
//! on beside it. So each line is read again from its folder once
//! the wait before it is over, and asked only where it is still
//! kept there and still due.

use std::sync::PoisonError;
use std::time::Duration;

use super::Shared;
use super::comes_back::{Kept, Line};
use crate::carry::easing;
use crate::record::{Session, State};
use crate::store::Store;

/// The longest a look waits on a session it began to say it is
/// here before it asks for the next. On 11 December 2026 a pi a
/// room's node began after a boot said its first presence 24
/// seconds after its begin; eight has three such starting at once
/// at the most, and twenty-six asked for inside three and a half
/// minutes where none says it is here sooner. A test waits two.
pub(super) const HERE_WITHIN: Duration = Duration::from_secs(if cfg!(test) { 2 } else { 8 });

impl<S: Store> Shared<S> {
    /// Waits until `session`, which this look began, says it is
    /// here, a presence of it on this machine saying it runs, or
    /// [`HERE_WITHIN`] has passed. It is told as the sessions move
    /// and reads them then, so nothing is asked on a clock.
    async fn here_or_capped(&self, session: &str) {
        let mut moved = self.said.sessions.subscribe();
        let lives = |one: &Session| matches!(one.state, State::Busy | State::Idle);
        let own = |one: &&Session| one.machine == self.machine && easing::id(one) == session;
        let here = || {
            let sessions = self.lock().state.sessions();
            sessions.iter().filter(own).any(lives)
        };
        let said = async { while !here() && moved.changed().await.is_ok() {} };
        // Whichever came, the next is asked for.
        let _ = tokio::time::timeout(HERE_WITHIN, said).await;
    }

    /// `line` as this run of the node last asked it, where what it
    /// asked couldn't be written on the line and is remembered here
    /// in its place ([`super::begins_again::Pace`]).
    pub(super) fn as_asked(&self, line: Line) -> Line {
        let unkept = self.begun_again.unkept.lock();
        let unkept = unkept.unwrap_or_else(PoisonError::into_inner);
        let again = unkept.get(&line.id).cloned();
        drop(unkept);
        Line {
            again: again.or(line.again),
            ..line
        }
    }

    /// `line`, which this look is about to ask, as it may be asked:
    /// itself where the look began nothing just `before` it; else
    /// what its folder keeps of it once that session says it is
    /// here or the wait on it is over, where the line is still kept
    /// and `due` says it is still to be asked, as the look judged it
    /// when it began ([`super::begins_again`]).
    ///
    /// What it gives: a boot's look has no more pis starting at
    /// once than started inside [`HERE_WITHIN`], and a line that
    /// was taken away or asked while the look waited is asked by
    /// nothing stale.
    pub(super) async fn paced(
        &self,
        kept: &Kept,
        before: Option<&str>,
        line: Line,
        due: impl Fn(&Line) -> bool,
    ) -> Option<Line> {
        let Some(session) = before else {
            return Some(line);
        };
        self.here_or_capped(session).await;
        let lines = kept.lines().ok()?;
        let same = |one: &Line| one.id == line.id && one.boot == line.boot;
        let fresh = self.as_asked(lines.into_iter().find(same)?);
        due(&fresh).then_some(fresh)
    }
}
