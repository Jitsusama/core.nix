use super::*;

#[test]
fn an_idle_host_allows_the_idle_bound_and_the_slack() {
    assert_eq!(
        allowance(Duration::from_secs(2), 0.3),
        Duration::from_secs(2) + SLACK
    );
}

#[test]
fn a_busy_host_stretches_the_bound_by_its_pace() {
    assert_eq!(
        allowance(Duration::from_secs(2), 2.5),
        Duration::from_secs(5) + SLACK
    );
}

#[test]
fn an_oversubscribed_host_stretches_it_no_further_than_the_most_pace() {
    assert_eq!(
        allowance(Duration::from_secs(2), 40.0),
        Duration::from_secs(8) + SLACK
    );
}

#[test]
fn a_pace_never_falls_below_one_or_past_the_most() {
    // Each pace is one of the figures given, unchanged, so comparing their
    // bits is exact.
    assert_eq!(pace(0.0).to_bits(), 1.0_f64.to_bits(), "an idle host");
    assert_eq!(pace(1.5).to_bits(), 1.5_f64.to_bits(), "a busy one");
    assert_eq!(
        pace(MOST_PACE * 3.0).to_bits(),
        MOST_PACE.to_bits(),
        "an oversubscribed one"
    );
    assert_eq!(
        pace(f64::NAN).to_bits(),
        1.0_f64.to_bits(),
        "one that can't be read"
    );
}

#[test]
fn the_last_minutes_ready_tasks_come_first_in_the_load_average() {
    assert_eq!(
        ready_each_minute("23.74 31.78 40.35 12/6940 458458\n").map(f64::to_bits),
        Some(23.74_f64.to_bits())
    );
    assert_eq!(ready_each_minute(""), None, "nothing said");
    assert_eq!(ready_each_minute("busy 1.0"), None, "not a number");
}

#[test]
fn the_host_says_how_many_tasks_were_ready() {
    // Linux's build sandbox leaves /proc/loadavg, and a Mac's getloadavg(3)
    // answers in one, so a bound paced as on an idle host is a fault here.
    let ready = ready_last_minute();

    assert!(
        ready
            .as_ref()
            .is_ok_and(|ready| ready.is_finite() && *ready >= 0.0),
        "the host's load: {ready:?}"
    );
}

#[test]
fn the_host_is_counted_whole_as_vm_helpers_counts_it() {
    let processors = processors();
    let ours = std::thread::available_parallelism().map_or(1, std::num::NonZero::get);

    assert!(
        usize::try_from(processors).is_ok_and(|processors| processors >= ours),
        "{processors} processors counted, fewer than the {ours} this test may run on"
    );
    // Linux lists each processor online in /proc/stat, which a build
    // sandbox leaves where it hides /sys, and from which glibc counts them
    // for os.cpu_count() there.
    #[cfg(not(target_os = "macos"))]
    {
        let stat = std::fs::read_to_string("/proc/stat").expect("the host's processors");
        let listed = stat
            .lines()
            .filter(|line| {
                line.strip_prefix("cpu")
                    .is_some_and(|rest| rest.starts_with(|first: char| first.is_ascii_digit()))
            })
            .count();
        assert_eq!(
            usize::try_from(processors).ok(),
            Some(listed),
            "{listed} processors listed in /proc/stat"
        );
    }
}

#[test]
fn a_step_shorter_than_its_bound_is_within_it() {
    let timed = Timed::start();

    assert!(
        timed.within(Duration::from_secs(60)),
        "{}",
        timed.said(Duration::from_secs(60))
    );
}

#[test]
fn a_step_longer_than_any_pace_allows_is_not_within_it() {
    let timed = Timed {
        began: Instant::now()
            .checked_sub(Duration::from_secs(60))
            .expect("the host has run for a minute"),
        busy: 0.0,
        wrong: None,
        judged: Cell::new(None),
    };

    assert!(
        !timed.within(Duration::from_millis(10)),
        "{}",
        timed.said(Duration::from_millis(10))
    );
}

#[test]
fn a_step_begun_on_a_busy_host_keeps_that_pace_though_the_host_quietens() {
    let timed = Timed {
        began: Instant::now(),
        busy: MOST_PACE,
        wrong: None,
        judged: Cell::new(None),
    };

    assert!(
        timed.allowed(Duration::from_secs(1)) >= Duration::from_secs(4) + SLACK,
        "{}",
        timed.said(Duration::from_secs(1))
    );
}

#[test]
fn a_bound_held_short_stops_short_of_the_wrong_behaviours_time() {
    // Asked, the desktop ends at once; ignoring it, it waits out five
    // seconds. At the most pace a two-second bound would reach eight.
    let timed = Timed {
        began: Instant::now(),
        busy: MOST_PACE,
        wrong: None,
        judged: Cell::new(None),
    }
    .short_of(Duration::from_secs(5));

    assert_eq!(
        timed.allowed(Duration::from_secs(2)),
        Duration::from_secs(5).saturating_sub(SLACK)
    );
}

#[test]
fn a_bound_held_short_keeps_a_stretch_short_of_the_wrong_time() {
    assert_eq!(
        held_short(
            Duration::from_secs(3),
            Duration::from_secs(2),
            Some(Duration::from_secs(5))
        ),
        Duration::from_secs(3),
        "a stretch short of the wrong time is kept"
    );
    assert_eq!(
        held_short(Duration::from_secs(9), Duration::from_secs(2), None),
        Duration::from_secs(9),
        "with no wrong time the stretch stands"
    );
}

#[test]
#[should_panic(expected = "a bound of 2s at idle can't tell a step from the wrong behaviour's 2s")]
fn an_idle_bound_at_the_wrong_time_panics_as_it_is_judged() {
    let timed = Timed::start().short_of(Duration::from_secs(2));

    let _ = timed.within(Duration::from_secs(2));
}

#[test]
#[should_panic(expected = "hold it under 1.75s, 250ms short of it")]
fn an_idle_bound_inside_the_slack_of_the_wrong_time_panics_too() {
    let _ = held_short(
        Duration::from_secs(2),
        Duration::from_millis(1800),
        Some(Duration::from_secs(2)),
    );
}

#[test]
fn what_a_failure_says_names_both_bounds() {
    // Begun at the most pace, so the bound on this machine is the most
    // whatever the host's load now.
    let timed = Timed {
        began: Instant::now(),
        busy: MOST_PACE,
        wrong: None,
        judged: Cell::new(None),
    };

    let said = timed.said(Duration::from_secs(2));

    assert!(
        said.ends_with("where 2s is allowed at idle and 8.25s on this machine"),
        "{said}"
    );
}

#[test]
fn what_a_failure_says_is_what_was_judged() {
    let timed = Timed {
        began: Instant::now()
            .checked_sub(Duration::from_secs(60))
            .expect("the host has run for a minute"),
        busy: 0.0,
        wrong: None,
        judged: Cell::new(None),
    };
    let judged = timed.within(Duration::from_millis(10));

    let said = timed.said(Duration::from_millis(10));

    assert!(!judged, "{said}");
    let Some(Judged { took, allowed, .. }) = timed.judged.get() else {
        panic!("within kept nothing of what it judged: {said}");
    };
    assert_eq!(
        said,
        format!("took {took:?}, where 10ms is allowed at idle and {allowed:?} on this machine")
    );
}
