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

    use crate::balance::{Reading, STALE_SECONDS, read, said};
    use crate::facts::{self, Machine, Readiness, Sources};
    use crate::record::Session;

    const NOW: &str = "2026-11-15T23:39:00Z";

    fn now() -> jiff::Timestamp {
        NOW.parse().expect("a time")
    }

    /// A machine of `cores` that stands as `state`, saying now how `busy`
    /// its cores are and how many sessions it `holds`, where it says
    /// either.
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
        machine.measured_at = NOW.to_owned();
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
                "machines": 4, "ready": 2, "stopped": 1, "measured": 2,
                "cores": 192, "cores_busy": 72.0, "sessions": 5,
            }),
            "the cores and sessions of those that take work alone: osprey's \
             three held, skiff's two the mesh knows running"
        );
        let kept: Reading =
            serde_json::from_value(line(&machines, &sessions)).expect("a line kept with it said");
        assert_eq!(
            serde_json::to_value(kept).expect("a reading"),
            line(&machines, &sessions),
            "a line kept with it said reads back saying the same"
        );
        let free = line(&machines[..1], &sessions);
        assert!(
            free.get("paid").is_none(),
            "a realm paying for no machine says nothing of them: {free}"
        );
        let mut older = line(&machines, &sessions);
        older.as_object_mut().expect("a line").remove("paid");
        let older: Reading = serde_json::from_value(older).expect("a line kept before it was said");
        assert!(
            serde_json::to_value(older)
                .expect("a reading")
                .get("paid")
                .is_none(),
            "a line kept before it was said says none"
        );
        let mut less = line(&machines, &sessions);
        less["paid"]
            .as_object_mut()
            .expect("what it says of them")
            .remove("measured");
        let less: Reading = serde_json::from_value(less).expect("a line saying less of them");
        let less = serde_json::to_value(less).expect("a reading");
        assert_eq!(
            (&less["paid"]["measured"], &less["paid"]["cores"]),
            (&json!(0), &json!(192)),
            "a line saying less of them still reads, the part unsaid as none"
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
                "machines": 2, "ready": 2, "stopped": 0, "measured": 1,
                "cores": 96, "cores_busy": 24.0, "sessions": 5,
            }),
            "skiff counts, and its sessions, but not its cores"
        );
        let mut unsaid = machine("osprey", true, Readiness::Ready, 96, Some(0.25), Some(3));
        unsaid.cpu.busy = Some(f64::NAN);
        assert_eq!(
            line(&[unsaid], &[])["paid"],
            json!({
                "machines": 1, "ready": 1, "stopped": 0, "measured": 0,
                "cores": 0, "cores_busy": 0.0, "sessions": 3,
            }),
            "a share that is no number says nothing of its cores"
        );
    }

    #[test]
    fn cores_last_said_too_long_ago_to_place_by_are_not_counted() {
        let old = (now() - jiff::SignedDuration::from_secs(STALE_SECONDS + 1)).to_string();
        let mut osprey = machine("osprey", true, Readiness::Ready, 96, Some(0.25), Some(3));
        osprey.measured_at = old;
        let mut skiff = machine("skiff", true, Readiness::Ready, 96, Some(0.5), Some(2));
        skiff.measured_at = (now() - jiff::SignedDuration::from_secs(STALE_SECONDS)).to_string();
        assert_eq!(
            line(&[osprey, skiff], &[])["paid"],
            json!({
                "machines": 2, "ready": 2, "stopped": 0, "measured": 1,
                "cores": 96, "cores_busy": 48.0, "sessions": 5,
            }),
            "osprey's link stands, so it and its sessions count, but how busy \
             it was that long ago says nothing of now"
        );
    }

    #[test]
    fn a_machine_s_sessions_are_the_most_its_node_or_the_mesh_says() {
        let sessions = [
            session("a", "osprey", "busy"),
            session("b", "osprey", "idle"),
            session("c", "osprey", "busy"),
        ];
        let held = |holds| {
            let osprey = machine("osprey", true, Readiness::Ready, 96, Some(0.25), holds);
            line(&[osprey], &sessions)["paid"]["sessions"].clone()
        };
        assert_eq!(
            held(Some(1)),
            json!(3),
            "the mesh knows three running there"
        );
        assert_eq!(held(Some(5)), json!(5), "its node holds two no mesh knows");
        assert_eq!(held(None), json!(3), "a node too old to count says none");
    }

    #[test]
    fn what_one_machine_says_of_itself_never_breaks_the_sum() {
        let machines = [
            machine(
                "osprey",
                true,
                Readiness::Ready,
                u32::MAX,
                Some(1.7),
                Some(u32::MAX),
            ),
            machine("skiff", true, Readiness::Ready, 7, Some(0.123), Some(2)),
            machine("tern", true, Readiness::Ready, 96, Some(-0.3), None),
        ];
        assert_eq!(
            line(&machines, &[])["paid"],
            json!({
                "machines": 3, "ready": 3, "stopped": 0, "measured": 3,
                "cores": u32::MAX, "cores_busy": f64::from(u32::MAX),
                "sessions": usize::try_from(u32::MAX).expect("a count") + 2,
            }),
            "the cores hold at the most their number holds, a share past \
             one is all a machine's cores, and no more are busy than counted"
        );
        assert_eq!(
            line(&machines[1..], &[])["paid"],
            json!({
                "machines": 2, "ready": 2, "stopped": 0, "measured": 2,
                "cores": 103, "cores_busy": 0.86, "sessions": 2,
            }),
            "a share under none is none busy, and skiff's 0.861 cores are \
             said to a hundredth"
        );
    }

    #[test]
    fn a_person_reads_what_is_paid_for_and_used_in_the_first_line() {
        let (machines, sessions) = realm();
        let shown = said(&read(&machines, &sessions, now()), "work", 200, false);
        assert_eq!(
            shown.lines().next(),
            Some(
                "work · 5 machines, 3 ready · 4 cost money, 1 stopped, 2 ready: \
                 72 of their 192 cores busy (38%), 5 sessions"
            ),
            "{shown}"
        );
        let narrow = said(&read(&machines, &sessions, now()), "work", 80, false);
        let head: Vec<&str> = narrow.lines().take(2).map(str::trim).collect();
        assert_eq!(
            head.join(" "),
            shown.lines().next().expect("a head"),
            "a terminal's width hangs the rest of it under the first line: {narrow}"
        );
        let silent = [
            machine("osprey", true, Readiness::Ready, 96, Some(0.25), Some(3)),
            machine("skiff", true, Readiness::Ready, 96, None, Some(2)),
        ];
        let part = said(&read(&silent, &[], now()), "work", 200, false);
        assert_eq!(
            part.lines().next(),
            Some(
                "work · 2 machines · 2 cost money, 2 ready: \
                 24 of 96 cores busy (25%) on the 1 that says, 5 sessions"
            ),
            "the cores are of the one that says how busy its are: {part}"
        );
        let unsaid = said(&read(&silent[1..], &[], now()), "work", 200, false);
        assert_eq!(
            unsaid.lines().next(),
            Some("work · 1 machine · 1 costs money, 1 ready: no cores said, 2 sessions"),
            "sessions are said though no cores are: {unsaid}"
        );
        let none_ready = said(&read(&machines[3..], &sessions, now()), "work", 200, false);
        assert_eq!(
            none_ready.lines().next(),
            Some("work · 2 machines, 0 ready · 2 cost money, 1 stopped, 0 ready"),
            "with none taking work there are no cores to say: {none_ready}"
        );
    }
}
