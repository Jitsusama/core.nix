//! The cases of a carry's ground ([`super`]): the fence a session is
//! judged to run in, where one lands, and which machine is a worker,
//! one of the person's own in the cloud, or a machine its node names for
//! agents. The cases of the doors a carry gains, of where an agent
//! may start, of a Mac's fence, of a fence that holds no agent, of
//! an arrival that turns strict and of how a refusal quotes a
//! machine's word are kept in [`doors`], which shares these helpers
//! and makes three of its own.

use std::collections::BTreeMap;

use super::*;
use crate::{facts, placement};

mod doors;

#[test]
fn a_session_claiming_a_looser_fence_than_its_process_shows_is_refused() {
    assert_eq!(
        as_shown(Some(Kind::None), Kind::Fence, "HARBOR"),
        Err(
            "HARBOR says it runs unfenced, but its process shows it fenced, so where it \
                 may land can't be told"
                .to_owned()
        ),
        "never carried as looser than it runs"
    );
    assert_eq!(
        as_shown(Some(Kind::Fence), Kind::Strict, "HARBOR"),
        Err(
            "HARBOR says it runs fenced, but its process shows it strictly fenced, so \
                 where it may land can't be told"
                .to_owned()
        ),
        "nor fenced where it runs strictly"
    );
    for (claimed, shown) in [
        (Kind::Strict, Kind::None),
        (Kind::Strict, Kind::Strict),
        (Kind::Fence, Kind::Fence),
        (Kind::None, Kind::None),
    ] {
        assert_eq!(
            as_shown(Some(claimed), shown, "HARBOR"),
            Ok(Some(claimed)),
            "the stricter of the two, claimed {claimed} and shown {shown}"
        );
    }
    assert_eq!(
        as_shown(None, Kind::Strict, "HARBOR"),
        Ok(None),
        "no claim is left for the ground to refuse"
    );
}

// Each system's strict fence reads and writes its own way, a Mac's
// more of the home folder than Linux's, and a node's own carry of a
// strict session was refused between the two for it.
#[test]
fn a_strict_session_is_carried_by_a_node_between_systems_that_each_say_theirs() {
    let strict = Some(Kind::Strict);
    let (linux, mac) = (Some("linux"), Some(MAC));
    assert_eq!(
        alike(strict, ("skiff", linux), ("tern", mac)),
        None,
        "wanted a strict session carried from Linux to a Mac that says its system"
    );
    assert_eq!(
        alike(strict, ("tern", mac), ("skiff", linux)),
        None,
        "wanted a strict session carried from a Mac to Linux that says its system"
    );
}

// A node that can't say its system is a node from before this, and
// what can't be told can't be judged.
#[test]
fn a_strict_session_is_carried_by_no_node_where_a_system_cant_be_told() {
    let strict = Some(Kind::Strict);
    let linux = Some("linux");
    assert_eq!(alike(strict, ("skiff", linux), ("osprey", linux)), None);
    assert_eq!(
        alike(strict, ("skiff", linux), ("tern", None)).as_deref(),
        Some("tern doesn't say its system, so only the person carries a strict session there"),
        "a node too old to say its system can't be judged"
    );
    for theirs in [None, linux, Some(MAC)] {
        assert_eq!(
            alike(strict, ("skiff", None), ("tern", theirs)).as_deref(),
            Some(
                "skiff can't say its own system, so only the person carries a strict \
                     session from it"
            ),
            "where this machine can't say, none is judged, whatever tern says"
        );
    }
    for kind in [None, Some(Kind::None), Some(Kind::Fence)] {
        for theirs in [None, Some(MAC)] {
            assert_eq!(
                alike(kind, ("skiff", linux), ("tern", theirs)),
                None,
                "only a strict session is held to what is told, so {kind:?} isn't"
            );
        }
    }
}

