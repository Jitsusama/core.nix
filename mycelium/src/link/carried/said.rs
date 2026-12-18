//! What a link said it carries as it connected, and which of its
//! node's asks one that said so can read.

use super::Carried;
use crate::wire::Request;

/// A kind of ask added after the first links ran, which a link says it
/// carries as it connects, since one older than it can't read one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Newer {
    /// A reopening.
    Reopening,
    /// A quest's ask.
    Hypha,
    /// An ask of what a machine senses.
    Senses,
    /// A run.
    Run,
    /// A take of a build.
    Take,
    /// An ask of how a machine's take went.
    Stood,
    /// A mark to lay or lift that keeps a machine on its build.
    Stays,
    /// That an ask of how a machine's take went is sent on only to
    /// an end something held to its name before it said one.
    Held,
    /// A take of mycelium that names the link's machine among the
    /// machines it goes onward to, which the link's end holds to a machine
    /// beside this one ([`crate::link::beside`]).
    Beside,
    /// That such a take is asked only of an end that says it holds
    /// one under its machine's mark.
    Braked,
    /// No kind of ask: that the link's end was started with the
    /// word that its machine keeps copies of the quests shared with
    /// it, which it says as it says the rest
    /// ([`Carries::keeps_copies`]).
    Copies,
    /// An ask whether an arrival began no session.
    Unbegun,
    /// An arrival to weigh before its carry tells a session
    /// anything.
    Weighs,
    /// An ask how sessions stand on the machine it reaches.
    Stands,
    /// An ask what sessions use on the machine it reaches.
    Uses,
    /// An ask that a stop's record be kept or dropped.
    Stops,
    /// An ask that a machine's starts be stopped, resumed or listed.
    StartsOf,
    /// Such an ask that names the machine whose starts they are.
    StartsNamed,
    /// An ask for a session's entries.
    Entries,
    /// A run's input, a piece a line.
    Feeds,
    /// Which session asks a session's entries, a word of that ask.
    EntriesAs,
    /// A chemosense asked of the machine the link reaches.
    Chemosense,
    /// An ask to regrow a session of the machine the link reaches.
    Regrows,
    /// No kind of ask: that the link reads the line its node writes
    /// it as what its machine says of itself moves
    /// ([`super::moved`]).
    MachineMoved,
    /// An ask of the own sessions of the machine the link reaches.
    Sessions,
    /// An ask that the machine the link reaches let go the trees a
    /// carry left there.
    Settles,
}

/// What a link from before [`Newer::EntriesAs`] is said not to
/// carry, what renews it, and the way its asker has meanwhile.
const ENTRIES_AS_A_SESSION: &str = "entries asked as a session; it carries them once this \
     machine's way in starts a newer build and that machine dials again; until then ask the \
     hypha of the session they are of";

/// What a link said it carries as it connected. A link runs apart from
/// its node and may be older than it, so one that doesn't say it
/// carries a kind of ask couldn't read the line that hands it one, and
/// would end its connection on it, with every ask and lend it carries.
#[derive(Debug, Clone)]
pub struct Carries(pub(super) Vec<Newer>);

impl Carries {
    /// What a link carries that said of each kind in `said` whether it
    /// carries it.
    #[must_use]
    pub fn of(said: impl IntoIterator<Item = (Newer, bool)>) -> Self {
        let carried = said
            .into_iter()
            .filter_map(|(kind, carries)| carries.then_some(kind));
        Self(carried.collect())
    }

    /// The machine a link's end names as it asks to carry its node's
    /// asks of it (`Carry`), and what it said it carries; none of
    /// any other request.
    #[must_use]
    pub fn asked(request: &Request) -> Option<(&str, Self)> {
        let Request::Carry {
            machine,
            reopens,
            hyphae,
            senses,
            runs,
            takes,
            stood,
            stays,
            held,
            beside,
            braked,
            copies,
            unbegun,
            weighs,
            stands,
            uses,
            stops,
            starts_of,
            starts_named,
            entries,
            feeds,
            entries_as,
            chemosense,
            regrows,
            machine_moved,
            sessions,
            settles,
        } = request
        else {
            return None;
        };
        let said = Self::of([
            (Newer::Reopening, *reopens),
            (Newer::Hypha, *hyphae),
            (Newer::Senses, *senses),
            (Newer::Run, *runs),
            (Newer::Take, *takes),
            (Newer::Stood, *stood),
            (Newer::Stays, *stays),
            (Newer::Held, *held),
            (Newer::Beside, *beside),
            (Newer::Braked, *braked),
            (Newer::Copies, *copies),
            (Newer::Unbegun, *unbegun),
            (Newer::Weighs, *weighs),
            (Newer::Stands, *stands),
            (Newer::Uses, *uses),
            (Newer::Stops, *stops),
            (Newer::StartsOf, *starts_of),
            (Newer::StartsNamed, *starts_named),
            (Newer::Entries, *entries),
            (Newer::Feeds, *feeds),
            (Newer::EntriesAs, *entries_as),
            (Newer::Chemosense, *chemosense),
            (Newer::Regrows, *regrows),
            (Newer::MachineMoved, *machine_moved),
            (Newer::Sessions, *sessions),
            (Newer::Settles, *settles),
        ]);
        Some((machine, said))
    }

