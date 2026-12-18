//! A presence sent as what moved of it since a link last sent it, so a
//! session whose `at` alone ticked crosses as that one field rather than
//! whole. A presence runs to about 2.3 KB, and every move of one went
//! whole to every machine linked, though most moves are of a few fields.
//!
//! Only an end whose hello said it takes patches ([`Hello::patches`]) is
//! sent one, and only of a session this link sent it before, whole or
//! patched. Each end keeps the body last said of each session over the
//! link: the sender in what it sent, the hearer in [`Heard`]. A link is
//! one ordered stream, begun afresh at each dial, so the two agree. The
//! hearer makes each patch whole before anything weighs it, so a patch is
//! judged as the presence it stands for, refusals and all. Only fields at
//! the top of a body are compared, and one that moved goes whole.
//!
//! What the sending end's node says a session is stuck on goes beside a
//! whole presence alone ([`crate::link::presence::told::stuck`]), so the
//! hearer keeps the word last said with the body, and a patch made whole
//! bears it: a patch leaves it standing, and a presence that says none
//! takes it back.
//!
//! The holds on other machines a session's cell started go beside a
//! presence or a patch only as they move, so the hearer keeps the
//! ones last said too, and each frame made whole bears them: one
//! that says none leaves them standing.
//!
//! [`Hello::patches`]: crate::link::membership::Hello::patches

use std::collections::HashMap;

use serde_json::{Map, Value};

use crate::link::Frame;
use crate::wire::{StartedOn, StartedOnSaid as Started};

/// What moved between two bodies of one presence: the fields set anew,
/// with their values, and those gone.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Moved {
    /// The fields new or changed, as they now stand.
    pub set: Map<String, Value>,
    /// The fields gone.
    pub unset: Vec<String>,
}

/// What moved from `before` to `after`, where both are objects, as every
/// presence is; of anything else, nothing can be said but the whole.
pub fn between(before: &Value, after: &Value) -> Option<Moved> {
    let (Value::Object(before), Value::Object(after)) = (before, after) else {
        return None;
    };
    let set = after
        .iter()
        .filter(|(field, value)| before.get(*field) != Some(*value))
        .map(|(field, value)| (field.clone(), value.clone()))
        .collect();
    let unset = before
        .keys()
        .filter(|field| !after.contains_key(*field))
        .cloned()
        .collect();
    Some(Moved { set, unset })
}

/// Makes `moved` in `body` where it is an object, saying whether it was;
/// anything else is left as it was.
fn apply(body: &mut Value, moved: Moved) -> bool {
    let Value::Object(fields) = body else {
        return false;
    };
    for field in &moved.unset {
        fields.remove(field);
    }
    fields.extend(moved.set);
    true
}

/// The body each session's presence last said over a link, as this end
/// heard it, so the patches that follow are made whole against it, and
/// what the presence that said it last whole said its node holds it
/// stuck on.
#[derive(Debug, Default)]
pub struct Heard {
    bodies: HashMap<String, Value>,
    /// The word of each session one was said of, whole and unread.
    stuck: HashMap<String, Value>,
    /// The holds on other machines last said of each session's cell,
    /// where any were.
    started_on: HashMap<String, Vec<StartedOn>>,
}

impl Heard {
    /// What the other end last said its node holds `session` stuck on,
    /// where the presence it last said whole said so: the word every
    /// keeping of that session's presence is put with, whenever it is
    /// put ([`crate::store::Store::put_presence_stuck`]).
    #[must_use]
    pub fn stuck_of(&self, session: &str) -> Option<&Value> {
        self.stuck.get(session)
    }

    /// What `session`'s presence last said over this link, where it
    /// said one that hasn't ended since.
    #[must_use]
    pub fn body_of(&self, session: &str) -> Option<&Value> {
        self.bodies.get(session)
    }

