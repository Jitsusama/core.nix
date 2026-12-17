//! The workers beside this one, asked a chemosense where the machine
//! this node hangs from said nothing; and every machine a link here
//! reaches, where this node hangs from none.
//!
//! That machine holds every worker's records, so while it answers no
//! other machine is asked: each would read its records for rows the
//! maker names already. Where it is silent, asleep or from before
//! the ask, a session here would find no record another worker
//! keeps. So each machine a link here reaches, the maker aside, is
//! asked the same words of its own records, once, inside what is
//! left of the wait the maker had. Each answers a worker beside it
//! as it answers a worker of its own, by its own book of starts
//! ([`crate::link::hyphae::chemosense`]), and passes the ask on to
//! none.
//!
//! A node that hangs from no machine is sent what its workers share
//! and no more, so a record a worker alone keeps is found only by
//! asking that worker. Such a node asks each machine its links
//! reach, in the same numbers and inside the whole wait, and each
//! answers it as an end its link proves alone: of the quests whose
//! README names its realm.

use std::time::Duration;

use tokio::task::JoinSet;

use crate::link::starts::Asks;
use crate::link::starts::chemosense::Sought;
use crate::wire::{OneMachine, OneSaid};

/// How many are asked at once: one that says nothing holds one of
/// these and not the rest.
const AT_ONCE: usize = 8;

/// The most asked for one ask, the first by name.
const MOST_ASKED: usize = 32;

/// The most named in an answer: a session reads eight machines of
/// one at the most, and this node and its maker are two.
const MOST_NAMED: usize = 6;

/// What each machine a link of `asks` reaches, `maker` aside where
/// the node hangs from one, says of its own records to `sought`,
/// or why it says nothing, each asked once and all inside `within`:
/// [`MOST_ASKED`] asked, [`AT_ONCE`] at a time, and [`MOST_NAMED`]
/// named ([`named`]).
pub(super) async fn asked(
    asks: &Asks,
    maker: Option<&str>,
    sought: &Sought,
    within: Duration,
) -> Vec<OneMachine> {
    let began = tokio::time::Instant::now();
    let reached = asks.reached();
    let mut reached = reached
        .iter()
        .filter(|machine| Some(machine.as_str()) != maker)
        .take(MOST_ASKED);
    let mut asking = JoinSet::new();
    let mut heard = Vec::new();
    loop {
        while asking.len() < AT_ONCE {
            let left = within.saturating_sub(began.elapsed());
            let Some(machine) = reached.next().filter(|_| !left.is_zero()) else {
                break;
            };
            let (asks, machine, sought) = (asks.clone(), machine.clone(), sought.clone());
            asking.spawn(async move {
                let said = asks.chemosense_within(&machine, sought, left).await;
                (machine, said)
            });
        }
        let Some(joined) = asking.join_next().await else {
            break;
        };
        // An ask that stopped is of no machine this could name.
        heard.extend(joined.ok());
    }
    named(heard)
}

/// `heard`, what each machine asked said or why it said nothing, as
/// an answer names it: those that named a quest first, then those
/// that named none, then the silent, each in the order of their
/// names, and [`MOST_NAMED`] at the most.
fn named(mut heard: Vec<(String, Result<OneSaid, String>)>) -> Vec<OneMachine> {
    let rank = |said: &Result<OneSaid, String>| match said {
        Ok(said) if !said.rows.is_empty() => 0,
        Ok(_) => 1,
        Err(_) => 2,
    };
    heard.sort_by_cached_key(|(machine, said)| (rank(said), machine.clone()));
    heard.truncate(MOST_NAMED);
    let one = |(machine, said): (String, Result<OneSaid, String>)| match said {
        Ok(said) => OneMachine::said(machine, said),
        Err(why) => OneMachine::silent(machine, why),
    };
    heard.into_iter().map(one).collect()
}
