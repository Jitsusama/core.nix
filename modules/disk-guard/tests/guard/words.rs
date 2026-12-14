use disk_guard::band::Band;
use disk_guard::words::{Room, cleared, filesystem, machine, span};
use std::path::Path;

const GIB: u64 = 1 << 30;

fn room(path: &str, band: Band, free: u64, full_in: Option<f64>) -> Room<'_> {
    Room {
        path: Path::new(path),
        band,
        free,
        size: 1000 * GIB,
        full_in,
        nix_floor: None,
        cleared_all: false,
        waiting: false,
        unmeasured: false,
    }
}

// A disk no step can measure gets no pass of its own, so nothing of
// what the guard does there is said of it, nor when it fills: only
// what it was when last measured. It leads the machine's sentence
// over a healthy disk's room, which would read as all being well.
#[test]
fn a_disk_that_cant_be_measured_is_said_as_it_was_last_measured() {
    let blind = |band| Room {
        unmeasured: true,
        cleared_all: true,
        ..room("/", band, 12 * GIB, Some(3600.0))
    };
    let said = [
        Band::Healthy,
        Band::Filling,
        Band::NearlyFull,
        Band::CriticallyFull,
    ]
    .map(|band| filesystem(&blind(band), None));
    assert_eq!(
        said,
        [
            "The disk can't be measured; it had 12.0 GiB free when last measured.",
            "The disk can't be measured; it was filling, with 12.0 GiB free when last measured.",
            "The disk can't be measured; it was nearly full, with 12.0 GiB free when last \
             measured.",
            "The disk can't be measured; it was critically full, with 12.0 GiB free when last \
             measured.",
        ],
        "a disk that can't be measured is said to be clearing, or to fill, or as measured now"
    );
    // As a status says one: with no forecast, which alone would lead
    // the machine's sentence over a healthy disk with none. So the
    // healthy disk beside it has one, and still doesn't lead.
    let held = Room {
        full_in: None,
        ..blind(Band::Healthy)
    };
    let roomy = room("/data", Band::Healthy, 500 * GIB, Some(3600.0));
    let short = room("/data", Band::NearlyFull, 50 * GIB, None);
    assert_eq!(
        (machine(&[roomy, held], None), machine(&[short, held], None)),
        (filesystem(&held, None), filesystem(&short, None)),
        "the machine's sentence passed over a disk that can't be measured for a healthy \
         disk's room, or told it before a disk short of room"
    );
}

#[test]
fn a_filling_disk_a_writers_hold_keeps_passes_off_says_its_clearing_waits_unless_none_is_left() {
    let held = |band, cleared_all| {
        filesystem(
            &Room {
                waiting: true,
                cleared_all,
                ..room("/", band, 200 * GIB, None)
            },
            None,
        )
    };
    let waits = "The disk is filling, with 200.0 GiB free. \
                 The guard waits to clear while heavy writing is held off.";
    assert_eq!(held(Band::Filling, false), waits);
    assert!(
        held(Band::Filling, true).contains("has cleared all it may"),
        "a held disk with nothing left to clear said clearing was to come: {}",
        held(Band::Filling, true),
    );
    assert_eq!(held(Band::Healthy, false), "The disk has 200.0 GiB free.");
    // A hold waits no pass at nearly full or worse, so they say what
    // the guard does.
    assert!(
        held(Band::NearlyFull, false).contains("is clearing everything"),
        "a nearly full disk under a hold said: {}",
        held(Band::NearlyFull, false),
    );
    assert!(
        !held(Band::CriticallyFull, false).contains("waits"),
        "a critically full disk under a hold said it waits: {}",
        held(Band::CriticallyFull, false),
    );
}

#[test]
fn a_healthy_disk_says_how_much_is_free_and_nothing_more() {
    assert_eq!(
        filesystem(&room("/", Band::Healthy, 412 * GIB, None), None),
        "The disk has 412.0 GiB free."
    );
}

#[test]
fn a_disk_filling_fast_says_when_it_fills() {
    assert_eq!(
        filesystem(
            &room("/", Band::Healthy, 300 * GIB, Some(5.0 * 3600.0)),
            None
        ),
        "The disk has 300.0 GiB free. At this rate it fills in 5 h."
    );
    assert_eq!(
        filesystem(
            &room("/", Band::Healthy, 300 * GIB, Some(30.0 * 86400.0)),
            None
        ),
        "The disk has 300.0 GiB free.",
        "a month away is nothing to tell"
    );
}

