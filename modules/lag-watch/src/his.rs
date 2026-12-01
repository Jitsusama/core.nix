//! What Joel's own units in his app.slice stalled, apart from the units
//! there that surely aren't his: the hourly test call's, a pi host's and a
//! mycelium pi's. cadence's hour reads it as "Joel slowed": the slice's
//! own pressure counted the test call, waiting for a CPU at :35 each hour,
//! as Joel slowed, 27 of 55 such minutes on 1 December (16V6F4 1c9e8001).
//!
//! The kernel keeps pressure per cgroup, and a slice's can't be split
//! among its units, since their stalls overlap. Two figures are each at
//! most what his units stalled: the most any one of them did, and the
//! slice's less all that the units not his did. Each share is the larger
//! of the two, and never more than the slice's.

use crate::window::{Snapshot, Stalls};

/// The group the stalls of Joel's own units in app.slice are kept under,
/// beside the slices'.
pub const APPS: &str = "app-his";

/// What units in his app.slice that surely aren't his are named from: the
/// hourly test call's, `call-under-load.service`, and an agent's pi, in
/// mycelium's (`mycelium-pi-*`) or its hosts' (`pi-host-*`). A terminal's
/// (`kitty-*`) may be his own, so it counts as his.
const NOT_HIS: [&str; 3] = ["call-under-load", "mycelium-pi-", "pi-host-"];

impl Stalls {
    /// Each share, in the order the fields are declared.
    fn each(&self) -> [f64; 6] {
        [
            self.cpu_some,
            self.cpu_full,
            self.memory_some,
            self.memory_full,
            self.io_some,
            self.io_full,
        ]
    }

    /// The stalls whose shares are `each`, in the order `each` gives them.
    fn of(each: [f64; 6]) -> Self {
        let [
            cpu_some,
            cpu_full,
            memory_some,
            memory_full,
            io_some,
            io_full,
        ] = each;
        Stalls {
            cpu_some,
            cpu_full,
            memory_some,
            memory_full,
            io_some,
            io_full,
        }
    }
}

/// Whether the unit `name` in his app.slice is surely not his.
fn not_his(name: &str) -> bool {
    NOT_HIS.iter().any(|not| name.starts_with(not))
}

/// What his own units in app.slice stalled from `then` to `now`, over
/// `seconds`, given the slice's `whole`. A unit read only at one end of
/// the window is left out, as the slices are.
pub fn apps(then: &Snapshot, now: &Snapshot, seconds: f64, whole: &Stalls) -> Stalls {
    let mut most_of_his = [0.0; 6];
    let mut all_not_his = [0.0; 6];
    for (name, g) in &now.apps {
        let Some(old) = then.apps.get(name) else {
            continue;
        };
        let each = Stalls::between(g, old, seconds).each();
        for (i, share) in each.into_iter().enumerate() {
            if not_his(name) {
                all_not_his[i] += share;
            } else {
                most_of_his[i] = f64::max(most_of_his[i], share);
            }
        }
    }
    let whole = whole.each();
    Stalls::of(std::array::from_fn(|i| {
        f64::max(most_of_his[i], whole[i] - all_not_his[i]).clamp(0.0, whole[i])
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kernel::{Group, Stall};

    /// A unit's group that has stalled `cpu` microseconds on a CPU, some.
    fn cpu(some: u64) -> Group {
        Group {
            cpu: Stall { some, full: 0 },
            ..Group::default()
        }
    }

    /// A ten-second window's two ends, each unit's CPU stall at the start
    /// and at the end.
    fn window(units: &[(&str, u64, u64)]) -> (Snapshot, Snapshot) {
        let at = |at: f64, pick: fn(&(&str, u64, u64)) -> u64| Snapshot {
            at,
            apps: units
                .iter()
                .map(|unit| (unit.0.to_owned(), cpu(pick(unit))))
                .collect(),
            ..Snapshot::default()
        };
        (at(0.0, |u| u.1), at(10.0, |u| u.2))
    }

    fn slice(cpu_some: f64) -> Stalls {
        Stalls {
            cpu_some,
            ..Stalls::default()
        }
    }

    #[test]
    fn the_test_call_waiting_alone_is_no_wait_of_his() {
        // The test call waits 0.5 s of ten, 5%, and his browser nothing.
        let (then, now) = window(&[
            ("call-under-load.service", 0, 500_000),
            ("app-com.google.Chrome-12.scope", 0, 0),
        ]);
        assert_eq!(
            apps(&then, &now, 10.0, &slice(5.0)).cpu_some,
            0.0,
            "the test call's own wait was counted as his"
        );
    }

    #[test]
    fn his_units_wait_counts_though_the_test_call_waited_alongside() {
        // Both wait the same 0.4 s, so the slice reads 4%, not 8%.
        let (then, now) = window(&[
            ("call-under-load.service", 0, 400_000),
            ("app-com.google.Chrome-12.scope", 0, 400_000),
        ]);
        assert_eq!(
            apps(&then, &now, 10.0, &slice(4.0)).cpu_some,
            4.0,
            "his wait went uncounted beside the test call's"
        );
        // The slice is read a moment apart from its units, so a unit can
        // read more than it did.
        assert_eq!(
            apps(&then, &now, 10.0, &slice(3.5)).cpu_some,
            3.5,
            "his units' stall was said past the slice's own"
        );
    }

    #[test]
    fn his_units_waiting_apart_count_as_the_slice_less_what_isnt_his() {
        // His browser and Slack wait 0.2 s each, at different moments, and a
        // pi host 0.1 s: the slice reads 5%, so his read at least 4%.
        let (then, now) = window(&[
            ("app-com.google.Chrome-12.scope", 0, 200_000),
            ("app-niri-slack-8.scope", 0, 200_000),
            ("pi-host-3.service", 0, 100_000),
        ]);
        let his = apps(&then, &now, 10.0, &slice(5.0)).cpu_some;
        assert!(
            (his - 4.0).abs() < 1e-9,
            "his units waiting apart read only the most of one: {his}"
        );
    }

    #[test]
    fn his_own_terminal_counts_as_his_and_a_unit_seen_once_counts_nowhere() {
        let (then, mut now) = window(&[("kitty-70-0.scope", 0, 300_000)]);
        now.apps
            .insert("mycelium-pi-4.scope".to_owned(), cpu(900_000));
        assert_eq!(
            apps(&then, &now, 10.0, &slice(3.0)).cpu_some,
            3.0,
            "a terminal, which may be his, wasn't counted, or a unit new in the \
             window was taken from his"
        );
    }
}
