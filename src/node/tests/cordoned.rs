//! The tests of a node given a cordon file (`--cordon`): where its new
//! work goes while the file names a machine, as the node itself places
//! it, past what `demand/cordon.rs` holds of the file alone.

use super::*;
use crate::declared::{Effect, Taint};
use crate::node::demand;
use crate::placement::CORDONED;

/// A node of the realm `work` on skiff given the cordon file `cordon`,
/// its book kept in `dir`.
fn given_a_cordon(dir: &Path, cordon: &Path) -> Shared<Memory> {
    let mut given = bare("/nowhere/steer".into(), None);
    given.book = Book::at(dir.join("made.jsonl")).of_realm("work");
    // Skiff says something of itself, if nothing in particular, so a
    // taint given it would have a word to ride on.
    let declared = json!({"reach": [], "outlives": [], "costs_money": false, "taints": []});
    fs::write(dir.join("declared.json"), declared.to_string()).expect("written");
    given.declared = dir.join("declared.json");
    given.demand = demand::Given {
        cordon: Some(cordon.to_owned()),
        ..demand::Given::default()
    };
    let membership = Realm {
        name: "work".to_owned(),
        machine: "skiff".to_owned(),
    };
    let (to_dial, _) = mpsc::unbounded_channel();
    let (shared, _) = Shared::of(
        Memory::default(),
        (membership.hello(), "/nowhere/node".into()),
        given,
        to_dial,
    );
    shared
}

/// `name` as it says itself now: reaching basin, heard with room, with
/// `free` GiB of its 64 available and its processors pressed `cpu`
/// percent.
fn heard_now(name: &str, free: u64, cpu: f64) -> facts::Machine {
    let mut machine = placement::tests::machine(name, "linux", free, &["basin"]);
    let room = machine.room.as_mut().expect("a room");
    room.said_at = jiff::Timestamp::now().to_string();
    placement::tests::pressed(machine, cpu)
}

/// Keeps what `idle` and `loaded` say now in `shared`'s store: the
/// first idle, the second loaded within its room.
fn idle_and_loaded(shared: &Shared<Memory>, idle: &str, loaded: &str) {
    for said in [heard_now(idle, 60, 0.0), heard_now(loaded, 4, 70.0)] {
        shared.store.put_machine(&said).expect("its word is kept");
    }
}

/// Writes `file` as a packer does: whole, as written now, naming
/// `machines`, with no write bit but its owner's.
fn cordon_naming(file: &Path, machines: &[&str]) {
    use std::os::unix::fs::PermissionsExt as _;
    let at = jiff::Timestamp::now().to_string();
    let said = json!({"v": 1, "at": at, "cordoned": machines});
    fs::write(file, said.to_string()).expect("written");
    fs::set_permissions(file, fs::Permissions::from_mode(0o644)).expect("set");
}

/// Whether `machine` carries a taint by the cordon's key.
fn carries_the_cordon(machine: &facts::Machine) -> bool {
    let taints = machine.declared.iter().flat_map(|said| said.taints.iter());
    taints.into_iter().any(|taint| taint.key == CORDONED)
}