#[test]
fn a_forecast_whose_moment_has_passed_says_nothing() {
    assert_eq!(
        filesystem(&room("/", Band::Filling, 104 * GIB, Some(-3600.0)), None),
        "The disk is filling, with 104.0 GiB free. \
         The guard is clearing builds and caches nobody has used lately.",
        "a disk with room left hasn't filled, whatever an old forecast said"
    );
}

#[test]
fn a_disk_above_nixs_floor_says_when_it_reaches_it_not_when_it_fills() {
    assert_eq!(
        filesystem(
            &Room {
                nix_floor: Some(50 * GIB),
                ..room("/", Band::Healthy, 170 * GIB, Some(22.0 * 3600.0))
            },
            None
        ),
        "The disk has 170.0 GiB free. At this rate it reaches the 50.0 GiB Nix keeps free \
         in 22 h, where Nix collects its own garbage as it builds."
    );
}

/// Reaching Nix's floor is routine, Nix collecting there, so a machine whose
/// store reaches it sooner than another disk fills names the disk that
/// fills.
#[test]
fn a_machine_names_a_disk_filling_before_one_reaching_nixs_floor() {
    let store = Room {
        nix_floor: Some(50 * GIB),
        ..room("/", Band::Healthy, 170 * GIB, Some(5.0 * 3600.0))
    };
    let builds = room("/var/builds", Band::Healthy, 100 * GIB, Some(10.0 * 3600.0));
    assert_eq!(
        machine(&[store, builds], None),
        "/var/builds has 100.0 GiB free. At this rate it fills in 10 h."
    );
}

/// A disk whose fill isn't worth telling, a forecast already passed or a
/// month away, gives way to the store's time to Nix's floor, so a machine
/// with only that to say still says it.
#[test]
fn a_machine_tells_nixs_floor_when_no_other_disk_fills_soon() {
    let store = Room {
        nix_floor: Some(50 * GIB),
        ..room("/", Band::Healthy, 170 * GIB, Some(5.0 * 3600.0))
    };
    let floor = "The disk has 170.0 GiB free. At this rate it reaches the 50.0 GiB Nix keeps free \
         in 5 h, where Nix collects its own garbage as it builds.";
    for (builds_in, why) in [
        (-3600.0, "a passed forecast"),
        (30.0 * 86400.0, "a month away"),
    ] {
        let builds = room("/var/builds", Band::Healthy, 100 * GIB, Some(builds_in));
        assert_eq!(
            machine(&[store, builds], None),
            floor,
            "another disk with {why} leaves the floor to be told"
        );
    }
}

#[test]
fn each_band_below_healthy_says_what_the_guard_is_doing() {
    let said = |band, free| filesystem(&room("/", band, free, None), None);
    assert_eq!(
        said(Band::Filling, 180 * GIB),
        "The disk is filling, with 180.0 GiB free. \
         The guard is clearing builds and caches nobody has used lately."
    );
    assert_eq!(
        said(Band::NearlyFull, 60 * GIB),
        "The disk is nearly full, with 60.0 GiB free. \
         The guard is clearing everything it safely can."
    );
    assert_eq!(
        said(Band::CriticallyFull, 20 * GIB),
        "The disk is critically full, with 20.0 GiB free. Saves may fail; \
         the guard is clearing everything it can and may freeze what is filling it."
    );
}

#[test]
fn a_band_whose_pass_left_nothing_to_clear_says_so_rather_than_clearing() {
    let said = |band, free| {
        filesystem(
            &Room {
                cleared_all: true,
                ..room("/", band, free, None)
            },
            None,
        )
    };
    assert_eq!(
        said(Band::Filling, 180 * GIB),
        "The disk is filling, with 180.0 GiB free. \
         The guard has cleared all it may; what's left is in use or kept."
    );
    assert_eq!(
        said(Band::NearlyFull, 60 * GIB),
        "The disk is nearly full, with 60.0 GiB free. \
         The guard has cleared all it safely can; delete something you don't need."
    );
    assert_eq!(
        said(Band::CriticallyFull, 20 * GIB),
        "The disk is critically full, with 20.0 GiB free. Saves may fail; \
         the guard has cleared all it can and may freeze what is filling it."
    );
    assert_eq!(
        said(Band::Healthy, 400 * GIB),
        "The disk has 400.0 GiB free."
    );
}

