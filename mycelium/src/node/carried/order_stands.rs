//! An order of a carry that stands through its session's refusal:
//! what the session is told of it, what this node keeps of it while
//! it carries the carry on, and how it is taken back.
//!
//! A session that refuses a carry ordered of it spends the order,
//! and whoever asked must ask again. A program that empties a
//! machine asked each minute, and a session that refused for a
//! command it had out stayed behind once the program gave up. Told
//! until when its order stands ([`UNTIL`]), the session keeps the
//! order and goes at its first look that finds nothing holding it.
//! Only this node lays that word, and only on a carry a program of
//! the machine that made this one asked with a count
//! ([`crate::carry::Standing`]): it is no field a steer is read with,
//! so whatever another asker says of it is dropped as the steer is
//! made, and the node carrying such a carry on waits its refusal
//! out ([`crate::carry::through::Stands`]).
//!
//! The program takes the order back where the machine stays after
//! all: each session of the quest that runs here is told so
//! ([`WITHDRAWN`]), which wakes no parked one, and a refusal is
//! waited out no longer. The orders are held in memory, so a node
//! started again holds none: it waits on no carry another run told,
//! and a taking back then only tells the sessions.

use std::sync::{Arc, Mutex, PoisonError};

use jiff::{SignedDuration, Timestamp, Unit};
use serde_json::{Map, Value, json};

use super::super::Shared;
use crate::carry::through::Stands;
use crate::carry::{Standing, ease, kept};
use crate::declared::Declared;
use crate::record::{Session, State};
use crate::steer::{self, Steer};
use crate::store::Store;
use crate::wire::{Reply, Response};

/// The word of an ordered carry's steer, of the line kept of it and
/// of its answer that says until when the order stands: a time in
/// UTC to the millisecond, as the harness's `toISOString` writes
/// one.
pub(in crate::node) const UNTIL: &str = "standsUntil";

/// A program's carry's reason, whole, and until when its order
/// stands, where it does.
pub(in crate::node) type Why<'a> = (&'a str, Option<Timestamp>);

/// How many letters of why a session wasn't told a refusal says at
/// the most, so that it stays under a refusal's 240.
const WHY_MOST: usize = 56;

/// The act of the steer that takes an order back, which names the
/// machine the carry was to go to and this node as who ordered it.
const WITHDRAWN: &str = "ordered-carry-withdrawn";

/// Until when an order told at `now` stands, where `standing` says
/// for how long: whole milliseconds, as it is written.
pub(in crate::node) fn until(standing: Standing, now: Timestamp) -> Option<Timestamp> {
    let seconds = i64::try_from(standing.stands?).ok()?;
    let until = now.checked_add(SignedDuration::from_secs(seconds)).ok()?;
    until.round(Unit::Millisecond).ok()
}

/// `until` as a steer says it.
pub(in crate::node) fn said(until: Timestamp) -> String {
    until.strftime("%Y-%m-%dT%H:%M:%S%.3fZ").to_string()
}

/// Whether the session of `carry`, kept here, went on the order
/// that carry told it, having left at `left`: the line says until
/// when the order stood ([`UNTIL`]), and its done file was written
/// since it was ordered and no later than a refusal of it is waited
/// out ([`Stands::PAST`]). A session that refuses such an order
/// keeps it and goes once nothing holds it, leaving the refusal it
/// wrote first beside its done file, so the done file is its later
/// word. One written after that is a later carry's.
pub(in crate::node) fn went(carry: &kept::Kept, left: Option<Timestamp>) -> bool {
    let until = carry.line.get(UNTIL).and_then(Value::as_str);
    let until = until.and_then(|until| until.parse::<Timestamp>().ok());
    let (Some(until), Some(left)) = (until, left) else {
        return false;
    };
    carry.at <= left && left <= until + Stands::PAST
}

/// The steer `address` is told as its carry is ordered, saying
/// `body`, what whoever asked the carry gave, under the words that
/// are this node's own to say whatever that was: `by`, who ordered
/// it, as `by` and as who it is from, so it never reads as the
/// person's; what the machine it goes to says the program laying
/// its work down there takes ([`steer::TAKES`]), only ever as
/// `there`, that machine's own record, declares it, which is kept
/// off the link that is that machine, and [`steer::TAKES_UNSAID`]
/// where it declares none or isn't known; and until when the order
/// stands ([`UNTIL`]), only as `extra`, what this node keeps beside
/// the carry's line, says it. The session's harness judges by the
/// line of what is taken whether its tree is taken there, before
/// anything leaves.
pub(in crate::node) fn as_judged(
    address: &str,
    mut body: Map<String, Value>,
    (by, there): (&str, Option<&Declared>),
    extra: &Value,
) -> Result<Steer, String> {
    body.insert("by".to_owned(), by.into());
    body.insert("from".to_owned(), by.into());
    let takes = there.and_then(|declared| declared.carry_takes.as_deref());
    let takes = takes.unwrap_or(steer::TAKES_UNSAID);
    body.insert(steer::TAKES.to_owned(), takes.into());
    let mut steer = Steer::new(address, &Value::Object(body))?;
    if let Some(until) = extra.get(UNTIL).filter(|until| until.is_string()) {
        steer.body.insert(UNTIL.to_owned(), until.clone());
    }
    Ok(steer)
}

