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
//! turns are let go oldest first (`aged`). A fork first read once every
//! twin of those was let go finds none, and waits for good, counted for
//! what it copied beside the hours that keep what its twins cost.

use crate::history::History;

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

/// Whether a turn `session` holds from before `until`, which is when
/// its header says it began, is counted under another session as that
/// session's own. A history that can't be asked says none is.
pub fn held_elsewhere(history: &History, session: &str, until: f64) -> bool {
    history
        .db
        .query_row(TWIN, rusqlite::params![session, until, ASKED], |row| {
            row.get(0)
        })
        .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A history holding `sessions`, each an id and when it began, and
    /// `turns`, each a session and the minute it was made at.
    fn holding(sessions: &[(&str, f64)], turns: &[(&str, u32)]) -> History {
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
            history
                .db
                .execute(
                    "INSERT INTO turns (session, at, hour, model, provider, kind, input,
                         output, cache_read, cache_write, cache_write_long, cost,
                         cost_cache_write, cost_output, rebuilt, rebuilt_cost)
                     VALUES (?1, ?2, 0, 'm', 'p', 'person', 1, 1, 0, 0, 0, 0.5, 0, 0, 0, 0)",
                    rusqlite::params![session, f64::from(*minute) * 60.0],
                )
                .unwrap();
        }
        history
    }

    /// The fork's start in every case: half an hour in.
    const FORKED: f64 = 30.0 * 60.0;

    #[test]
    fn a_turn_copied_is_held_elsewhere_where_another_session_holds_it_as_its_own() {
        let history = holding(
            &[("s1", 0.0), ("s2", FORKED)],
            &[("s1", 1), ("s2", 1), ("s2", 31)],
        );
        assert!(
            held_elsewhere(&history, "s2", FORKED),
            "a turn a fork copied, held under the session it was made in, isn't found there"
        );
        assert!(
            !held_elsewhere(&history, "s1", FORKED),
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
            !held_elsewhere(&history, "s2", FORKED),
            "a twin held as another fork's copy, from before that fork began, is taken as \
             that fork's own"
        );
    }

    #[test]
    fn a_twin_under_no_session_the_history_knows_proves_nothing() {
        let history = holding(&[("s2", FORKED)], &[("unknown", 1), ("s2", 1)]);
        assert!(
            !held_elsewhere(&history, "s2", FORKED),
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
            !held_elsewhere(&history, "s2", 40.0 * 60.0),
            "a twin of a copy older than the newest thirty-two was asked for"
        );
        // The reader takes a turn as copied only where it was made before
        // the fork began, so one made at that very second is the fork's.
        let own = holding(&[("s1", 0.0), ("s2", FORKED)], &[("s1", 30), ("s2", 30)]);
        assert!(
            !held_elsewhere(&own, "s2", FORKED),
            "a turn from the fork's start on, which it didn't copy, was asked for a twin"
        );
    }
}
