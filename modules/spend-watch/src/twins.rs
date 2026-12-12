//! Whether what a fork copied is counted under another session already,
//! asked of the history alone. A fork whose header names a snapshot
//! taken for it says nothing of the session the snapshot was taken of,
//! so the log that counts what it copied can't be looked for by name. It
//! is looked for by what it holds: a turn the fork copied, held under
//! another session too, as that session's own. Where one is, the log the
//! snapshot was taken of was read here, from whichever machine's
//! folders, and what the fork copied is counted there.
//!
//! A twin held as another fork's copy proves nothing. Two forks of one
//! log, both carried in from another machine, each hold what the other
//! copied, and each giving its copies up for the other's would leave
//! them counted nowhere. So a twin counts only from when the session
//! holding it began, which is its header's time: a fork's own turns
//! come after that, and what it copied before.
//!
//! Only the newest turns a fork copied are asked (`ASKED`), so a fork
//! that waits for good costs each pass the same however much it
//! copied. They are the ones a twin is likeliest held for still, since
//! turns are let go oldest first (`aged`).
//!
//! A fork taken of a session left longer than turns are kept finds no
//! twin: every turn it copied was let go, and the hours keep what they
//! cost. What is kept of them is each session's latest turn let go, to
//! the instant. A fork takes a session's log whole, so its newest copy
//! is that turn, and that is asked too (`WENT`): the instant itself, at
//! or after the session began as a twin is, never a span the copy falls
//! in, since sessions run beside one another and any would cover it.
//! A fork whose newest copy is older than the latest turn its source
//! let go, as one first read long after it was made, finds neither,
//! and waits for good, counted for what it copied beside those hours.
//!
//! A log is trusted for the turns it holds, from whichever machine's
//! folders it was read: a fork carried in, whose source's log is only
//! ever brought from the machine that made it, is counted once by that.
//! So a brought log holding a turn that twins what a fork of this
//! machine's copied takes what the fork copied, true or not.

use crate::history::{History, sql};

/// How many of the newest turns a fork copied are asked for a twin.
const ASKED: u32 = 32;

/// A turn among the newest `session` holds from before `until`, held
/// under another session too, at or after that session's own start.
const TWIN: &str = "SELECT EXISTS (
    SELECT 1
    FROM (SELECT at, model, kind, input, output FROM turns
          WHERE session = ?1 AND at < ?2 ORDER BY at DESC LIMIT ?3) AS copied
    JOIN turns AS twin
      ON twin.at = copied.at AND twin.model = copied.model AND twin.kind = copied.kind
     AND twin.input = copied.input AND twin.output = copied.output
    JOIN sessions AS holder ON holder.id = twin.session
    WHERE twin.session <> ?1 AND twin.at >= holder.started)";

/// The newest turn `session` holds from before `until`, where it is to
/// the instant the latest turn another session let go, at or after that
/// session's own start.
const WENT: &str = "SELECT EXISTS (
    SELECT 1
    FROM (SELECT at FROM turns
          WHERE session = ?1 AND at < ?2 ORDER BY at DESC LIMIT 1) AS copied
    JOIN aged_sessions AS gone ON gone.upto = copied.at
    JOIN sessions AS holder ON holder.id = gone.session
    WHERE gone.session <> ?1 AND gone.upto >= holder.started)";

/// Whether a turn `session` holds from before `until`, which is when
/// its header says it began, is counted under another session as that
/// session's own: held there still, or the latest that session let go.
/// A history that has let nothing go has no table of what went, and
/// is asked for what is held alone.
///
/// # Errors
///
/// A history that can't be asked says so, since "none is" would leave a
/// fork waiting, counted for what it copied, with no word of why.
pub fn held_elsewhere(history: &History, session: &str, until: f64) -> Result<bool, String> {
    let held = history
        .db
        .query_row(TWIN, rusqlite::params![session, until, ASKED], |row| {
            row.get(0)
        })
        .map_err(sql)?;
    if held || !crate::aged::holds(history, "table", "aged_sessions")? {
        return Ok(held);
    }
    history
        .db
        .query_row(WENT, rusqlite::params![session, until], |row| row.get(0))
        .map_err(sql)
}

#[cfg(test)]
#[path = "twins_pinned_tests.rs"]
mod pinned;

#[cfg(test)]
mod tests {
    use super::*;

    /// A history holding `sessions`, each an id and when it began, and
    /// `turns`, each a session and the minute it was made at.
    pub(super) fn holding(sessions: &[(&str, f64)], turns: &[(&str, u32)]) -> History {
        let history = History::memory();
        for (id, started) in sessions {
            history
                .db
                .execute(
                    "INSERT INTO sessions (id, cwd, repo, started) VALUES (?1, '/x', '', ?2)",
                    rusqlite::params![id, started],
                )
                .unwrap();
        }
        for (session, minute) in turns {
            put(&history, session, *minute);
        }
        history
    }

    /// Puts a turn of `session`, made at `minute`, in the history.
    pub(super) fn put(history: &History, session: &str, minute: u32) {
        put_as(history, session, minute, ("m", "person", 1, 1));
    }

