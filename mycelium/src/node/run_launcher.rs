//! The launcher a run goes through on this machine: the words its
//! file declares for the fence the run asks as, read as each run
//! begins, so a run starts in the fence its machine says and in no
//! other.

use super::{Shared, refused, spares};
use crate::store::Store;
use crate::wire::By;

impl<S: Store> Shared<S> {
    /// The launcher a run `by` asks goes through here, standing on
    /// `ground` where it was judged, from machine `from`; it keeps in
    /// `started` the folder a judged run entered and what it was spared.
    /// One a room `beside` asked goes through the words this machine
    /// declares for such a run, so its launcher is told every one.
    pub(super) fn launcher(
        &self,
        by: By,
        ground: Option<&spares::Ground>,
        from: &str,
        beside: bool,
        started: &mut serde_json::Value,
    ) -> Result<Vec<String>, String> {
        let launcher = match by {
            By::Person => Vec::new(),
            By::Agent(kind) => {
                let declared = if beside {
                    crate::declared::launcher_beside
                } else {
                    crate::declared::launcher
                };
                declared(&self.declared, kind, &self.runs.declarers)
                    .map_err(|why| {
                        let here = self.here_to(Some(from));
                        format!("this asks as {by}, so it runs {here} only in that fence: {why}")
                    })
                    .inspect_err(|why| {
                        if ground.is_some() {
                            refused(why);
                        }
                    })?
            }
        };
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
                crate::declared::sparing(launcher)
            }
            None => launcher,
        })
    }
}
