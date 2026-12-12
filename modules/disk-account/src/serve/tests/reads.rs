//! When an ask brings a whole read and what a read says of a disk that
//! is no mount now, and what health says of a read under way.

use std::sync::atomic::{AtomicUsize, Ordering};

use super::*;

// Daemon-serve hands the daemon every get, list and watch beginning,
// whatever it names. A client that asks again for a key the daemon
// doesn't serve, as one trying a mount that went would, had every
// served disk read whole at each ask, and was answered with nothing.
#[test]
fn an_ask_that_names_no_disk_it_serves_reads_none_whole() {
    let served = Served::saying(&[], &json!({"used_bytes": 1}));
    let here = served.root.path().display().to_string();
    let mut client = served.client();
    let elsewhere = [
        json!({"id": 1, "ask": "get", "keys": ["disk-account:/else"]}),
        json!({"id": 2, "ask": "list", "kind": "disk-account", "place": "/else"}),
        json!({"id": 3, "ask": "watch", "keys": [format!("{}/else", served.key())]}),
        json!({"id": 4, "ask": "watch", "kind": "disk-account", "place": "/else"}),
    ];
    for ask in &elsewhere {
        let answer = client.ask(ask);
        assert_eq!(
            (answer["records"].as_array().map(Vec::len), served.reads()),
            (Some(0), 0),
            "{ask} names no disk it serves, and was answered {answer} or read one whole"
        );
    }
    // Each ask that names the disk reads it, a second apart so none
    // stands for the next.
    let of_it = [
        json!({"id": 5, "ask": "get", "keys": [served.key()]}),
        json!({"id": 6, "ask": "list"}),
        json!({"id": 7, "ask": "list", "kind": "disk-account", "place": &here}),
        json!({"id": 8, "ask": "watch", "keys": [served.key(), "disk-account:/else"]}),
        json!({"id": 9, "ask": "watch", "kind": "disk-account"}),
    ];
    for (asked, ask) in of_it.iter().enumerate() {
        served.at(200.0 + 2.0 * f64::from(u8::try_from(asked).expect("a few asks")));
        let answer = client.ask(ask);
        assert_eq!(
            (answer["records"].as_array().map(Vec::len), served.reads()),
            (Some(1), asked + 1),
            "{ask} names the disk it serves, and wasn't answered its record from a whole \
             read: {answer}"
        );
    }
}

// A mount named by hand and unmounted since is still a folder, of the
// disk beneath it: read, its key held that disk's sizes, classes and
// budgets, and health said it answered.
#[test]
fn a_disk_that_is_no_mount_now_has_no_record_until_it_is_mounted_again() {
    let (served, more, mut watching) = Served::of_two_watched();
    served.set(|set| set.mounts.retain(|disk| *disk != more));
    assert!(
        served.looked(160.0),
        "a disk that is no mount now wasn't seen at the next look"
    );
    assert_eq!(
        watching.gone(),
        [json!(format!("disk-account:{}", more.display()))],
        "the watch wasn't told the record of the disk unmounted is gone"
    );
    let health = served.health();
    assert_eq!(
        health["sources"][more.display().to_string()],
        json!({"state": "not answering", "reason": "is no mount now"}),
        "health doesn't say the disk is no mount now: {health}"
    );
    assert!(
        !served.looked(220.0),
        "a disk that is still no mount was read again at each look"
    );
    served.set(|set| set.mounts.push(more.clone()));
    assert!(
        served.looked(280.0),
        "a disk mounted again wasn't read at the next look"
    );
    assert_eq!(
        served.listed().len(),
        2,
        "a disk mounted again should have a record from then on"
    );
}

// A read stuck on a disk that went holds every ask behind it, and
// health then said what a daemon nobody asks says: an old `read_at`.
#[test]
fn health_says_since_when_a_whole_read_is_under_way_and_nothing_once_it_ended() {
    let served = Served::saying(&[], &json!({"used_bytes": 1}));
    assert_eq!(
        served.health()["reading_since"],
        json!(null),
        "a daemon that read nothing says a read is under way"
    );
    served.at(130.0);
    served.listed();
    assert_eq!(
        locked(&served.set).mid_read,
        Some(json!(130.0)),
        "health asked as the disk was read didn't say since when"
    );
    let health = served.health();
    assert_eq!(
        (&health["reading_since"], &health["read_at"]),
        (&json!(null), &json!(130.0)),
        "a read that ended is still said as under way: {health}"
    );
}

// The daemon's own reads take the list where the kernel keeps it, and
// the root, a mount wherever it is, asks for none: the unit's daemon,
// which names no disk, reads no list.
#[test]
fn a_mount_named_by_hand_is_one_while_the_kernel_lists_it_and_the_root_always() {
    let root = tempfile::tempdir().expect("the case has a folder");
    let env = places(root.path());
    let more = root.path().join("more");
    let asked = Arc::new(AtomicUsize::new(0));
    let (own, counted) = (Reads::own(&env).mounts, Arc::clone(&asked));
    let counting = Reads {
        mounts: Box::new(move || {
            counted.fetch_add(1, Ordering::SeqCst);
            own()
        }),
        ..reads(&Set::of_a_disk())
    };
    let (_shared, holder, _wakes) = serving(env.clone(), vec![more.clone()], counting);
    assert_eq!(
        (
            holder.mounted_still(Path::new("/")),
            asked.load(Ordering::SeqCst)
        ),
        (true, 0),
        "the root should be a mount with no list asked for"
    );
    assert_eq!(
        (holder.mounted_still(&more), asked.load(Ordering::SeqCst)),
        (false, 1),
        "with no list to read, a mount named by hand should be none, asked once"
    );
    let list = env.processes.join("self/mountinfo");
    std::fs::create_dir_all(env.processes.join("self")).expect("the list has a folder");
    let listing = |disk: &Path| format!("1 1 0:1 / {} rw - tmpfs tmpfs rw\n", disk.display());
    std::fs::write(&list, listing(&more)).expect("the kernel lists the mount");
    assert!(
        holder.mounted_still(&more),
        "a mount the kernel lists isn't seen as one"
    );
    std::fs::write(&list, listing(root.path())).expect("the kernel lists another");
    assert!(
        !holder.mounted_still(&more),
        "a folder of a mount the kernel lists is seen as a mount"
    );
}
