//! What the realm's machines that cost money carry between them, said in
//! every reading of its balance: how many there are, how many take work,
//! the cores those have and how many of them are busy, and the sessions
//! they hold. One reading says whether what is paid for is used; the
//! lines kept each minute say it over an hour or a day.
//!
//! A machine counts where its node declares that it costs money. Only
//! one that takes work adds its cores and its sessions: one out of reach
//! says nothing of what it carries now, and one stopped rents no cores.
//! One that takes work but doesn't say now how busy its cores are, as a
//! node too old to or one whose facts are too old to place by
//! ([`STALE_SECONDS`]), adds none of its cores, so busy cores are never
//! set against cores whose use is unknown; `measured` says how many
//! machines the cores are summed over, so fewer cores is told apart
//! from fewer machines saying theirs. Likewise `holding` says how many
//! say what sessions they hold: a node too old to say, or one whose
//! facts are too old to place by, adds only those the mesh knows, so
//! with fewer holding than take work the sessions are a least.
//!
//! It is no count of what is rented. Every figure is the counted
//! machine's own word, as its row's is, which the node doesn't vouch
//! for. It counts the machines the node answers `machines` with, which
//! leaves out one past the end it was made to, and, while the node's
//! book of what it made is in doubt, one that costs money with no end
//! known; a machine rented that never linked is not among them either.
//! Only a provider can say those, and with none left in the answer the
//! reading says no `paid` at all, as one from a build before this
//! does: nothing said is not none rented. A node's own reading as it
//! looks to ease itself is made before it marks the machines it hasn't
//! heard again as out of reach, so the `paid` kept in a line of what
//! it did may count one as taking work that the command would not.
//!
//! A machine declaring fewer cores than it lists says a share of all
//! it lists, so its busy cores read low, and one that runs within
//! another counted here adds its cores beside its host's.

use serde::{Deserialize, Serialize};

use super::STALE_SECONDS;
use crate::facts::{Machine, Readiness, Stopped};
use crate::record::{Session, State};

/// What the machines that cost money carry between them. Each part
/// reads as none where a line doesn't say it, so a line kept by another
/// build still reads, loads and all.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Paid {
    /// How many machines cost money.
    pub machines: usize,
    /// How many of them take work.
    pub ready: usize,
    /// How many of them are stopped, which rent no cores.
    pub stopped: usize,
    /// How many of those that take work say now how busy their cores
    /// are: the machines `cores` and `cores_busy` are summed over.
    pub measured: usize,
    /// The cores of those, held at the most the number holds.
    pub cores: u32,
    /// How many of those cores are busy, to a hundredth of a core.
    pub cores_busy: f64,
    /// How many of those that take work say now how many sessions they
    /// hold: with fewer than `ready`, `sessions` is a least. One whose
    /// facts are too old to place by says what it held then, not now,
    /// so it adds only the sessions the mesh knows running there.
    pub holding: usize,
    /// The sessions held on those that take work: for each, the more of
    /// what its node counts and what the mesh knows running there, as
    /// placement fills a machine, since a node counts starts no mesh
    /// sees and the mesh sessions no node started.
    pub sessions: usize,
}

