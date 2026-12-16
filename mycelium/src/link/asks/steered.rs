//! A steer the other end carries, as this end hears it: what may
//! cross a link, the writing of it into its session's inbox here,
//! and the answer that it reached this machine.

use std::io;

use serde_json::Value;
use tokio::io::AsyncWrite;

use crate::carry::ordered;
use crate::link::steers::Following;
use crate::link::tally::Counted;
use crate::link::{End, Frame, send};
use crate::steer::{self, Crossed, Steer};
use crate::store::Store;
use crate::wire::Response;

impl Following {
    /// Writes what the other end says to `address` into its inbox here,
    /// following the talk it opens from the start. What claims to be from
    /// the person goes only where the end it came `from` checked who asked,
    /// as a node that can't tell, or an older one, never says it did; and
    /// a line said typed, only from this machine's maker ([`Steer::crossed`]).
    pub(in crate::link) fn deliver(
        &mut self,
        address: &str,
        said: &Value,
        from: Crossed,
    ) -> Result<(), String> {
        let steer = Steer::crossed(address, said, from)?;
        // Only the node where both sessions run proves who ordered a carry,
        // so none arrives from another machine.
        if said.get("act").and_then(Value::as_str) == Some(ordered::ACT) {
            return Err(
                "a carry is ordered only on the machine its session runs on, where \
                        its orchestrator is proved"
                    .to_owned(),
            );
        }
        if steer::claims_the_person(said) && !from.checked {
            return Err(
                "the machine it was asked on didn't say it saw who asked, so it \
                        can't come from the person: that machine's mycelium may be too old \
                        to say, or it couldn't tell"
                    .to_owned(),
            );
        }
        steer
            .deliver(&self.inboxes)
            .map_err(|error| format!("its inbox refused it: {error}"))?;
        if let Some(talk) = steer.talk() {
            self.carry_from((steer.address.clone(), talk.to_owned()), 0);
        }
        Ok(())
    }
}

impl<S: Store> End<S> {
    /// Hears a steer the other end carries, and answers as a start is
    /// answered whether it was delivered here.
    pub(in crate::link) async fn hear_steer(
        &mut self,
        frame: Frame,
        writing: &mut Counted<impl AsyncWrite + Unpin>,
    ) -> io::Result<()> {
        let Frame::Steer {
            ask,
            address,
            steer,
            checked,
        } = frame
        else {
            return Ok(());
        };
        let reply = self.steered(&address, &steer, checked);
        send(writing, &Frame::Started { ask, reply }).await
    }

    /// Delivers a steer the other end carries to the session it names here,
    /// saying it reached this machine, where this end carries steers. A
    /// line it says the person typed is written so only where that end
    /// made this machine, by the proof its here-mark is kept by.
    fn steered(&mut self, address: &str, steer: &Value, checked: bool) -> Result<Response, String> {
        let here = self.here.clone();
        let makers = self.homed.made && self.proven;
        let from = Crossed { checked, makers };
        match self.following.as_mut() {
            Some(following) => {
                following
                    .deliver(address, steer, from)
                    .map(|()| Response::Steered {
                        machine: here,
                        by: None,
                        carries_on: false,
                        carries_with: false,
                        surface: None,
                    })
            }
            None => Err(format!("{here} carries no steers over this link")),
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    /// What lies in `address`'s inbox in `inboxes`, in no order.
    fn held(inboxes: &Path, address: &str) -> Vec<String> {
        let mut held: Vec<String> = std::fs::read_dir(inboxes.join(address))
            .into_iter()
            .flatten()
            .flatten()
            .filter(|entry| entry.path().extension().is_some_and(|it| it == "json"))
            .map(|entry| {
                let read: Value =
                    serde_json::from_str(&std::fs::read_to_string(entry.path()).expect("it reads"))
                        .expect("it is JSON");
                read.to_string()
            })
            .collect();
        held.sort();
        held
    }

    #[test]
    fn a_steer_as_the_person_crosses_only_where_the_other_end_saw_who_asked() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let mut following = Following::new(dir.path().to_owned());
        let pause = json!({"act": "pause", "from": "joel"});

        assert_eq!(
            following.deliver("SAK9FZ", &pause, Crossed::seen(false)),
            Err(
                "the machine it was asked on didn't say it saw who asked, so it can't come \
                 from the person: that machine's mycelium may be too old to say, or it \
                 couldn't tell"
                    .to_owned()
            ),
            "a pause as Joel nobody checked is refused, saying why"
        );
        assert!(
            following
                .deliver("SAK9FZ", &json!({"text": "hello"}), Crossed::seen(false))
                .is_err(),
            "so is a steer naming nobody, which the harness reads as the person"
        );
        assert_eq!(held(dir.path(), "SAK9FZ"), Vec::<String>::new());

        let own = json!({"text": "the build is done", "from": "machine"});
        following
            .deliver("SAK9FZ", &own, Crossed::seen(false))
            .expect("what an agent says as itself needs no check");
        following
            .deliver("SAK9FZ", &pause, Crossed::seen(true))
            .expect("a pause the other end checked is delivered");
        let mut wanted = vec![pause.to_string(), own.to_string()];
        wanted.sort();
        assert_eq!(held(dir.path(), "SAK9FZ"), wanted);
    }

    #[test]
    fn an_ordered_carry_never_crosses_a_link() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let mut following = Following::new(dir.path().to_owned());
        let ordered = json!({"act": "ordered-carry", "to": "tern", "why": "its camera",
                             "by": "WCJQSG", "from": "WCJQSG"});
        for checked in [false, true] {
            assert_eq!(
                following.deliver("SAK9FZ", &ordered, Crossed::seen(checked)),
                Err(
                    "a carry is ordered only on the machine its session runs on, where its \
                     orchestrator is proved"
                        .to_owned()
                ),
                "the far end can't prove who ordered it, checked or not"
            );
        }
        assert_eq!(held(dir.path(), "SAK9FZ"), Vec::<String>::new());
    }
}
