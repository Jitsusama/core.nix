//! When an ask brings a whole read, what a read says of a disk that is
//! no mount now or whose mount can't be checked, and what health says
//! of a read under way.

use super::*;

// Daemon-serve hands the daemon every get, list and watch beginning,
// whatever it names. A client that asks again for a key the daemon was
// never started with had every served disk read whole at each ask, and
// was answered with nothing. Two disks are served, so an ask of the
// second alone shows each is asked after, not the first or all.
#[test]
fn an_ask_that_names_no_disk_it_serves_reads_none_whole() {
    let served = Served::saying(&["more"], &json!({"used_bytes": 1}));
    let more = served.root.path().join("more");
    std::fs::create_dir(&more).expect("the second disk is there");
    let (here, there) = (served.root.path().display(), more.display());
    let (here, there) = (here.to_string(), there.to_string());
    let of_more = format!("disk-account:{there}");
    let mut client = served.client();
    let elsewhere = [
        json!({"id": 1, "ask": "get", "keys": ["disk-account:/else"]}),
        json!({"id": 2, "ask": "list", "kind": "disk-account", "place": "/else"}),
        json!({"id": 3, "ask": "list", "kind": []}),
        json!({"id": 3, "ask": "list", "kind": [], "place": &there}),
        json!({"id": 4, "ask": "watch", "keys": [format!("{of_more}/else")]}),
        json!({"id": 5, "ask": "watch", "kind": "disk-account", "place": "/else"}),
        // A key wins over a place where the ask is answered.
        json!({"id": 6, "ask": "watch", "keys": ["disk-account:/else"], "place": &there}),
    ];
    for ask in &elsewhere {
        let answer = client.ask(ask);
        assert_eq!(
            (answer["records"].as_array().map(Vec::len), served.reads()),
            (Some(0), 0),
            "{ask} names no disk it serves, and was answered {answer} or read one whole"
        );
    }
    // Each ask that names a disk reads both, a second apart so no read
    // stands for the next, and is answered with what it names.
    let of_them = [
        (json!({"id": 7, "ask": "get", "keys": [&of_more]}), 1),
        (json!({"id": 8, "ask": "list"}), 2),
        (
            json!({"id": 9, "ask": "list", "kind": "disk-account", "place": &there}),
            1,
        ),
        (
            json!({"id": 10, "ask": "watch", "keys": [served.key(), "disk-account:/else"]}),
            1,
        ),
        (
            json!({"id": 11, "ask": "watch", "keys": [&of_more], "place": "/else"}),
            1,
        ),
        (
            json!({"id": 12, "ask": "watch", "kind": "disk-account", "place": &here}),
            1,
        ),
        (json!({"id": 13, "ask": "watch", "kind": "disk-account"}), 2),
    ];
    for (asked, (ask, records)) in of_them.iter().enumerate() {
        served.at(200.0 + 2.0 * f64::from(u8::try_from(asked).expect("a few asks")));
        let answer = client.ask(ask);
        assert_eq!(
            (answer["records"].as_array().map(Vec::len), served.reads()),
            (Some(*records), 2 * (asked + 1)),
            "{ask} names a disk it serves, and wasn't answered from a whole read of \
             both: {answer}"
        );
    }
}