/// What `machines` that cost money carry as of `now`, with the
/// `sessions` the mesh knows, or nothing where none costs money.
pub(super) fn read(
    machines: &[Machine],
    sessions: &[Session],
    now: jiff::Timestamp,
) -> Option<Paid> {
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
    // One that holds this machine off for a while, or whose link the
    // node let rest, reads stopped in
    // what a node answers, and runs still, so it is counted as it was
    // before it read so: among those out of reach.
    let holding_off = |one: &&&Machine| {
        let stopped = one.stopped.as_ref();
        one.state == Readiness::Stopped && stopped.is_some_and(Stopped::runs_still)
    };
    let mut carried = Paid {
        machines: paid.len(),
        ready: standing(Readiness::Ready),
        stopped: standing(Readiness::Stopped) - paid.iter().filter(holding_off).count(),
        ..Paid::default()
    };
    for machine in paid.iter().filter(|one| one.state == Readiness::Ready) {
        // Facts that don't say when they were measured, or say a time
        // further from now either way than may be placed by, say
        // nothing of now, as its row flags them.
        let fresh = (machine.measured_at.parse::<jiff::Timestamp>())
            .is_ok_and(|measured| now.duration_since(measured).as_secs().abs() <= STALE_SECONDS);
        let stale = !fresh;
        // A share that is no number says nothing of its cores either,
        // and a share of no cores adds none.
        let busy = machine.cpu.busy.filter(|busy| busy.is_finite() && !stale);
        let cores = machine.cpu.cores.filter(|&cores| cores > 0);
        if let (Some(cores), Some(busy)) = (cores, busy) {
            carried.measured += 1;
            carried.cores = carried.cores.saturating_add(cores);
            carried.cores_busy += f64::from(cores) * busy.clamp(0.0, 1.0);
        }
        let known = sessions
            .iter()
            .filter(|one| one.machine == machine.name)
            .filter(|one| matches!(one.state, State::Busy | State::Idle))
            .count();
        // What it held is as old as how busy it was, and no least of
        // what it holds now, so only those the mesh knows count for it.
        let holds = machine.holds.filter(|_| !stale);
        carried.holding += usize::from(holds.is_some());
        let held = holds.map_or(0, |holds| usize::try_from(holds).unwrap_or(usize::MAX));
        carried.sessions = carried.sessions.saturating_add(known.max(held));
    }
    // Held to the cores counted, where that sum was held at its most.
    carried.cores_busy =
        ((carried.cores_busy * 100.0).round() / 100.0).min(f64::from(carried.cores));
    Some(carried)
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use crate::balance::{Flag, Reading, STALE_SECONDS, read, said};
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

    // The council on reading a machine that holds off as stopped, 7
    // December 2026 (000042): a paid room that held its home off read
    // stopped, which is counted here as renting no cores.
    #[test]
    fn a_paid_machine_that_holds_this_one_off_isnt_counted_stopped() {
        let (mut machines, sessions) = realm();
        let stopped_by = |by: &str| {
            Some(facts::Stopped {
                since: 0,
                said: 0,
                by: by.to_owned(),
            })
        };
        let wren = machines.last_mut().expect("wren, the one stopped");
        wren.stopped = stopped_by(
            "skiff is held off until 2026-12-07T00:22:00Z by a word said on wren (mycelium \
             hold-off)",
        );
        assert_eq!(
            line(&machines, &sessions)["paid"]["stopped"],
            json!(0),
            "one that holds this machine off runs still, so it isn't among those stopped"
        );
        let wren = machines.last_mut().expect("wren, the one stopped");
        wren.stopped = stopped_by("wren is TERMINATED");
        assert_eq!(
            line(&machines, &sessions)["paid"]["stopped"],
            json!(1),
            "one its provider says is stopped is"
        );
    }

    #[test]
    fn a_reading_says_what_the_machines_that_cost_money_carry() {
        let (machines, sessions) = realm();
        assert_eq!(
            line(&machines, &sessions)["paid"],
            json!({
                "machines": 4, "ready": 2, "stopped": 1, "measured": 2,
                "cores": 192, "cores_busy": 72.0, "holding": 1, "sessions": 5,
            }),
            "the cores and sessions of those that take work alone: osprey's \
             three held, skiff's two the mesh knows running, its node \
             saying none it holds"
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
                "cores": 96, "cores_busy": 24.0, "holding": 2, "sessions": 5,
            }),
            "skiff counts, and its sessions, but not its cores"
        );
        // A node that says how busy its cores are but not how many.
        let mut coreless = machine("skiff", true, Readiness::Ready, 96, Some(0.5), Some(2));
        coreless.cpu.cores = None;
        // A machine whose node declares nothing of it costs none.
        let mut undeclared = machine("tern", true, Readiness::Ready, 96, Some(0.5), Some(4));
        undeclared.declared = None;
        assert_eq!(
            line(&[machines[0].clone(), coreless, undeclared], &[])["paid"],
            json!({
                "machines": 2, "ready": 2, "stopped": 0, "measured": 1,
                "cores": 96, "cores_busy": 24.0, "holding": 2, "sessions": 5,
            }),
            "a share of cores unsaid is no cores busy, and a machine \
             declaring nothing is not one that costs money"
        );
        let mut unsaid = machine("osprey", true, Readiness::Ready, 96, Some(0.25), Some(3));
        unsaid.cpu.busy = Some(f64::NAN);
        assert_eq!(
            line(&[unsaid], &[])["paid"],
            json!({
                "machines": 1, "ready": 1, "stopped": 0, "measured": 0,
                "cores": 0, "cores_busy": 0.0, "holding": 1, "sessions": 3,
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
        let machines = [osprey, skiff];
        assert_eq!(
            line(&machines, &[])["paid"],
            json!({
                "machines": 2, "ready": 2, "stopped": 0, "measured": 1,
                "cores": 96, "cores_busy": 48.0, "holding": 1, "sessions": 2,
            }),
            "osprey's link stands, so it counts, but how busy it was and what \
             it held that long ago say nothing of now"
        );
        let stale = |name: &str| Flag::Stale {
            machine: name.to_owned(),
        };
        let flags = read(&machines, &[], now()).flags;
        assert!(
            flags.contains(&stale("osprey")) && !flags.contains(&stale("skiff")),
            "the cores left out are those of the machine its row flags: {flags:?}"
        );
        // Facts that can't be placed in time say nothing of now, as
        // the machine's row flags them: a node that says no time, and
        // one whose clock runs too far ahead of the reader's. They
        // were taken as of now until our council on a move's target
        // (8 December 2026), which left such a machine fresh for good.
        let mut untimed = machine("osprey", true, Readiness::Ready, 96, Some(0.25), Some(3));
        untimed.measured_at = String::new();
        let mut ahead = machine("skiff", true, Readiness::Ready, 96, Some(0.5), Some(2));
        ahead.measured_at =
            (now() + jiff::SignedDuration::from_secs(STALE_SECONDS + 1)).to_string();
        let machines = [untimed, ahead];
        assert_eq!(
            (
                &line(&machines, &[])["paid"]["measured"],
                &line(&machines, &[])["paid"]["cores_busy"]
            ),
            (&json!(0), &json!(0.0)),
            "a time unsaid or too far ahead is no time to count by"
        );
        let flags = read(&machines, &[], now()).flags;
        assert!(
            flags.contains(&stale("osprey")) && flags.contains(&stale("skiff")),
            "and its row flags both: {flags:?}"
        );
    }

    // Our council on a reading's one freshness (8 December 2026): the
    // edge ahead was held only a second past it, and only for cores.
    #[test]
    fn cores_dated_as_far_ahead_as_may_be_placed_by_are_counted_with_what_it_held() {
        let paid = |ahead: i64| {
            let mut skiff = machine("skiff", true, Readiness::Ready, 96, Some(0.5), Some(2));
            skiff.measured_at = (now() + jiff::SignedDuration::from_secs(ahead)).to_string();
            line(&[skiff], &[])["paid"].clone()
        };
        let counted = |paid: &Value| {
            ["measured", "cores_busy", "holding", "sessions"].map(|key| paid[key].clone())
        };
        assert_eq!(
            counted(&paid(STALE_SECONDS)),
            [json!(1), json!(48.0), json!(1), json!(2)],
            "as far ahead as may be placed by"
        );
        assert_eq!(
            counted(&paid(STALE_SECONDS + 1)),
            [json!(0), json!(0.0), json!(0), json!(0)],
            "a second further"
        );
    }

    #[test]
    fn what_a_machine_held_too_long_ago_leaves_its_sessions_a_least() {
        let mut osprey = machine("osprey", true, Readiness::Ready, 96, Some(0.25), Some(3));
        osprey.measured_at =
            (now() - jiff::SignedDuration::from_secs(STALE_SECONDS + 1)).to_string();
        let skiff = machine("skiff", true, Readiness::Ready, 96, Some(0.5), Some(2));
        let paid = line(&[osprey, skiff], &[])["paid"].clone();
        assert_eq!(
            (&paid["holding"], &paid["sessions"]),
            (&json!(1), &json!(2)),
            "what osprey held is as old as how busy it was, so skiff alone \
             says what it holds now and osprey's three are no least"
        );
    }

    // A machine that held ten three minutes ago and holds two now read
    // "at least 10 sessions": a count that old is no least of now.
    #[test]
    fn a_machine_that_held_more_too_long_ago_adds_only_what_the_mesh_knows() {
        let mut osprey = machine("osprey", true, Readiness::Ready, 96, Some(0.25), Some(10));
        osprey.measured_at =
            (now() - jiff::SignedDuration::from_secs(STALE_SECONDS + 1)).to_string();
        let sessions = [
            session("a", "osprey", "busy"),
            session("b", "osprey", "idle"),
        ];
        let paid = line(&[osprey], &sessions)["paid"].clone();
        assert_eq!(
            (&paid["holding"], &paid["sessions"]),
            (&json!(0), &json!(2)),
            "the two the mesh knows running there are the least known now, \
             as for a node too old to say what it holds"
        );
    }

    #[test]
    fn a_machine_that_says_no_cores_is_not_one_measured() {
        let osprey = machine("osprey", true, Readiness::Ready, 0, Some(0.5), Some(1));
        let skiff = machine("skiff", true, Readiness::Ready, 96, Some(0.5), Some(2));
        let paid = line(&[osprey, skiff], &[])["paid"].clone();
        assert_eq!(
            (&paid["measured"], &paid["cores"], &paid["cores_busy"]),
            (&json!(1), &json!(96), &json!(48.0)),
            "a share of no cores adds none, so skiff alone is measured"
        );
    }

    #[test]
    fn a_machine_s_sessions_are_the_most_its_node_or_the_mesh_says() {
        let sessions = [
            session("a", "osprey", "busy"),
            session("b", "osprey", "idle"),
            session("c", "osprey", "busy"),
            // One last known there before a link dropped: whether it
            // runs is unknown, so the mesh doesn't know it running.
            session("d", "osprey", "unreachable"),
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
        let holding = |holds| {
            let osprey = machine("osprey", true, Readiness::Ready, 96, Some(0.25), holds);
            line(&[osprey], &sessions)["paid"]["holding"].clone()
        };
        assert_eq!(
            (holding(Some(0)), holding(None)),
            (json!(1), json!(0)),
            "so the reading says how many say what they hold: with fewer \
             than take work, the sessions are a least"
        );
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
                "holding": 2,
                "sessions": usize::try_from(u32::MAX).expect("a count") + 2,
            }),
            "the cores hold at the most their number holds, no more are \
             busy than counted, and sessions aren't held to that number"
        );
        let past = [
            machine("osprey", true, Readiness::Ready, 10, Some(1.7), Some(1)),
            machine("skiff", true, Readiness::Ready, 10, Some(0.0), Some(1)),
        ];
        assert_eq!(
            (
                &line(&past, &[])["paid"]["cores"],
                &line(&past, &[])["paid"]["cores_busy"]
            ),
            (&json!(20), &json!(10.0)),
            "a share past one is all of a machine's own cores, never \
             some of another's"
        );
        assert_eq!(
            line(&machines[1..], &[])["paid"],
            json!({
                "machines": 2, "ready": 2, "stopped": 0, "measured": 2,
                "cores": 103, "cores_busy": 0.86, "holding": 1, "sessions": 2,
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
                "work · 5 machines, 3 ready · 4 cost money, 1 stopped, 1 out of reach, \
                 2 ready with at least 5 sessions: 72 of their 192 cores busy (38%)"
            ),
            "skiff's node says none it holds, so the five are a least: {shown}"
        );
        let narrow = said(&read(&machines, &sessions, now()), "work", 80, false);
        let head: Vec<&str> = narrow.lines().take(2).collect();
        assert_eq!(
            head.iter()
                .map(|line| line.trim())
                .collect::<Vec<_>>()
                .join(" "),
            shown.lines().next().expect("a head"),
            "a terminal's width breaks the head in two: {narrow}"
        );
        assert!(
            head.iter().all(|line| line.chars().count() <= 80)
                && !head[0].starts_with(' ')
                && head[1].starts_with("  "),
            "each within the width, the second hung under the first: {narrow}"
        );
        let silent = [
            machine("osprey", true, Readiness::Ready, 96, Some(0.25), Some(3)),
            machine("skiff", true, Readiness::Ready, 96, None, Some(2)),
            machine("wren", true, Readiness::Ready, 96, Some(0.75), Some(0)),
        ];
        let part = said(&read(&silent[..2], &[], now()), "work", 200, false);
        assert_eq!(
            part.lines().next(),
            Some(
                "work · 2 machines · 2 cost money, 2 ready with 5 sessions: \
                 24 of 96 cores busy (25%) on the 1 that says"
            ),
            "the sessions are of both, the cores of the one that says how \
             busy its are: {part}"
        );
        let parts = said(&read(&silent, &[], now()), "work", 200, false);
        assert_eq!(
            parts.lines().next(),
            Some(
                "work · 3 machines · 3 cost money, 3 ready with 5 sessions: \
                 96 of 192 cores busy (50%) on the 2 that say"
            ),
            "{parts}"
        );
        let unsaid = said(&read(&silent[1..2], &[], now()), "work", 200, false);
        assert_eq!(
            unsaid.lines().next(),
            Some("work · 1 machine · 1 costs money, 1 ready with 2 sessions: no cores said"),
            "sessions are said though no cores are: {unsaid}"
        );
        let one = [machine(
            "osprey",
            true,
            Readiness::Ready,
            96,
            Some(0.25),
            Some(1),
        )];
        let one = said(&read(&one, &[], now()), "work", 200, false);
        assert_eq!(
            one.lines().next(),
            Some(
                "work · 1 machine · 1 costs money, 1 ready with 1 session: \
                 24 of their 96 cores busy (25%)"
            ),
            "{one}"
        );
        let none_ready = said(&read(&machines[3..], &sessions, now()), "work", 200, false);
        assert_eq!(
            none_ready.lines().next(),
            Some("work · 2 machines, 0 ready · 2 cost money, 1 stopped, 1 out of reach, 0 ready"),
            "with none taking work there are no cores or sessions to say: {none_ready}"
        );
    }
}