    /// Puts a turn of `session`, made at `minute`, in the history, as
    /// `said`: its model, its kind and the tokens it took in and gave.
    pub(super) fn put_as(history: &History, session: &str, minute: u32, said: Said) {
        let (model, kind, input, output) = said;
        history
            .db
            .execute(
                "INSERT INTO turns (session, at, hour, model, provider, kind, input,
                     output, cache_read, cache_write, cache_write_long, cost,
                     cost_cache_write, cost_output, rebuilt, rebuilt_cost)
                 VALUES (?1, ?2, 0, ?3, 'p', ?4, ?5, ?6, 0, 0, 0, 0.5, 0, 0, 0, 0)",
                rusqlite::params![
                    session,
                    f64::from(minute) * 60.0,
                    model,
                    kind,
                    input,
                    output
                ],
            )
            .unwrap();
    }

    /// What tells one turn of a minute from another: its model, its kind
    /// and the tokens it took in and gave.
    pub(super) type Said = (&'static str, &'static str, u32, u32);

    /// Thirty days on from the cases' first minute, as minutes.
    const LATER: u32 = 30 * 24 * 60;

    /// Lets every turn held go but one of a new session's, made thirty
    /// days on, which the days kept are counted back from.
    pub(super) fn all_let_go(history: &History) {
        history
            .db
            .execute(
                "INSERT INTO sessions (id, cwd, repo, started) VALUES ('new', '/x', '', ?1)",
                [f64::from(LATER) * 60.0],
            )
            .unwrap();
        put(history, "new", LATER);
        let went = crate::aged::let_go(history, f64::from(LATER) * 60.0);
        assert!(
            matches!(went, Ok(gone) if gone > 0),
            "no old turn went: {went:?}"
        );
    }

    // A fork taken of a session whose turns all went finds no twin, but
    // the session's latest turn let go is kept to the instant, and the
    // fork's newest copy is that turn: its cost is in the hours still.
    #[test]
    fn a_copy_that_is_another_session_s_latest_turn_let_go_is_held_elsewhere() {
        let history = holding(&[("s1", 0.0), ("s2", FORKED)], &[("s1", 1), ("s1", 5)]);
        all_let_go(&history);
        put(&history, "s2", 1);
        assert!(
            !counted(&history, "s2", FORKED),
            "a copy older than the latest turn another session let go, which that \
             session's span alone covers, was taken as counted under it"
        );
        put(&history, "s2", 5);
        assert!(
            counted(&history, "s2", FORKED),
            "a fork's newest copy, the latest turn the session it was taken of let go, \
             isn't found counted in that session's hours"
        );
    }

    // A fork's own copies may be what it last let go. They are from
    // before it began, so they prove nothing for another fork, as a twin
    // held from before its holder began proves nothing.
    #[test]
    fn the_latest_turn_a_fork_let_go_from_before_it_began_proves_nothing() {
        let history = holding(&[("s2", FORKED), ("s3", FORKED + 600.0)], &[("s3", 1)]);
        all_let_go(&history);
        put(&history, "s2", 1);
        assert!(
            !counted(&history, "s2", FORKED),
            "a turn another fork let go, from before that fork began, is taken as that \
             fork's own"
        );
    }

    /// The fork's start in every case: half an hour in.
    pub(super) const FORKED: f64 = 30.0 * 60.0;

    /// What `held_elsewhere` says of a history that can be asked.
    pub(super) fn counted(history: &History, session: &str, until: f64) -> bool {
        held_elsewhere(history, session, until).expect("the history is asked")
    }

    #[test]
    fn a_turn_copied_is_held_elsewhere_where_another_session_holds_it_as_its_own() {
        let history = holding(
            &[("s1", 0.0), ("s2", FORKED)],
            &[("s1", 1), ("s2", 1), ("s2", 31)],
        );
        assert!(
            counted(&history, "s2", FORKED),
            "a turn a fork copied, held under the session it was made in, isn't found there"
        );
        assert!(
            !counted(&history, "s1", FORKED),
            "a session's own turn is taken as counted under the fork that copied it"
        );
    }

    #[test]
    fn a_twin_another_fork_copied_is_no_one_s_own() {
        let history = holding(
            &[("s2", FORKED), ("s3", FORKED + 600.0)],
            &[("s2", 1), ("s3", 1), ("s3", 41)],
        );
        assert!(
            !counted(&history, "s2", FORKED),
            "a twin held as another fork's copy, from before that fork began, is taken as \
             that fork's own"
        );
    }

    #[test]
    fn a_twin_under_no_session_the_history_knows_proves_nothing() {
        let history = holding(&[("s2", FORKED)], &[("unknown", 1), ("s2", 1)]);
        assert!(
            !counted(&history, "s2", FORKED),
            "a twin under a session with no start kept is taken as that session's own"
        );
    }

    #[test]
    fn only_the_newest_turns_copied_are_asked_and_none_from_the_fork_on() {
        let mut turns: Vec<(&str, u32)> = vec![("s1", 0), ("s2", 0)];
        // Thirty-two newer copies with no twin push the one with a twin
        // out of what is asked.
        turns.extend((1..=32).map(|minute| ("s2", minute)));
        let history = holding(&[("s1", 0.0), ("s2", 40.0 * 60.0)], &turns);
        assert!(
            !counted(&history, "s2", 40.0 * 60.0),
            "a twin of a copy older than the newest thirty-two was asked for"
        );
        // The reader takes a turn as copied only where it was made before
        // the fork began, so one made at that very second is the fork's.
        let own = holding(&[("s1", 0.0), ("s2", FORKED)], &[("s1", 30), ("s2", 30)]);
        assert!(
            !counted(&own, "s2", FORKED),
            "a turn from the fork's start on, which it didn't copy, was asked for a twin"
        );
    }
}
