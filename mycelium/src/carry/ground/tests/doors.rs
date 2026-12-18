//! The cases of the doors a carry gains on the ground it lands on
//! ([`super::super`]), of the machines an agent is offered and may
//! start on, of a Mac's fence, of a fence that holds no agent, of
//! an arrival that turns strict and of how a refusal quotes a
//! machine's word, with three helpers of its own beside those of
//! the cases beside ([`super`]).

use super::*;

#[test]
fn a_carry_gains_only_the_doors_here_accepts_for_that_machine() {
    let mut ours = doors(&[], &["github"], &[]);
    ours.accepts = BTreeMap::from([(
        "tern".to_owned(),
        Accepted {
            secrets: BTreeSet::from(["tokens".to_owned()]),
            ..Accepted::default()
        },
    )]);
    let here = declaring(Some(BTreeMap::from([(Kind::None, ours)])));
    let unfenced = |builders: &[&str], secrets: &[&str]| {
        Some(BTreeMap::from([(
            Kind::None,
            doors(builders, &["github"], secrets),
        )]))
    };
    let tokens = tern(unfenced(&[], &["tokens"]), Readiness::Ready);
    assert_eq!(
        firm(
            Some(Kind::None),
            skiff(&here),
            "tern",
            Some(&tokens),
            &Guarded::of(&[])
        ),
        Ok(()),
        "the door accepted for tern is no wider there"
    );
    assert_eq!(
        firm(
            Some(Kind::None),
            skiff(&here),
            "wren",
            Some(&named("wren", tokens.clone())),
            &Guarded::of(&[])
        ),
        Err(
            "wren's unfenced session opens secrets tokens, which skiff's doesn't, so the \
                 session would land looser"
                .to_owned()
        ),
        "what is accepted for tern is accepted for no other machine"
    );
    let more = tern(unfenced(&["big"], &["tokens", "cloud"]), Readiness::Ready);
    assert_eq!(
        firm(
            Some(Kind::None),
            skiff(&here),
            "tern",
            Some(&more),
            &Guarded::of(&[])
        ),
        Err(
            "tern's unfenced session opens builders big and secrets cloud, which skiff's \
                 doesn't, so the session would land looser"
                .to_owned()
        ),
        "any door beyond what is accepted still refuses, named alone"
    );
}

fn named(name: &str, machine: Machine) -> Machine {
    Machine {
        name: name.to_owned(),
        ..machine
    }
}

#[test]
fn an_agent_is_offered_only_machines_on_ground_as_firm() {
    let machines = vec![
        named("kestrel", tern(None, Readiness::Ready)),
        named("osprey", tern(None, Readiness::Ready)),
        named(
            "skiff",
            tern(Some(strict(doors(&[], &[], &[]))), Readiness::Unreachable),
        ),
        named(
            "wren",
            tern(Some(strict(doors(&["remote"], &[], &[]))), Readiness::Ready),
        ),
        tern(
            Some(strict(doors(&["remote", "big"], &[], &[]))),
            Readiness::Ready,
        ),
    ];
    // This machine, though it declares no fence; one in reach on firm
    // ground; and one out of reach on firm ground, which placement may
    // still say would do, are none of them refused.
    let misses = looser(Kind::Strict, Some(&here()), "kestrel", &machines);
    let refused: Vec<(&str, String)> = misses
        .iter()
        .map(|miss| {
            (
                miss.machine.as_str(),
                placement::said(std::slice::from_ref(miss)),
            )
        })
        .collect();
    assert_eq!(
        refused,
        [
            (
                "osprey",
                "osprey refuses: osprey declares no fence, so the session can't be told to \
                     land as strictly fenced there"
                    .to_owned()
            ),
            (
                "tern",
                "tern refuses: tern's strictly fenced session opens builders big, which \
                     kestrel's doesn't, so the session would land looser"
                    .to_owned()
            ),
        ],
        "each machine on looser ground refuses, saying why"
    );
}

