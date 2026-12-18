//! A command to run on a machine, and where, as it is asked of a
//! node.

use std::num::{NonZeroU16, NonZeroU32};
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use super::{Acting, By, Laid, OfLaid};
use crate::placement::Work;

/// A command to run, and where. It never makes a machine, since a run
/// is over long before one would link.
///
/// It is read and written by what is derived here, through
/// [`Run::says_alike`] each way, so no reader is left, and no
/// writer writes, a stranger's laying its run doesn't say is one.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(remote = "Self")]
pub struct Run {
    /// What the machine it runs on must be.
    pub work: Work,
    /// The folder it runs in there, as for [`super::Start`]. An agent's run
    /// that machine's launcher runs as another account is refused one
    /// that machine hasn't; any other begins in its home then, until
    /// its caller names none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub folder: Option<PathBuf>,
    /// The command and its arguments, run through the login shell there,
    /// or the plain one where `asked_by` says so, with nothing on its
    /// standard input.
    pub command: Vec<String>,
    /// Who asks it, as the machine it was asked of judged them. A node
    /// takes what is said here only as stricter than what it judges, and
    /// a run from another machine that says nothing as a strictly fenced
    /// agent's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub by: Option<By>,
    /// The machine it was asked of, for the record of runs, and so that a
    /// run asked elsewhere is told no session here (`PI_SESSION_ID`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
    /// The person, where they asked it and their node sent it to a machine
    /// made for agents as an agent's (`by`). It runs there through a
    /// shell that reads no profile, since the home it runs in is the
    /// agent's to write, and the record of runs there keeps who asked.
    /// Only a node says it: one asking here has it cleared.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub asked_by: Option<By>,
    /// The quest of the session the node it was asked of proved asks it,
    /// so an agent's run is told that quest's scratch there as its
    /// temporary folder, which is how pi-fence knows the one quest whose
    /// scratch it may write. Only a node says it: one asking here has it
    /// cleared, and set from the session it proves.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quest: Option<String>,
    /// Whether a link's end, handing this run to its own node, let it
    /// as one a machine beside this one asked: a pinned key proved that
    /// machine, and the machine that made this one said it was given the
    /// run's quest. Left out where false, so a node from before it reads a
    /// run as it did. Only a link's end says it: what a far end says of it
    /// is dropped as the run is heard. A node that keeps which machine made
    /// it believes it only of a link's end, and runs what is so marked
    /// strictly fenced in the scratch of its quest, counted apart and
    /// bounded. An act ([`Self::act`]) such a machine asks is let
    /// under no hypha, handed on naming none and marked so too: its
    /// node runs what this machine declares for it, counted and
    /// bounded as that machine's run.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub proven: bool,
    /// Whether a link's end, handing this run to its own node, says
    /// the machine that made this one asked it: the link's key proved
    /// that machine, and this machine's record of its maker names it,
    /// as for a start it relays ([`super::Request::Relayed`]). Left out where
    /// false, so a node from before it reads a run as it did. Only a
    /// link's end says it: what a far end says of it is dropped as the
    /// run is heard. A worker's node that keeps which machine made it
    /// believes it, of the askers it believes a relayed start's word of, and
    /// runs it as that machine's node judged it; a run any other
    /// machine asks it runs strictly fenced where a person works,
    /// and where none does only one its end marked a machine beside's
    /// ([`Self::proven`]).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub made: bool,
    /// Whether a link's end, handing this run to its own node, let it
    /// as one a machine beside this one asked on no word of the quest it
    /// names: that machine was proved as a sibling is, by a pinned key or
    /// by this node's dial of its line, the machine that made this one gave
    /// that one no part in that quest, or one in a quest this machine
    /// doesn't share itself, and that one said on that link that the
    /// same machine made it too. Never said with [`Self::proven`]: a node
    /// from before it reads a run so marked as one no end marked, and where
    /// no person works refuses it, where one it read as `proven` would
    /// begin in the scratch of the quest named, which the asking machine
    /// was given no part in. Left out where false. Only a link's end says
    /// it: what a far end says of it is dropped as the run is heard. A node
    /// believes it as it believes [`Self::proven`], and only where it reads
    /// for itself which machine made it; what is so marked runs strictly
    /// fenced in a scratch kept for the asking machine alone, for no quest,
    /// counted apart and bounded.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub made_alike: bool,
    /// The act this run is, where it is one ([`super::Act`]): it names no
    /// command then, and the machine it names runs the words it
    /// declares for the act, as its node's own account, through no
    /// launcher and no shell. Left out where none, so a run is read as
    /// it was. A node or a link's end from before the word reads past
    /// it and is left a run that names no command, which every node
    /// refuses before anything runs: an act asked of an older machine
    /// runs nothing. A node that knows the word refuses a run saying
    /// it beside any command, whole.
    /// Boxed, so a frame that carries a run is no larger for the word.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub act: Option<Box<Acting>>,
    /// The command this run is fed its asker's input for, and how many
    /// bytes follow the ask ([`crate::run::fed`]): it names none of its
    /// own then. Left out where none, so an older node or end reads a
    /// run that names no command, as for [`Self::act`], and runs nothing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fed: Option<Box<crate::run::fed::Fed>>,
    /// The worker the node that hands this run on took it from, where
    /// it hands on one a worker it dialled asked: that node's own
    /// word, which the link that carries it proves nothing of. The
    /// machine that hears it keeps it beside `from` in its record of
    /// runs, only in a machine's name's shape, and steers nothing by
    /// it. Left out where none, so a run is read as it was, and a
    /// node or an end from before the word reads past it. Only a node
    /// handing on its worker's run says it. Boxed to keep a frame small.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub asked_on: Option<Box<Box<str>>>,
    /// The commit this run runs at, where it runs at one, and the
    /// command it runs there ([`crate::run::at_commit`]): it names
    /// none of its own then. Left out where none, so an older node
    /// or end reads a run that names no command, as for
    /// [`Self::act`], and runs nothing with no commit laid.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub commit: Option<Box<crate::run::at_commit::Commit>>,
    /// Whether the code it runs is not the person's own
    /// ([`crate::run::stranger`]). Written only where it is, and a
    /// node from before the word reads past it, so it is asked only
    /// of a machine that says the words such a run goes through.
    #[serde(default, skip_serializing_if = "crate::run::stranger::Whose::is_own")]
    pub stranger: crate::run::stranger::Whose,
    /// The command this run lays, where it is laid ([`Laid`]): it
    /// names none of its own then, as for [`Self::fed`]. Written
    /// as `laid`, or as `laid_stranger` where it lays a stranger's
    /// run: one field for both, for a frame no larger
    /// ([`super::laid::keyed`]). A node or a link's end from before
    /// `laid_stranger` reads past it, is left a run that names no
    /// command and refuses it, laying nothing. Read beside
    /// [`Self::stranger`], the stricter of the two holds: `laid`
    /// alone lays the person's own; `laid` beside `stranger` said
    /// true lays a stranger's; `laid_stranger` beside `stranger`
    /// said true lays a stranger's; and `laid_stranger` alone, or
    /// beside `stranger` said false, lays a stranger's too. Each of
    /// the last three is written as `laid_stranger` beside
    /// `stranger` said true, and never as `laid`. Both keys said,
    /// or `laid_stranger` said as anything that is no laying, is no
    /// run.
    #[serde(flatten, with = "super::laid::keyed")]
    pub laid: Option<Box<Laid>>,
    /// The run laid before that it asks of ([`OfLaid`]), naming no
    /// command: an older node or end reads past it and runs nothing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ran: Option<Box<OfLaid>>,
    /// The cores it said it needs, where it said some: written by
    /// the node that asks it of the machine chosen for it, as the
    /// need itself goes no further ([`Work::asked_there`]), or said
    /// at a worker socket. The machine it runs on reads it only to
    /// tell the launcher a worker machine beside's run goes through
    /// ([`crate::declared::launcher_beside`]), and neither places nor
    /// refuses by it. Left out where it said none, so a run is read
    /// as it was, and a node or an end from before the word reads
    /// past it and tells its launcher nothing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cores: Option<Cores>,
}

