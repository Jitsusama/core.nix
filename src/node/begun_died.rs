//! A session begun again whose hold ended before it said it was
//! here.
//!
//! A start is answered as started the moment its holder holds
//! ([`crate::hold::start`]), so a look that begins a session again
//! ([`super::begins_again`]) keeps its line as begun whatever the
//! held program then does. On 11 December 2026 a room was booted
//! with three sessions held: each was begun again in a hold whose
//! program exited within a second, and each line read as asked for
//! the rest of that boot, with no hold, no session and no word.
//! Only a line that keeps a tree was ever looked at again
//! ([`Shared::tree_unentered`]).
//!
//! So the look that keeps the lines judges every line begun in this
//! boot whose session isn't here and that no hold here resumes
//! ([`Shared::begun_gone`]). Where the hold it was begun in kept
//! how it ended ([`crate::hold::outcome`]) and that is a failure,
//! and no presence of the session here was written since the
//! begin, its program never said it was here: the line is marked
//! as waiting with why, which names the program the hold was begun
//! as, and is asked again on the wait a refusal that may pass rides.
//! A hold that was ended as asked, or whose program ended well, is
//! its person's and is asked nothing. Where no end was kept, a line
//! with a tree is judged as before, and one with none the same way
//! [`UNSAID`] after the begin: each presence of it here written
//! before the begin says it never ran.
//!
//! Nothing stops the asking while the boot lasts but the session
//! coming here, its line being let go, or a start of it refused for
//! good: each mark doubles the wait to the most a refusal waits, so
//! a program that dies at every start costs one start each time
//! that wait is over.

use std::path::Path;
use std::sync::PoisonError;

use super::comes_back::{Kept, Line};
use super::{Shared, begins_again};
use crate::carry::easing;
use crate::hold;
use crate::hold::outcome::Outcome;
use crate::record::{Session, State};
use crate::store::Store;

/// How long after a begin a line with no tree and no end kept of
/// its hold is judged by its session's presence alone, as a line
/// with a tree is.
const UNSAID: jiff::SignedDuration = jiff::SignedDuration::from_mins(10);

/// The most a line keeps of the program a hold was begun as, in
/// characters.
const WORD_MOST: usize = 120;

/// The most the log says of the last line a hold showed, in
/// characters.
const LAST_MOST: usize = 200;

/// The end kept among `ended` of the hold `session` was begun again
/// in at `begun`: the newest of a hold that resumed it and ended no
/// longer before `begun` than the least a marked line waits to be
/// asked again, since a begin is that long after the end of the
/// hold before it. None where no such end was kept.
fn ended_since(ended: Vec<Outcome>, session: &str, begun: jiff::Timestamp) -> Option<Outcome> {
    let least = begun - jiff::SignedDuration::from_secs(begins_again::WAITS_FIRST);
    (ended.into_iter())
        .filter(|one| hold::turn::resumes(&one.command, session))
        .filter_map(|one| Some((one.at.parse::<jiff::Timestamp>().ok()?, one)))
        .filter(|(at, _)| *at > least)
        .max_by_key(|(at, _)| *at)
        .map(|(_, one)| one)
}

/// Whether `ended` is a hold that failed: not one ended as asked,
/// nor one whose program ended well.
fn failed(ended: &Outcome) -> bool {
    !ended.asked && ended.code != Some(0)
}

/// Why a line waits whose session was begun again in the hold that
/// `ended` so: the hold, the program it was begun as, cut to
/// [`WORD_MOST`], and how it ended. On a machine that declares
/// what starts a session the program is that word, so a machine
/// whose declared word can't run reads it here.
fn why_died(ended: &Outcome) -> String {
    let word = ended.command.first().map_or("", String::as_str);
    let word: String = word.chars().take(WORD_MOST).collect();
    format!(
        "its hold {}, begun as {}, {} before its session said it was here",
        ended.id.escape_debug(),
        word.escape_debug(),
        ended.how()
    )
}

