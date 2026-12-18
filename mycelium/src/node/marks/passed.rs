//! A pick passed on: an answer the person picked on another
//! machine, of a session that machine knows only by a stub this
//! node told it, which the end of this node's link with that
//! machine hands to it ([`SteerPassed`]) to send on to the machine
//! the session lives on. Sent on, it reaches its session as the
//! person's own, so this node vouches it, and vouches nothing it
//! can't hold to all of these:
//!
//! - who asks is the end of this node's own link with the machine
//!   the pick was made on, by the kernel's marks of it and the
//!   claim it holds ([`Shared::ends_link_with`]), and no word it
//!   says. A process nothing marks an agent's is the person's own
//!   login at this socket already, so this proves no less;
//! - that end dialled the machine itself, by a line of this node's
//!   SSH file that names it, so a key this node keeps held it to
//!   its name. One that dialled here is vouched nothing;
//! - that machine's node said it saw the person's own login make
//!   the pick, which says it is theirs;
//! - that machine's node proved which of the person's surfaces
//!   made it, and the frame bears the word. A login is told there
//!   by less than a surface is, so a pick that bears none, as a
//!   bare command's does, is turned back to the desk's row;
//! - it is a pick and no more: one of the choices the session's
//!   ask shows now, under the raising the pick names, or `seen` of
//!   a look it shows now. Words of the person's own stay on the
//!   machine they typed them on;
//! - its ask is no approval and no call held for them, whose yes
//!   is given only where it is asked.
//!
//! Each refusal is one line under 240 characters that ends on what
//! the person does next, said back through the link to where they
//! picked, and the log says each but that of an asker unproved,
//! never with what was picked. A pick for a machine out of this
//! node's reach is no refusal: it is handed nowhere, and answered
//! in words that open so ([`PASSED_NOWHERE`]), for the
//! machine it was made on to keep.
//!
//! The session's mark bears no surface: the surface that made the
//! pick is another machine's, and a mark has no word for whose. The
//! log says it, in the one line of each pick vouched.

use serde_json::{Map, Value};

use super::super::{Shared, sessions_going_by};
use super::named;
use crate::record::{Session, State};
use crate::steer::{self, Steer};
use crate::store::Store;
use crate::wire::Reply;
use crate::wire::passed::{PASSED_NOWHERE, SteerPassed, passed_nowhere};

/// Every word a pick says: its act, the ask or the look it answers,
/// the choice it gives, which showing of that it names, who it is
/// from and when, and the talk it goes with. One that says any
/// other is passed on by nobody, whatever a steer makes of the
/// word.
const PICK_SAYS: [&str; 8] = ["act", "want", "look", "value", "raised", "from", "at", "id"];

/// Why `pick` answers nothing `session` shows its person now, as
/// the node of the machine `here` refuses it for a session going
/// by `address` on the machine `on`, or nothing where it picks one
/// of the choices its ask shows, or `seen` of a look it shows.
fn unshown(
    session: &Session,
    pick: &Map<String, Value>,
    (here, address, on): (&str, &str, &str),
) -> Option<String> {
    let said = |word: &str| pick.get(word).and_then(Value::as_str);
    let raised = pick.get("raised").and_then(Value::as_u64);
    let changed = || {
        format!(
            "this changed since you saw it, and {address} no longer asks what this pick \
             answers: pick again from what it shows now"
        )
    };
    let no_choice = || {
        format!(
            "only the shown choices can be picked from here, and {address} shows no such \
             choice: pick one it shows, or answer on {on}"
        )
    };
    if let Some(look) = said("look") {
        let looks = session.presence.get("looks").and_then(Value::as_array);
        let mut looks = looks.into_iter().flatten();
        let shown = looks.find(|one| one.get("id").and_then(Value::as_str) == Some(look));
        let Some(shown) = shown else {
            return Some(changed());
        };
        let stands = shown.get("raised").and_then(Value::as_u64) == raised;
        return match said("value") {
            _ if !stands => Some(changed()),
            Some("seen") => None,
            _ => Some(no_choice()),
        };
    }
    let wants = session.wants.as_ref();
    let Some(want) = wants.filter(|want| want.id.as_deref() == said("want")) else {
        return Some(changed());
    };
    if want.kind == "approval" || want.held {
        return Some(format!(
            "{address} asks an approval, and {here} passes a yes on from no other machine: \
             approve on {on}"
        ));
    }
    let Some(ask) = want.ask.as_deref() else {
        return Some(no_choice());
    };
    let picked = |value: &str| ask.choices.iter().any(|choice| choice.value == value);
    match said("value") {
        _ if ask.raised != raised => Some(changed()),
        Some(value) if picked(value) => None,
        _ => Some(no_choice()),
    }
}

