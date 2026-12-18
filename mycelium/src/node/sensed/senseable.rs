//! What may be sensed on this machine, answered to whoever asks
//! ([`crate::sense::senseable`]), and which rows of the person's
//! table each asker is named.
//!
//! The answer opens nothing: it names sources and rows, never what a
//! unit holds. So it is refused to nobody, and who asks decides only
//! which rows come with it. The person's own login is named every
//! row. A session is named the rows open to the fence it is judged by
//! where it names the address it goes by and is proved to be that
//! session and no other of its machine, as the gathering judges what
//! it may sense ([`fenced`]): the strictest of what its presence
//! claims, what a look at its process shows at this ask and what it
//! was ever seen in. Any other asker is named the rows open to every
//! session: one that names no address, one proved only by the name
//! its process gives ([`Proof::Named`]), as its tray shows it only
//! what every cell may read, and one whose fence can't be told. A
//! session learns no row here that a refusal of a sense wouldn't
//! name to it.
//!
//! A session that has no sense yet is judged as one that has, so it
//! asks before it says its first: the look here is the ask's own, of
//! that one session, and what it shows is kept nowhere.

use serde_json::Value;

use super::super::asker::{self, Proof};
use super::super::sensing::{Fence, fenced};
use super::super::{Shared, store};
use crate::declared::Kind;
use crate::sense::Open;
use crate::store::Store;
use crate::wire::{By, Reply, Request, Response, Senseable};

/// What an ask of what is sensed that reached the node's one answer to
/// any request is told: each is answered where the socket takes it.
pub(in crate::node) const ANSWERED_BY: &str = "what is sensed is answered by `of_a_sense`";

/// Whether `of` is an ask of what is sensed that is answered at once:
/// what a receptor found, what a cell was told, or what may be sensed
/// here.
pub(in crate::node) fn is_one(of: &Request) -> bool {
    matches!(
        of,
        Request::Found(_) | Request::Sensed(_) | Request::Senseable(_)
    )
}

/// Who asks what may be sensed, as far as a look at the asker tells.
enum Asker {
    /// The person's own login.
    Person,
    /// The session proved to ask, alone of its machine, and the fence
    /// its process shows now, where a look tells one.
    Session(String, Option<Kind>),
    /// Anyone else.
    Any,
}

/// The presence in `standing` of this machine's session `session`
/// that goes by `address` on `machine` and that `is` holds of, where
/// there is one.
fn goes_by<'a>(
    standing: &'a [store::Presence],
    machine: &str,
    address: &str,
    is: impl Fn(&store::Presence) -> bool,
) -> Option<&'a store::Presence> {
    standing
        .iter()
        .filter(|presence| presence.elsewhere.is_none() && is(presence))
        .find(|presence| {
            crate::mesh::session(presence, machine).is_some_and(|here| here.address == address)
        })
}

impl<S: Store + Clone + Send + Sync + 'static> Shared<S> {
    /// Answers `of`, an ask of what is sensed ([`is_one`]).
    pub(in crate::node) async fn of_a_sense(&self, of: Request) -> Reply {
        match of {
            Request::Found(crate::wire::ReceptorFound { source, lines }) => {
                self.found(source, lines).await
            }
            Request::Sensed(crate::wire::SensedAsked { cell, after }) => {
                self.sensed(cell, after).await
            }
            Request::Senseable(asked) => Ok(self.senseable(asked).await),
            _ => Err(ANSWERED_BY.to_owned()),
        }
    }

    /// What may be sensed here, with the rows of the table open to
    /// who asks: the person's own login, every row; the session at
    /// the address `asked` names, where the asker is proved to be it
    /// alone, those open to the fence it is judged by; anyone else,
    /// those open to every session. Who asks is proved on a thread of
    /// its own.
    async fn senseable(&self, asked: Senseable) -> Response {
        let standing = self.standing();
        let claims: Vec<asker::Claim> = standing
            .iter()
            .filter_map(|presence| asker::Claim::of(&presence.session, &presence.body))
            .collect();
        let (client, processes, hosts, logs, spawners) = (
            (self.client, self.client_started),
            self.processes.clone(),
            self.hosts.clone(),
            self.logs.clone(),
            std::sync::Arc::clone(&self.spawners),
        );
        let named = asked.address.is_some();
        let looked = tokio::task::spawn_blocking(move || {
            let (above, _) = asker::unread_above(client.0, &processes, &claims);
            if asker::judge(client.0, &processes, &above) == By::Person {
                return Asker::Person;
            }
            if !named {
                return Asker::Any;
            }
            let proved = asker::proved(&claims, &processes, &hosts, &logs).and_then(|owners| {
                asker::session_reading(client, &processes, &owners, &claims, &hosts, &spawners)
            });
            let Ok((session, Proof::Alone)) = proved else {
                return Asker::Any;
            };
            let shown = asker::shown_fence(&claims, &processes, &hosts, &logs, &session).ok();
            Asker::Session(session, shown)
        })
        .await
        .unwrap_or(Asker::Any);
        let fence = match looked {
            Asker::Person => None,
            Asker::Any => Some(Kind::Strict),
            Asker::Session(session, shown) => {
                let own = (asked.address.as_deref()).and_then(|address| {
                    let is = |presence: &store::Presence| presence.session == session;
                    goes_by(&standing, &self.machine, address, is)
                });
                let seen = self.fences.strictest(&session).ok();
                Some(match own.map(|own| fenced(&own.body, shown, seen)) {
                    Some(Fence::Told(kind)) => kind,
                    _ => Kind::Strict,
                })
            }
        };
        self.senseable_by(fence)
    }

    /// What may be sensed here, asked through the worker socket: by a
    /// process the kernel names in the hold woken by `wake`, which
    /// this node says it started in the fence `told`, where it runs in
    /// one. The rows are those open to that fence where `asked` names
    /// the address a session standing here goes by whose presence the
    /// node stamped with that wake, and where the node says the
    /// hold's fence; else those open to every session.
    pub(in crate::node) fn lane_senseable(
        &self,
        asked: &Senseable,
        held: Option<(&str, Option<Kind>)>,
    ) -> Response {
        let told = held.and_then(|(wake, told)| {
            let stamped = |presence: &store::Presence| {
                presence.body.get("wake").and_then(Value::as_str) == Some(wake)
            };
            let address = asked.address.as_deref()?;
            goes_by(&self.standing(), &self.machine, address, stamped).and(told)
        });
        self.senseable_by(Some(told.unwrap_or(Kind::Strict)))
    }

    /// What may be sensed here by an asker judged by `fence`, or by
    /// the person where none is given, under the table as the node
    /// last read it; one it hasn't read yet opens no row. With it, as
    /// `unmet`, what the sessions here want and are refused, the same
    /// to every asker, where any is ([`Self::unmet`]).
    fn senseable_by(&self, fence: Option<Kind>) -> Response {
        let open = self.sensing.tray.open();
        let shut = Open::shut();
        let open = open.as_deref().unwrap_or(&shut);
        let mut said = crate::sense::senseable(open, fence, &self.machine);
        if let Some(unmet) = self.unmet(open) {
            said["unmet"] = unmet;
        }
        Response::Senseable(said)
    }
}
