//! The launcher a run goes through on this machine: the words its
//! file declares for the fence the run asks as, read as each run
//! begins, so a run starts in the fence its machine says and in no
//! other.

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

impl<S: Store> Shared<S> {
    /// The launcher a run `by` asks goes through here, standing on
    /// `ground` where it was judged, from machine `from`; it keeps in
    /// `started` the folder a judged run entered and what it was spared.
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
            By::Person => Ok(Vec::new()),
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
