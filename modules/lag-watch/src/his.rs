//! What Joel's own units in his app.slice stalled, apart from the units
//! there that surely aren't his: the hourly test call's, a pi host's and a
//! mycelium pi's. cadence's hour reads it as "Joel slowed": the slice's
//! own pressure counted the test call, waiting for a CPU at :35 each hour,
//! as Joel slowed, 27 of 55 such minutes on 1 December (16V6F4 1c9e8001).
//!
//! The kernel keeps pressure per cgroup, and a slice's can't be split
//! among its units, since their stalls overlap. So each share is at least
//! what his units stalled, never less, since reading less would hide a
//! pain: the sum of his units' own, which counts twice what two of them
//! stalled at once, and never more than the slice's. A unit first read
//! inside the window counts from nothing, as its cgroup began there; one
//! of his that ended in it took its stall with it, so the window reads the
//! slice's. Units not his never enter, so the test call starting inside a
//! window, Chrome and all, is left out as it is when it runs on.
//!
//! Names alone tell his units, so a unit `systemd-run` made or an agent's
//! browser in a scope of its own reads as his until jobs-sorter moves it:
//! more than he waited, never less.

use crate::kernel::Group;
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

/// Whether a unit's totals went back from `old` to `now`, as when it
/// restarted under the same name inside the window, or was read as it was
/// torn down: its cgroup began again, so what it stalled before is lost.
fn went_back(now: &Group, old: &Group) -> bool {
    [
        (now.cpu, old.cpu),
        (now.memory, old.memory),
        (now.io, old.io),
    ]
    .iter()
    .any(|(now, old)| now.some < old.some || now.full < old.full)
}

