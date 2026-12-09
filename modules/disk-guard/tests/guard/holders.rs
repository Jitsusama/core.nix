use disk_guard::activity::Use;
use disk_guard::anchor::Dir;
use disk_guard::config::Config;
use disk_guard::holders::{
    self, Kind, LastMeasure, MOVED, Offered, Offers, Place, Sized, due, holders, mark, places,
};
use disk_guard::keeps::{Keep, Keeps};
use disk_guard::ledger::{Grown, Growth};
use disk_guard::subvolume::Stamp;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

/// A home with a checkout, a worktree, a quest's workspace and a cache,
/// each with a file of `kib` KiB in it, and a config naming them as this
/// machine's sources do: the workspaces under a cargo root as well.
fn home(root: &Path) -> Config {
    let write = |path: &str, kib: usize| {
        let path = root.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, vec![7u8; kib * 1024]).unwrap();
    };
    write("src/app/main.rs", 8);
    write("trees/fix-1/target/debug/app", 64);
    write("trees/fix-1/.git", 1);
    write("cache/quests/QEST-20261026-ABCDEF/build.log", 32);
    write("cache/sccache/blob", 16);
    Config::parse(&format!(
        r#"{{ "version": 1, "scope": "user",
             "nix": {{ "bin": "{0}/no-nix/nix", "store": "{0}/no-nix/store" }},
             "sources": {{
               "src": {{ "kind": "cargo", "roots": ["{0}/src", "{0}/trees", "{0}/cache/quests"] }},
               "targets": {{ "kind": "cargo", "roots": ["{0}/cache"] }},
               "sccache": {{ "kind": "cache", "path": "{0}/cache/sccache" }},
               "workspaces": {{ "kind": "workspaces", "path": "{0}/cache/quests",
                                "quests": "{0}/quests" }} }} }}"#,
        root.display()
    ))
    .unwrap()
}

fn found(config: &Config) -> Vec<(String, Kind, String)> {
    let mut found: Vec<_> = places(config)
        .into_iter()
        .map(|place| {
            let path = place.path.to_string_lossy().into_owned();
            (path, place.owner.kind, place.owner.name)
        })
        .collect();
    found.sort_by(|one, other| one.0.cmp(&other.0));
    found
}

#[test]
fn each_place_is_the_folder_under_a_root_named_by_whose_it_is() {
    let dir = tempfile::tempdir().unwrap();
    let root = fs::canonicalize(dir.path()).unwrap();
    let config = home(&root);
    let at = |path: &str| root.join(path).to_string_lossy().into_owned();
    assert_eq!(
        found(&config),
        [
            (
                at("cache/quests/QEST-20261026-ABCDEF"),
                Kind::Quest,
                "QEST-20261026-ABCDEF".to_owned()
            ),
            (at("cache/sccache"), Kind::Cache, "sccache".to_owned()),
            (at("src/app"), Kind::Other, "app".to_owned()),
            (at("trees/fix-1"), Kind::Worktree, "fix-1".to_owned()),
        ],
        "the cache root's own quests folder holds the quests, so it isn't one"
    );
}

#[test]
fn a_place_is_sized_as_it_takes_the_disk() {
    let dir = tempfile::tempdir().unwrap();
    let root = fs::canonicalize(dir.path()).unwrap();
    let config = home(&root);
    let (measured, spared) = measure(places(&config), &mut Sized::default(), &|_, _| None);
    assert_eq!(spared, 0, "nothing says a place is as it was");
    let size = |name: &str| taken(&measured, name);
    assert!(size("fix-1") >= 65 * 1024, "{measured:?}");
    assert!(size("QEST-20261026-ABCDEF") >= 32 * 1024, "{measured:?}");
    assert!(size("fix-1") > size("QEST-20261026-ABCDEF"), "{measured:?}");
}

/// A subvolume's stamp, as Btrfs would tell it: the subvolume `id`, last
/// changed in `transaction`.
fn stamp(id: u64, transaction: u64) -> Stamp {
    Stamp {
        id,
        transaction,
        seconds: 1_796_688_000,
        nanos: 0,
    }
}

