//! What the realm's machines that cost money carry between them, said in
//! every reading of its balance: how many there are, how many take work,
//! the cores those have and how many of them are busy, and the sessions
//! they hold. One reading says whether what is paid for is used; the
//! lines kept each minute say it over an hour or a day.
//!
//! A machine counts where its node declares that it costs money. Only
//! one that takes work adds its cores and its sessions: one out of reach
//! says nothing of what it carries now, and one stopped rents no cores.
//! One that takes work but doesn't say how busy its cores are, as a node
//! too old to, adds none of its cores, so busy cores are never set
//! against cores whose use is unknown.
//!
//! It counts the machines the node knows: a machine rented that never
//! linked is not among them, and only its provider can say it.

use serde::{Deserialize, Serialize};

use crate::facts::{Machine, Readiness};
use crate::record::{Session, State};

/// What the machines that cost money carry between them.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Paid {
    /// How many machines cost money.
    pub machines: usize,
    /// How many of them take work.
    pub ready: usize,
    /// How many of them are stopped, which rent no cores.
    pub stopped: usize,
    /// The cores of those that take work and say how busy theirs are.
    pub cores: u32,
    /// How many of those cores are busy, to a hundredth of a core.
    pub cores_busy: f64,
    /// The sessions held on those that take work: as each one's node
    /// counts them, or, from a node too old to, those the mesh knows
    /// running there.
    pub sessions: usize,
}

/// What `machines` that cost money carry, with `sessions` for those
/// whose node doesn't count its own, or nothing where none costs money.
pub(super) fn read(machines: &[Machine], sessions: &[Session]) -> Option<Paid> {
    let paid: Vec<&Machine> = machines
        .iter()
        .filter(|machine| {
            machine
                .declared
                .as_ref()
                .is_some_and(|declared| declared.costs_money)
        })
        .collect();
    if paid.is_empty() {
        return None;
    }
    let standing = |state: Readiness| paid.iter().filter(|one| one.state == state).count();
    let mut carried = Paid {
        machines: paid.len(),
        ready: standing(Readiness::Ready),
        stopped: standing(Readiness::Stopped),
        cores: 0,
        cores_busy: 0.0,
        sessions: 0,
    };
    for machine in paid.iter().filter(|one| one.state == Readiness::Ready) {
        if let (Some(cores), Some(busy)) = (machine.cpu.cores, machine.cpu.busy) {
            carried.cores += cores;
            // A share that isn't a number says nothing, so it adds its
            // cores and none busy rather than making the sum no number.
            if !busy.is_nan() {
                carried.cores_busy += f64::from(cores) * busy.clamp(0.0, 1.0);
            }
        }
        carried.sessions += machine.holds.map_or_else(
            || {
                sessions
                    .iter()
                    .filter(|one| one.machine == machine.name)
                    .filter(|one| matches!(one.state, State::Busy | State::Idle))
                    .count()
            },
            |holds| usize::try_from(holds).unwrap_or(usize::MAX),
        );
    }
    carried.cores_busy = (carried.cores_busy * 100.0).round() / 100.0;
    Some(carried)
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use crate::balance::{Reading, read, said};
    use crate::facts::{self, Machine, Readiness, Sources};
    use crate::record::Session;

    const NOW: &str = "2026-11-15T23:39:00Z";

    fn now() -> jiff::Timestamp {
        NOW.parse().expect("a time")
    }

    /// A machine of `cores` that stands as `state`, saying how `busy` its
    /// cores are and how many sessions it `holds`, where it says either.
    fn machine(
        name: &str,
        costs_money: bool,
        state: Readiness,
        cores: u32,
        busy: Option<f64>,
        holds: Option<u32>,
    ) -> Machine {
        let mut machine = facts::measure(name, &Sources::nowhere());
        machine.state = state;
        machine.cpu.cores = Some(cores);
        machine.cpu.busy = busy;
        machine.holds = holds;
        machine
            .declared
            .get_or_insert_with(Default::default)
            .costs_money = costs_money;
        machine
    }

    fn session(id: &str, machine: &str, state: &str) -> Session {
        serde_json::from_value(json!({
            "id": id, "address": id, "machine": machine, "groups": [],
            "state": state, "at": NOW,
        }))
        .expect("a session")
    }

    /// A free machine, two paid ones that take work, one out of reach and
    /// one stopped, with the sessions the mesh knows of.
    fn realm() -> (Vec<Machine>, Vec<Session>) {
        let machines = vec![
            machine("kestrel", false, Readiness::Ready, 16, Some(0.5), Some(40)),
            machine("osprey", true, Readiness::Ready, 96, Some(0.25), Some(3)),
            machine("skiff", true, Readiness::Ready, 96, Some(0.5), None),
            machine("tern", true, Readiness::Unreachable, 96, Some(0.9), Some(4)),
            machine("wren", true, Readiness::Stopped, 96, Some(0.0), Some(1)),
        ];
        let sessions = vec![
            session("a", "skiff", "busy"),
            session("b", "skiff", "idle"),
            session("c", "skiff", "ended"),
            session("d", "osprey", "busy"),
            session("e", "kestrel", "busy"),
        ];
        (machines, sessions)
    }

    fn line(machines: &[Machine], sessions: &[Session]) -> Value {
        serde_json::to_value(read(machines, sessions, now())).expect("a reading")
    }

    #[test]
    fn a_reading_says_what_the_machines_that_cost_money_carry() {
        let (machines, sessions) = realm();
        assert_eq!(
            line(&machines, &sessions)["paid"],
            json!({
                "machines": 4, "ready": 2, "stopped": 1,
                "cores": 192, "cores_busy": 72.0, "sessions": 5,
            }),
            "the cores and sessions of those that take work alone: osprey's \
             three held, skiff's two the mesh knows running"
        );
        let free = line(&machines[..1], &sessions);
        assert!(
            free.get("paid").is_none(),
            "a realm paying for no machine says nothing of them: {free}"
        );
        let older: Reading = serde_json::from_value(free).expect("a line kept before it was said");
        assert_eq!(
            serde_json::to_value(older).expect("a reading").get("paid"),
            None,
            "and reads back as saying none"
        );
    }

    #[test]
    fn cores_whose_use_is_unknown_are_never_set_against_busy_ones() {
        let machines = [
            machine("osprey", true, Readiness::Ready, 96, Some(0.25), Some(3)),
            // A node too old to say how busy its cores are.
            machine("skiff", true, Readiness::Ready, 96, None, Some(2)),
        ];
        assert_eq!(
            line(&machines, &[])["paid"],
            json!({
                "machines": 2, "ready": 2, "stopped": 0,
                "cores": 96, "cores_busy": 24.0, "sessions": 5,
            }),
            "skiff counts, and its sessions, but not its cores"
        );
    }

    #[test]
    fn a_person_reads_what_is_paid_for_and_used_in_the_first_line() {
        let (machines, sessions) = realm();
        let shown = said(&read(&machines, &sessions, now()), "work", 200, false);
        assert_eq!(
            shown.lines().next(),
            Some(
                "work · 5 machines, 3 ready · 4 cost money, 2 ready, 1 stopped: \
                 72 of 192 cores busy (38%), 5 sessions"
            ),
            "{shown}"
        );
        let none_ready = said(&read(&machines[3..], &sessions, now()), "work", 200, false);
        assert_eq!(
            none_ready.lines().next(),
            Some("work · 2 machines, 0 ready · 2 cost money, 0 ready, 1 stopped"),
            "with none taking work there are no cores to say: {none_ready}"
        );
    }
}
