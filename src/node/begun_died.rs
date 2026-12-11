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
        // A row the node made of the line itself is no presence's
        // word of when its session was last here.
        let own = |one: &&Session| {
            one.machine == self.machine
                && easing::id(one) == line.session
                && crate::carry::session_id(one).is_some()
        };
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

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    /// A time all of these are laid at or about.
    const AT: &str = "2026-12-11T03:00:00Z";

    /// The end a holder kept of the hold `id`, which ran `command`
    /// and ended at `at`, with `more` of how it went.
    fn end(id: &str, command: &[&str], at: &str, more: &serde_json::Value) -> Outcome {
        let mut kept = json!({"id": id, "command": command,
                              "since": "2026-12-11T02:00:00Z", "at": at});
        for (word, said) in more.as_object().into_iter().flatten() {
            kept[word] = said.clone();
        }
        serde_json::from_value(kept).expect("an end as a holder keeps it")
    }

    // The end read for a begin is the newest one a hold that resumed
    // the session kept, from a minute before the begin on. An end at
    // that minute or before is of the hold before it, another
    // session's is nobody's, and one whose time can't be read is
    // none.
    #[test]
    fn the_end_of_a_begin_is_the_newest_its_session_kept_since_a_minute_before_it() {
        let begun: jiff::Timestamp = AT.parse().expect("a time");
        let resume = ["pi", "--session", "s-one"];
        let other = ["pi", "--session", "s-two"];
        let fell = json!({"code": 1});
        let kept = vec![
            end("a1", &resume, "2026-12-11T02:59:00Z", &fell),
            end("a2", &resume, "2026-12-11T02:59:01Z", &fell),
            end("a3", &resume, "2026-12-11T03:00:04Z", &fell),
            end("a4", &other, "2026-12-11T03:00:09Z", &fell),
            end("a5", &resume, "no time at all", &fell),
        ];
        let read = |kept: &[Outcome]| ended_since(kept.to_vec(), "s-one", begun).map(|one| one.id);
        assert_eq!(read(&kept), Some("a3".to_owned()), "the newest of its own");
        assert_eq!(
            read(&kept[..2]),
            Some("a2".to_owned()),
            "one inside the minute before the begin"
        );
        assert_eq!(
            read(&kept[..1]),
            None,
            "one a minute before is the hold before it"
        );
        assert_eq!(
            read(&kept[3..]),
            None,
            "another's, or one with no time, is none"
        );
    }

    // A hold failed unless a hand ended it or its program ended
    // well: only a failure has its session begun once more.
    #[test]
    fn a_hold_failed_unless_it_was_ended_as_asked_or_its_program_ended_well() {
        let says = |more: serde_json::Value| failed(&end("f1", &["pi"], AT, &more));
        assert!(says(json!({"code": 126})), "a program that exited badly");
        assert!(says(json!({"signal": 9})), "one that was killed");
        assert!(says(json!({})), "one that never started");
        assert!(!says(json!({"code": 0})), "one that ended well");
        assert!(
            !says(json!({"code": 1, "asked": true})),
            "one ended as asked, however its program went"
        );
        assert!(
            !says(json!({"signal": 15, "asked": true})),
            "or was killed for it"
        );
    }

    // Why a line waits names the hold, the program it was begun as
    // and how it ended, on one line and within a bound, since the
    // program's word is whatever a machine declares.
    #[test]
    fn why_a_hold_died_names_it_its_program_within_a_bound_and_how_it_ended() {
        let after = "before its session said it was here";
        let door = ["/store/door/bin/pi", "--session", "s-one"];
        assert_eq!(
            why_died(&end("d1", &door, AT, &json!({"code": 126}))),
            format!("its hold d1, begun as /store/door/bin/pi, exited 126 {after}")
        );
        assert_eq!(
            why_died(&end("d2", &["pi"], AT, &json!({"signal": 9}))),
            format!("its hold d2, begun as pi, was killed by signal 9 {after}")
        );
        let long = "p".repeat(WORD_MOST + 80);
        let cut = "p".repeat(WORD_MOST);
        assert_eq!(
            why_died(&end("d3", &[long.as_str()], AT, &json!({}))),
            format!("its hold d3, begun as {cut}, ended before its program started {after}")
        );
        let two = why_died(&end("d4", &["pi\nnext"], AT, &json!({"code": 1})));
        assert!(
            two.contains("begun as pi\\nnext,") && !two.contains('\n'),
            "a word of two lines is said on one: {two}"
        );
        assert_eq!(
            why_died(&end("d5", &[], AT, &json!({"code": 1}))),
            format!("its hold d5, begun as , exited 1 {after}"),
            "a hold that kept no command names none"
        );
    }

    // A session ran since its begin only on word of it: a presence
    // written at the begin or after. Each written before says it
    // didn't; a time that can't be read, or a begin with none,
    // tells nothing; and none here is a no only where it is asked
    // to read so.
    #[test]
    fn a_session_ran_since_its_begin_only_where_a_presence_was_written_since() {
        let at = |said: &str| said.parse::<jiff::Timestamp>().ok();
        let begun = at(AT);
        let before = at("2026-12-11T02:59:59Z");
        let after = at("2026-12-11T03:00:01Z");
        assert_eq!(
            ran_since(&[before], begun, false),
            Some(false),
            "written before"
        );
        assert_eq!(
            ran_since(&[before, after], begun, false),
            Some(true),
            "one since"
        );
        assert_eq!(
            ran_since(&[begun], begun, false),
            Some(true),
            "or at the begin"
        );
        assert_eq!(
            ran_since(&[after, None], begun, true),
            None,
            "a time unread"
        );
        assert_eq!(
            ran_since(&[], begun, true),
            Some(false),
            "none here, read as no"
        );
        assert_eq!(
            ran_since(&[], begun, false),
            None,
            "none here, read as nothing"
        );
        assert_eq!(
            ran_since(&[after], None, true),
            None,
            "a begin with no time"
        );
    }
}