/// What tells each place's stamp from `stamps`, by the folder's name: none
/// for a folder not named there, as for one that lies in no subvolume.
fn told<'a>(stamps: &'a [(&'a str, Stamp)]) -> impl Fn(&Path, &Dir) -> Option<Stamp> + 'a {
    |path, _| {
        let name = path.file_name()?.to_str()?;
        stamps
            .iter()
            .find(|(named, _)| *named == name)
            .map(|(_, stamp)| *stamp)
    }
}

/// What stamps a place for a measure.
type Stamps<'a> = &'a dyn Fn(&Path, &Dir) -> Option<Stamp>;

/// A measure nothing stops.
fn measure(places: Vec<Place>, kept: &mut Sized, stamp: Stamps) -> (Vec<(Place, u64)>, usize) {
    holders::measure(places, kept, stamp, &|| false).unwrap()
}

/// A measure nothing stops, by the sizes kept in `state`.
fn measure_kept(
    state: &Path,
    places: Vec<Place>,
    boot: Option<String>,
    stamp: Stamps,
) -> (Vec<(Place, u64)>, usize) {
    holders::measure_kept(state, places, boot, stamp, &|| false).unwrap()
}

/// What a measure said `name` takes.
fn taken(measured: &[(Place, u64)], name: &str) -> u64 {
    measured
        .iter()
        .find(|(place, _)| place.owner.name == name)
        .map(|(_, bytes)| *bytes)
        .unwrap()
}

#[test]
fn a_place_whose_subvolume_is_as_it_was_is_sized_from_what_was_kept_and_not_walked() {
    let dir = tempfile::tempdir().unwrap();
    let root = fs::canonicalize(dir.path()).unwrap();
    let config = home(&root);
    let mut kept = Sized::default();
    let stamps = [("fix-1", stamp(258, 40)), ("app", stamp(259, 40))];
    let (first, spared) = measure(places(&config), &mut kept, &told(&stamps));
    assert_eq!(spared, 0, "nothing was kept yet");
    let tree = root.join("trees/fix-1");
    assert_eq!(
        kept.places.get(&tree),
        Some(&(stamp(258, 40), taken(&first, "fix-1"))),
        "kept by the stamp it was sized at"
    );
    assert_eq!(kept.places.len(), 2, "only what a stamp was told for");
    // Written behind the stamp's back, as nothing on a real disk is, so
    // a walk would show.
    fs::write(tree.join("more"), vec![7u8; 256 * 1024]).unwrap();
    fs::write(root.join("cache/sccache/more"), vec![7u8; 256 * 1024]).unwrap();
    let (again, spared) = measure(places(&config), &mut kept, &told(&stamps));
    assert_eq!(spared, 2, "the two whose stamps hold");
    assert_eq!(
        taken(&again, "fix-1"),
        taken(&first, "fix-1"),
        "nothing beneath it was read"
    );
    assert!(
        taken(&again, "sccache") >= taken(&first, "sccache") + 256 * 1024,
        "a place no stamp is told for is walked each time: {again:?}"
    );
    let moved = [("fix-1", stamp(258, 41)), ("app", stamp(259, 40))];
    let (after, spared) = measure(places(&config), &mut kept, &told(&moved));
    assert_eq!(spared, 1, "the one whose stamp still holds");
    assert!(
        taken(&after, "fix-1") >= taken(&first, "fix-1") + 256 * 1024,
        "a stamp that moved has it walked: {after:?}"
    );
    assert_eq!(
        kept.places.get(&tree),
        Some(&(stamp(258, 41), taken(&after, "fix-1"))),
        "kept by the stamp read before its walk"
    );
}

#[test]
fn a_folder_replaced_by_another_subvolume_at_the_same_change_is_walked() {
    let dir = tempfile::tempdir().unwrap();
    let root = fs::canonicalize(dir.path()).unwrap();
    let config = home(&root);
    let mut kept = Sized::default();
    let (first, _) = measure(
        places(&config),
        &mut kept,
        &told(&[("fix-1", stamp(258, 40))]),
    );
    fs::write(root.join("trees/fix-1/more"), vec![7u8; 256 * 1024]).unwrap();
    // A snapshot carries its source's last change, under an id of its own.
    let snapshot = [("fix-1", stamp(260, 40))];
    let (after, spared) = measure(places(&config), &mut kept, &told(&snapshot));
    assert_eq!(spared, 0, "another subvolume is another folder");
    assert!(taken(&after, "fix-1") > taken(&first, "fix-1"), "{after:?}");
}

#[test]
fn a_place_told_no_stamp_now_or_gone_or_named_no_more_is_kept_no_longer() {
    let dir = tempfile::tempdir().unwrap();
    let root = fs::canonicalize(dir.path()).unwrap();
    let config = home(&root);
    let mut kept = Sized::default();
    let stamps = [
        ("fix-1", stamp(258, 40)),
        ("app", stamp(259, 40)),
        ("sccache", stamp(261, 40)),
    ];
    let named = places(&config);
    measure(named.clone(), &mut kept, &told(&stamps));
    assert_eq!(kept.places.len(), 3, "{kept:?}");
    fs::remove_dir_all(root.join("src/app")).unwrap();
    let fewer: Vec<Place> = named
        .into_iter()
        .filter(|place| place.owner.name != "sccache")
        .collect();
    let (measured, spared) = measure(fewer, &mut kept, &told(&stamps[1..]));
    assert_eq!(
        spared, 0,
        "none of the three is as it was and still told of"
    );
    assert_eq!(taken(&measured, "app"), 0, "a folder gone takes nothing");
    assert!(
        taken(&measured, "fix-1") >= 65 * 1024,
        "one told no stamp now is walked: {measured:?}"
    );
    assert_eq!(
        kept.places,
        BTreeMap::new(),
        "and none is kept by an old stamp"
    );
}

#[test]
fn a_measure_stopped_on_the_way_keeps_what_it_sized_and_what_it_didnt_reach() {
    let dir = tempfile::tempdir().unwrap();
    let root = fs::canonicalize(dir.path()).unwrap();
    let config = home(&root);
    let mut kept = Sized::default();
    let was = [("fix-1", stamp(258, 40)), ("sccache", stamp(261, 40))];
    measure(places(&config), &mut kept, &told(&was));
    // Both changed since, and a hold begins as the third place is come
    // to: they are sized in the order of their paths, the cache's two first.
    let now = [("fix-1", stamp(258, 41)), ("sccache", stamp(261, 41))];
    let asked = std::cell::Cell::new(0);
    let stamping = |path: &Path, dir: &Dir| {
        asked.set(asked.get() + 1);
        told(&now)(path, dir)
    };
    let stopped = holders::measure(places(&config), &mut kept, &stamping, &|| asked.get() > 2);
    assert!(stopped.is_none(), "a measure told to stop ended whole");
    let sized = |place: &str| kept.places[&root.join(place)].0.transaction;
    assert_eq!(sized("cache/sccache"), 41, "what it sized wasn't kept");
    assert_eq!(sized("trees/fix-1"), 40, "what it never reached was let go");
    let (_, spared) = measure(places(&config), &mut kept, &told(&now));
    assert_eq!(spared, 1, "what it sized before the stop was walked again");
}

#[test]
fn sizes_kept_in_a_guards_state_spare_the_next_measure_within_the_same_boot_alone() {
    let dir = tempfile::tempdir().unwrap();
    let root = fs::canonicalize(dir.path()).unwrap();
    let config = home(&root);
    let state = root.join("state");
    fs::create_dir(&state).unwrap();
    let stamps = [("fix-1", stamp(258, 40))];
    let measure = |boot: Option<&str>| {
        let boot = boot.map(str::to_owned);
        measure_kept(&state, places(&config), boot, &told(&stamps)).1
    };
    assert_eq!(measure(Some("first")), 0, "a guard's first measure");
    assert_eq!(measure(Some("first")), 1, "kept across guards in one boot");
    assert_eq!(
        measure(Some("second")),
        0,
        "a boot later the stamp may be the one of before a write that was synced"
    );
    assert_eq!(measure(Some("second")), 1, "kept afresh in the new boot");
    assert_eq!(measure(None), 0, "a boot nobody can name keeps nothing");
    assert_eq!(measure(None), 0, "nor does the one after it");
    fs::write(state.join("sized.json"), "not a record").unwrap();
    assert_eq!(
        measure(Some("second")),
        0,
        "sizes that won't read are sized again"
    );
    assert_eq!(
        measure(Some("second")),
        1,
        "and kept over what wouldn't read"
    );
}

#[test]
fn off_btrfs_no_stamp_is_told_and_every_place_is_walked_each_time() {
    let dir = tempfile::tempdir().unwrap();
    let root = fs::canonicalize(dir.path()).unwrap();
    // Told only where the test's folder isn't on Btrfs, where a stamp is.
    let on_btrfs = fs::read_to_string("/proc/self/mountinfo").is_ok_and(|mounts| {
        mounts
            .lines()
            .filter(|line| line.contains(" - btrfs "))
            .filter_map(|line| line.split(' ').nth(4))
            .any(|mount| root.starts_with(mount))
    });
    if on_btrfs {
        return;
    }
    let config = home(&root);
    let state = root.join("state");
    fs::create_dir(&state).unwrap();
    let boot = || Some("boot".to_owned());
    let stamped = &disk_guard::holders::stamped;
    let (first, _) = measure_kept(&state, places(&config), boot(), stamped);
    fs::write(root.join("trees/fix-1/more"), vec![7u8; 256 * 1024]).unwrap();
    let (again, spared) = measure_kept(&state, places(&config), boot(), stamped);
    assert_eq!(spared, 0, "nothing tells a folder here is as it was");
    assert!(
        taken(&again, "fix-1") >= taken(&first, "fix-1") + 256 * 1024,
        "{again:?}"
    );
}

fn place(path: &str, kind: Kind, name: &str) -> Place {
    Place {
        path: PathBuf::from(path),
        owner: disk_guard::holders::Owner {
            kind,
            name: name.to_owned(),
        },
    }
}

const GIB: u64 = 1 << 30;

#[test]
fn each_holder_says_whose_it_is_and_why_the_guard_may_clear_none_of_it() {
    let home = Path::new("/home/u");
    let measured = [
        (
            place("/home/u/trees/fix-1", Kind::Worktree, "fix-1"),
            40 * GIB,
        ),
        (
            place(
                "/home/u/quests/QEST-20261026-ABCDEF",
                Kind::Quest,
                "QEST-20261026-ABCDEF",
            ),
            30 * GIB,
        ),
        (
            place("/home/u/trees/fix-2", Kind::Worktree, "fix-2"),
            20 * GIB,
        ),
        (place("/home/u/src/app", Kind::Other, "app"), GIB),
        (place("/home/u/src/empty", Kind::Other, "empty"), 0),
    ];
    let offered = [offered("/home/u/trees/fix-2/target", 12 * GIB, true)];
    let kept = [(PathBuf::from("/home/u/trees/fix-1/target"), Use::Busy(4242))];
    let said = holders(
        &measured,
        Some(&Offers::new(offered.to_vec())),
        &kept,
        &Grown::new(),
        Some(home),
    );
    let says: Vec<_> = said.iter().map(|holder| holder.says.as_str()).collect();
    assert_eq!(
        says,
        [
            "The worktree fix-1 holds 40.0 GiB; a build is using it (process 4242).",
            "QEST-20261026-ABCDEF's workspace holds 30.0 GiB; its quest is still open, or \
             only just finished. That's past the 5.0 GiB a quest's scratch is meant to \
             stay under.",
            "The worktree fix-2 holds 20.0 GiB, of which 12.0 GiB can be cleared now.",
            "~/src/app holds 1.0 GiB; nothing in it is a build or cache the guard clears.",
        ],
        "biggest first, and an empty one says nothing"
    );
    assert!(!said[0].clearable, "a worktree a build uses was clearable");
    assert_eq!(
        said[0].why.as_deref(),
        Some("a build is using it (process 4242)")
    );
    assert!(
        said[2].clearable && said[2].why.is_none(),
        "fix-2: {:?}",
        said[2]
    );
    let json = serde_json::to_value(&said[1]).unwrap();
    assert_eq!(json["owner"]["kind"], "quest");
    assert_eq!(json["owner"]["name"], "QEST-20261026-ABCDEF");
    assert_eq!(json["bytes"], 30 * GIB);
}

// Measured before the guard's first survey, which may be six hours off
// on a disk well under its budget, a holder said nothing in it was a
// build or cache the guard clears, of a tree full of them.
#[test]
fn a_holder_measured_before_any_survey_says_the_guard_hasnt_looked_yet() {
    let measured = [(
        place("/home/u/trees/fix-1", Kind::Worktree, "fix-1"),
        40 * GIB,
    )];
    let said = holders(&measured, None, &[], &Grown::new(), None);
    assert!(!said[0].clearable, "clearable before any survey");
    assert_eq!(
        said[0].says,
        "The worktree fix-1 holds 40.0 GiB; the guard hasn't yet looked at what of it \
         it could clear."
    );
}

#[test]
fn only_the_ten_biggest_are_listed() {
    let measured: Vec<_> = (1..=12)
        .map(|n| (place(&format!("/x/{n}"), Kind::Other, "x"), n * GIB))
        .collect();
    let said = holders(
        &measured,
        Some(&Offers::default()),
        &[],
        &Grown::new(),
        None,
    );
    assert_eq!(said.len(), 10);
    assert_eq!(said[0].bytes, 12 * GIB);
    assert_eq!(said[9].bytes, 3 * GIB);
}

#[test]
fn a_kept_holder_says_his_reason_and_says_the_guard_s_own_once_let_go() {
    let home = Path::new("/home/u");
    let measured = [(
        place("/home/u/trees/fix-2", Kind::Worktree, "fix-2"),
        20 * GIB,
    )];
    let offered = [offered("/home/u/trees/fix-2/target", 12 * GIB, true)];
    let offered = Offers::new(offered.to_vec());
    let mut said = holders(&measured, Some(&offered), &[], &Grown::new(), Some(home));
    let judged = said.clone();
    assert_eq!(said[0].kept, None);
    assert_eq!(said[0].clears, 12 * GIB);
    assert_eq!(said[0].name, "fix-2");
    let mut keeps = Keeps::new();
    keeps.insert(
        PathBuf::from("/home/u/trees"),
        Keep {
            reason: "the release builds".to_owned(),
            at: 5.0,
            declared: false,
        },
    );
    mark(&mut said, &keeps, &[], Some(home));
    assert_eq!(
        said[0].says,
        "The worktree fix-2 holds 20.0 GiB; you keep it: the release builds."
    );
    assert_eq!(
        said[0].kept.as_ref().map(|keep| keep.reason.as_str()),
        Some("the release builds")
    );
    assert!(
        said[0].clearable,
        "what the guard judged of its contents stands beside the keep"
    );
    mark(&mut said, &Keeps::new(), &[], Some(home));
    assert_eq!(said, judged, "marking again with no keep undoes it");
}

fn offered(path: &str, size: u64, now: bool) -> Offered {
    Offered {
        path: PathBuf::from(path),
        size,
        now,
    }
}

#[test]
fn offers_in_any_order_count_only_toward_the_place_they_lie_beneath() {
    let measured = [
        (
            place("/home/u/trees/fix-1", Kind::Worktree, "fix-1"),
            40 * GIB,
        ),
        (
            place("/home/u/trees/fix-10", Kind::Worktree, "fix-10"),
            30 * GIB,
        ),
        (
            place("/home/u/trees/fix-2", Kind::Worktree, "fix-2"),
            20 * GIB,
        ),
    ];
    let offered = Offers::new(vec![
        offered("/home/u/trees/fix-2/target", 5 * GIB, true),
        offered("/home/u/trees/fix-10/target", 7 * GIB, true),
        offered("/home/u/trees/fix-1/target", 3 * GIB, true),
        offered("/home/u/trees/fix-1-old", GIB, true),
        offered("/home/u/trees/fix-1/scratch", 2 * GIB, true),
    ]);
    let said = holders(&measured, Some(&offered), &[], &Grown::new(), None);
    let clears: Vec<_> = said
        .iter()
        .map(|holder| (holder.path.to_str().unwrap(), holder.clears / GIB))
        .collect();
    assert_eq!(
        clears,
        [
            ("/home/u/trees/fix-1", 5),
            ("/home/u/trees/fix-10", 7),
            ("/home/u/trees/fix-2", 5),
        ]
    );
}

#[test]
fn a_holder_says_how_much_a_clear_takes_now_and_whether_the_rest_waits() {
    let home = Path::new("/home/u");
    let measured = [
        (
            place("/home/u/trees/fix-1", Kind::Worktree, "fix-1"),
            20 * GIB,
        ),
        (
            place("/home/u/trees/fix-2", Kind::Worktree, "fix-2"),
            10 * GIB,
        ),
    ];
    let offered = [
        offered("/home/u/trees/fix-1/target", 6 * GIB, true),
        offered("/home/u/trees/fix-1/scratch", 3 * GIB, false),
        offered("/home/u/trees/fix-2/scratch", 4 * GIB, false),
    ];
    let offered = Offers::new(offered.to_vec());
    let said = holders(&measured, Some(&offered), &[], &Grown::new(), Some(home));
    assert_eq!(
        said[0].clears,
        6 * GIB,
        "only what a clear takes now counts"
    );
    assert!(said[1].clearable, "the guard still clears it in time");
    assert_eq!(said[1].clears, 0);
    assert_eq!(
        said[1].says,
        "The worktree fix-2 holds 10.0 GiB; the guard clears some of it once it has sat idle \
         long enough."
    );
}

#[test]
fn a_holder_being_cleared_says_so_until_its_clear_ends() {
    let measured = [(
        place("/home/u/trees/fix-2", Kind::Worktree, "fix-2"),
        20 * GIB,
    )];
    let offered = [offered("/home/u/trees/fix-2/target", 12 * GIB, true)];
    let offered = Offers::new(offered.to_vec());
    let mut said = holders(&measured, Some(&offered), &[], &Grown::new(), None);
    assert!(!said[0].clearing, "clearing before any clear was asked");
    let asked = [PathBuf::from("/home/u/trees/fix-2/target")];
    mark(&mut said, &Keeps::new(), &asked, None);
    assert!(said[0].clearing, "a clear of part of it is a clear of it");
    mark(&mut said, &Keeps::new(), &[], None);
    assert!(!said[0].clearing, "still clearing once its clear ended");
}

#[test]
fn a_holder_says_how_much_it_grew_in_a_day_from_a_gibibyte() {
    let home = Path::new("/home/u");
    let measured = [
        (place("/home/u/src/app", Kind::Other, "app"), 10 * GIB),
        (place("/home/u/src/lib", Kind::Other, "lib"), 4 * GIB),
    ];
    let mut grew = Grown::new();
    let over = 20.0 * 3600.0;
    grew.insert(
        PathBuf::from("/home/u/src/app"),
        Growth {
            bytes: 6 * GIB,
            over,
        },
    );
    grew.insert(
        PathBuf::from("/home/u/src/lib"),
        Growth {
            bytes: GIB / 2,
            over,
        },
    );
    let said = holders(&measured, Some(&Offers::default()), &[], &grew, Some(home));
    assert_eq!(
        said[0].says,
        "~/src/app holds 10.0 GiB; nothing in it is a build or cache the guard clears. It \
         grew 6.0 GiB in 20 h."
    );
    assert_eq!(
        said[0].grew,
        Some(Growth {
            bytes: 6 * GIB,
            over
        })
    );
    assert_eq!(
        said[1].says,
        "~/src/lib holds 4.0 GiB; nothing in it is a build or cache the guard clears.",
        "growing less than a gibibyte a day isn't news"
    );
}

#[test]
fn a_holder_growing_fast_is_listed_beyond_the_ten_biggest() {
    let measured: Vec<_> = (10..=21)
        .map(|n| (place(&format!("/x/{n}"), Kind::Other, "x"), n * GIB))
        .collect();
    let mut grew = Grown::new();
    let over = 3600.0;
    grew.insert(
        PathBuf::from("/x/10"),
        Growth {
            bytes: 5 * GIB,
            over,
        },
    );
    grew.insert(
        PathBuf::from("/x/11"),
        Growth {
            bytes: 4 * GIB,
            over,
        },
    );
    let said = holders(&measured, Some(&Offers::default()), &[], &grew, None);
    let listed: Vec<u64> = said.iter().map(|holder| holder.bytes / GIB).collect();
    assert_eq!(listed, [21, 20, 19, 18, 17, 16, 15, 14, 13, 12, 10]);
}

#[test]
fn each_folder_in_a_holders_root_is_a_holder_unless_a_source_says_more() {
    let dir = tempfile::tempdir().unwrap();
    let root = fs::canonicalize(dir.path()).unwrap();
    for folder in [
        "share/versions/1",
        "share/containers/storage",
        "share/Trash/files",
    ] {
        fs::create_dir_all(root.join(folder)).unwrap();
    }
    fs::write(root.join("share/loose"), "a file is no holder").unwrap();
    let config = Config::parse(&format!(
        r#"{{ "version": 1, "scope": "user",
             "nix": {{ "bin": "{0}/no-nix/nix", "store": "{0}/no-nix/store" }},
             "holders": {{ "roots": ["{0}/share"] }},
             "sources": {{
               "trash": {{ "kind": "trash", "path": "{0}/share/Trash" }},
               "podman": {{ "kind": "podman", "command": "/bin/podman",
                            "path": "{0}/share/containers/storage" }} }} }}"#,
        root.display()
    ))
    .unwrap();
    let at = |path: &str| root.join(path).to_string_lossy().into_owned();
    assert_eq!(
        found(&config),
        [
            (at("share/Trash"), Kind::Other, "trash".to_owned()),
            (
                at("share/containers/storage"),
                Kind::Containers,
                "podman".to_owned()
            ),
            (at("share/versions"), Kind::Other, "versions".to_owned()),
        ],
        "the containers folder holds podman's storage, so it isn't one"
    );
}