/// Whether a presence written at each of `written` says its session
/// ran since `begun`: yes where one was written since; no where each
/// was written before, or none is here and `none` reads that as no;
/// and none where a time can't be read or nothing here tells.
fn ran_since(
    written: &[Option<jiff::Timestamp>],
    begun: Option<jiff::Timestamp>,
    none: bool,
) -> Option<bool> {
    let begun = begun?;
    if written.is_empty() {
        return none.then_some(false);
    }
    if written.iter().any(Option::is_none) {
        return None;
    }
    Some(written.iter().flatten().any(|written| *written >= begun))
}

impl<S: Store> Shared<S> {
    /// Judges `line`, a line of a boot before `boot`, at the look
    /// at `now` that keeps the lines, among `sessions`. Nothing
    /// where it wasn't begun again in `boot`, its session lives
    /// here, or a hold here resumes it. Else, where the hold it
    /// was begun in kept how it ended: one that failed, with no
    /// presence of the session here written since the begin, has
    /// the line marked as asked again ([`Self::asks_once_more`])
    /// and the log told the last line the hold showed; any other
    /// end is left as it is. Where no end was kept, a line with a
    /// tree is judged by [`Self::tree_unentered`], and one with
    /// none is marked [`UNSAID`] after its begin where each
    /// presence of it here was written before that.
    ///
    /// What it gives: a session begun again whose program died
    /// before it was here comes back at a later look, and says
    /// why meanwhile; one its person ended is begun by none.
    pub(super) fn begun_gone(
        &self,
        kept: &Kept,
        line: &Line,
        boot: &str,
        sessions: &[Session],
        now: jiff::Timestamp,
    ) {
        let begun = (line.again.as_ref())
            .filter(|again| again.boot == boot && again.why.is_none() && again.waits == 0);
        let Some(again) = begun else {
            return;
        };
        let own = |one: &&Session| one.machine == self.machine && easing::id(one) == line.session;
        let lives = |one: &Session| matches!(one.state, State::Busy | State::Idle);
        let paced = self.begun_again.unkept.lock();
        let paced = (paced.unwrap_or_else(PoisonError::into_inner)).contains_key(&line.id);
        let resumes = |held: &hold::Held| hold::turn::resumes(&held.command, &line.session);
        if paced
            || sessions.iter().filter(own).any(lives)
            || hold::held(&self.held).iter().any(resumes)
        {
            return;
        }
        let at = again.at.parse::<jiff::Timestamp>().ok();
        let written: Vec<_> = (sessions.iter().filter(own))
            .map(|one| one.at.parse::<jiff::Timestamp>().ok())
            .collect();
        let ended = at.and_then(|at| self.ended_in(&line.session, at));
        match ended {
            Some(ended) if failed(&ended) => {
                if ran_since(&written, at, true) == Some(false) {
                    self.asks_once_more(kept, line, why_died(&ended), (boot, now));
                    self.says_last(line, &ended);
                }
            }
            Some(_) => {}
            None if line.tree.is_some() && !line.treeless => {
                self.tree_unentered(kept, line, boot, sessions, now);
            }
            None => {
                let long = at.is_some_and(|at| now.duration_since(at) >= UNSAID);
                if long && ran_since(&written, at, false) == Some(false) {
                    let why = "ten minutes after it was begun again it isn't here, no hold \
                               here resumes it and its presence here was last written before \
                               that, so it never said it was here";
                    self.asks_once_more(kept, line, why.to_owned(), (boot, now));
                }
            }
        }
    }

    /// The end kept here of the hold `session` was begun again in at
    /// `begun` ([`ended_since`]).
    fn ended_in(&self, session: &str, begun: jiff::Timestamp) -> Option<Outcome> {
        ended_since(hold::outcome::kept(Path::new(&self.held)), session, begun)
    }

    /// Says on the log, once for a hold, the last line the hold
    /// that `ended` showed, cut to [`LAST_MOST`], where it showed
    /// one: what its program said of why it ended, which went to a
    /// window nobody had.
    fn says_last(&self, line: &Line, ended: &Outcome) {
        let Some(last) = ended.tail.last() else {
            return;
        };
        let last: String = last.chars().take(LAST_MOST).collect();
        let told = format!(
            "the hold {} that {} was begun again in showed last: {}",
            ended.id.escape_debug(),
            line.session.escape_debug(),
            last.escape_debug()
        );
        if self.unreadable.first(&told) {
            said!("{told}");
        }
    }
}