#[test]
fn a_look_judges_a_fence_as_a_carry_would() {
    for (claimed, shown, judged) in [
        (None, Kind::Strict, None),
        (Some(Kind::None), Kind::Fence, None),
        (Some(Kind::Fence), Kind::Strict, None),
        (Some(Kind::Strict), Kind::None, Some(Kind::Strict)),
        (Some(Kind::Fence), Kind::Fence, Some(Kind::Fence)),
    ] {
        assert_eq!(
            judged_as_carried(claimed, shown),
            judged,
            "claimed {claimed:?} and shown {shown}"
        );
    }
}

fn doors(builders: &[&str], forges: &[&str], secrets: &[&str]) -> Doors {
    let names = |all: &[&str]| all.iter().map(|&one| one.to_owned()).collect();
    Doors {
        builders: names(builders),
        forges: names(forges),
        secrets: names(secrets),
        ..Doors::default()
    }
}

fn declaring(fence: Option<BTreeMap<Kind, Doors>>) -> Declared {
    Declared {
        fence,
        ..Declared::default()
    }
}

fn strict(doors: Doors) -> BTreeMap<Kind, Doors> {
    BTreeMap::from([(Kind::Strict, doors)])
}

fn tern(fence: Option<BTreeMap<Kind, Doors>>, state: Readiness) -> Machine {
    Machine {
        state,
        declared: Some(declaring(fence)),
        ..facts::measure("tern", &facts::Sources::nowhere())
    }
}

/// Skiff as the machine that judges, declaring `declared`.
fn skiff(declared: &Declared) -> Judge<'_> {
    ("skiff", Some(declared))
}

fn here() -> Declared {
    declaring(Some(strict(doors(&["remote"], &["github"], &["registry"]))))
}

#[test]
fn a_session_lands_where_its_fence_is_as_shut() {
    let there = tern(Some(strict(doors(&["remote"], &[], &[]))), Readiness::Ready);
    assert_eq!(
        firm(
            Some(Kind::Strict),
            skiff(&here()),
            "tern",
            Some(&there),
            &Guarded::of(&[])
        ),
        Ok(()),
        "the same fence with fewer doors is firm ground"
    );
}

#[test]
fn a_machine_not_of_this_realm_or_out_of_reach_takes_nothing() {
    assert_eq!(
        firm(
            Some(Kind::Strict),
            skiff(&here()),
            "elsewhere",
            None,
            &Guarded::of(&[])
        ),
        Err("elsewhere isn't one of this realm's machines, so nothing is carried there".to_owned()),
        "a machine the realm doesn't know, as one of another realm"
    );
    let away = tern(Some(strict(doors(&[], &[], &[]))), Readiness::Unreachable);
    assert_eq!(
        firm(
            Some(Kind::Strict),
            skiff(&here()),
            "tern",
            Some(&away),
            &Guarded::of(&[])
        ),
        Err("tern is out of reach, so nothing is carried there now".to_owned()),
        "a machine no link reaches now"
    );
    let stopped = tern(Some(strict(doors(&[], &[], &[]))), Readiness::Stopped);
    assert_eq!(
        firm(
            Some(Kind::Strict),
            skiff(&here()),
            "tern",
            Some(&stopped),
            &Guarded::of(&[])
        ),
        Err("tern is stopped, so nothing is carried there now".to_owned()),
        "a machine said stopped, said as stopped rather than lost"
    );
}

#[test]
fn a_fence_that_cant_be_told_refuses_the_carry() {
    let there = tern(Some(strict(doors(&[], &[], &[]))), Readiness::Ready);
    assert_eq!(
        firm(
            None,
            skiff(&here()),
            "tern",
            Some(&there),
            &Guarded::of(&[])
        ),
        Err(
            "the session doesn't say which fence it runs in, so where it lands can't be \
                 judged"
                .to_owned()
        ),
        "a session whose presence says no fence"
    );
    let bare = tern(None, Readiness::Ready);
    assert_eq!(
        firm(
            Some(Kind::Strict),
            skiff(&here()),
            "tern",
            Some(&bare),
            &Guarded::of(&[])
        ),
        Err(
            "tern declares no fence, so the session can't be told to land as \
                 strictly fenced there"
                .to_owned()
        ),
        "a machine declaring no fence"
    );
    assert_eq!(
        firm(
            Some(Kind::Strict),
            skiff(&declaring(None)),
            "tern",
            Some(&there),
            &Guarded::of(&[])
        ),
        Err(
            "skiff declares no strictly fenced session, so tern's can't be \
                 judged against it"
                .to_owned()
        ),
        "this machine declaring no fence"
    );
}