impl<S: Store> Shared<S> {
    /// Answers a pick the end of a link hands this node to pass on:
    /// vouched and sent on to the machine it names where all this
    /// file's head says holds, as a steer the person asked here for
    /// that machine alone is, and answered as that steer is. One
    /// handed nowhere for reach is answered in words that open
    /// [`PASSED_NOWHERE`]; any other untold, why.
    pub(super) async fn steer_passed(&self, asked: SteerPassed) -> Reply {
        let (here, on) = (named(&self.machine), named(&asked.on));
        if !self.ends_its_link_with(&asked.from).await {
            return Err(format!(
                "{here} passes a pick on only for the end of its own link with the machine it \
                 was made on, and this asker isn't proved that end: answer on {on}"
            ));
        }
        let from = named(&asked.from);
        let address = asked.address.clone();
        let passed = self.vouched(&asked).await;
        match &passed {
            Ok(_) => {
                // None is vouched that bears no surface.
                let by = asked.surface.as_deref().unwrap_or_default();
                said!("relayed pick vouched: made on {from} by its {by}, for {address} on {on}");
            }
            Err(why) => {
                let what = match passed_nowhere(why) {
                    Some(_) => "passed nowhere",
                    None => "turned back",
                };
                said!("relayed pick {what}: made on {from}, for {address} on {on}: {why}");
            }
        }
        passed
    }

    /// Whether the process asking is the end of this node's own
    /// link with `machine` ([`Shared::ends_link_with`]), no
    /// session's claim marking it.
    async fn ends_its_link_with(&self, machine: &str) -> bool {
        let Ok((_, claims)) = self.judged().await else {
            return false;
        };
        let (shared, with) = (self.clone(), machine.to_owned());
        // Apart from the node's one thread: it is files, as many as
        // the asker opened.
        tokio::task::spawn_blocking(move || shared.ends_link_with(&with, &claims))
            .await
            .is_ok_and(|ends| ends.is_some())
    }

    /// Sends `asked`, a pick a proved end handed on, to the machine
    /// it names where it is vouched, and answers as that machine
    /// does, or why it wasn't.
    async fn vouched(&self, asked: &SteerPassed) -> Reply {
        let (here, on) = (named(&self.machine), named(&asked.on));
        let (from, address) = (named(&asked.from), asked.address.as_str());
        if !asked.dialled {
            return Err(format!(
                "{here} takes no pick from {from}, which it didn't dial itself by a line of \
                 its SSH file: answer on {on}"
            ));
        }
        let said = Value::Object(asked.steer.clone());
        if !(asked.checked && steer::claims_the_person(&said)) {
            return Err(format!(
                "{from}'s node didn't say it saw the person's own login make this pick, so \
                 {here} passes it on to nobody: answer on {on}"
            ));
        }
        if asked.surface.is_none() {
            return Err(format!(
                "{from}'s node didn't say which surface of the person's made this pick, so \
                 {here} passes it on to nobody: pick it on the desk's row, or answer on {on}"
            ));
        }
        let bare = (asked.steer.keys()).all(|word| PICK_SAYS.contains(&word.as_str()));
        if !(bare && Steer::new(address, &said).is_ok_and(|steer| steer.picks())) {
            return Err(format!(
                "only the shown choices can be picked from here, and this is no pick of one: \
                 say it on {on}"
            ));
        }
        let all = self.lock().state.sessions();
        let mut there = sessions_going_by(&all, address).into_iter();
        let lives = |one: &&Session| one.machine == asked.on && one.machine != self.machine;
        let Some(session) = there.find(lives) else {
            return Err(format!(
                "this changed since you saw it, and {here} holds no session going by \
                 {address} on {on}: look at what your desk shows now"
            ));
        };
        if session.state == State::Unreachable {
            return Err(format!(
                "{PASSED_NOWHERE}{on} is out of reach, so {address} can't be told now"
            ));
        }
        if let Some(why) = unshown(session, &asked.steer, (&here, address, &on)) {
            return Err(why);
        }
        let only = Some(asked.on.as_str());
        let told = self.steer_seen(address, &said, only, true, None).await;
        told.map_err(|untold| {
            let nowhere = if untold.went_nowhere() {
                PASSED_NOWHERE
            } else {
                ""
            };
            format!("{nowhere}{untold}")
        })
    }
}