// KP0L6A's ruling on the packer's acting loop (2026-12-06): the machine
// a held verdict names is cordoned, so nothing new lands there while
// another machine fits, and no session is moved. DU4LUY's council on
// the first shape of this: its machines were unheard, so nothing held
// that the cordon turns work from the idle machine to a loaded one.
#[test]
fn a_cordoned_machine_takes_no_new_work_while_another_heard_with_room_fits() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let cordon = dir.path().join("cordon.json");
    let shared = given_a_cordon(dir.path(), &cordon);
    let person = Admits::Asker(made::PERSON.to_owned());
    // Skiff says nothing of basin, so only the two rooms fit.
    let basin = work(vec![Need::Reach("basin".to_owned())]);
    let decided = |work: &Work| {
        let ground = (Counts::Never, None, Screen::Ground);
        let (decision, _) = shared.decided(work, ground.0, ground.1, ground.2, &person);
        let landed = match &decision.placement {
            Placement::Placed { machine, .. } => Some(machine.clone()),
            _ => None,
        };
        let judged = |name: &str| {
            let one = decision.judged.iter().find(|one| one.machine == name);
            one.map(|one| (one.cordoned, one.chance > 0.0))
        };
        (landed, judged("harbour"), judged("tern"))
    };

    // By hand: with the cordon's taint never given in `others`, this
    // leg fails.
    for (cordoned, other) in [("harbour", "tern"), ("tern", "harbour")] {
        idle_and_loaded(&shared, cordoned, other);
        cordon_naming(&cordon, &[cordoned]);
        let (landed, harbour, tern) = decided(&basin);
        let (idle, loaded) = if cordoned == "harbour" {
            (harbour, tern)
        } else {
            (tern, harbour)
        };
        assert_eq!(
            (landed.as_deref(), idle, loaded),
            (Some(other), Some((true, false)), Some((false, true))),
            "with {cordoned} cordoned and idle, work both fit goes to {other}, \
             loaded within its room, and never to {cordoned}"
        );

        // By hand: with the cordon given as `never`, this leg fails.
        let mut on_it = basin.clone();
        on_it.needs.push(Need::Machine(cordoned.to_owned()));
        let (landed, ..) = decided(&on_it);
        assert_eq!(
            landed.as_deref(),
            Some(cordoned),
            "work naming {cordoned} still goes to it"
        );

        // By hand: with the taint given by another key than the one a
        // start tolerates, this leg fails.
        let mut tolerant = basin.clone();
        tolerant.tolerates.push("cordoned".to_owned());
        let (landed, harbour, tern) = decided(&tolerant);
        let idle = if cordoned == "harbour" { harbour } else { tern };
        assert_eq!(
            (landed.is_some(), idle),
            (true, Some((false, true))),
            "work that tolerates `cordoned` weighs {cordoned} as any machine"
        );
    }
    let said = crate::lines::said();
    let named = |name: &str| {
        let words = format!("cordon.json names {name}, to be given new work only");
        said.iter().filter(|line| line.contains(&words)).count()
    };
    assert_eq!(
        (named("harbour"), named("tern")),
        (1, 1),
        "the journal says each machine cordoned once, placed as often: {said:?}"
    );
}

// KP0L6A's third condition for the loop switching on at home
// (2026-12-07): `mycelium balance`, which reads the machines its node
// answers with, says which machine new work is kept off and why.
#[test]
fn the_balance_of_a_nodes_machines_says_which_one_its_cordon_keeps_new_work_off() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let cordon = dir.path().join("cordon.json");
    let shared = given_a_cordon(dir.path(), &cordon);
    idle_and_loaded(&shared, "harbour", "tern");
    // Council 000120: both linked in this run, or the answer says each
    // out of reach and the reading weighs neither.
    let linked = jiff::Timestamp::now().as_millisecond();
    for name in ["harbour", "tern"] {
        shared.store.mark_linked(name, linked).expect("marked");
    }
    // Council 000119: as the node answers `machines`, which is what
    // `mycelium balance` asks, and not as it weighs them itself: the
    // answer is those marked as heard and as a carry reads them.
    let shown = || {
        let Ok(Response::Machines(mut answered)) = shared.answer(Request::Machines) else {
            panic!("the node answers with its machines");
        };
        // Council 000121: the two it was given alone, since this
        // machine's own facts are measured on whatever runs the test.
        answered.retain(|one| ["harbour", "tern"].contains(&one.name.as_str()));
        let reading = crate::balance::read(&answered, &[], jiff::Timestamp::now());
        crate::balance::said(&reading, "work", crate::swarm::WHOLE, false)
    };
    let before = shown();
    assert!(
        before.contains("\n  harbour ") && !before.contains("cordoned"),
        "with no file, the balance of what the node answers says no cordon:\n{before}"
    );
    cordon_naming(&cordon, &["harbour"]);
    let after = shown();
    let kept_off = "cordoned: new work is kept off harbour while another machine fits as \
                    well, since the cordon file names it\n";
    assert!(
        after.contains(kept_off) && after.matches("\ncordoned: ").count() == 1,
        "with the file naming harbour it says so, of harbour alone:\n{after}"
    );
    // Both are weighed, the idle one cordoned, which is the realm a
    // packer makes: the lean to it is said as the cordon keeps it.
    let lean = "which would lean new work to harbour, but it is cordoned, so new work goes \
                there only where no other machine fits as well\n";
    assert!(
        !after.contains("not ready") && after.contains(lean),
        "heard and weighed, the imbalance says no plain lean to harbour:\n{after}"
    );
}

