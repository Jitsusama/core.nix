//! Whether an agent's run taken strictly fenced would begin at home,
//! where its fence lets no command write. A run that names no folder
//! begins in the scratch of its quest, where it is told one, and at
//! home otherwise. The strict fence starts nothing in a home, so such
//! a run would end in its launcher's words, which name no call that
//! works.
//! The node refuses it before anything runs, naming the call. A run
//! of the agent's own program is passed over: a worker machine's
//! launcher takes that to the door a session begins by, in a home of
//! its own and never in the fence.

use std::path::Path;

use super::{Shared, refused};
use crate::declared::{Declared, Kind};
use crate::store::Store;
use crate::wire::{By, Run};

/// What a machine, named before it, answers an agent's run it takes
/// strictly fenced that names no folder and is told no scratch
/// ([`Shared::folder_named`]): one thing said one way with a start's
/// ([`crate::hold::start::AT_HOME_STRICTLY`]).
pub(super) const AT_HOME_STRICTLY: &str = " would begin this run at home, which its strict fence \
     won't let it write, so the run must name the folder of the work it's for: \
     `mycelium run --folder DIR -- COMMAND`";

/// What follows the realm's `agent` program, or `pi`, where `words`
/// open with it named bare; none where they open with anything else,
/// a path to it or an `env` before it among them. It asks whether a
/// command is the agent's program at all, never what that is told.
pub(super) fn the_agents<'a>(words: &'a [String], agent: &str) -> Option<&'a [String]> {
    let (program, arguments) = words.split_first()?;
    (program == agent || program == "pi").then_some(arguments)
}

/// The program the agent of `realm` is by `declared`, what was last
/// read of this machine's record: the one it declares for the realm,
/// and `pi` where it declares none or nothing of it was read.
pub(super) fn agent_by(declared: Option<&Declared>, realm: &str) -> String {
    declared
        .and_then(|declared| declared.agents.get(realm).cloned())
        .unwrap_or_else(|| "pi".to_owned())
}

impl<S: Store> Shared<S> {
    /// The program the realm's agent is by this machine's record as it
    /// reads now ([`agent_by`]).
    pub(super) fn agent(&self) -> String {
        agent_by(crate::declared::kept(&self.declared).as_ref(), &self.realm)
    }

    /// The folder `asked`, a run `by` asks here that is told the
    /// scratch `temporary` or none, names, and none where it names
    /// none, unless naming none it would begin at home in the strict
    /// fence: an agent's taken strict that is told no scratch and runs
    /// no program of the agent's own ([`the_agents`]).
    ///
    /// # Errors
    ///
    /// Where it would, in words that name the call that works; the
    /// log keeps them as it keeps a run refused its folder.
    pub(super) fn folder_named<'a>(
        &self,
        by: By,
        asked: &'a Run,
        temporary: Option<&Path>,
    ) -> Result<Option<&'a Path>, String> {
        let named = asked.folder.as_deref();
        let strict = matches!(by, By::Agent(Kind::Strict));
        if !strict || named.is_some() || temporary.is_some() {
            return Ok(named);
        }
        if the_agents(&asked.command, &self.agent()).is_some() {
            return Ok(named);
        }
        let why = format!("{}{AT_HOME_STRICTLY}", self.machine);
        refused(&why);
        Err(why)
    }
}
