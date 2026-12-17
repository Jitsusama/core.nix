//! Whether a session a reopening names ended on this machine, so that
//! the reopening relayed here may begin it again.
//!
//! A session ended here is one this machine's sessions say ended, or
//! one the record of every end ([`super::every`]) keeps as ended. A
//! node that speaks for its sessions lets a session's presence go as
//! its hold ends, so there the record alone says it: without it every
//! session whose hold was over, a parked one too, read as one that
//! never ended here, and nothing reopened it where its log lay.

use std::collections::HashSet;

use super::super::{
    NOTHING_REOPENED, Seen, Shared, coming_back_here, held_already, moved_on, turns::Turns,
};
use super::asked::still;
use super::every::Stood;
use crate::hold;
use crate::record::Session;
use crate::store::Store;

impl<S: Store> Shared<S> {
    /// Each session of `asked` the record of every end keeps as ended
    /// here, as it stands among `sessions` and `turns` now: one no
    /// turn holds and no machine says anything of but this one, of
    /// its end ([`still`]). One kept as having left is another
    /// machine's, and is never among them. An end is taken from the
    /// look that noted it, with no wait for it to settle: what may
    /// yet bring the session back is asked of each reopening apart
    /// ([`Self::unclaimed_here`]).
    pub(in crate::node) fn ended_by_record(
        &self,
        asked: &[String],
        turns: &Turns,
        sessions: &[Session],
    ) -> HashSet<String> {
        let still = still(turns, sessions, &self.machine);
        let now = jiff::Timestamp::now();
        let ended = |id: &&String| {
            matches!(
                self.ends.kept_of(id, now, 0, &still),
                Some(Stood::Ended(..))
            )
        };
        asked.iter().filter(ended).cloned().collect()
    }

    /// Refuses a reopening of `session` relayed here unless it ended on
    /// this machine and nothing here brings it back already: an asking
    /// node lets an agent's reopening through without its asker's fence
    /// ([`super::super::reopening`]), so this node, which alone keeps
    /// its own ended sessions, must find it one of them, or an agent
    /// could start a fresh session on looser ground. It is one of them
    /// where a session of this machine's has its id, or where the
    /// record of every end keeps it as ended here
    /// ([`Self::ended_by_record`]). One still live, parked with a
    /// holder a steer would wake ([`Self::parked_here`]), held by a
    /// holder here, carried away or waiting for its turn is coming
    /// back by itself, and a second pi on it would write over the
    /// first, so each is refused too, with why. A park whose holder
    /// has gone is not: it has nothing left to wake it, whatever its
    /// marker says. One that never ended here is held or coming back
    /// by that very id where a holder resumes it, as a carry's holder
    /// does before its pi writes its presence, or it was carried away
    /// from here or waits its turn here, and refused so; any other is
    /// said never to have ended here, which an asker on another
    /// machine reads as nothing begun and no log here
    /// ([`super::super::began_nothing_here`]). Ids it begins, and
    /// holders' words beginning it, are judged only of one that ended
    /// here, as pi opens that one by its id, and the never-ended
    /// refusal keeps pi from the rest.
    pub(in crate::node) fn reopened_here(
        &self,
        session: &str,
        sessions: &[Session],
        seen: &Seen<'_>,
    ) -> Result<(), String> {
        let machine = &self.machine;
        let stands = (sessions.iter()).any(|one| one.id == session && one.machine == *machine);
        if stands || seen.ended.contains(session) {
            self.unclaimed_here(session, sessions, seen)
        } else if seen.held.iter().any(|held| {
            hold::turn::resumes(&held.command, session)
                && !moved_on(held, session, sessions, machine)
        }) {
            Err(held_already(session, machine))
        } else if seen.coming_back.contains(session) {
            Err(coming_back_here(session, machine))
        } else {
            Err(format!(
                "no session {} ended on {machine}{NOTHING_REOPENED}",
                session.escape_debug()
            ))
        }
    }
}
