//! The temporary folder a run here is told, which an agent's run
//! that names no folder begins in: the scratch of its quest where
//! that quest counts here, and, of one asked from another machine
//! whose quest doesn't, a scratch this node keeps for that machine
//! alone. Such a run began in the home of the account that runs it,
//! which no fence lets a command take as its own, so it ended 126
//! having run nothing: every run one machine sent another without a
//! folder, for a quest the two don't share.

use std::path::PathBuf;

use super::at_home::the_agents;
use super::{Shared, Untold, counts_here, machines_scratch, temporary_for, temporary_of};
use crate::store::Store;
use crate::wire::{By, Run};

impl<S: Store> Shared<S> {
    /// The temporary folder a run `asked` here as `by` is told, kept in
    /// its record `started`. An agent's is its quest's scratch, as a
    /// session of that quest is told, which is how pi-fence knows the one
    /// scratch it may write; a person's keeps the node's own, as does an
    /// agent's refused one, said once. A run whose quest doesn't count
    /// here runs for none, whoever asked it, so its record keeps no quest;
    /// one whose check couldn't finish is taken as refused. `beside`
    /// says whether it was taken as a machine beside's, whose quest counts
    /// on the word of the link's end that let it ([`counts_here`]).
    ///
    /// An agent's run asked from another machine, taken as no machine
    /// beside's and naming no folder, that names no quest or one that
    /// doesn't count here is told the scratch this node keeps for the
    /// machine that asked ([`Self::temporary_beside`]), so it begins
    /// there and not in a home its fence refuses. The quest it named
    /// is then its asker's own word, kept in its record as `names`.
    /// A run of the agent's own program is passed over, as it is where
    /// a strict run is judged for home ([`the_agents`]): its launcher
    /// takes that to the door a session begins by, in a home of its
    /// own.
    pub(super) async fn temporary(
        &self,
        by: By,
        asked: &Run,
        beside: bool,
        started: &mut serde_json::Value,
    ) -> Option<PathBuf> {
        if beside && asked.made_alike {
            return self.temporary_beside(asked, started).await;
        }
        let agent = matches!(by, By::Agent(_));
        let far = agent && !beside && asked.from.is_some() && asked.folder.is_none();
        let askers = far && the_agents(&asked.command, &self.agent()).is_none();
        let Some(quest) = asked.quest.clone() else {
            return if askers {
                self.temporary_beside(asked, started).await
            } else {
                None
            };
        };
        let (scratch, shares, far) = (
            self.scratch.clone(),
            self.shares.clone(),
            asked.from.clone(),
        );
        let checked = quest.clone();
        let told = tokio::task::spawn_blocking(move || {
            let far = far.as_deref().map(|far| (far, beside));
            if agent {
                temporary_for(scratch.as_deref(), shares.as_deref(), far, &checked).map(Some)
            } else {
                counts_here(shares.as_deref(), far, &checked)
                    .map(|()| None)
                    .map_err(Untold::Quest)
            }
        })
        .await
        .unwrap_or_else(|error| {
            Err(Untold::Quest(format!(
                "{quest} couldn't be checked: {error}"
            )))
        });
        match told {
            Ok(Some(temporary)) => {
                started["temporary"] = serde_json::json!(temporary);
                Some(temporary)
            }
            Ok(None) => None,
            Err(Untold::Quest(why)) => {
                if let Some(kept) = started.as_object_mut() {
                    kept.remove("quest");
                }
                if askers {
                    started["names"] = serde_json::json!(quest);
                    return self.temporary_beside(asked, started).await;
                }
                if agent {
                    self.untemporary(started, why, beside);
                }
                None
            }
            Err(Untold::Folder(why)) => {
                self.untemporary(started, why, beside);
                None
            }
        }
    }

    /// The temporary folder a run let by the word of which machine
    /// made both machines ([`Run::made_alike`]) is told and begins in, kept
    /// in its record `started`: the `tmp` of a scratch this node keeps for
    /// the machine that asked alone ([`machines_scratch`]), made as a
    /// quest's is ([`temporary_of`]). The quest such a run names is its
    /// asking session's own word, which the machine that made this one gave
    /// that machine no part in, so it is never begun in that quest's
    /// scratch, shared here or not. An agent's run from any other machine
    /// that names no folder and no quest that counts here is told the same
    /// ([`Self::temporary`]).
    async fn temporary_beside(
        &self,
        asked: &Run,
        started: &mut serde_json::Value,
    ) -> Option<PathBuf> {
        let (scratch, from) = (self.scratch.clone(), asked.from.clone()?);
        let told = tokio::task::spawn_blocking(move || {
            let unkept = || format!("this machine keeps no scratch for {from:?}");
            let scratch = scratch.ok_or_else(unkept)?;
            let unnamed = || format!("{from:?} is no name a folder may be named by");
            let folder = machines_scratch(&from).ok_or_else(unnamed)?;
            temporary_of(&scratch, &folder)
        })
        .await
        .unwrap_or_else(|error| Err(format!("its room's scratch couldn't be made: {error}")));
        match told {
            Ok(temporary) => {
                started["temporary"] = serde_json::json!(temporary);
                Some(temporary)
            }
            Err(why) => {
                self.untemporary(started, why, true);
                None
            }
        }
    }
}