#[test]
fn a_fenced_session_never_lands_looser() {
    let fenced_only = tern(
        Some(BTreeMap::from([(Kind::Fence, doors(&[], &[], &[]))])),
        Readiness::Ready,
    );
    assert_eq!(
        firm(
            Some(Kind::Strict),
            skiff(&here()),
            "tern",
            Some(&fenced_only),
            &Guarded::of(&[])
        ),
        Err(
            "tern runs no strictly fenced session, so the session would land \
                 looser there"
                .to_owned()
        ),
        "a machine without the session's fence"
    );
    let wide = tern(
        Some(strict(doors(
            &["remote", "big"],
            &["github"],
            &["registry", "cloud"],
        ))),
        Readiness::Ready,
    );
    assert_eq!(
        firm(
            Some(Kind::Strict),
            skiff(&here()),
            "tern",
            Some(&wide),
            &Guarded::of(&[])
        ),
        Err(
            "tern's strictly fenced session opens builders big and secrets cloud, \
                 which skiff's doesn't, so the session would land looser"
                .to_owned()
        ),
        "a machine whose doors are wider names each"
    );
}

/// A worker, as its link marks it, declaring both fences with no
/// doors, and whether it `takes` carries.
fn worker(takes: bool) -> Machine {
    let both = BTreeMap::from([
        (Kind::Fence, doors(&[], &[], &[])),
        (Kind::Strict, doors(&[], &[], &[])),
    ]);
    Machine {
        worker: true,
        declared: Some(Declared {
            takes_carries: takes,
            ..declaring(Some(both))
        }),
        ..tern(None, Readiness::Ready)
    }
}

#[test]
fn a_worker_takes_a_carry_only_where_it_declares_it_does() {
    let here = declaring(Some(BTreeMap::from([
        (Kind::Fence, doors(&[], &[], &[])),
        (Kind::Strict, doors(&[], &[], &[])),
    ])));
    for kind in [Kind::Fence, Kind::Strict] {
        assert_eq!(
            firm(
                Some(kind),
                skiff(&here),
                "tern",
                Some(&worker(false)),
                &Guarded::of(&[])
            ),
            Err(
                "tern is a worker that doesn't declare it takes carries, so nothing is \
                     carried there (a worker is lent by a provider's link, reaches a guarded \
                     network, or leaves within 30 days; where the machine that judged this \
                     read no answer from its own node of the networks it guards, any network \
                     tern says, probes for or was found to reach counts as guarded, and the \
                     carry may be asked again once that machine's node answers)"
                    .to_owned()
            ),
            "a worker saying nothing takes no {kind} session"
        );
    }
    assert_eq!(
        firm(
            Some(Kind::Fence),
            skiff(&here),
            "tern",
            Some(&worker(true)),
            &Guarded::of(&[])
        ),
        Ok(()),
        "one that declares it takes a fenced session on ground as firm"
    );
    assert_eq!(
        firm(
            Some(Kind::Strict),
            skiff(&here),
            "tern",
            Some(&worker(true)),
            &Guarded::of(&[])
        ),
        Err(
            "tern is a worker, whose strict fence is its own word, so no node carries a \
                 strict session there"
                .to_owned()
        ),
        "but never a strict one"
    );
    let lent = Machine {
        worker: false,
        declared: Some(Declared {
            costs_money: true,
            reach: vec!["moorage".to_owned()],
            ..declaring(None)
        }),
        ..tern(None, Readiness::Ready)
    };
    assert_eq!(
        worker_takes(Some(Kind::Fence), "tern", &lent, &Guarded::of(&["moorage"])),
        Err(takes_none("tern")),
        "a machine that reaches what only a lent one does is a worker, whatever its link \
             says"
    );
    assert_eq!(
        worker_takes(
            Some(Kind::Strict),
            "tern",
            &tern(None, Readiness::Ready),
            &Guarded::of(&[])
        ),
        Ok(()),
        "one of the person's own machines is no worker"
    );
}

