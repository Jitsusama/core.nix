//! Which of the machines a node links itself it says it would let its
//! link with rest, asked at its socket, and what keeps each other: a
//! session, a program its node holds, its own word gone old, no machine
//! beside it naming it, or its place among the few kept as ground.

use super::shown_alone::{Home, home, runs};
use super::*;

/// What the node answers a client that asks which links it would let
/// rest, once `settled` holds of it: nothing tells a client when a
/// machine's word is heard, so it asks again every few milliseconds.
/// A node that refuses the word fails here at once, saying what it
/// answered, and one that never settles fails saying what it last
/// answered.
async fn rests(skiff: &Home, settled: impl Fn(&Value) -> bool) -> Value {
    let last = std::cell::RefCell::new(Value::Null);
    let asking = async {
        loop {
            let mut reply = skiff.answers("\"Rests\"").await;
            let rests = reply["Ok"]["Rests"].take();
            assert!(
                rests.is_object(),
                "the node says which links it would let rest, not {reply}"
            );
            if settled(&rests) {
                return rests;
            }
            last.replace(rests);
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    };
    let Ok(said) = tokio::time::timeout(PATIENCE, asking).await else {
        panic!("the node never said so; it last said {}", last.borrow());
    };
    said
}

/// What the node answers once it says `whole` of its machines.
pub(super) async fn machines(skiff: &Home, whole: Value) -> Value {
    rests(skiff, |said| said["machines"] == whole).await
}

/// What `said`, a machine's word of itself, says with a room of its
/// own beside: `free` bytes of memory free for more work, `running`
/// heavy runs in hand, under each of its limits, and its processors
/// saturated or not.
pub(super) fn with_room(
    said: link::Frame,
    free: u64,
    running: u32,
    saturated: bool,
) -> link::Frame {
    let link::Frame::Machine(machine) = said else {
        panic!("a machine's word of itself");
    };
    let said = under_its_limits(*machine, free, running, saturated);
    link::Frame::Machine(Box::new(said))
}

/// `machine` saying the same of itself, as its record holds it.
pub(in crate::node) fn under_its_limits(
    mut machine: facts::Machine,
    free: u64,
    running: u32,
    saturated: bool,
) -> facts::Machine {
    machine.room = Some(
        serde_json::from_value(json!({
            "said_at": machine.measured_at, "memory_available": free,
            "pressure": {"cpu": 0.0, "memory": 0.0, "io": 0.0},
            "takes": {"builds": 1, "vm_tests": 0}, "over": [], "saturated": saturated,
            "in_hand": {"running": running, "waiting": 0, "cores": {"said": 0, "unsaid": 0}},
        }))
        .expect("a room said"),
    );
    machine
}

/// `machine` saying that some work waited on a processor for `cpu`
/// percent of the ten seconds before it measured itself, with no
/// memory free for more and nothing in hand.
pub(in crate::node) fn waited_on_a_processor(machine: facts::Machine, cpu: f64) -> facts::Machine {
    let mut machine = under_its_limits(machine, 0, 0, false);
    if let Some(room) = machine.room.as_mut() {
        room.pressure.cpu = cpu;
    }
    machine
}

/// `machine` saying that a session started there would lack `lacks`,
/// or saying none of it.
pub(in crate::node) fn lacking(
    mut machine: facts::Machine,
    lacks: Option<&[&str]>,
) -> facts::Machine {
    let said = lacks.map(|names| names.iter().map(|&one| one.to_owned()).collect());
    machine.room.as_mut().expect("a room said").lacks = said;
    machine
}

/// What `said`, a machine's word of itself, says where its machine
/// declares that it leaves at `at`.
pub(super) fn leaving(said: link::Frame, at: &str) -> link::Frame {
    let link::Frame::Machine(mut machine) = said else {
        panic!("a machine's word of itself");
    };
    machine.declared = Some(
        serde_json::from_value(json!({
            "reach": [], "outlives": [], "costs_money": true, "taints": [],
            "leaves_at": at,
        }))
        .expect("a declaration"),
    );
    link::Frame::Machine(machine)
}

/// What `said`, a machine's word of itself, says where it says no
/// room of its own, so none of the runs its harness has in hand.
pub(super) fn untold(said: link::Frame) -> link::Frame {
    let link::Frame::Machine(mut machine) = said else {
        panic!("a machine's word of itself");
    };
    machine.room = None;
    link::Frame::Machine(machine)
}

/// The machine `name` as it says itself `ago` before now: that its
/// own link stands with each of `stands`, that its node holds
/// `holds` programs running, or says nothing of that, and that its
/// harness has no heavy run in hand.
pub(super) fn itself(
    name: &str,
    stands: &[&str],
    holds: Option<u32>,
    ago: Duration,
) -> link::Frame {
    let mut machine = facts::measure(name, &facts::Sources::nowhere());
    machine.state = Readiness::Ready;
    machine.stands = stands.iter().map(|&one| one.to_owned()).collect();
    machine.holds = holds;
    let ago = jiff::SignedDuration::try_from(ago).expect("a short while");
    machine.measured_at = (jiff::Timestamp::now() - ago).to_string();
    with_room(link::Frame::Machine(Box::new(machine)), 0, 0, false)
}

/// Each of `names` but `but`.
pub(super) fn others<'a>(names: &[&'a str], but: &str) -> Vec<&'a str> {
    names.iter().copied().filter(|one| *one != but).collect()
}

// What is on an agents' machine keeps its link: a session living there, and
// a program its own node holds, which may be a fenced session no presence
// counts. A node that hasn't said what it holds may hold work, so its
// machine is kept too.
#[tokio::test]
async fn a_machine_with_a_session_or_a_program_its_node_holds_is_kept() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let names = ["gull", "tern", "wren"];
    let (skiff, mut machines) = home(dir.path(), &store, &names, &[]);
    for (machine, (name, holds)) in
        machines
            .iter_mut()
            .zip([("gull", None), ("tern", Some(0)), ("wren", Some(2))])
    {
        machine.opens(&[]).await;
        let said = itself(name, &others(&names, name), holds, Duration::ZERO);
        machine.says(&[said]).await;
    }
    machines[1].says(&[runs("s-one", "ONEAAA")]).await;

    let whole = json!([
        {"machine": "gull", "keeps": ["holds"], "named_by": 2},
        {"machine": "tern", "keeps": ["sessions"], "named_by": 2},
        {"machine": "wren", "keeps": ["holds"], "named_by": 2},
    ]);
    rests(&skiff, |said| said["machines"] == whole).await;
}
