//! The one network the source names, at every judge.
//!
//! One name is guarded whatever a node says or doesn't, until every
//! node's start names it: a machine that reaches it is held to a
//! worker's rules and given a worker's standing by each judge. The
//! case reads the name from the source, so no file but that one
//! spells it.

use std::collections::BTreeMap;

use super::super::{ALWAYS, Guarded, Guards};
use crate::carry::ground::Lent;
use crate::declared::{Declared, Probe};
use crate::facts::{self, HeldFor, Machine};

/// The five judges a carry's ground is asked under: a node started
/// to guard `moorage`, one that answered `moorage` and `cove`, one
/// started to guard nothing, no node, and a node that gave no
/// answer.
fn judges() -> [Guarded; 5] {
    let answered = vec!["moorage".to_owned(), "cove".to_owned()];
    [
        Guards::started_with(vec!["moorage".to_owned()])
            .word()
            .clone(),
        Guarded::asked(|_| Some(crate::wire::Response::Guarded(answered))),
        Guards::started_with(Vec::new()).word().clone(),
        Guarded::of_no_node(),
        Guarded::asked(|_| None),
    ]
}

/// Tern, one of the person's own machines in the cloud that its
/// node names for agents: paid for, staying as long as time can,
/// and marked a worker by its link.
fn named_for_agents() -> Machine {
    let mut tern = facts::measure("tern", &facts::Sources::nowhere());
    tern.worker = true;
    tern.held_for = HeldFor::Agents;
    tern.declared = Some(Declared {
        costs_money: true,
        leaves_at: Some("9999-01-01T00:00:00Z".parse().expect("a time")),
        ..Declared::default()
    });
    tern
}

// Under each of the five judges a machine that says only that it
// always reaches the one name is held to a worker's rules and
// given a worker's standing, and takes no carry: not one named
// for agents that reaches it always, by a probe, or as its node
// last reached it, and not one no link marks a worker.
#[test]
fn the_one_name_the_source_holds_is_held_and_given_by_every_judge_an_answer_or_none() {
    let now: jiff::Timestamp = "2026-12-11T17:00:00Z".parse().expect("a time");
    let said = Declared {
        reach: vec![ALWAYS.to_owned()],
        ..Declared::default()
    };
    let (mut always, mut probed, mut reached) =
        (named_for_agents(), named_for_agents(), named_for_agents());
    always.declared.as_mut().expect("declared").reach = vec![ALWAYS.to_owned()];
    probed.declared.as_mut().expect("declared").probes = BTreeMap::from([(
        ALWAYS.to_owned(),
        Probe::Connect("192.0.2.7:443".to_owned()),
    )]);
    reached.reached = BTreeMap::from([(ALWAYS.to_owned(), true)]);
    let mut unmarked = facts::measure("tern", &facts::Sources::nowhere());
    unmarked.declared = Some(said.clone());
    let machines = [always, probed, reached, unmarked];
    for (nth, guarded) in judges().iter().enumerate() {
        assert!(
            said.held_as_worker(guarded) && said.given_as_worker(guarded),
            "the one name the source holds is held and given by judge {nth}"
        );
        let lent = machines.each_ref().map(|one| Lent::at(one, now, guarded));
        assert_eq!(
            lent,
            [Lent::TakesNone; 4],
            "and each machine that reaches it takes no carry, by judge {nth}"
        );
    }
}