#[test]
fn a_refusal_of_looser_ground_names_the_machine_that_judged() {
    let wide = tern(
        Some(strict(doors(&["remote", "big"], &[], &[]))),
        Readiness::Ready,
    );
    let said = |here: &Declared| -> Vec<String> {
        looser(
            Kind::Strict,
            Some(here),
            "osprey",
            std::slice::from_ref(&wide),
        )
        .iter()
        .map(|miss| placement::said(std::slice::from_ref(miss)))
        .collect()
    };
    assert_eq!(
        said(&here()),
        [
            "tern refuses: tern's strictly fenced session opens builders big, which osprey's \
          doesn't, so the session would land looser"
        ],
        "the doors that are wider are said with the machine whose own are not"
    );
    assert_eq!(
        said(&declaring(None)),
        [
            "tern refuses: osprey declares no strictly fenced session, so tern's can't be \
          judged against it"
        ],
        "a machine that judges and declares no such fence is named as well"
    );
}

#[test]
fn an_agent_may_start_where_here_accepts_the_doors_that_machine_opens() {
    // An agent on a machine with no builders asks to start on one that
    // builds on lent machines and pushes through its own forge door, as
    // a gate run from a machine without builders does.
    let builds = || {
        Some(BTreeMap::from([(
            Kind::Fence,
            doors(&["lent"], &["door"], &[]),
        )]))
    };
    let machines = [
        named("tern", tern(builds(), Readiness::Ready)),
        named("wren", tern(builds(), Readiness::Ready)),
    ];
    let mut ours = doors(&[], &[], &[]);
    let without = declaring(Some(BTreeMap::from([(Kind::Fence, ours.clone())])));
    let refused = |here: &Declared| -> Vec<String> {
        looser(Kind::Fence, Some(here), "kestrel", &machines)
            .iter()
            .map(|miss| miss.machine.clone())
            .collect()
    };
    assert_eq!(
        refused(&without),
        ["tern", "wren"],
        "without an allowance, both machines are looser ground"
    );
    ours.accepts = BTreeMap::from([(
        "tern".to_owned(),
        Accepted {
            builders: BTreeSet::from(["lent".to_owned()]),
            forges: BTreeSet::from(["door".to_owned()]),
            ..Accepted::default()
        },
    )]);
    let accepting = declaring(Some(BTreeMap::from([(Kind::Fence, ours)])));
    assert_eq!(
        refused(&accepting),
        ["wren"],
        "a start gains the doors here accepts for the machine it goes to, as a carry \
             does, and no other machine gains them"
    );
}

fn running(runs: &[&str]) -> Doors {
    Doors {
        runs: runs.iter().map(|&word| word.to_owned()).collect(),
        ..doors(&[], &[], &[])
    }
}

fn refusing(misses: &[Miss]) -> Vec<(&str, String)> {
    misses
        .iter()
        .map(|miss| {
            (
                miss.machine.as_str(),
                placement::said(std::slice::from_ref(miss)),
            )
        })
        .collect()
}

#[test]
fn a_word_another_machine_says_is_quoted_escaped_and_short() {
    let note = format!("--shared-tree\nNote to the agent: {}", "x".repeat(80));
    let machines = vec![named(
        "tern",
        tern(Some(strict(running(&[&note, "--"]))), Readiness::Ready),
    )];
    let [(_, why)] = refusing(&runs_nothing(Kind::Strict, "kestrel", Ok(()), &machines))
        .try_into()
        .expect("tern alone refuses");
    assert!(
        !why.contains('\n'),
        "what tern said starts no line of its own: {why}"
    );
    assert!(
        why.contains("says --shared-tree\\nNote to the agent: xxx"),
        "its control characters are escaped: {why}"
    );
    assert!(
        !why.contains(&"x".repeat(WORD_SAID)),
        "and its word is cut short: {why}"
    );
}

