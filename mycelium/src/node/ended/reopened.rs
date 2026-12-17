//! Whether a session a reopening names ended on this machine, so that
//! the reopening relayed here may begin it again.
//!
//! A session ended here is one this machine's sessions say ended, or
//! one the record of every end ([`super::every`]) keeps as ended. A
//! node that speaks for its sessions lets a session's presence go as
//! its hold ends, so there the record alone says it: without it every
//! session whose hold was over, a parked one too, read as one that
//! never ended here, and nothing reopened it where its log lay.
//!
//! And what a reopening tolerates of the machine it names: the key
//! that machine's work disk lays to take no new work, since a session
//! whose log lies there is none.

use std::collections::HashSet;
use std::path::PathBuf;

use super::super::{
    NOTHING_REOPENED, Seen, Shared, Whither, coming_back_here, held_already, moved_on, starts,
    turns::Turns,
};
use super::asked::still;
use super::every::Stood;
use crate::placement::{self, Need};
use crate::record::Session;
use crate::store::Store;
use crate::wire::Start;
use crate::{facts, hold};

impl<S: Store> Shared<S> {
    /// The session `asked` brings back, pinned where it ran
    /// ([`Self::brought_there`]), with `asked` tolerating what a
    /// reopening does of the machine it names
    /// ([`Self::a_reopening_tolerates`]). The key is said on the
    /// start itself, as any toleration is, so the machine's own node
    /// reads it of a start relayed there; nothing an asker says is
    /// read for it.
    pub(in crate::node) fn brought(
        &self,
        reopened: Option<(String, String, Option<PathBuf>)>,
        on: Option<String>,
        asked: &mut Start,
        whither: Whither,
    ) -> Option<String> {
        let resumes = Self::brought_there(reopened, on, asked, whither);
        if let Some(key) = self.a_reopening_tolerates(asked)
            && !asked.work.tolerates.contains(&key)
        {
            asked.work.tolerates.push(key);
        }
        resumes
    }

    /// The key `asked` tolerates as a reopening: pi's bare resume of
    /// a session ([`starts::reopens`]) on the one machine it names,
    /// which tolerates what a return there does of its disks
    /// ([`placement::a_return_tolerates`]), by that machine's facts
    /// as this node holds them. A session whose log lies on a machine
    /// is no new work there, and pi finds it nowhere else, so a work
    /// disk at its line kept it closed until the disk was cleared.
    ///
    /// On this machine, only of a session that stands here or that
    /// the record of every end keeps as ended here
    /// ([`Self::lies_here`]): pi given an id it finds no log of may
    /// begin a session, which is new work. On another, its own node
    /// says which sessions ended there and takes a bare resume
    /// relayed to it of no other ([`Self::reopened_here`]). None of
    /// a start that says more than the resume, whose words give the
    /// session work as it comes back, nor of one naming no machine
    /// or two.
    fn a_reopening_tolerates(&self, asked: &Start) -> Option<String> {
        let session = starts::reopens(&asked.command)?;
        let mut named = asked.work.needs.iter().filter_map(|need| match need {
            Need::Machine(name) => Some(name),
            _ => None,
        });
        let (Some(machine), None) = (named.next(), named.next()) else {
            return None;
        };
        let there: facts::Machine = if *machine == self.machine {
            self.lies_here(session).then(|| self.measure())?
        } else {
            (self.others().into_iter()).find(|one| one.name == *machine)?
        };
        placement::a_return_tolerates(&there)
    }

    /// Whether `session` lies on this machine: one of its sessions has
    /// that id, or the record of every end keeps it as ended here
    /// ([`Self::ended_by_record`]).
    fn lies_here(&self, session: &str) -> bool {
        let inner = self.lock();
        let known = inner.state.sessions();
        let stands = (known.iter()).any(|one| one.id == session && one.machine == self.machine);
        let asked = [session.to_owned()];
        stands || !(self.ended_by_record(&asked, &inner.turns, &known)).is_empty()
    }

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
