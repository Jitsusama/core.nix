//! Whether the agent that asks is shown unfenced, and by which
//! sessions: what lets a start it asks go where only an unfenced
//! session's may, lets it lay the realm's bearing, and lets it have
//! done at a machine this one made what the person has done there
//! ([`Shared::person_or_unfenced`]).

use std::collections::HashMap;
use std::path::PathBuf;

use super::{Shared, asker};
use crate::placement::DeclaredFence;
use crate::store::Store;
use crate::wire::By;

/// Who has a thing done at a machine this one made: the two askers
/// a node takes such an ask from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Asks {
    /// The person's own login.
    Person,
    /// An agent shown unfenced ([`Shared::unfenced_asking`]).
    Unfenced,
}

impl Asks {
    /// Who said a word, as the log names them.
    pub(super) const fn who(self) -> &'static str {
        match self {
            Self::Person => "the person",
            Self::Unfenced => "an unfenced agent",
        }
    }

    /// Whose a word is, as the log says it.
    pub(super) const fn whose(self) -> &'static str {
        match self {
            Self::Person => "the person's",
            Self::Unfenced => "an unfenced agent's",
        }
    }
}

/// The way that works, which a refusal of an agent ends on.
const WAY: &str = "ask from a session begun outside every fence";

impl<S: Store> Shared<S> {
    /// Who asks for `has`, what a refusal says is had, where the
    /// asker may: the person's own login, or an agent the judge names
    /// short of strictly fenced that the second reading shows
    /// unfenced ([`Self::unfenced_asking`]), as a bearing is laid.
    /// Else why not, which ends on the way that works for an agent.
    pub(super) async fn person_or_unfenced(&self, has: &str) -> Result<Asks, String> {
        use crate::declared::Kind;
        let by = match self.judged().await {
            Ok((by, _)) => by,
            Err(why) => {
                return Err(format!(
                    "who asks couldn't be judged, so it is taken as no person's: {why}"
                ));
            }
        };
        let only = format!("only the person or an unfenced agent has {has}");
        match by {
            By::Person => Ok(Asks::Person),
            By::Agent(Kind::Strict) => Err(format!("{only}, and this asks as {by}; {WAY}")),
            By::Agent(_) => match self.unfenced_asking(by, None).await {
                Some(_) => Ok(Asks::Unfenced),
                None => Err(format!(
                    "{only}, and the agent that asks isn't shown unfenced, by each session \
                     claiming it and by the kernel; {WAY}"
                )),
            },
        }
    }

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