// Whether a watch is open is asked of each disk it serves: the daemon
// of two looked for a watch of its second by key or by place as it
// does for its first.
#[test]
fn a_watch_of_its_second_disk_by_key_or_by_place_is_a_watch() {
    let served = Served::saying(&["more"], &json!({"used_bytes": 1}));
    let more = served.root.path().join("more");
    std::fs::create_dir(&more).expect("the second disk is there");
    let seen = || {
        let woken = served.wakes.recv_timeout(Duration::from_secs(10));
        (woken, served.holder.watched())
    };
    let mut by_key = served.client();
    let of_more = format!("disk-account:{}", more.display());
    by_key.ask(&json!({"id": 7, "ask": "watch", "keys": [of_more]}));
    assert_eq!(
        seen(),
        (Ok(()), true),
        "a watch of the second disk's key isn't seen as one"
    );
    by_key.ask(&json!({"id": 7, "ask": "unwatch"}));
    assert_eq!(
        seen(),
        (Ok(()), false),
        "a watch of the second disk's key that ended is still seen as one"
    );
    let mut by_place = served.client();
    by_place.ask(&json!({"id": 8, "ask": "watch", "kind": "disk-account", "place": more}));
    assert_eq!(
        seen(),
        (Ok(()), true),
        "a watch of the second disk's place isn't seen as one"
    );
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

// The daemon's own reads take the list where the kernel keeps it, once
// for a glance and once for each disk of a whole read.
// One that won't read says so, where it said each disk was no mount,
// and a mount elsewhere whose name is no text leaves the list read:
// any account that may mount a folder of its own could name one so.
// The second disk's name holds a space, which the kernel lists as
// `\040`: a disk a person plugs in and names is the likeliest to.
// The third is named as a mount whose name is no text reads once it
// is taken for text, which is how such a mount stood in for it.
#[test]
fn a_list_of_mounts_that_wont_read_is_said_as_that_and_one_naming_no_text_is_read() {
    let served = Served::saying(&["more disk", "more\u{fffd}"], &json!({"used_bytes": 1}));
    let here = served.root.path().to_owned();
    let (more, lossy) = (here.join("more disk"), here.join("more\u{fffd}"));
    std::fs::create_dir(&more).expect("the second disk is there");
    std::fs::create_dir(&lossy).expect("the third disk is there");
    served.set(|set| set.own_list = Some(served.env.clone()));
    let sources = || {
        let said = served.health()["sources"].clone();
        let of = |disk: &Path| said[disk.display().to_string()].clone();
        [of(&here), of(&more), of(&lossy)]
    };
    assert!(
        served.listed().is_empty(),
        "with no list of mounts to read, a disk named by hand has a record"
    );
    let unlisted = "mount couldn't be checked (os error 2)";
    let unchecked = json!({"state": "not answering", "reason": unlisted});
    assert_eq!(
        (sources(), locked(&served.set).listed),
        ([unchecked.clone(), unchecked.clone(), unchecked], 4),
        "a list that isn't there should be said of each disk, by its kind and the \
         kernel's number, and read once for the glance and once for each disk of the \
         whole read"
    );
    assert_eq!(
        (served.looked(130.0), locked(&served.set).listed),
        (false, 5),
        "a look with the list still unread should glance once and read no disk whole: \
         one that can't be checked is asked nothing, or each look would read whole"
    );
    let list = served.env.processes.join("self/mountinfo");
    std::fs::create_dir_all(served.env.processes.join("self")).expect("the list has a folder");
    let mut lines = [listing(&here), listing(&more)].concat().into_bytes();
    let unspoken = listing(&here.join("more"));
    let (place, rest) = unspoken
        .split_once(" rw - ")
        .expect("a mount's line says where it is");
    lines.extend_from_slice(&[place.as_bytes(), b"\xff rw - ", rest.as_bytes()].concat());
    std::fs::write(&list, lines).expect("the kernel lists the mounts");
    assert!(
        served.looked(160.0),
        "disks the list came to name weren't read at the next look"
    );
    let answering = json!({"state": "answering", "reason": ""});
    let unmounted = json!({"state": "not answering", "reason": "is no mount now"});
    assert_eq!(
        sources(),
        [answering.clone(), answering.clone(), unmounted.clone()],
        "a mount whose name is no text should leave the list read, and be no mount \
         of a disk named in text"
    );
    std::fs::write(&list, listing(&here)).expect("the kernel lists the one");
    assert!(
        served.looked(220.0),
        "a disk the list no longer names wasn't seen at the next look"
    );
    assert_eq!(
        sources(),
        [answering, unmounted.clone(), unmounted],
        "a folder of a mount the kernel lists is served as a mount"
    );
}

// What the guards kept is the same whichever disk is asked about, and
// reading it reads the README of each quest the account's config names
// a folder of: read with each disk's account, a daemon of three disks
// read those three times at every whole read. Each disk is read by the
// daemon's own two reads here, so the count is of what it hands on.
#[test]
fn a_whole_read_reads_what_the_guards_kept_once_for_all_its_disks() {
    let served = Served::disks(&["more", "third"]);
    for disk in ["more", "third"] {
        std::fs::create_dir(served.root.path().join(disk)).expect("the disk is there");
    }
    let read = || {
        let set = locked(&served.set);
        (set.reads, set.kept_read, set.listed)
    };
    let records = served.listed().len();
    let (reads, kept, lists) = read();
    assert_eq!(
        (records, reads, kept),
        (3, 3, 1),
        "a whole read of three disks should read each, and what the guards kept once"
    );
    // The first disk is no mount now: the next that is one asks, and
    // each whole read asks anew, nothing being kept from the last.
    let first = served.root.path().to_owned();
    served.set(|set| set.mounts.retain(|disk| *disk != first));
    served.at(200.0);
    let records = served.listed().len();
    let (reads, kept, _) = read();
    assert_eq!(
        (records, reads, kept),
        (2, 5, 2),
        "a read whose first disk is no mount should read the guards' files once, for \
         the two that are"
    );
    // A disk that is no mount is asked nothing, so a read that finds
    // none of them one has nothing to say the guards' files beside.
    served.set(|set| set.mounts.clear());
    served.at(300.0);
    let records = served.listed().len();
    let (reads, kept, listed) = read();
    assert_eq!(
        (records, reads, kept, listed > lists),
        (0, 5, 2, true),
        "a read that finds no disk a mount should run, read none, and nothing the \
         guards kept"
    );
}

// The root is a mount wherever it is, so the unit's daemon, which names
// no disk, reads no list at a read or a look.
#[test]
fn a_daemon_of_the_root_alone_reads_no_list_of_mounts() {
    let folder = tempfile::tempdir().expect("the case has a folder");
    let set = Set::of_a_disk();
    locked(&set).answer = Some(json!({"used_bytes": 1}));
    let root = vec![PathBuf::from("/")];
    let (_shared, holder, _wakes) = serving(places(folder.path()), root, reads(&set));
    holder.read();
    let looked = holder.look();
    let set = locked(&set);
    assert_eq!(
        (set.reads, looked, set.listed, set.reached),
        (1, false, 0, 0),
        "it should read the root whole once, see nothing moved, and ask for no list \
         and no path's mount"
    );
}

// What holding a disk named by hand to its mount costs, as the guide
// says it: a list and one ask of its path a look, and a list and two
// asks more a whole read, before it and after.
#[test]
fn a_disk_named_by_hand_is_held_by_one_list_a_look_and_one_more_a_whole_read() {
    let served = Served::saying(&[], &json!({"used_bytes": 1}));
    let asked = || {
        let set = locked(&served.set);
        (set.listed, set.reached)
    };
    served.listed();
    assert_eq!(
        asked(),
        (2, 3),
        "a whole read should read the list for its glance and once more, and ask the \
         path's mount at the glance, before the read and after it"
    );
    assert_eq!(
        (served.looked(160.0), asked()),
        (false, (3, 4)),
        "a look that sees nothing moved should read the list and ask the path's mount once"
    );
}

// A list that won't read says nothing of a mount named by hand, and
// takes neither the root's record nor a look at it from a daemon that
// serves both.
#[test]
fn a_list_that_wont_read_leaves_the_root_read_beside_a_mount_named_by_hand() {
    let folder = tempfile::tempdir().expect("the case has a folder");
    let env = places(folder.path());
    let set = Set::of_a_disk();
    locked(&set).answer = Some(json!({"used_bytes": 1}));
    locked(&set).own_list = Some(env.clone());
    let disks = vec![PathBuf::from("/"), folder.path().to_owned()];
    let (_shared, holder, _wakes) = serving(env, disks, reads(&set));
    holder.read();
    let looked = holder.look();
    let seen = |set: &Set| (set.reads, set.listed, set.reached);
    assert_eq!(
        (seen(&locked(&set)), looked),
        ((1, 3, 0), false),
        "the root alone should be read whole, nothing seen to move, the list asked \
         for at each glance and at the whole read, and no path's mount with no list"
    );
    locked(&set).used = Some(HELD + MOVED);
    assert_eq!(
        (holder.look(), locked(&set).reads),
        (true, 2),
        "the root that moved wasn't seen, or more than it was read whole"
    );
}

// A read stuck on a disk that went holds every ask behind it, and
// health then said what a daemon nobody asks says: an old `read_at`.
// The glance's `statvfs` is the first thing to wait on such a disk.
// It says for how long too, by a clock of its own: whoever reads
// health has another wall, or none the daemon's agrees with.
#[test]
fn health_says_since_when_its_disks_are_being_read_and_nothing_once_they_were() {
    let served = Served::saying(&[], &json!({"used_bytes": 1}));
    let unsaid = || {
        let health = served.health();
        let none = Some(&Value::Null);
        health.get("reading_since") == none && health.get("reading_for") == none
    };
    assert!(
        unsaid(),
        "a daemon that read nothing should say the field, as none"
    );
    served.set(|set| set.asks_health = Some(served.socket.clone()));
    served.at(130.0);
    served.listed();
    assert_eq!(
        locked(&served.set).mid,
        [json!(130.0), json!(130.0)],
        "health asked as the disk was glanced at, then as it was read whole, didn't say \
         since when"
    );
    let health = served.health();
    assert_eq!(
        (health.get("reading_since"), &health["read_at"]),
        (Some(&Value::Null), &json!(130.0)),
        "a read that ended is still said as under way: {health}"
    );
    assert!(
        !served.looked(190.0),
        "a look that saw nothing move read whole"
    );
    assert_eq!(
        (locked(&served.set).mid.last(), unsaid()),
        (Some(&json!(190.0)), true),
        "a look should be said as a read while it glances, and not once it ended"
    );
    served.set(|set| set.used = Some(HELD + MOVED));
    assert!(served.looked(220.0), "a disk that moved wasn't read whole");
    assert_eq!(
        (&locked(&served.set).mid[3..], unsaid()),
        (&[json!(220.0), json!(220.0)][..], true),
        "a look that reads whole should be said as a read from its glance to the end \
         of its whole read, and not after"
    );
    assert_eq!(
        locked(&served.set).mid_for,
        [0.25, 0.5, 0.25, 0.25, 0.5].map(Some),
        "health asked as the disks were read should say for how long the read under \
         way has run, by the clock that only runs on, begun anew at each"
    );
    served.set(|set| set.fails = true);
    served.at(250.0);
    served.listed();
    assert!(unsaid(), "a read that failed is still said as under way");
    served.set(|set| set.panics = true);
    served.at(310.0);
    let holder = Arc::clone(&served.holder);
    let unwound = std::thread::spawn(move || holder.read()).join();
    assert!(
        unwound.is_err() && unsaid(),
        "a read that unwound, {unwound:?}, is still said as under way"
    );
}