const HOUR: f64 = 3600.0;

/// Bytes used on each disk, by device.
fn used(disks: &[(u64, u64)]) -> BTreeMap<u64, u64> {
    disks.iter().copied().collect()
}

/// A measure taken at hour zero, with 500 GiB used on disk 1.
fn last() -> LastMeasure {
    LastMeasure {
        at: 0.0,
        used: used(&[(1, 500 * GIB)]),
        took: 15.0,
        sources: None,
    }
}

#[test]
fn a_first_measure_is_due_at_once() {
    assert!(
        due(None, 0.0, &used(&[(1, 500 * GIB)])),
        "a first measure wasn't due"
    );
}

#[test]
fn a_measure_kept_from_ahead_of_now_is_due_at_once() {
    // `last` began at 0.0, so a clock set back an hour reads it as an hour
    // ahead, which would otherwise wait out that hour and the spacing.
    assert!(
        due(Some(&last()), -HOUR, &used(&[(1, 500 * GIB)])),
        "a measure from ahead of now held the next"
    );
}

#[test]
fn no_measure_is_taken_within_half_an_hour_of_the_last_however_the_disk_moves() {
    assert!(
        !due(Some(&last()), 0.4 * HOUR, &used(&[(1, 600 * GIB)])),
        "due within half an hour"
    );
}