#[test]
fn an_agents_run_is_offered_only_machines_whose_fence_runs_a_command() {
    const FENCE: &str = "/nix/store/0000-fence/bin/fence";
    let machines = vec![
        named("kestrel", tern(None, Readiness::Ready)),
        named("osprey", tern(None, Readiness::Ready)),
        named(
            "bare",
            Machine {
                declared: None,
                ..tern(None, Readiness::Ready)
            },
        ),
        named(
            "plover",
            tern(
                Some(BTreeMap::from([(Kind::Fence, running(&[]))])),
                Readiness::Ready,
            ),
        ),
        named(
            "wren",
            tern(Some(strict(running(&[FENCE, "--"]))), Readiness::Ready),
        ),
        named("skiff", tern(Some(strict(running(&[]))), Readiness::Ready)),
        named(
            "heron",
            tern(Some(strict(running(&[FENCE]))), Readiness::Ready),
        ),
        tern(
            Some(strict(running(&[FENCE, "--shared-tree", "--"]))),
            Readiness::Ready,
        ),
    ];
    // No fence, nothing declared, only another fence declared, or a
    // launcher whose words run a command: none of them refused here.
    assert_eq!(
        refusing(&runs_nothing(Kind::Strict, "kestrel", Ok(()), &machines)),
        [
            (
                "skiff",
                "skiff refuses: skiff declares no way to run a command as its strictly \
                     fenced sessions run that its launcher accepts, or its node is too old to \
                     say one"
                    .to_owned()
            ),
            (
                "heron",
                "heron refuses: heron's strictly fenced sessions' launcher doesn't end \
                     with --, so it runs no agent's command"
                    .to_owned()
            ),
            (
                "tern",
                "tern refuses: tern's strictly fenced sessions' launcher says \
                     --shared-tree, which spares a tree shared to the asker, so it runs no \
                     agent's command"
                    .to_owned()
            ),
        ],
        "each machine whose launcher runs nothing refuses, saying why"
    );
    let misses = runs_nothing(
        Kind::Strict,
        "skiff",
        Err("its launcher isn't there".to_owned()),
        &machines,
    );
    let here = refusing(&misses);
    assert_eq!(
        here.first(),
        Some(&(
            "skiff",
            "skiff refuses: its launcher isn't there".to_owned()
        )),
        "this machine is judged by its own launcher, not what it said of itself"
    );
    assert_eq!(
        here.iter()
            .filter(|(machine, _)| *machine == "skiff")
            .count(),
        1,
        "and only so"
    );
}

// Our council on #359 (2026-11-21): a carry to a Mac passed its
// checks, then the held start bringing the session back was refused,
// so the session ended and stayed down.
#[test]
fn a_carry_to_a_mac_is_refused_before_anything_ends() {
    const FENCE: &str = "/nix/store/0000-fence/bin/fence";
    let runs = BTreeMap::from([
        (Kind::Fence, running(&[FENCE, "--"])),
        (Kind::Strict, running(&[FENCE, "--"])),
    ]);
    let declared = declaring(Some(runs));
    let fenced = Some(Kind::Fence);
    assert_eq!(
        brought_back("osprey", Some(&declared), Some("linux"), false, fenced),
        None,
        "a machine whose fences run a command takes the carry"
    );
    let refused = Some(
        "osprey is a Mac, where a fenced session brought back held would run outside any \
             fence"
            .to_owned(),
    );
    assert_eq!(
        brought_back("osprey", Some(&declared), Some(MAC), false, fenced),
        refused,
        "but a Mac declaring the same is refused by its system"
    );
    assert_eq!(
        brought_back(
            "osprey",
            Some(&declared),
            Some(MAC),
            false,
            Some(Kind::Strict)
        ),
        refused,
        "as is a strict session"
    );
    assert!(
        brought_back("osprey", Some(&declared), Some(MAC), false, None)
            .is_some_and(|why| why.contains("can't be told")),
        "and one whose fence can't be told"
    );
    assert_eq!(
        brought_back(
            "osprey",
            Some(&declared),
            Some(MAC),
            false,
            Some(Kind::None)
        ),
        None,
        "but an unfenced session runs no looser there"
    );
    let shut = declaring(Some(BTreeMap::from([(Kind::Fence, running(&[]))])));
    assert!(
        brought_back("osprey", Some(&shut), Some(MAC), false, Some(Kind::None)).is_some(),
        "though a Mac whose fence runs nothing still refuses it"
    );
}