/// One of the person's own machines in the cloud: paid for, and saying
/// it lasts as long as time can, as a provider's machine made to stay
/// does, with the same fences as `here`.
fn in_the_cloud(fence: BTreeMap<Kind, Doors>) -> Machine {
    Machine {
        worker: false,
        declared: Some(Declared {
            costs_money: true,
            leaves_at: Some("9999-01-01T00:00:00Z".parse().expect("a time")),
            ..declaring(Some(fence))
        }),
        ..tern(None, Readiness::Ready)
    }
}

#[test]
fn a_machine_of_the_persons_in_the_cloud_takes_any_carry_on_ground_as_firm() {
    let fences = BTreeMap::from([
        (Kind::None, doors(&[], &[], &[])),
        (Kind::Fence, doors(&[], &[], &[])),
        (Kind::Strict, doors(&[], &[], &[])),
    ]);
    let here = declaring(Some(fences.clone()));
    let cloud = in_the_cloud(fences.clone());
    let now: jiff::Timestamp = "2026-11-26T15:00:00Z".parse().expect("a time");
    assert_eq!(
        Lent::at(&cloud, now, &Guarded::of(&[])),
        Lent::Not,
        "paid for, but no provider lent it"
    );
    for kind in [Kind::None, Kind::Fence, Kind::Strict] {
        assert_eq!(
            firm(
                Some(kind),
                skiff(&here),
                "tern",
                Some(&cloud),
                &Guarded::of(&[])
            ),
            Ok(()),
            "a {kind:?} session lands there under its own fence, as on any of the \
                 person's machines"
        );
    }
    assert!(
        firm(None, skiff(&here), "tern", Some(&cloud), &Guarded::of(&[])).is_err(),
        "one that doesn't say its fence is refused, as it is everywhere"
    );
    let looser = in_the_cloud(BTreeMap::from([(Kind::Fence, doors(&[], &[], &[]))]));
    assert!(
        firm(
            Some(Kind::Strict),
            skiff(&here),
            "tern",
            Some(&looser),
            &Guarded::of(&[])
        )
        .is_err(),
        "but never onto looser ground"
    );
    let mut gone = cloud.clone();
    gone.state = Readiness::Unreachable;
    assert!(
        firm(
            Some(Kind::Fence),
            skiff(&here),
            "tern",
            Some(&gone),
            &Guarded::of(&[])
        )
        .is_err(),
        "nor out of reach"
    );
    let mut lent = cloud.clone();
    lent.worker = true;
    assert_eq!(
        Lent::at(&lent, now, &Guarded::of(&[])),
        Lent::TakesNone,
        "one a provider's link lent is a worker still"
    );
    let mut leaving = cloud.clone();
    leaving.declared.as_mut().expect("declared").leaves_at =
        Some(now + jiff::SignedDuration::from_hours(24));
    assert_eq!(
        Lent::at(&leaving, now, &Guarded::of(&[])),
        Lent::TakesNone,
        "and one that leaves within the month, since a carried session lasts"
    );
    let leaving_in = |days: i64| {
        let mut one = cloud.clone();
        one.declared.as_mut().expect("declared").leaves_at =
            Some(now + jiff::SignedDuration::from_hours(24 * days));
        Lent::at(&one, now, &Guarded::of(&[]))
    };
    assert_eq!(
        leaving_in(29),
        Lent::TakesNone,
        "29 days is within the month"
    );
    assert_eq!(
        leaving_in(30),
        Lent::TakesNone,
        "30 days to the minute is within it too"
    );
    assert_eq!(leaving_in(31), Lent::Not, "31 days stays the month");
    let mut staying = cloud;
    staying.declared.as_mut().expect("declared").leaves_at = None;
    assert_eq!(
        Lent::at(&staying, now, &Guarded::of(&[])),
        Lent::Not,
        "one that names no time it leaves stays"
    );
}