    /// What stands of the holds `session`'s cell started on other
    /// machines once a frame of it says `said`: `said` kept where it
    /// says any, let go where it says there are none, and the ones
    /// last said where it says nothing of them.
    fn started_on(&mut self, session: &str, said: Started) -> Started {
        match said.0 {
            Some(holds) if holds.is_empty() => self.started_on.remove(session),
            Some(holds) => self.started_on.insert(session.to_owned(), holds),
            None => None,
        };
        Started(self.started_on.get(session).cloned())
    }

    /// `frame` made whole where it is a patch, keeping what each presence
    /// now says and letting go of each session ended; a patch of a session
    /// this end holds no body of can't be, and says so.
    pub fn whole(&mut self, frame: Frame) -> Result<Frame, String> {
        match frame {
            Frame::Patch {
                session,
                set,
                unset,
                leases,
                held,
                started_by,
                held_before,
                returning,
                started_on,
            } => {
                let started_on = self.started_on(&session, started_on);
                // Made in the body kept, so each patch copies it once.
                let Some(body) = self.bodies.get_mut(&session) else {
                    return Err(format!(
                        "a patch of {session}, whose presence this link never heard"
                    ));
                };
                if !apply(body, Moved { set, unset }) {
                    return Err(format!(
                        "a patch of {session}, whose presence heard was no object"
                    ));
                }
                Ok(Frame::Presence {
                    body: body.clone(),
                    stuck: self.stuck.get(&session).cloned(),
                    session,
                    leases,
                    held,
                    started_by,
                    held_before,
                    returning,
                    started_on,
                })
            }
            mut frame => {
                match &mut frame {
                    Frame::Presence {
                        session,
                        body,
                        stuck,
                        started_on,
                        ..
                    } => {
                        self.bodies.insert(session.clone(), body.clone());
                        match stuck {
                            Some(stuck) => self.stuck.insert(session.clone(), stuck.clone()),
                            None => self.stuck.remove(session),
                        };
                        *started_on = self.started_on(session, std::mem::take(started_on));
                    }
                    Frame::Ended { session } => {
                        self.bodies.remove(session);
                        self.stuck.remove(session);
                        self.started_on.remove(session);
                    }
                    _ => {}
                }
                Ok(frame)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    /// `before` as `moved` leaves it, where it is an object.
    fn applied(before: &Value, moved: Moved) -> Option<Value> {
        let mut after = before.clone();
        apply(&mut after, moved).then_some(after)
    }

    fn presence(session: &str, body: Value) -> Frame {
        Frame::Presence {
            session: session.to_owned(),
            body,
            leases: Some(Vec::new()),
            held: None,
            stuck: None,
            started_by: None,
            held_before: Vec::new(),
            returning: None,
            started_on: Started::default(),
        }
    }

    fn patch(session: &str, moved: Moved) -> Frame {
        Frame::Patch {
            session: session.to_owned(),
            set: moved.set,
            unset: moved.unset,
            leases: Some(Vec::new()),
            held: None,
            started_by: None,
            held_before: Vec::new(),
            returning: None,
            started_on: crate::wire::StartedOnSaid::default(),
        }
    }

    #[test]
    fn a_patch_moving_no_field_keeps_the_body_and_carries_what_rides_it() {
        // Proves a patch whose body moved not at all, as when only its
        // leases, holder or starter did, is made whole as the body last
        // heard with each of those it carries.
        let mut heard = Heard::default();
        let body = json!({"session": "a", "at": "1"});
        heard
            .whole(presence("a", body.clone()))
            .expect("a presence is kept");
        let leased = Frame::Patch {
            session: "a".to_owned(),
            set: Map::new(),
            unset: Vec::new(),
            leases: Some(vec![json!({"name": "tern"})]),
            held: Some("wren".to_owned()),
            started_by: Some("skiff".to_owned()),
            held_before: Vec::new(),
            returning: None,
            started_on: crate::wire::StartedOnSaid::default(),
        };
        assert_eq!(
            heard.whole(leased),
            Ok(Frame::Presence {
                session: "a".to_owned(),
                body,
                leases: Some(vec![json!({"name": "tern"})]),
                held: Some("wren".to_owned()),
                stuck: None,
                started_by: Some("skiff".to_owned()),
                held_before: Vec::new(),
                returning: None,
                started_on: crate::wire::StartedOnSaid::default(),
            })
        );
    }

    #[test]
    fn a_patch_of_a_presence_heard_as_no_object_is_refused_and_leaves_it() {
        // Proves a patch is never made against a body that isn't an
        // object, and the body heard stays as it was.
        let mut heard = Heard::default();
        heard
            .whole(presence("a", json!("a")))
            .expect("a presence is kept");
        let tick = Moved {
            set: Map::from_iter([("at".to_owned(), json!("2"))]),
            unset: Vec::new(),
        };
        assert_eq!(
            heard.whole(patch("a", tick)),
            Err("a patch of a, whose presence heard was no object".to_owned())
        );
        assert_eq!(heard.bodies.get("a"), Some(&json!("a")));
    }

    #[test]
    fn what_moved_names_only_the_fields_set_anew_and_gone() {
        // Proves a tick moves one field, a new or changed field goes with
        // its value, one gone is named, and the rest go not.
        let before = json!({"session": "a", "at": "18:00:00", "state": "busy", "step": "x"});
        let after = json!({"session": "a", "at": "18:00:20", "state": "busy", "doing": "y"});
        let moved = between(&before, &after).expect("two objects");
        assert_eq!(
            Value::Object(moved.set.clone()),
            json!({"at": "18:00:20", "doing": "y"})
        );
        assert_eq!(moved.unset, ["step"]);
        assert_eq!(applied(&before, moved), Some(after));
    }

    #[test]
    fn of_two_bodies_alike_nothing_moved_and_of_no_object_nothing_is_said() {
        let body = json!({"session": "a", "usage": {"turns": 3}});
        assert_eq!(between(&body, &body), Some(Moved::default()));
        assert_eq!(between(&json!("a"), &body), None);
        assert_eq!(between(&body, &json!(null)), None);
        assert_eq!(applied(&json!([1]), Moved::default()), None);
    }

    #[test]
    fn a_patch_is_made_whole_against_the_presence_last_heard() {
        // Proves each patch is made whole against what the presence last
        // said, a patch made whole included, so patches can follow patches.
        let mut heard = Heard::default();
        let first = presence("a", json!({"session": "a", "at": "1", "state": "idle"}));
        assert_eq!(heard.whole(first.clone()), Ok(first));
        let ticked = json!({"session": "a", "at": "2", "state": "idle"});
        let moved = between(
            &json!({"session": "a", "at": "1", "state": "idle"}),
            &ticked,
        )
        .expect("two objects");
        assert_eq!(
            heard.whole(patch("a", moved)),
            Ok(presence("a", ticked.clone()))
        );
        let busy = json!({"session": "a", "at": "3", "state": "busy"});
        let moved = between(&ticked, &busy).expect("two objects");
        assert_eq!(heard.whole(patch("a", moved)), Ok(presence("a", busy)));
    }

    #[test]
    fn a_patch_of_a_session_unheard_or_ended_is_refused() {
        // Proves a patch is never made whole against nothing: neither of a
        // session never heard, nor of one whose end was heard since.
        let mut heard = Heard::default();
        let tick = || {
            patch(
                "a",
                Moved {
                    set: Map::from_iter([("at".to_owned(), json!("2"))]),
                    unset: Vec::new(),
                },
            )
        };
        assert_eq!(
            heard.whole(tick()),
            Err("a patch of a, whose presence this link never heard".to_owned())
        );
        heard
            .whole(presence("a", json!({"session": "a", "at": "1"})))
            .expect("a presence is kept");
        let ended = Frame::Ended {
            session: "a".to_owned(),
        };
        assert_eq!(heard.whole(ended.clone()), Ok(ended));
        assert!(heard.whole(tick()).is_err(), "its end let its body go");
    }
}