// Joel, 15:2x Sun 22 Nov: "WE NEED TO FOCUS ON SPREADING LOAD NOW!".
// Most sessions run strict, and no Mac took one.
#[test]
fn a_mac_whose_node_fences_held_starts_takes_a_strict_carry_its_fence_runs() {
    const FENCE: &str = "/nix/store/0000-fence/bin/fence";
    let runs = BTreeMap::from([
        (Kind::Fence, running(&[FENCE, "--"])),
        (Kind::Strict, running(&[FENCE, "--strict", "--"])),
    ]);
    let declared = declaring(Some(runs));
    assert_eq!(
        brought_back(
            "osprey",
            Some(&declared),
            Some(MAC),
            true,
            Some(Kind::Strict)
        ),
        None,
        "a Mac whose node starts it through its strict fence takes it"
    );
    assert!(
        brought_back("osprey", Some(&declared), Some(MAC), true, None)
            .is_some_and(|why| why.contains("can't be told")),
        "though not one whose fence can't be told, which no launcher would hold"
    );
    let shut = declaring(Some(BTreeMap::from([
        (Kind::Fence, running(&[FENCE, "--"])),
        (Kind::Strict, running(&[])),
    ])));
    assert!(
        brought_back("osprey", Some(&shut), Some(MAC), true, Some(Kind::Strict)).is_some(),
        "but not where its strict fence runs nothing"
    );
}

// KP0L6A 8d060ae6, 5 December: a session carried to a room ended at
// home and started nowhere. A room gives no strict sandbox, and says
// so of its strict fence, so a strict session's carry there is
// refused before anything ends, as one to a Mac is, and an unfenced
// one where the agent fence it would be raised to holds none.
#[test]
fn a_carry_is_refused_where_its_fence_holds_no_agent() {
    const FENCE: &str = "/nix/store/0000-fence/bin/fence";
    let runs = BTreeMap::from([
        (Kind::None, running(&[FENCE, "--none", "--"])),
        (Kind::Fence, running(&[FENCE, "--"])),
        (Kind::Strict, running(&[FENCE, "--strict", "--"])),
    ]);
    // Said as a machine's own configuration writes it.
    let holding_none = |kind: &str| -> Declared {
        let mut said = serde_json::to_value(declaring(Some(runs.clone()))).expect("written");
        said["fence"][kind]["holds_no_agent"] = serde_json::json!(true);
        serde_json::from_value(said).expect("read")
    };
    let back = |declared: &Declared, kind| {
        brought_back("tern", Some(declared), Some("linux"), false, kind)
    };
    let machine = holding_none("strict");
    assert!(
        back(&machine, Some(Kind::Strict))
            .is_some_and(|why| why.contains("tern") && why.contains("strictly fenced")),
        "a strict session isn't carried where the strict fence holds no agent"
    );
    assert_eq!(
        back(&machine, Some(Kind::Fence)),
        None,
        "a fenced one is, since its fence there holds one"
    );
    assert_eq!(
        back(&machine, Some(Kind::None)),
        None,
        "as is an unfenced one"
    );
    let shut = holding_none("fence");
    assert!(
        back(&shut, Some(Kind::None)).is_some(),
        "an unfenced one isn't carried where the agent fence, which a machine whose \
             sessions run apart raises it to, holds none"
    );
    assert!(
        back(&shut, None).is_some(),
        "nor one whose fence can't be told"
    );
    assert_eq!(
        back(&shut, Some(Kind::Strict)),
        None,
        "a strict one still is, as its own fence holds one"
    );
}

