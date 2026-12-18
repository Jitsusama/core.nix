use disk_guard::clock::{Awake, Tick, stamp};

fn tick(wall: f64, monotonic: f64, suspended: f64, boot: &str) -> Tick {
    Tick {
        wall,
        monotonic,
        suspended,
        boot: boot.to_string(),
    }
}

#[test]
fn a_stamp_reads_the_local_time_as_date_does() {
    let wall = 1_794_242_000.75;
    let said = crate::date_at(1_794_242_000, "%Y-%m-%d %H:%M:%S");
    assert_eq!(
        stamp(wall),
        said,
        "a stamp wasn't the local time the machine's own date says"
    );
}

// A profile's young generations keep the last made in each local day,
// so a day is the machine's own date and nothing finer: read to the
// hour, each generation would be its own day's last, and a filling disk
// would free none of them.
#[test]
fn a_day_is_the_local_date_whatever_the_hour() {
    let wall = 1_794_242_000.75;
    let said = crate::date_at(1_794_242_000, "%Y %m %d %H");
    let mut parts = said.split(' ').map(|part| part.parse::<u32>().unwrap());
    let (year, month, day) = (parts.next(), parts.next(), parts.next());
    let hour = parts.next().unwrap();
    let read = disk_guard::clock::day(wall)
        .map(|(year, month, day)| (u32::try_from(year).ok(), Some(month), Some(day)));
    assert_eq!(read, Some((year, month, day)), "the day `date` says");
    // An hour on within that day, or an hour back where it ends the day.
    let beside = if hour < 23 {
        wall + 3600.0
    } else {
        wall - 3600.0
    };
    assert_eq!(
        disk_guard::clock::day(beside),
        disk_guard::clock::day(wall),
        "two times an hour apart in one local day read as two days"
    );
    let midnight = wall - f64::from(hour * 3600) - 3600.0;
    assert_ne!(
        disk_guard::clock::day(midnight),
        disk_guard::clock::day(wall),
        "a time before that day's midnight read as within it"
    );
}

#[test]
fn with_no_history_wall_time_counts() {
    crate::assert_exactly(Awake::default().since(0.0, 100.0), 100.0);
}

#[test]
fn the_first_tick_counts_back_to_the_boot() {
    let mut awake = Awake::default();
    awake.observe(&tick(1000.0, 10.0, 0.0, "a"));
    crate::assert_exactly(awake.since(995.0, 1000.0), 5.0);
    // Before the boot, with nothing recorded, wall time stands in.
    crate::assert_exactly(awake.since(900.0, 1000.0), 100.0);
}

#[test]
fn ticks_while_awake_extend_the_span() {
    let mut awake = Awake::default();
    awake.observe(&tick(1000.0, 10.0, 0.0, "a"));
    awake.observe(&tick(1005.0, 15.0, 0.0, "a"));
    crate::assert_exactly(awake.since(995.0, 1005.0), 10.0);
}

#[test]
fn a_suspend_adds_nothing() {
    let mut awake = Awake::default();
    awake.observe(&tick(1000.0, 10.0, 0.0, "a"));
    awake.observe(&tick(4600.0, 15.0, 3595.0, "a"));
    crate::assert_exactly(awake.since(995.0, 4600.0), 10.0);
}

#[test]
fn a_night_off_adds_nothing() {
    let mut awake = Awake::default();
    awake.observe(&tick(1000.0, 10.0, 0.0, "a"));
    awake.observe(&tick(90000.0, 60.0, 0.0, "b"));
    crate::assert_exactly(awake.since(995.0, 90000.0), 65.0);
}

#[test]
fn a_restart_within_a_boot_bridges_the_gap() {
    let mut awake = Awake::default();
    awake.observe(&tick(1000.0, 10.0, 0.0, "a"));
    let saved = serde_json::to_string(&awake).unwrap();
    let mut restarted: Awake = serde_json::from_str(&saved).unwrap();
    restarted.observe(&tick(1030.0, 40.0, 0.0, "a"));
    crate::assert_exactly(restarted.since(995.0, 1030.0), 35.0);
}

#[test]
fn a_wall_clock_set_back_starts_afresh() {
    let mut awake = Awake::default();
    awake.observe(&tick(1000.0, 10.0, 0.0, "a"));
    awake.observe(&tick(500.0, 15.0, 0.0, "a"));
    crate::assert_exactly(awake.since(495.0, 500.0), 5.0);
}

#[test]
fn spans_older_than_the_horizon_are_dropped() {
    let mut awake = Awake::default();
    awake.observe(&tick(1000.0, 10.0, 0.0, "a"));
    awake.observe(&tick(200.0 * 86400.0, 10.0, 0.0, "b"));
    awake.forget_before(100.0 * 86400.0);
    assert_eq!(awake.spans().len(), 1);
}
