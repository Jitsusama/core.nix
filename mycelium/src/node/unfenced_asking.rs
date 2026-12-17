//! Whether the agent that asks is shown unfenced, and by which
//! sessions: what lets a start it asks go where only an unfenced
//! session's may, and lets it lay the realm's bearing.

use std::collections::HashMap;
use std::path::PathBuf;

use super::{Shared, asker};
use crate::placement::DeclaredFence;
use crate::store::Store;
use crate::wire::By;

impl<S: Store> Shared<S> {
    /// The sessions claiming the agent that asks `by` for a held start
    /// declaring `declared`, each with the quest its presence names, where
    /// a Mac may take that start by ISXEG8's terms of 21 November: the
    /// start isn't strict, by what it declares or who asks; every session
    /// claiming the asker says it runs unfenced and was never seen
    /// stricter; the kernel shows it unfenced too, from the asker's own
    /// process and each of those sessions' ([`asker::shows_unfenced`]);
    /// and the hosts' records it reads lie in the harness's own state.
    /// None where any of it fails or can't be told, so the start is held
    /// off every Mac as [`super::held_screen`] says.
    pub(super) async fn unfenced_asking(
        &self,
        by: By,
        declared: Option<DeclaredFence>,
    ) -> Option<Vec<(String, serde_json::Value)>> {
        use crate::declared::Kind;
        let By::Agent(kind) = by else {
            return None;
        };
        if kind == Kind::Strict
            || declared.is_some_and(|declared| Kind::from(declared.kind) == Kind::Strict)
        {
            return None;
        }
        if let Some(vouched) = &self.vouched {
            return vouched.unfenced.clone();
        }
        let home = PathBuf::from(std::env::var_os("HOME")?);
        if !asker::hosts_are_the_harnesses(&self.hosts, &home) {
            return None;
        }
        let quests: HashMap<String, serde_json::Value> = self
            .standing()
            .into_iter()
            .map(|presence| {
                let quest = presence
                    .body
                    .get("quest")
                    .cloned()
                    .unwrap_or(serde_json::Value::Null);
                (presence.session, quest)
            })
            .collect();
        let (claims, said) = self.claims_saying_fences();
        let (client, processes, hosts, logs, seen) = (
            self.client,
            self.processes.clone(),
            self.hosts.clone(),
            self.logs.clone(),
            self.fences.clone(),
        );
        tokio::task::spawn_blocking(move || {
            let above = asker::claimed_above(client, &processes, &claims);
            let loose = above.iter().all(|session| {
                said.get(session).copied().flatten() == Some(Kind::None)
                    && seen.strictest(session) == Ok(Kind::None)
            });
            (loose && asker::shows_unfenced(client, &processes, &claims, &hosts, &logs)).then(
                || {
                    above
                        .into_iter()
                        .map(|session| {
                            let quest = quests
                                .get(&session)
                                .cloned()
                                .unwrap_or(serde_json::Value::Null);
                            (session, quest)
                        })
                        .collect()
                },
            )
        })
        .await
        .ok()
        .flatten()
    }
}