#[test]
fn after_half_an_hour_a_disk_moved_by_a_gibibyte_is_measured_again() {
    assert!(
        due(Some(&last()), 0.5 * HOUR, &used(&[(1, 500 * GIB + MOVED)])),
        "a disk a gibibyte fuller wasn't due"
    );
    assert!(
        due(Some(&last()), 0.5 * HOUR, &used(&[(1, 500 * GIB - MOVED)])),
        "a disk a gibibyte emptier wasn't due"
    );
}

#[test]
fn a_disk_that_held_still_is_measured_again_only_after_six_hours() {
    let still = used(&[(1, 500 * GIB + MOVED - 1)]);
    assert!(
        !due(Some(&last()), 5.9 * HOUR, &still),
        "a still disk was due before six hours"
    );
    assert!(
        due(Some(&last()), 6.0 * HOUR, &still),
        "a still disk wasn't due at six hours"
    );
}

/// A walk of every holder took 6 to 12 minutes of a core at a time on 9
/// November, every half hour on a filling disk, a fifth of a core. Spaced
/// at twenty times its length it still read 98 GB in 19.5 hours on 8
/// December, four walks, a third of all a laptop's guard read that day.
#[test]
fn a_measure_that_took_long_waits_a_hundred_times_its_length_before_the_next() {
    let slow = LastMeasure {
        took: 300.0,
        ..last()
    };
    let moved = used(&[(1, 600 * GIB)]);
    let wait = 30_000.0;
    assert!(
        !due(Some(&slow), wait - 1.0, &moved),
        "a five minute walk waits {wait} s however the disk moved"
    );
    assert!(due(Some(&slow), wait, &moved), "and is due once it has");
    let slower = LastMeasure {
        took: HOUR / 2.0,
        ..last()
    };
    let longer = 12.0 * HOUR;
    assert!(
        !due(Some(&slower), longer - 1.0, &moved),
        "a half hour walk waits {longer} s, a measure within the day for the ledger"
    );
    assert!(due(Some(&slower), longer, &moved), "and is due once it has");
}

#[test]
fn what_moved_on_each_disk_counts_together_and_a_new_disk_counts_whole() {
    let half = MOVED / 2;
    let both = LastMeasure {
        at: 0.0,
        used: used(&[(1, 500 * GIB), (2, 100 * GIB)]),
        took: 15.0,
        sources: None,
    };
    let opposite = used(&[(1, 500 * GIB + half), (2, 100 * GIB - half)]);
    assert!(
        due(Some(&both), HOUR, &opposite),
        "one filling as another empties"
    );
    let added = used(&[(1, 500 * GIB), (2, 100 * GIB), (3, MOVED)]);
    assert!(
        due(Some(&both), HOUR, &added),
        "a disk the last measure didn't see"
    );
}
