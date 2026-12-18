//! The tests of a node that holds a machine cordoned: where its new
//! work goes, as the node itself places it, and what its answer of
//! its machines says to a balance, past what placement and a reading
//! hold of each alone. Until 12 December 2026 a node gave the mark
//! itself from a file a pack loop kept, and these cases fed it in so;
//! the loop and its file left and the mark stays. In the first case
//! here, and the last leg of the balance's, its maker's marks give
//! it to a machine that says nothing of it; in the rest the machine
//! says it of itself.

use super::*;
use crate::declared::{Effect, Taint};
use crate::placement::CORDONED;

/// A node of the realm `work` on skiff, its book kept in `dir`.
fn a_node(dir: &Path) -> Shared<Memory> {
    let mut given = bare("/nowhere/steer".into(), None);
    given.book = Book::at(dir.join("made.jsonl")).of_realm("work");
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

/// `machine` saying of itself, among what it declares, that it would
/// rather take no new work: a taint by the cordon's key that only
/// prefers not.
fn cordoned(mut machine: facts::Machine) -> facts::Machine {
    let declared = machine.declared.as_mut().expect("it declares");
    declared.taints.push(Taint {
        key: CORDONED.to_owned(),
        effect: Effect::PreferNot,
        why: "it is being emptied".to_owned(),
    });
    machine
}

/// Keeps what `idle` and `loaded` say now in `shared`'s store: the
/// first idle, the second loaded within its room, neither cordoned.
fn idle_and_loaded(shared: &Shared<Memory>, idle: &str, loaded: &str) {
    for said in [heard_now(idle, 60, 0.0), heard_now(loaded, 4, 70.0)] {
        shared.store.put_machine(&said).expect("its word is kept");
    }
}

/// As [`idle_and_loaded`], the idle one saying it is cordoned.
fn idle_cordoned_and_loaded(shared: &Shared<Memory>, idle: &str, loaded: &str) {
    for said in [
        cordoned(heard_now(idle, 60, 0.0)),
        heard_now(loaded, 4, 70.0),
    ] {
        shared.store.put_machine(&said).expect("its word is kept");
    }
}

/// A make of `name` whose maker's marks say it would rather take no
/// new work, by the cordon's key, as a make's line says them. A case
/// books it as the running node books a make (`Shared::book_for`).
fn emptied_by_its_maker(name: &str) -> Made {
    let mut made = made_by("/usr/bin/lend", name, a_day_out());
    made.marks = Some(made::Marks {
        reach: Vec::new(),
        taints: vec![Taint {
            key: CORDONED.to_owned(),
            effect: Effect::PreferNot,
            why: "its maker empties it".to_owned(),
        }],
    });
    made
}

/// Each machine `shared` weighs as cordoned, as it weighs the others
/// of its realm, with how the mark refuses.
fn weighed_cordoned(shared: &Shared<Memory>) -> Vec<(String, Effect)> {
    (shared.others().into_iter())
        .flat_map(|one| {
            let taints = one.declared.map(|said| said.taints).unwrap_or_default();
            taints
                .into_iter()
                .map(move |taint| (one.name.clone(), taint))
        })
        .filter(|(_, taint)| taint.key == CORDONED)
        .map(|(name, taint)| (name, taint.effect))
        .collect()
}

// Our councils on the pack loop's leaving (000310 and 000311, 11 and
// 12 December 2026): with the loop's file gone, its maker's marks are
// the one way a node gives a machine the mark where the machine says
// nothing of it, and no case gave it so. By hand: the marks' taints
// dropped as a node weighs the others, or given to each machine, and
// this fails.
#[test]
fn a_machine_its_makers_marks_cordon_is_weighed_so_by_the_node_that_made_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = a_node(dir.path());
    idle_and_loaded(&shared, "harbour", "tern");
    assert_eq!(
        weighed_cordoned(&shared),
        [],
        "neither says it of itself, and no mark is held yet"
    );
    shared.book_for(&emptied_by_its_maker("harbour"));
    assert_eq!(
        weighed_cordoned(&shared),
        [("harbour".to_owned(), Effect::PreferNot)],
        "harbour alone is weighed as cordoned, which only prefers not"
    );
}