/// What his own units in app.slice stalled from `then` to `now`, over
/// `seconds`, given the slice's `whole`: their sum, at most the slice's.
/// A full share is capped at the slice's some, since all of his units
/// waiting at once is some of the slice waiting. What the slice stalled
/// past all its units read at the window's end is a unit's that lived
/// and ended inside it, read at neither end, as a launcher's scope for a
/// screenshot may: it counts as his, but in a window where a unit not his
/// ended or restarted too, since then it can't be told whose it was. A unit
/// not his read at neither end, as the minutely camera check may be, is
/// counted as his so: names can't tell it there, and of hiding his wait
/// and saying a moment too much, the second is the lesser.
pub fn apps(then: &Snapshot, now: &Snapshot, seconds: f64, whole: &Stalls) -> Stalls {
    let whole = whole.each();
    let his = |name: &&String| !not_his(name);
    let ended = |name: &String, old: &Group| now.apps.get(name).is_none_or(|g| went_back(g, old));
    let (his_ended, others_ended) = then
        .apps
        .iter()
        .filter(|(name, old)| ended(name, old))
        .fold((false, false), |(h, o), (name, _)| {
            if his(&name) { (true, o) } else { (h, true) }
        });
    if his_ended {
        return Stalls::of(whole);
    }
    let nothing = Group::default();
    let mut sum = [0.0; 6];
    let mut all = [0.0; 6];
    for (name, g) in &now.apps {
        let old = then.apps.get(name).unwrap_or(&nothing);
        for (i, share) in Stalls::between(g, old, seconds)
            .each()
            .into_iter()
            .enumerate()
        {
            all[i] += share;
            if his(&name) {
                sum[i] += share;
            }
        }
    }
    let unread = |i: usize| {
        if others_ended {
            0.0
        } else {
            f64::max(whole[i] - all[i], 0.0)
        }
    };
    // The fields go some, full, for each of the three, so a field's some
    // is the even one at or before it. `min` gives the other for a NaN.
    Stalls::of(std::array::from_fn(|i| {
        (sum[i] + unread(i)).min(whole[i - i % 2])
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kernel::Stall;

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
    fn the_test_call_starting_inside_a_window_is_no_wait_of_his() {
        // At :35 the test call starts, Chrome and all, and waits 0.5 s of
        // the ten it was there for, all the slice waited.
        let (then, mut now) = window(&[("app-com.google.Chrome-12.scope", 0, 0)]);
        now.apps
            .insert("call-under-load.service".to_owned(), cpu(500_000));
        assert_eq!(
            apps(&then, &now, 10.0, &slice(5.0)).cpu_some,
            0.0,
            "the test call's start-up was counted as his"
        );
    }

    #[test]
    fn his_unit_starting_inside_a_window_counts_from_nothing() {
        // His Slack opens inside the window and waits 0.3 s there, and the
        // test call 0.2 s at other moments; a pi host ends, so no stall
        // unread goes to him.
        let (mut then, mut now) = window(&[("call-under-load.service", 0, 200_000)]);
        now.apps
            .insert("app-niri-slack-8.scope".to_owned(), cpu(300_000));
        then.apps.insert("pi-host-3.service".to_owned(), cpu(0));
        assert_eq!(
            apps(&then, &now, 10.0, &slice(5.0)).cpu_some,
            3.0,
            "a unit of his new in the window went uncounted, or the slice was read"
        );
    }

    #[test]
    fn his_unit_living_wholly_inside_a_window_is_the_slice_s_wait_no_unit_read() {
        // A screenshot's scope opens, waits 0.3 s and ends inside the
        // window, and the test call waits 0.1 s apart.
        let (then, now) = window(&[("call-under-load.service", 0, 100_000)]);
        assert_eq!(
            apps(&then, &now, 10.0, &slice(4.0)).cpu_some,
            3.0,
            "a unit of his read at neither end had its wait taken from him"
        );
    }

    #[test]
    fn his_unit_whose_any_total_went_back_reads_as_restarted() {
        // 1Password restarted inside the window: its CPU waits rose past
        // what they were, but its io's full went back. The test call's
        // 0.3 s and its read 0.1 s are all the slice's 4% but for what
        // the restart lost.
        let unit = |cpu: u64, io_full: u64| Group {
            cpu: Stall { some: cpu, full: 0 },
            io: Stall {
                some: 900_000,
                full: io_full,
            },
            ..Group::default()
        };
        let (mut then, mut now) = window(&[("call-under-load.service", 0, 300_000)]);
        then.apps
            .insert("onepassword.service".into(), unit(100_000, 500_000));
        now.apps
            .insert("onepassword.service".into(), unit(200_000, 100_000));
        assert_eq!(
            apps(&then, &now, 10.0, &slice(4.0)).cpu_some,
            4.0,
            "a unit whose io full alone went back wasn't read as restarted"
        );
    }

    #[test]
    fn his_unit_restarting_inside_a_window_leaves_the_slice_s_whole() {
        // His 1Password waited 0.9 s before, then restarted inside the
        // window, its new cgroup reading 0.1 s.
        let (then, now) = window(&[
            ("call-under-load.service", 0, 100_000),
            ("onepassword.service", 900_000, 100_000),
        ]);
        assert_eq!(
            apps(&then, &now, 10.0, &slice(4.0)).cpu_some,
            4.0,
            "a unit of his that restarted in the window had its wait taken from him"
        );
    }

    #[test]
    fn a_unit_not_his_ending_inside_a_window_leaves_his_own() {
        // The test call waits 0.5 s and ends inside the window, and his
        // browser waits 0.2 s apart.
        let (mut then, now) = window(&[("app-com.google.Chrome-12.scope", 0, 200_000)]);
        then.apps
            .insert("call-under-load.service".to_owned(), cpu(0));
        assert_eq!(
            apps(&then, &now, 10.0, &slice(7.0)).cpu_some,
            2.0,
            "the test call's last wait was counted as his, or his own went uncounted"
        );
    }

    #[test]
    fn a_unit_not_his_restarting_inside_a_window_leaves_his_own() {
        // The test call's totals went back, as when it's read torn down,
        // and his browser waits 0.2 s apart from its 0.5 s.
        let (then, now) = window(&[
            ("app-com.google.Chrome-12.scope", 0, 200_000),
            ("call-under-load.service", 900_000, 100_000),
        ]);
        assert_eq!(
            apps(&then, &now, 10.0, &slice(7.0)).cpu_some,
            2.0,
            "a unit not his read as torn down gave its wait to him"
        );
    }

    #[test]
    fn his_unit_ending_inside_a_window_leaves_the_slice_s_whole() {
        // His Slack waits and quits inside the window, so what it waited
        // there is read nowhere but in the slice.
        let (mut then, now) = window(&[("call-under-load.service", 0, 100_000)]);
        then.apps
            .insert("app-niri-slack-8.scope".to_owned(), cpu(0));
        assert_eq!(
            apps(&then, &now, 10.0, &slice(4.0)).cpu_some,
            4.0,
            "a unit of his that ended in the window had its wait taken from him"
        );
    }

    #[test]
    fn each_of_his_shares_is_read_from_its_own_field_and_capped_at_its_some() {
        let stalled = |us: u64| Stall {
            some: us,
            full: us / 2,
        };
        let unit = |s: [u64; 3]| Group {
            cpu: stalled(s[0]),
            memory: stalled(s[1]),
            io: stalled(s[2]),
            ..Group::default()
        };
        let mut then = Snapshot::default();
        then.apps
            .insert("app-niri-slack-8.scope".into(), unit([0; 3]));
        let mut now = Snapshot {
            at: 10.0,
            ..Snapshot::default()
        };
        now.apps.insert(
            "app-niri-slack-8.scope".into(),
            unit([100_000, 200_000, 400_000]),
        );
        let roomy = Stalls::of([1.0, 0.0, 2.0, 0.0, 4.0, 0.0]);
        assert_eq!(
            apps(&then, &now, 10.0, &roomy).each(),
            [1.0, 0.5, 2.0, 1.0, 4.0, 2.0],
            "a share was read from another field, or a full one capped at the slice's full"
        );
        let tight = Stalls::of([0.4, 0.0, 0.8, 0.0, 3.0, 0.0]);
        assert_eq!(
            apps(&then, &now, 10.0, &tight).each(),
            [0.4, 0.4, 0.8, 0.8, 3.0, 2.0],
            "a share was said past the slice's some"
        );
    }

    #[test]
    fn his_units_waiting_apart_count_together_and_none_that_isnt_his() {
        // His browser and Slack wait 0.2 s each, at different moments, and a
        // pi host 0.1 s: the slice reads 5%, and his 4%, not the 2% of one.
        let (then, now) = window(&[
            ("app-com.google.Chrome-12.scope", 0, 200_000),
            ("app-niri-slack-8.scope", 0, 200_000),
            ("pi-host-3.service", 0, 100_000),
        ]);
        let his = apps(&then, &now, 10.0, &slice(5.0)).cpu_some;
        assert!(
            (his - 4.0).abs() < 1e-9,
            "his units waiting apart read only the most of one, or with the pi \
             host's: {his}"
        );
    }

    #[test]
    fn his_own_terminal_counts_as_his_and_an_agent_s_pi_new_in_a_window_not() {
        // His terminal waits 0.3 s and a mycelium pi, new in the window,
        // 0.2 s at the same moments, so the slice reads 3%.
        let (then, mut now) = window(&[("kitty-70-0.scope", 0, 300_000)]);
        now.apps
            .insert("mycelium-pi-4.scope".to_owned(), cpu(200_000));
        assert_eq!(
            apps(&then, &now, 10.0, &slice(3.0)).cpu_some,
            3.0,
            "a terminal, which may be his, wasn't counted"
        );
        assert_eq!(
            apps(&then, &now, 10.0, &slice(5.0)).cpu_some,
            3.0,
            "an agent's pi new in the window was counted as his"
        );
    }
}