/// One order that stands: the quest whose sessions were told it, the
/// machine they go to, and when their carry began.
struct Order {
    quest: String,
    to: String,
    began: Timestamp,
    stands: Arc<Stands>,
}

/// The orders this run of the node told that may stand yet, by the
/// quest each carries: held until a refusal of one would be waited
/// out no longer.
#[derive(Default)]
pub(in crate::node) struct Orders(Mutex<Vec<Order>>);

impl Orders {
    /// Holds the order of `quest`'s sessions to `to`, told for a
    /// carry that began at `began`, as one that stands until
    /// `until`. Each held that is waited out no longer is let go.
    pub(in crate::node) fn told(
        &self,
        (quest, to): (&str, &str),
        began: Timestamp,
        until: Timestamp,
    ) {
        let mut orders = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let now = Timestamp::now();
        orders.retain(|one| one.stands.waits(now));
        orders.push(Order {
            quest: quest.to_owned(),
            to: to.to_owned(),
            began,
            stands: Arc::new(Stands::until(until)),
        });
    }

    /// The order told for the carry of `quest` that began at
    /// `began`, where one stands.
    pub(in crate::node) fn of(&self, quest: &str, began: Timestamp) -> Option<Arc<Stands>> {
        let orders = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let its = |one: &&Order| one.quest == quest && one.began == began;
        orders.iter().find(its).map(|one| one.stands.clone())
    }

    /// Whether an order of `quest`'s sessions to `to` is waited out
    /// now.
    pub(in crate::node) fn waits(&self, quest: &str, to: &str) -> bool {
        let orders = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let now = Timestamp::now();
        let mut its = orders
            .iter()
            .filter(|one| one.quest == quest && one.to == to);
        its.any(|one| one.stands.waits(now))
    }

    /// Takes back each order of `quest`'s sessions to `to`, and
    /// answers how many stood.
    fn take_back(&self, quest: &str, to: &str) -> usize {
        let mut orders = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let now = Timestamp::now();
        let (its, rest): (Vec<Order>, Vec<Order>) = std::mem::take(&mut *orders)
            .into_iter()
            .partition(|one| one.quest == quest && one.to == to);
        *orders = rest;
        its.iter()
            .filter(|one| one.stands.waits(now))
            .inspect(|one| one.stands.take_back())
            .count()
    }
}

impl<S: Store> Shared<S> {
    /// Takes back the order of `quest`'s sessions here to the
    /// machine `to` that the unit `unit` on `from` asked: each
    /// session of the quest that runs here is told so, as this
    /// node's own word of the order it gave ([`WITHDRAWN`]), and a
    /// refusal of the order is waited out no longer, so the carry
    /// this node carries on ends as refused where its session
    /// refused it. A session parked or ended is told nothing: it
    /// keeps no order, and the word would wake it. One that took no
    /// such order makes nothing of the word. A carry already under
    /// way goes on. Answers the address of each session told, which
    /// is none where none of the quest runs here now.
    ///
    /// # Errors
    ///
    /// Where a session's inbox refused the word, counting those told
    /// before it; the order is waited out no longer all the same.
    pub(in crate::node) fn order_taken_back(
        &self,
        (quest, to): (&str, &str),
        (from, unit): (&str, &str),
    ) -> Reply {
        let by = ease::by(&self.machine);
        let stood = self.standing.take_back(quest, to);
        let sessions = self.lock().state.sessions();
        let runs_it = |one: &&Session| {
            one.machine == self.machine
                && matches!(one.state, State::Busy | State::Idle)
                && one.quest.as_deref() == Some(quest)
        };
        let said = json!({"act": WITHDRAWN, "to": to, "by": by, "from": by});
        let mut told = Vec::new();
        let those = |told: &[String]| match told {
            [] => "no session".to_owned(),
            told => told.join(", "),
        };
        let many = |told: usize| match told {
            0 => "no session".to_owned(),
            1 => "1 session".to_owned(),
            told => format!("{told} sessions"),
        };
        for one in sessions.iter().filter(runs_it) {
            let address = one.address.to_ascii_uppercase();
            let steer = Steer {
                address: address.clone(),
                body: said.as_object().cloned().unwrap_or_default(),
                checked: false,
            };
            // Named no session, so none parked is woken for it.
            self.steer_here(&steer, &[]).map_err(|why| {
                format!(
                    "{} didn't tell {address} that its carry to {to} is taken back: {}; told \
                     by then: {}; ask the taking back again",
                    self.machine,
                    why.chars().take(WHY_MOST).collect::<String>(),
                    many(told.len())
                )
            })?;
            told.push(address);
        }
        said!(
            "the carry of {} to {} that {} on {} asked is taken back: {} told; {stood} {} \
             of it stood here, and no refusal of one is waited out now",
            quest.escape_debug(),
            to.escape_debug(),
            unit.escape_debug(),
            from.escape_debug(),
            those(&told),
            if stood == 1 { "order" } else { "orders" }
        );
        Ok(Response::Carried(json!({
            "step": "withdrawn", "state": "done", "machine": to, "sessions": told,
        })))
    }
}