#[test]
fn a_machine_its_node_names_for_agents_takes_any_carry_on_ground_as_firm() {
    let fences = BTreeMap::from([
        (Kind::None, doors(&[], &[], &[])),
        (Kind::Fence, doors(&[], &[], &[])),
        (Kind::Strict, doors(&[], &[], &[])),
    ]);
    let here = declaring(Some(fences.clone()));
    let now: jiff::Timestamp = "2026-11-26T17:00:00Z".parse().expect("a time");
    // Lent by a provider's link, leaving within the day, and named
    // for agents by its node.
    let mut machine = in_the_cloud(fences);
    machine.worker = true;
    let said = machine.declared.as_mut().expect("declared");
    said.leaves_at = Some(now + jiff::SignedDuration::from_hours(12));
    said.reach = vec!["experiments".to_owned(), "basin".to_owned()];
    assert_eq!(
        Lent::at(&machine, now, &Guarded::of(&[])),
        Lent::TakesNone,
        "unnamed, it is a worker that takes no carries"
    );
    machine.held_for = HeldFor::Agents;
    assert_eq!(
        Lent::at(&machine, now, &Guarded::of(&[])),
        Lent::Not,
        "named, it is a full place for sessions, with no word of its own"
    );
    for kind in [Kind::None, Kind::Fence, Kind::Strict] {
        assert_eq!(
            firm(
                Some(kind),
                skiff(&here),
                "tern",
                Some(&machine),
                &Guarded::of(&[])
            ),
            Ok(()),
            "a {kind:?} session lands there under its own fence"
        );
    }
    let mut cell = machine.clone();
    cell.declared.as_mut().expect("declared").reach = vec!["moorage".to_owned()];
    assert_eq!(
        Lent::at(&cell, now, &Guarded::of(&["moorage"])),
        Lent::TakesNone,
        "but one reaching a guarded network stays a worker, whatever its node names it"
    );
}

// #501's council (26 November): a room reaching a guarded network only by a
// probe, or as its node last reached, passed as the person's own.
#[test]
fn a_machine_reaching_a_guarded_network_by_a_probe_or_as_last_reached_stays_a_worker() {
    let guarded = Guarded::of(&["moorage"]);
    let now: jiff::Timestamp = "2026-11-26T17:00:00Z".parse().expect("a time");
    let mut machine = in_the_cloud(BTreeMap::new());
    machine.worker = true;
    machine.held_for = HeldFor::Agents;
    assert_eq!(
        Lent::at(&machine, now, &guarded),
        Lent::Not,
        "a room, reaching nothing"
    );
    let mut probed = machine.clone();
    probed.declared.as_mut().expect("declared").probes = BTreeMap::from([(
        "moorage".to_owned(),
        crate::declared::Probe::Connect("192.0.2.7:443".to_owned()),
    )]);
    assert_eq!(
        Lent::at(&probed, now, &guarded),
        Lent::TakesNone,
        "one that probes for a guarded network stays a worker"
    );
    let mut reached = machine.clone();
    reached.reached = BTreeMap::from([("moorage".to_owned(), true)]);
    assert_eq!(
        Lent::at(&reached, now, &guarded),
        Lent::TakesNone,
        "and so does one its node last reached one from"
    );
    let mut unreached = machine;
    unreached.reached = BTreeMap::from([("moorage".to_owned(), false)]);
    assert_eq!(
        Lent::at(&unreached, now, &guarded),
        Lent::Not,
        "while one that tried and failed to reach it, declaring no probe, is a room"
    );
}