// A node armed to empty a machine says in its own machine's record
// which it cordons, and a node that hears that record gives the
// machine the mark as it weighs the others, so new work is turned
// from it by every node that places it and not by its maker's node
// alone: but only once it has seen the sayer's look change, since a
// record outlives its node.
#[test]
fn a_machine_its_makers_node_says_it_cordons_is_weighed_so_by_a_node_that_hears_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = a_node(dir.path());
    let mut harbour = heard_now("harbour", 60, 0.0);
    harbour.made_by = Some("kestrel".to_owned());
    shared
        .store
        .put_machine(&harbour)
        .expect("its word is kept");
    let says_it_looked = |at: &str| {
        let looked = at.parse().expect("a time");
        let cordons = vec!["harbour".to_owned()];
        let mut kestrel = heard_now("kestrel", 4, 70.0);
        kestrel.stops_and_starts = Some(facts::StopsAndStarts::cordoning(looked, cordons));
        shared
            .store
            .put_machine(&kestrel)
            .expect("its word is kept");
    };
    let linked = jiff::Timestamp::now().as_millisecond();
    for name in ["harbour", "kestrel"] {
        shared.store.mark_linked(name, linked).expect("marked");
    }
    says_it_looked("2026-12-15T15:00:00Z");
    assert_eq!(
        weighed_cordoned(&shared),
        [],
        "a word met and not yet seen to change is believed"
    );
    says_it_looked("2026-12-15T15:01:00Z");
    assert_eq!(
        weighed_cordoned(&shared),
        [("harbour".to_owned(), Effect::PreferNot)],
        "harbour, which says kestrel made it, isn't weighed as cordoned once kestrel's \
         node is seen to look and says it cordons it"
    );
}

// KP0L6A's ruling on the packer's acting loop (2026-12-06): the machine
// a held verdict names is cordoned, so nothing new lands there while
// another machine fits, and no session is moved. DU4LUY's council on
// the first shape of this: its machines were unheard, so nothing held
// that the cordon turns work from the idle machine to a loaded one.
// Our council on the loop's leaving (000303, 11 December 2026): the
// mark stays and so does this join, which no other case walks.
#[test]
fn a_cordoned_machine_takes_no_new_work_while_another_heard_with_room_fits() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = a_node(dir.path());
    let person = Admits::Asker(made::PERSON.to_owned());
    // Skiff says nothing of basin, so only the two machines fit.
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

    // By hand: with what a machine declares dropped as `others`
    // weighs it, this leg fails.
    for (cordoned, other) in [("harbour", "tern"), ("tern", "harbour")] {
        idle_cordoned_and_loaded(&shared, cordoned, other);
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

        let mut on_it = basin.clone();
        on_it.needs.push(Need::Machine(cordoned.to_owned()));
        let (landed, ..) = decided(&on_it);
        assert_eq!(
            landed.as_deref(),
            Some(cordoned),
            "work naming {cordoned} still goes to it"
        );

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
}

// KP0L6A's third condition for the loop switching on at home
// (2026-12-07): `mycelium balance`, which reads the machines its node
// answers with, says which machine new work is kept off and why.
#[test]
fn the_balance_of_a_nodes_machines_says_which_one_its_cordon_keeps_new_work_off() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = a_node(dir.path());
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
        "with neither saying so, the balance of what the node answers says no \
         cordon:\n{before}"
    );
    idle_cordoned_and_loaded(&shared, "harbour", "tern");
    let after = shown();
    let kept_off = "cordoned: new work is kept off harbour while another machine fits as \
                    well, since it is being emptied\n";
    assert!(
        after.contains(kept_off) && after.matches("\ncordoned: ").count() == 1,
        "with harbour saying it is cordoned it says so, of harbour alone:\n{after}"
    );
    // Both are weighed, the idle one cordoned: the lean to it is said
    // as the cordon keeps it.
    let lean = "which would lean new work to harbour, but it is cordoned, so new work goes \
                there only where no other machine fits as well\n";
    assert!(
        !after.contains("not ready") && after.contains(lean),
        "heard and weighed, the imbalance says no plain lean to harbour:\n{after}"
    );
    // Our council on the loop's leaving (000313, 12 December 2026):
    // the answer was read only of a machine that says the mark, and
    // the pages say the sentence names one its maker's marks say it
    // of too. Harbour says nothing of it here and its make's marks
    // do. By hand: the marks left off the answer, and this fails.
    idle_and_loaded(&shared, "harbour", "tern");
    shared.book_for(&emptied_by_its_maker("harbour"));
    let marked = shown();
    let by_its_maker = "cordoned: new work is kept off harbour while another machine fits \
                        as well, since its maker empties it\n";
    assert!(
        marked.contains(by_its_maker) && marked.matches("\ncordoned: ").count() == 1,
        "with its maker's marks saying so it is said the same, by their why:\n{marked}"
    );
}

// KP0L6A's second bound: a cordon never causes a make. A machine is made
// only for work no machine takes ([`Shared::placed`]), and a start goes
// to the cloud instead only where it is placed past a machine's room, so
// work only the cordoned machine fits must be placed there, neither
// pending nor refused nor past its room. Council 000009: this holds
// the decision a make follows from and asks no provider, which its
// name said it did, so it is named for what it holds. Its legs of a
// file naming this node's own machine left with the file.
#[test]
fn work_only_a_cordoned_machine_fits_is_placed_on_it_and_not_past_its_room() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = a_node(dir.path());
    idle_cordoned_and_loaded(&shared, "harbour", "tern");

    assert_eq!(
        weighed_cordoned(&shared),
        [("harbour".to_owned(), Effect::PreferNot)],
        "what harbour says of itself is weighed as it said it, and of no other"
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
}
