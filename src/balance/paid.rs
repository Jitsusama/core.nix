//! What the realm's machines that cost money carry between them, said in
//! every reading of its balance: how many there are, how many take work,
//! the cores those have and how many of them are busy, and the sessions
//! they hold. One reading says whether what is paid for is used; the
//! lines kept each minute say it over an hour or a day.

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