/// What two judges make of `network`, each handed in turn what a
/// node started to guard `moorage` says, what a node that answered
/// `moorage` and `cove` says, what a node started to guard nothing
/// says, that no node stands behind it and that its node gave no
/// answer: whether a machine that declares it always
/// reaches `network`, and nothing else of itself, is held to a
/// worker's rules and is given a worker's standing by its own
/// word ([`Declared::held_as_worker`],
/// [`Declared::given_as_worker`]); and what a machine its node names
/// for agents is ([`Lent::at`]) that reaches it always, by a
/// probe, and as its node last reached it, and last what a machine
/// no link marks a worker is that says only that it reaches it.
fn judged(network: &str) -> Vec<((bool, bool), [Lent; 4])> {
    let now: jiff::Timestamp = "2026-12-11T17:00:00Z".parse().expect("a time");
    let said = Declared {
        reach: vec![network.to_owned()],
        ..Declared::default()
    };
    let mut machine = in_the_cloud(BTreeMap::new());
    machine.worker = true;
    machine.held_for = HeldFor::Agents;
    let (mut always, mut probed, mut reached) = (machine.clone(), machine.clone(), machine);
    always.declared.as_mut().expect("declared").reach = vec![network.to_owned()];
    probed.declared.as_mut().expect("declared").probes = BTreeMap::from([(
        network.to_owned(),
        crate::declared::Probe::Connect("192.0.2.7:443".to_owned()),
    )]);
    reached.reached = BTreeMap::from([(network.to_owned(), true)]);
    let mut unmarked = tern(None, Readiness::Ready);
    unmarked.declared = Some(said.clone());
    let machines = [always, probed, reached, unmarked];
    let answered = vec!["moorage".to_owned(), "cove".to_owned()];
    [
        crate::guarded::Guards::started_with(vec!["moorage".to_owned()])
            .word()
            .clone(),
        Guarded::asked(|_| Some(crate::wire::Response::Guarded(answered))),
        crate::guarded::Guards::started_with(Vec::new())
            .word()
            .clone(),
        Guarded::of_no_node(),
        Guarded::asked(|_| None),
    ]
    .iter()
    .map(|guarded| {
        let lent = |machine: &Machine| Lent::at(machine, now, guarded);
        let asked = (said.held_as_worker(guarded), said.given_as_worker(guarded));
        (asked, machines.each_ref().map(lent))
    })
    .collect()
}

// A lead's rulings of 11 and 12 December 2026: a node is started
// with the networks it guards, and two questions are asked of a
// machine that reaches one, never one. Is it held to a worker's
// rules: yes for each network its judge's node named, by its start
// or by its answer, and yes for any reach where that node gave no
// answer, since which it guards can't then be told. Is it given a
// worker's standing: only for a network the node named, so by no
// such network where the node gave no answer. One name is guarded
// besides, whatever a node says or doesn't, until every node's
// start names it: each judge holds and gives by it, which the
// guarded word's own cases hold, where that name is read and
// never spelt (`../../guarded/tests/named.rs`). A worker is kept
// from the person's own ground as a machine is held, and a carry
// takes a machine no link marks for a worker by the first
// question. Not run here: the other judges, each of which judges
// through one of these.
#[test]
fn a_reach_holds_a_machine_where_no_node_answers_and_gives_it_standing_only_by_a_guarded_name() {
    let named = ((true, true), [Lent::TakesNone; 4]);
    let unanswered = ((true, false), [Lent::TakesNone; 4]);
    let free = ((false, false), [Lent::Not; 4]);
    assert_eq!(
        judged("moorage"),
        vec![named, named, free, unanswered, unanswered],
        "a name the first was started with and the second answered: held and given by both, \
         neither by a node started to guard nothing, and held alone where none answered"
    );
    assert_eq!(
        judged("cove"),
        vec![free, named, free, unanswered, unanswered],
        "the second name of an answer, which the node started with one never said"
    );
    for near in ["basin", "moor", "Moorage", "moorage2"] {
        let all = judged(near);
        assert_eq!(
            all,
            vec![free, free, free, unanswered, unanswered],
            "{near}: no node said it, letter for letter, and one that gave no answer holds it"
        );
    }
}