impl Run {
    /// Whether its laying and it say unlike whose code it runs.
    fn says_unlike(&self) -> bool {
        let laid = self.laid.as_deref();
        laid.is_some_and(|laid| laid.stranger != self.stranger)
    }

    /// Has it and its laying, where it is laid, say alike whose code
    /// it runs, a stranger's where either says so: a laying said a
    /// stranger's by its key ([`Laid::stranger`]) makes its run one,
    /// fenced and launched as one, and a run said a stranger's
    /// beside a laying makes the laying one, so it is written under
    /// the key a node from before it reads past.
    pub fn says_alike(&mut self) {
        if self.says_unlike() {
            self.stranger = crate::run::stranger::Whose::Strangers;
            if let Some(laid) = self.laid.as_deref_mut() {
                laid.stranger = self.stranger;
            }
        }
    }
}

impl Serialize for Run {
    fn serialize<S: serde::Serializer>(&self, onto: S) -> Result<S::Ok, S::Error> {
        if self.says_unlike() {
            let mut alike = self.clone();
            alike.says_alike();
            return Self::serialize(&alike, onto);
        }
        Self::serialize(self, onto)
    }
}

impl<'de> Deserialize<'de> for Run {
    fn deserialize<D: serde::Deserializer<'de>>(written: D) -> Result<Self, D::Error> {
        let mut run = Self::deserialize(written)?;
        run.says_alike();
        Ok(run)
    }
}

/// The cores a run says beside its work: a whole number above none,
/// as a need for cores is. It is kept in two bytes, so a run's frame
/// is no larger for it, and a count past what those hold is kept as
/// the most they hold, which is more cores than a machine has.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "NonZeroU32", into = "NonZeroU32")]
pub struct Cores(NonZeroU16);

impl From<NonZeroU32> for Cores {
    fn from(cores: NonZeroU32) -> Self {
        Self(NonZeroU16::try_from(cores).unwrap_or(NonZeroU16::MAX))
    }
}

impl From<Cores> for NonZeroU32 {
    fn from(Cores(cores): Cores) -> Self {
        cores.into()
    }
}