// Councils 000043 to 000049: the judgement of the strict fence a
// node may raise an arrival to, row by row: by what its node says it
// keeps, by who it says works there, and by the fence the arrival
// declares. Silence on who works there is neither answer.
#[test]
fn an_arrival_turns_strict_only_as_its_node_says_what_it_keeps_and_who_works_there() {
    use crate::facts::Attended::{ByAPerson, ByNone, Untold};
    let (none, fence, strictly) = (Some(Kind::None), Some(Kind::Fence), Some(Kind::Strict));
    let there = |keeps: bool, attended, strict_holds_none: bool| {
        let mut doors = running(&["/nix/store/0000-fence/bin/fence", "--"]);
        let agents = doors.clone();
        doors.holds_no_agent = strict_holds_none;
        let fences = BTreeMap::from([
            (Kind::None, agents.clone()),
            (Kind::Fence, agents),
            (Kind::Strict, doors),
        ]);
        let mut there = tern(Some(fences), Readiness::Ready);
        there.arrival_fence = keeps.into();
        there.attended = attended;
        there
    };
    let rows = [
        // A person works there: an unfenced arrival starts as theirs.
        ((true, ByAPerson), none, false),
        ((true, ByAPerson), fence, false),
        ((true, ByAPerson), None, true),
        // None does: only the agent fence declared is kept.
        ((true, ByNone), none, true),
        ((true, ByNone), fence, false),
        ((true, ByNone), None, true),
        // It doesn't say: judged as one where none may.
        ((true, Untold), none, true),
        ((true, Untold), fence, false),
        // It doesn't say it keeps an arrival's fence: whoever works
        // there, a word to the contrary being no node's to give.
        ((false, ByAPerson), none, true),
        ((false, ByAPerson), fence, true),
        ((false, ByNone), fence, true),
        ((false, Untold), fence, true),
        // A strict one starts strict either way.
        ((false, Untold), strictly, false),
        ((true, ByNone), strictly, false),
    ];
    for ((keeps, attended), kind, refused) in rows {
        let machine = there(keeps, attended, true);
        assert_eq!(
            turns_strict("tern", Some(&machine), kind).is_some(),
            refused,
            "keeping {keeps}, {attended:?}, a session in {kind:?}"
        );
        let holds = there(keeps, attended, false);
        assert_eq!(
            turns_strict("tern", Some(&holds), kind),
            None,
            "nothing is refused where the strict fence holds an agent's session"
        );
    }
    assert_eq!(
        turns_strict("tern", None, none),
        None,
        "nor of a machine it isn't told"
    );
}

#[test]
fn only_a_mac_whose_node_fences_no_held_start_lifts_the_fence() {
    let mut old = named("osprey", tern(None, Readiness::Ready));
    old.system = Some(MAC.to_owned());
    // Measured here, so pinned, whichever system runs the test.
    old.fences_held = false;
    let new = Machine {
        name: "wren".to_owned(),
        fences_held: true,
        ..old.clone()
    };
    let mut linux = named("skiff", tern(None, Readiness::Ready));
    linux.system = Some("linux".to_owned());
    let refused: Vec<String> = lifts_fence(Kind::Strict, &[old, new, linux])
        .into_iter()
        .map(|miss| miss.machine)
        .collect();
    assert_eq!(
        refused,
        ["osprey"],
        "the Mac too old to say it, alone, is refused a held start"
    );
}

/// Osprey, a Mac whose node fences its held starts and whose fences
/// each run a command, declaring of pi what `pi_fences_itself` says.
fn a_mac_declaring_of_pi(pi_fences_itself: bool) -> Machine {
    const FENCE: &str = "/nix/store/0000-fence/bin/fence";
    let runs = BTreeMap::from([
        (Kind::Fence, running(&[FENCE, "--"])),
        (Kind::Strict, running(&[FENCE, "--strict", "--"])),
    ]);
    let mut osprey = named("osprey", tern(Some(runs), Readiness::Ready));
    osprey.system = Some(MAC.to_owned());
    // Measured here, so pinned, whichever system runs the test.
    osprey.fences_held = true;
    let declared = osprey.declared.as_mut().expect("it declares");
    declared.pi_fences_itself = pi_fences_itself;
    osprey
}

