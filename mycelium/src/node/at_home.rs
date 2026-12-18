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
//!
//! A start is refused a home in the same way, by the machine that
//! would begin it, which names the call a start names its folder by.
//! That machine is told a start alone, so the node a sprout was asked
//! of says the sprout's call in its place ([`a_sprouts`]).

use std::path::Path;

use super::{Shared, refused};
use crate::declared::{Declared, Kind};
use crate::hold::start;
use crate::store::Store;
use crate::wire::{By, Run};

/// What a machine, named before it, answers an agent's run it takes
/// strictly fenced that names no folder and is told no scratch
/// ([`Shared::folder_named`]): one thing said one way with a start's
/// ([`crate::hold::start::AT_HOME_STRICTLY`]).
pub(super) const AT_HOME_STRICTLY: &str = " would begin this run at home, which its strict fence \
     won't let it write, so the run must name the folder of the work it's for: \
     `mycelium run --folder DIR -- COMMAND`";

/// How a machine ends its refusal of a start it won't begin at home
/// ([`start::begins_strictly`]), after what opens it
/// ([`start::AT_HOME_STRICTLY`]): the call a start names its folder
/// by.
const A_STARTS_CALL: &str = ": `mycelium start --folder DIR -- COMMAND`";

/// How that refusal ends where the start is a sprout's: the call a
/// sprout names its folder by.
const A_SPROUTS_CALL: &str = ": `mycelium sprout --in DIR -- WORDS`";

/// `why`, what refused a sprout's start, as the sprout's asker is
/// told it: a machine's refusal to begin the start at home ends on
/// the sprout that names a folder, since its asker asked a sprout
/// and made no start; any other refusal is as it came. How it opens
/// stays word for word, so whoever reads it by that reads nothing
/// else.
pub(super) fn a_sprouts(why: String) -> String {
    let opens = start::AT_HOME_STRICTLY;
    let a_starts = format!("{opens}{A_STARTS_CALL}");
    if !why.contains(&a_starts) {
        return why;
    }
    why.replace(&a_starts, &format!("{opens}{A_SPROUTS_CALL}"))
}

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

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::super::began_nothing_here;
    use crate::hold::start::{Needs, begins_strictly};

    // A machine that won't begin a start at home ends its refusal on
    // the command that names a folder, and a node of an older kit
    // ends it a clause sooner. Whoever asked reads either as nothing
    // begun there, and reads neither of another machine nor where
    // words only quote it.
    #[test]
    fn a_start_refused_home_began_nothing_whether_or_not_it_names_the_command() {
        let bare = "wren would begin this start at home, which its strict fence won't let it \
                    write, so the start must name the folder of the work it's for";
        let naming = format!("{bare}: `mycelium start --folder DIR -- COMMAND`");
        let home = Path::new("/home/wren");
        let said = begins_strictly(None, Needs::AwayFromHome, home, "wren");
        let said = said.expect_err("it names no folder, so it would begin at home");
        for (why, case) in [
            (bare, "bare"),
            (&*naming, "naming"),
            (&*said, "as it is said"),
        ] {
            assert!(began_nothing_here(why, "wren", None), "{case}: {why}");
            assert!(
                !began_nothing_here(why, "tern", None),
                "{case}, of another machine"
            );
            let quoting = format!("couldn't hold pi why: {why}");
            assert!(
                !began_nothing_here(&quoting, "wren", None),
                "{case}, only quoted"
            );
        }
    }
}