// Our councils 000016 and 000017: a carry to a machine held as a
// worker for want of an answer was refused in words that gave three
// things that make a worker and not that one, so nobody refused so
// could tell the machine from a worker or know what to wait for.
// The judge that refuses it says whose answer was missing, what
// then counts as guarded and that the carry may be asked again; a
// judge whose node answered that it guards nothing refuses no such
// carry.
#[test]
fn a_carry_to_a_machine_that_says_a_reach_is_refused_where_no_node_answered_and_not_by_none() {
    let mut tern = tern(None, Readiness::Ready);
    tern.declared = Some(Declared {
        reach: vec!["cove".to_owned()],
        ..Declared::default()
    });
    assert_eq!(
        worker_takes(None, "tern", &tern, &Guarded::of(&[])),
        Ok(()),
        "one of the person's own to a node that guards nothing"
    );
    let refused = worker_takes(None, "tern", &tern, &Guarded::of_no_node());
    let cause = "where the machine that judged this read no answer from its own node of the \
                 networks it guards, any network tern says, probes for or was found to reach \
                 counts as guarded, and the carry may be asked again once that machine's node \
                 answers)";
    assert!(
        matches!(&refused, Err(why) if why.ends_with(cause)),
        "refused where no node answered, by that cause: {refused:?}"
    );
}

#[test]
fn a_machine_probing_for_a_guarded_network_in_a_later_builds_way_stays_a_worker() {
    let now: jiff::Timestamp = "2026-11-26T17:00:00Z".parse().expect("a time");
    let mut machine = in_the_cloud(BTreeMap::new());
    machine.worker = true;
    machine.held_for = HeldFor::Agents;
    let said = serde_json::json!({
        "reach": [], "outlives": [], "costs_money": false, "taints": [],
        "probes": {"moorage": {"ping": "192.0.2.7"}},
    });
    let heard: Declared = serde_json::from_value(said).expect("it reads");
    machine.declared.as_mut().expect("declared").probes = heard.probes;
    assert_eq!(
        Lent::at(&machine, now, &Guarded::of(&["moorage"])),
        Lent::TakesNone,
        "its probe keeps its name, whatever its kind"
    );
}

#[test]
fn a_machine_that_declares_nothing_is_a_worker_taking_none_until_it_does() {
    let now: jiff::Timestamp = "2026-11-26T17:00:00Z".parse().expect("a time");
    let mut machine = in_the_cloud(BTreeMap::new());
    machine.worker = true;
    machine.held_for = HeldFor::Agents;
    machine.declared = None;
    assert_eq!(
        Lent::at(&machine, now, &Guarded::of(&[])),
        Lent::TakesNone,
        "what it reaches can't be told, so it keeps the worker's rules"
    );
}

#[test]
fn a_carry_is_kept_in_the_log_wherever_a_providers_link_lent_the_machine() {
    let now: jiff::Timestamp = "2026-11-26T17:00:00Z".parse().expect("a time");
    let ours = in_the_cloud(BTreeMap::new());
    assert_eq!(
        Lent::at(&ours, now, &Guarded::of(&[])),
        Lent::Not,
        "the person's own"
    );
    assert!(!kept_as_lent(&ours, &Guarded::of(&[])), "keeps no line");
    let mut machine = ours.clone();
    machine.worker = true;
    machine.held_for = HeldFor::Agents;
    assert_eq!(
        Lent::at(&machine, now, &Guarded::of(&[])),
        Lent::Not,
        "a room, as a carry counts it"
    );
    assert!(
        kept_as_lent(&machine, &Guarded::of(&[])),
        "keeps one, since a provider's link lent it"
    );
    let mut worker = machine;
    worker.held_for = HeldFor::AsBooked;
    assert!(kept_as_lent(&worker, &Guarded::of(&[])), "as a worker does");
}
