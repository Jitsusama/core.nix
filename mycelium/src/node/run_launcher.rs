//! The launcher a run goes through on this machine: the words its
//! file declares for the fence the run asks as, read as each run
//! begins, so a run starts in the fence its machine says and in no
//! other. The person's run asks as no fence, and goes through none on
//! a machine whose sessions run as its node's own account. Where they
//! run as another, it goes through the words declared for that
//! machine's unfenced sessions, which make it that account's, and is
//! refused where none are declared: the node's own account holds its
//! socket, its keys and its records, and nothing of the sessions'.

use std::path::Path;

use super::run_beside::Told;
use super::{Shared, refused, spares};
use crate::declared::Kind;
use crate::run::{self, stranger};
use crate::store::Store;
use crate::wire::By;
use crate::{declared, facts};

/// The shell a run here goes through: for the person's run sent here as
/// an agent's ([`super::asked_by`]), one that reads no profile of `home`,
/// the node's own, nor of the `HOME` its launcher gives it, which the
/// agent may have written, and finds no tool in either; the login shell
/// for every other.
pub(super) fn shell_for(asked_by: Option<By>, home: &Path) -> run::Shell<'_> {
    if asked_by == Some(By::Person) {
        run::Shell::Plain { home }
    } else {
        run::Shell::Login
    }
}

/// What `machine`, whose sessions run as another account than its
/// node, refuses the person's run with where it declares no words
/// that run a command as its unfenced sessions run, or none that can
/// be taken: nothing says how the run becomes that account's, and it
/// never runs as the node's.
#[must_use]
pub(super) fn runs_as_no_node(machine: &str) -> String {
    format!(
        "{machine} runs the person's command only as its sessions' account, and declares no \
         way to run it as its unfenced sessions run, so nothing ran; ask it from a session \
         there, and say the lack here as a finding"
    )
}