// KP0L6A's second bound: a cordon never causes a make. A machine is made
// only for work no machine takes ([`Shared::placed`]), and a start goes
// to the cloud instead only where it is placed past a machine's room, so
// work only the cordoned machine fits must be placed there, neither
// pending nor refused nor past its room. Council 000009: this holds
// the decision a make follows from and asks no provider, which its
// name said it did, so it is named for what it holds.
#[test]
fn work_only_a_cordoned_machine_fits_is_placed_on_it_and_not_past_its_room() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let cordon = dir.path().join("cordon.json");
    let shared = given_a_cordon(dir.path(), &cordon);
    idle_and_loaded(&shared, "harbour", "tern");
    cordon_naming(&cordon, &["harbour"]);

    // By hand: given as `never`, or to each machine, this leg fails.
    let weighed = shared.others();
    let effects: Vec<_> = weighed
        .iter()
        .filter_map(|one| one.declared.as_ref().map(|said| (&one.name, said)))
        .flat_map(|(name, said)| said.taints.iter().map(move |taint| (name, taint)))
        .filter(|(_, taint)| taint.key == CORDONED)
        .map(|(name, taint)| (name.as_str(), taint.effect))
        .collect();
    assert_eq!(
        effects,
        [("harbour", Effect::PreferNot)],
        "harbour alone is weighed as cordoned, which only prefers not"
    );

    // Tern refuses the work outright, so only harbour fits it.
    let mut tern = heard_now("tern", 4, 70.0);
    tern.declared.as_mut().expect("declared").taints = vec![Taint {
        key: "fleets".to_owned(),
        effect: Effect::Never,
        why: "no fleets here".to_owned(),
    }];
    shared.store.put_machine(&tern).expect("its word is kept");
    let person = Admits::Asker(made::PERSON.to_owned());
    // By hand: with a cordoned machine refused or left pending while
    // another might be made, this leg fails.
    for needs in [
        vec![Need::Reach("basin".to_owned())],
        vec![Need::Machine("harbour".to_owned())],
    ] {
        let (decision, _) = shared.decided(
            &work(needs.clone()),
            Counts::Never,
            None,
            Screen::Ground,
            &person,
        );
        assert!(
            matches!(
                &decision.placement,
                Placement::Placed { machine, .. } if machine == "harbour"
            ),
            "work needing {needs:?} is placed on harbour, so none is made: {:?}",
            decision.placement
        );
        assert!(
            !placement::placed_past_room(&decision),
            "and not as past its room, so it is asked of no cloud machine instead"
        );
    }

    // By hand: with the taint given to this node's own machine where
    // the file names it, this leg fails. A start asked on the machine
    // a packer cordons is that machine's own node's to place, and it
    // lands there as before. Council 000009: skiff said nothing of
    // itself here, so no taint could have been given it and the leg
    // held nothing; and the journal said skiff cordoned all the while.
    cordon_naming(&cordon, &["skiff"]);
    let _ = shared.machines();
    let known = shared.machines();
    assert!(
        known
            .first()
            .is_some_and(|here| here.name == "skiff" && here.declared.is_some())
            && !known.iter().any(carries_the_cordon),
        "a node whose own machine the file names cordons none: its own is weighed \
         as it says itself"
    );
    // By hand: with the cordon given again over the machines last
    // known, this node's own among them, this leg fails.
    let _ = shared.keep_measured(&known[0]);
    let last = shared.known_machines();
    assert!(
        last.first().is_some_and(|here| here.name == "skiff")
            && !last.iter().any(carries_the_cordon),
        "nor is it cordoned as it was last measured"
    );
    // By hand: with the node's own name kept from the cordon, the
    // journal says no machine heard goes by it, and this leg fails.
    let said = crate::lines::said();
    let own = "names skiff, this node's own machine, which it never cordons";
    assert_eq!(
        said.iter().filter(|line| line.contains(own)).count(),
        1,
        "which its journal says once, weighed as often: {said:?}"
    );
}