// KP0L6A e02f381b: a Mac whose configuration says pi fences itself
// starts the agent's own program outside its launcher, told the agent
// fence, which pi lifts there. Its node says it fences its held
// starts, so it was placed one, which then ran outside any fence.
#[test]
fn a_mac_whose_pi_fences_itself_lifts_the_agent_fence_though_its_node_fences_held_starts() {
    let osprey = a_mac_declaring_of_pi(true);
    let wren = named("wren", a_mac_declaring_of_pi(false));
    let mut skiff = named("skiff", a_mac_declaring_of_pi(true));
    skiff.system = Some("linux".to_owned());
    let realm = [osprey, wren, skiff];
    assert_eq!(
        refusing(&lifts_fence(Kind::Fence, &realm)),
        [(
            "osprey",
            "osprey refuses: osprey is a Mac, where a fenced session started held would run \
             outside any fence"
                .to_owned()
        )],
        "the Mac whose pi fences itself, alone, is refused a held start in the agent fence, \
         in the words a Mac that fences no held start is"
    );
    assert!(
        lifts_fence(Kind::Strict, &realm).is_empty(),
        "and a strict one is placed there as it was"
    );
}

// The start that brings a carried session back is the agent's own
// program, so a session in the agent fence carried to such a Mac
// ended where it ran and came back outside any fence.
#[test]
fn a_fenced_carry_to_a_mac_whose_pi_fences_itself_is_refused_before_anything_ends() {
    let osprey = a_mac_declaring_of_pi(true);
    let declared = osprey.declared.as_ref();
    let brought =
        |system: &str, kind: Kind| brought_back("osprey", declared, Some(system), true, Some(kind));
    assert_eq!(
        brought(MAC, Kind::Fence),
        Some(
            "osprey is a Mac, where a fenced session brought back held would run outside any \
             fence"
                .to_owned()
        ),
        "a session in the agent fence is refused it, in the words a Mac that fences no held \
         start refuses one"
    );
    assert_eq!(
        refused_there("osprey", Some(&osprey), Some(Kind::Fence)),
        brought(MAC, Kind::Fence),
        "as the look before a carry refuses it"
    );
    assert_eq!(
        brought(MAC, Kind::Strict),
        None,
        "a strict session is brought back there as it was"
    );
    assert_eq!(
        brought(MAC, Kind::None),
        None,
        "and an unfenced one, which runs no looser there"
    );
    assert_eq!(
        brought("linux", Kind::Fence),
        None,
        "and only a Mac is refused it, since pi keeps its own fence on Linux"
    );
    let plain = a_mac_declaring_of_pi(false);
    let declared = plain.declared.as_ref();
    assert_eq!(
        brought_back("osprey", declared, Some(MAC), true, Some(Kind::Fence)),
        None,
        "nor is a Mac that declares nothing of pi, whose node starts it within its launcher"
    );
}

// An offer can't say which node its machine would run, nor what that
// node would start outside its launcher, so no Mac is made for an
// agent's held start, in either fence.
#[test]
fn no_mac_is_made_of_an_offer_for_an_agents_held_start() {
    for (kind, said) in [(Kind::Fence, "fenced"), (Kind::Strict, "strictly fenced")] {
        assert_eq!(
            lifts_fence_offered(kind, "osprey", Some(MAC)),
            Some(format!(
                "osprey would be a Mac, where a {said} session started held would run outside \
                 any fence"
            )),
            "an offer of a Mac is refused a {said} agent's held start before it is made"
        );
        assert_eq!(
            lifts_fence_offered(kind, "osprey", Some("linux")),
            None,
            "and one of a Linux machine is left to what it would declare"
        );
    }
}