    /// Whether the link said its end was started with the word that
    /// its machine keeps copies of the quests shared with it.
    pub(super) fn keeps_copies(&self) -> bool {
        self.0.contains(&Newer::Copies)
    }

    /// Whether the link said it reads the line that says its
    /// machine moved.
    pub(super) fn reads_moves(&self) -> bool {
        self.0.contains(&Newer::MachineMoved)
    }

    /// `carried` where the link can read it, or what its asker is told
    /// in place of handing the link reaching `machine` a line it can't.
    pub(super) fn reads<T>(
        &self,
        carried: (Carried, T),
        machine: &str,
    ) -> Result<(Carried, T), String> {
        // A link from before the word reads the line passing over
        // which session asks, and the ask would be answered as the
        // person's own.
        if let Carried::Entries(wanted) = &carried.0
            && wanted.asker.is_some()
            && !self.0.contains(&Newer::EntriesAs)
        {
            return Err(format!(
                "{machine}'s link is too old to carry {ENTRIES_AS_A_SESSION}"
            ));
        }
        if matches!(carried.0, Carried::Regrow { .. }) && !self.0.contains(&Newer::Regrows) {
            return Err(format!(
                "this machine's link with {machine} is from before a link could carry a \
                 regrow: ask it there"
            ));
        }
        // Told in words of this ask's own, which say what its asker
        // does.
        if matches!(carried.0, Carried::Settle { .. }) && !self.0.contains(&Newer::Settles) {
            return Err(crate::link::settle::link_from_before(machine));
        }
        let (kind, unread) = match &carried.0 {
            // A node that declares itself a worker lets by a take
            // that names a machine beside it, and says so, for the
            // end of its link to hold to a machine beside it: an end from
            // before that hold would send it on whatever the machine is.
            Carried::Take { take, .. } if take.named => {
                (Newer::Beside, "a build asked of it by name")
            }
            Carried::Reopen(_) => (Newer::Reopening, "a reopening"),
            Carried::Hypha(_) => (Newer::Hypha, "a quest's ask"),
            Carried::Senses { .. } => (Newer::Senses, "what a room senses"),
            Carried::Chemosense(_) => (Newer::Chemosense, "a chemosense"),
            Carried::Run(_) => (Newer::Run, "a run"),
            Carried::Entries(_) => (Newer::Entries, "a session's entries"),
            Carried::Take { .. } => (Newer::Take, "a take"),
            Carried::Stood => (Newer::Stood, "how a take went"),
            Carried::Stays { .. } => (Newer::Stays, "a brake's word"),
            Carried::Unbegun { .. } => (Newer::Unbegun, "an ask whether an arrival began"),
            Carried::Regrow { .. } => (Newer::Regrows, "a regrow"),
            Carried::Weigh { .. } => (Newer::Weighs, "an arrival to weigh"),
            Carried::Stands { .. } => {
                (Newer::Stands, crate::link::stands::AN_OLDER_LINK_CARRIES_NO)
            }
            Carried::Uses { .. } => (Newer::Uses, crate::wire::uses::AN_OLDER_LINK_CARRIES_NO),
            Carried::Sessions => (
                Newer::Sessions,
                crate::link::stands::sessions_here::AN_OLDER_LINK_CARRIES_NO,
            ),
            Carried::Stops(_) => (Newer::Stops, crate::stop_kept::AN_OLDER_LINK_CARRIES_NO),
            // A link from before a machine was named reads no such
            // line, so it is handed the ask that names none alone.
            Carried::StartsOf(of) if of.machine.is_some() => (
                Newer::StartsNamed,
                crate::starts_of::AN_OLDER_LINK_CARRIES_NO,
            ),
            Carried::StartsOf(_) => (Newer::StartsOf, crate::starts_of::AN_OLDER_LINK_CARRIES_NO),
            // Each named, so a kind added later says here whether a
            // link older than it is handed one.
            Carried::Start(_)
            | Carried::Settle { .. }
            | Carried::Steer { .. }
            | Carried::Update
            | Carried::Carry { .. }
            | Carried::End { .. }
            | Carried::Lend(_) => return Ok(carried),
        };
        if !self.0.contains(&kind) {
            return Err(format!(
                "{machine}'s link here is too old to carry {unread}"
            ));
        }
        // A link reads this ask from the day it carried one, and sent
        // it on to any end until it held it to one something held to
        // its name. It runs apart from its node, so one from before
        // that hold stays up as its node takes a newer build, and is
        // asked nothing (council 000164, F23).
        if matches!(carried.0, Carried::Stood) && !self.0.contains(&Newer::Held) {
            return Err(format!(
                "{machine}'s link here is too old to be asked how a take went"
            ));
        }
        // And a link held a take by name to a room beside before its
        // end asked one only of an end that says it holds it, so one
        // from before that is handed none (council 000186, F1). The
        // node holds one it says is by name to that where it is
        // passed on too, which it says of no build today; the link's
        // end would ask that one as any build passed on (council
        // 000191, F4).
        let by_name = matches!(&carried.0, Carried::Take { take, .. } if take.named);
        if by_name && !self.0.contains(&Newer::Braked) {
            return Err(crate::link::too_old::handed_none_by_name(machine));
        }
        Ok(carried)
    }
}