#[test]
fn a_disk_is_named_as_people_know_it() {
    let home = Path::new("/home/u");
    let said = |path| filesystem(&room(path, Band::Healthy, GIB, None), Some(home));
    assert_eq!(said("/"), "The disk has 1.0 GiB free.");
    assert_eq!(said("/nix/store"), "The Nix store has 1.0 GiB free.");
    assert_eq!(said("/home/u"), "Your home folder has 1.0 GiB free.");
    assert_eq!(said("/home/u/vms"), "~/vms has 1.0 GiB free.");
    assert_eq!(said("/data"), "/data has 1.0 GiB free.");
}

#[test]
fn the_machine_speaks_for_its_worst_disk() {
    let disks = [
        room("/", Band::Healthy, 400 * GIB, None),
        room("/scratch", Band::NearlyFull, 60 * GIB, None),
    ];
    assert_eq!(machine(&disks, None), filesystem(&disks[1], None));
}

// With room everywhere, the system disk speaks for the machine: on 12
// November a build disk of 47 GiB with 20 GiB free led while / had over
// 300 GiB, and Joel read a nearly full laptop. A smaller disk leads only
// once it's in a worse band, or filling fast.
#[test]
fn a_machine_with_room_everywhere_says_so_by_its_system_disk() {
    let disks = [
        room("/scratch", Band::Healthy, 20 * GIB, None),
        room("/", Band::Healthy, 300 * GIB, None),
    ];
    assert_eq!(
        machine(&disks, None),
        "Plenty of room: 300.0 GiB free on the disk."
    );
    assert_eq!(
        machine(&disks[..1], None),
        "Plenty of room: 20.0 GiB free on /scratch.",
        "without the system disk, the tightest watched speaks"
    );
    let disks = [
        room("/", Band::Healthy, 400 * GIB, None),
        room("/scratch", Band::Healthy, 300 * GIB, None),
    ];
    assert_eq!(
        machine(&disks[..1], None),
        "Plenty of room: 400.0 GiB free on the disk."
    );
    let disks = [
        room("/", Band::Healthy, 300 * GIB, None),
        room("/scratch", Band::Healthy, 20 * GIB, Some(-3600.0)),
    ];
    assert_eq!(
        machine(&disks, None),
        "Plenty of room: 300.0 GiB free on the disk.",
        "a forecast whose moment passed doesn't put the small disk first"
    );
}

#[test]
fn a_machine_filling_fast_says_so_while_still_healthy() {
    let disks = [room("/", Band::Healthy, 300 * GIB, Some(3.0 * 3600.0))];
    assert_eq!(machine(&disks, None), filesystem(&disks[0], None));
}

#[test]
fn a_machine_watching_nothing_says_so() {
    assert_eq!(machine(&[], None), "Not watching any disk yet.");
}

#[test]
fn what_was_cleared_is_said_by_what_it_was() {
    // Its size is its files' as read, which on a compressed disk can be
    // three times what clearing them frees, so it's said as theirs.
    let home = Some(Path::new("/home/u"));
    assert_eq!(
        cleared(
            "target",
            Path::new("/home/u/src/app/target"),
            42 * GIB,
            home
        ),
        "Cleared a Rust build, ~/src/app/target (42.0 GiB of files)."
    );
    assert_eq!(
        cleared("cache", Path::new("/home/u/.cache/go-build"), GIB, home),
        "Cleared a cache, ~/.cache/go-build (1.0 GiB of files)."
    );
    assert_eq!(
        cleared("garbage", Path::new("/nix/store/abc-x"), GIB, home),
        "Cleared unused Nix store paths, /nix/store/abc-x (1.0 GiB of files)."
    );
    assert_eq!(
        cleared("something-new", Path::new("/x"), 2048, home),
        "Cleared /x (2.0 KiB of files).",
        "a kind it doesn't know is said by its path alone"
    );
}

#[test]
fn a_span_that_never_ends_says_forever() {
    // A producer whose folder changed is offered as idle forever, and the
    // plan's table once said that as 213503982334601 d 7 h.
    assert_eq!(span(f64::INFINITY), "forever", "a span that never ends");
    assert_eq!(
        span(90.0),
        "1 m 30 s",
        "a span that ends still says its length"
    );
}