impl<S: Store> Shared<S> {
    /// The shell a run `by` asks here goes through, `asked_by` being who
    /// asked it where that isn't `by` ([`shell_for`]). The person's own
    /// on a machine whose sessions run as another account than its node
    /// goes through the one that reads no profile too: it runs as that
    /// account, in a home its sessions write, as the person's run sent
    /// to an agents' machine as an agent's does.
    pub(super) fn shell<'a>(&self, by: By, asked_by: Option<By>, home: &'a Path) -> run::Shell<'a> {
        let theirs = by == By::Person && self.launches_as.is_some();
        shell_for(asked_by.or(theirs.then_some(By::Person)), home)
    }

    /// The launcher a run `by` asks goes through here, standing on
    /// `ground` where it was judged, from machine `from`; it keeps in
    /// `started` the folder a judged run entered and what it was spared.
    /// The person's goes through none where this machine's sessions run
    /// as its node's account, and through the words declared for its
    /// unfenced sessions where they run as another
    /// ([`Self::persons_launcher`]).
    /// One an agents' machine `beside` asked goes through the words this
    /// machine declares for such a run, so its launcher is told every one,
    /// and the cores `beside` holds where the run said some
    /// ([`super::run_beside::told`]);
    /// and a `stranger`'s, whoever asked it, through the words
    /// declared for one and no other ([`Self::strangers_launcher`]),
    /// kept in `started` as one and spared no tree shared to its
    /// asker.
    pub(super) fn launcher(
        &self,
        by: By,
        ground: Option<&spares::Ground>,
        from: &str,
        (beside, stranger): (Option<Told>, bool),
        started: &mut serde_json::Value,
    ) -> Result<Vec<String>, String> {
        let declarers = &self.runs.declarers;
        let in_its_fence = |why: String| {
            let here = self.here_to(Some(from));
            format!("this asks as {by}, so it runs {here} only in that fence: {why}")
        };
        let launcher = match by {
            _ if stranger => {
                started["stranger"] = serde_json::json!(true);
                self.strangers_launcher(from)
            }
            By::Person => self.persons_launcher(),
            By::Agent(kind) => match beside {
                Some(Told(cores)) => {
                    let cores = cores.map(Into::into);
                    declared::launcher_beside(&self.declared, kind, declarers, cores)
                }
                None => declared::launcher(&self.declared, kind, declarers),
            }
            .map_err(in_its_fence),
        };
        let launcher = launcher.inspect_err(|why| {
            if ground.is_some() {
                refused(why);
            }
        })?;
        if stranger {
            let entered = ground.map(|ground| match ground {
                spares::Ground::Plain(entered) => entered,
                spares::Ground::Shared { folder, .. } => folder,
            });
            if let Some(entered) = entered {
                started["entered"] = serde_json::json!(entered);
            }
            return Ok(launcher);
        }
        // A run judged is kept with the folder it entered, which a link
        // swapped since the ask no longer names.
        Ok(match ground {
            Some(spares::Ground::Plain(entered)) => {
                started["entered"] = serde_json::json!(entered);
                launcher
            }
            Some(spares::Ground::Shared { folder, quests }) => {
                started["entered"] = serde_json::json!(folder);
                started["spared"] = serde_json::json!(quests);
                said!(
                    "{} runs in {}, a work tree of {}, shared with it",
                    from.escape_debug(),
                    folder.display().to_string().escape_debug(),
                    quests.join(", ")
                );
                declared::sparing(launcher)
            }
            None => launcher,
        })
    }

    /// The words the person's run goes through here: none where this
    /// machine's sessions run as its node's own account, since the run
    /// is the person's there as the node starts it; and where they run
    /// as another, those this machine declares for its unfenced
    /// sessions, which run a command as that account with no fence
    /// about it, as the person's run on their own machine has none.
    ///
    /// # Errors
    ///
    /// That nothing ran ([`runs_as_no_node`]), where the sessions'
    /// account is another and no such words are declared or those
    /// declared aren't taken; the log says once why they weren't.
    fn persons_launcher(&self) -> Result<Vec<String>, String> {
        if self.launches_as.is_none() {
            return Ok(Vec::new());
        }
        declared::launcher(&self.declared, Kind::None, &self.runs.declarers).map_err(|why| {
            let line = format!(
                "the person's run is refused rather than run as this node's account: {why}"
            );
            if self.untold.first(&line) {
                // A reason may hold what a file says, so it is escaped.
                said!("{}", line.escape_debug());
            }
            runs_as_no_node(&self.machine)
        })
    }

    /// The words a stranger's run asked from machine `from` goes
    /// through here: those this machine's strict fence declares for
    /// one ([`declared::launcher_stranger`]).
    ///
    /// # Errors
    ///
    /// That this machine runs no stranger's code, where it declares
    /// no such words ([`stranger::declares_none`]); and why the
    /// words it declares, or its declaration, aren't taken.
    pub(super) fn strangers_launcher(&self, from: &str) -> Result<Vec<String>, String> {
        match declared::launcher_stranger(&self.declared, &self.runs.declarers) {
            Ok(Some(words)) => Ok(words),
            Ok(None) => Err(stranger::declares_none(&self.machine)),
            Err(why) => {
                let (by, here) = (By::Agent(Kind::Strict), self.here_to(Some(from)));
                Err(format!(
                    "this asks as {by}, so it runs {here} only in that fence: {why}"
                ))
            }
        }
    }

    /// Leaves `here`, this machine as it measured itself, saying of
    /// each fence only the words its own launcher takes, so a machine
    /// judging this one by its words judges it as a run here is
    /// judged, sealing and the store among them: a fence's `runs`,
    /// and the strict fence's words for a stranger's run, which no
    /// other fence says.
    pub(super) fn says_its_launchers(&self, here: &mut facts::Machine) {
        let declarers = &self.runs.declarers;
        let fences = (here.declared.as_mut()).and_then(|declared| declared.fence.as_mut());
        for (kind, doors) in fences.into_iter().flatten() {
            if declared::launcher(&self.declared, *kind, declarers).is_err() {
                doors.runs.clear();
            }
            let takes = || declared::launcher_stranger(&self.declared, declarers);
            if *kind != Kind::Strict || !matches!(takes(), Ok(Some(_))) {
                doors.runs_stranger = None;
            }
        }
    }
}
