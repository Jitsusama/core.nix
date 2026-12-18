//! The node as what a client of the daemon interface steers, updates,
//! carries and recalls through ([`daemon::Steers`]), each as the
//! node's own socket does it, here or through the link reaching its
//! machine. And what the node reads of a steer before it hands it
//! on: whether it is one at all by what it says, whoever asks it
//! and wherever its session runs. Nobody takes a steer that is none
//! however often it is asked, so the interface answers it by a code
//! of its own, apart from one the node read as a steer and couldn't
//! tell, which may be told once it is asked again. One of those the
//! node handed nowhere, its session's machine out of reach, is
//! answered by another code of its own ([`super::unsteered`]). The
//! node's own socket answers each refusal in words alone, with no
//! code, so a client that must tell them apart and says which of
//! the person's surfaces asks says both here.

use serde_json::{Map, Value};

use super::Shared;
use crate::carry::{Standing, ordered};
use crate::daemon;
use crate::steer::Steer;
use crate::store::Store;
use crate::wire::{Response, Tell};

/// Why a steer whose `surface` is neither a word a surface is named
/// by nor `null` is no ask.
const NO_SURFACE: &str = "a steer's `surface` is one word of 1 to 32 lowercase letters, \
                          and this is none";

impl<S: Store + Clone + Send + Sync + 'static> daemon::Steers for Shared<S> {
    fn not_a_steer(&self, address: &str, said: &Value) -> Option<String> {
        not_a_steer(address, said)
    }

    async fn steer(
        &self,
        address: &str,
        said: &Value,
        surface: Option<&Value>,
    ) -> Result<daemon::Steered, daemon::Refusal> {
        // Judged as a mark's is, by the one function that does, so a
        // client that says its word wrongly reads so at once, where
        // a word dropped unread would only show as a pick turned
        // back later.
        let surface = crate::wire::marked::surface(surface)
            .map_err(|_| daemon::Refusal::NotAnAsk(NO_SURFACE.to_owned()))?;
        // The daemon interface's client says no link proved it, and
        // the surface it says is proved as the own socket's is.
        let told = Tell {
            surface,
            ..Tell::to(address, said.clone())
        };
        match Shared::steer(self, &told).await? {
            Response::Steered {
                machine, surface, ..
            } => Ok(daemon::Steered { machine, surface }),
            other => Err(daemon::Refusal::Refused(format!(
                "its machine answered {other:?}, not that it was steered"
            ))),
        }
    }

    async fn update(&self, machine: &str) -> Result<Value, String> {
        match Shared::update(self, machine).await? {
            Response::Updated(ending) => Ok(ending),
            other => Err(format!(
                "its machine answered {other:?}, not how its update ended"
            )),
        }
    }

    async fn carry(
        &self,
        quest: &str,
        to: &str,
        why: Option<&str>,
        standing: Standing,
    ) -> Result<Value, String> {
        // A taking back says no reason, and is a program's all the same.
        let carried = match why.or(standing.withdrawn.then_some("")) {
            Some(why) => Shared::carry_for_a_program(self, quest, to, (why, standing)).await,
            None => Shared::carry_back(self, quest, to).await,
        };
        match carried? {
            Response::Carried(carried) => Ok(carried),
            other => Err(format!(
                "its machine answered {other:?}, not where its sessions went"
            )),
        }
    }

    async fn recall(&self, asked: &Value) -> Result<Map<String, Value>, String> {
        Shared::recall(self, asked).await
    }
}

/// Why `said` is no steer for `address` as this node reads one, or
/// nothing where it is one: what [`Steer::not_one`] says of it. A
/// carry the node routes itself is read as its routing reads it
/// first, and for no `typed`, which that routing never weighs: an
/// ordered carry as [`Steer::new`] reads it, and a session's carry
/// of itself as the ordered carry it is told as.
fn not_a_steer(address: &str, said: &Value) -> Option<String> {
    match said.get("act").and_then(Value::as_str) {
        Some(ordered::ACT) => Steer::new(address, said).err(),
        Some(ordered::ITSELF) => {
            let mut told = said.as_object().cloned().unwrap_or_default();
            told.insert("act".to_owned(), ordered::ACT.into());
            Steer::new(address, &Value::Object(told)).err()
        }
        _ => Steer::not_one(address, said),
    }
}
