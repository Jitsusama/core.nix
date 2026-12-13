//! What a look sees and when it brings a whole read: a kept file that
//! moved, by its time, its size or which file it is, and a tenth of a
//! GiB on a disk or in swap.

use super::*;

#[test]
fn a_kept_file_that_moved_is_read_at_the_next_look_and_told_to_a_watch() {
    let served = Served::disks(&[]);
    let mut watching = served.client();
    let answer = watching.ask(&json!({"id": 7, "ask": "watch", "kind": "disk-account"}));
    assert_eq!(
        answer["records"][0]["swap_peaks"],
        json!([]),
        "no peaks are kept yet, so the watch's first answer should say none: {answer}"
    );
    assert!(
        !served.looked(160.0),
        "a look that saw nothing move read the disk whole"
    );
    std::fs::write(served.env.state.join("swap.json"), PEAKS).expect("the peaks are kept");
    assert!(
        served.looked(220.0),
        "a look that saw a kept file move didn't read the disk whole"
    );
    let told = watching.changed(&served.key());
    assert_eq!(
        (&told["swap_peaks"][0]["day"], &told["read_at"]),
        (&json!("2026-12-10"), &json!(220.0)),
        "the watch wasn't told the day the guard kept, as read at the look: {told}"
    );
    assert!(
        !served.looked(280.0),
        "a look after the read that took the file in read the disk whole again"
    );
    let health = watching.ask(&json!({"id": 8, "ask": "health"}));
    assert_eq!(
        (&health["read_at"], &health["looked_at"], &health["watched"]),
        (&json!(220.0), &json!(280.0), &json!(true)),
        "health doesn't say the last whole read, the last look and the watch: {health}"
    );
}

// The night's word is a file the machine's config names, so a look
// asks the config which: one named after the daemon began is watched
// from that look on, as it comes, moves and is removed.
#[test]
fn a_nights_word_the_machines_config_names_brings_a_whole_read_when_it_moves() {
    let served = Served::saying(&[], &json!({"used_bytes": 1}));
    served.listed();
    let short = served.root.path().join("short");
    std::fs::write(&short, "{}").expect("a word is kept");
    assert!(
        !served.looked(160.0),
        "a file no config names brought a whole read"
    );
    let config = format!(
        r#"{{"version": 1, "scope": "system", "boot": "/boot",
            "account": {{"chunks_short": {{"file": "{}", "of": "/"}}}},
            "sources": {{"cores": {{"kind": "coredumps", "path": "/var/c"}}}}}}"#,
        short.display()
    );
    std::fs::write(&served.env.system_config, config).expect("the config names the word");
    assert!(
        served.looked(220.0) && !served.looked(221.0),
        "a config that came to name a night's word didn't bring one whole read"
    );
    std::fs::write(&short, "{ }").expect("the word is kept again");
    assert!(
        served.looked(280.0) && !served.looked(281.0),
        "a night's word that moved didn't bring one whole read"
    );
    std::fs::remove_file(&short).expect("the night removes its word");
    assert!(
        served.looked(340.0) && !served.looked(341.0),
        "a night's word removed didn't bring one whole read"
    );
}

#[test]
fn each_file_the_account_reads_brings_a_whole_read_when_it_moves() {
    let served = Served::saying(&[], &json!({"used_bytes": 1}));
    let kept = cli::account_kept_files(&served.env);
    served.listed();
    let mut now = 160.0;
    for file in &kept {
        std::fs::write(file, "{}").expect("the file is kept");
        assert!(
            served.looked(now),
            "{} came and the next look read nothing",
            file.display()
        );
        assert!(
            !served.looked(now + 1.0),
            "the look after {} was taken in read the disk again",
            file.display()
        );
        now += 60.0;
    }
    assert_eq!(
        (kept.len(), served.reads()),
        (9, 10),
        "the nine files the account reads didn't each bring one whole read"
    );
    // The machine's config is a link into a store, where every file is
    // dated the same: one put in its place at the same size shows by
    // being another file alone.
    let config = &served.env.system_config;
    let dated = |file: &Path| {
        let opened = std::fs::File::options().write(true).open(file);
        opened
            .and_then(|opened| opened.set_modified(UNIX_EPOCH + Duration::from_secs(1000)))
            .expect("the file's time is set");
    };
    std::fs::write(config, "{}").expect("the config is written again");
    dated(config);
    assert!(
        served.looked(now),
        "a kept file written again at the same size wasn't seen to move"
    );
    std::fs::write(config, "{ }").expect("the config is written longer");
    dated(config);
    assert!(
        served.looked(now + 60.0),
        "a kept file written again in the same second wasn't seen to move"
    );
    let another = config.with_extension("next");
    std::fs::write(&another, "{ }").expect("another config is written");
    dated(&another);
    std::fs::rename(&another, config).expect("it is put in the config's place");
    assert!(
        served.looked(now + 120.0),
        "another file of the same size and time in a kept file's place wasn't seen"
    );
    assert!(
        !served.looked(now + 180.0),
        "a look after each was taken in read the disk again"
    );
}

// The guard saves its memory every five minutes whatever changed in
// it, and at every step that passed: watched as a file, it brought a
// whole read of every disk each time.
#[test]
fn the_guards_memory_brings_a_whole_read_only_when_what_it_owes_moves() {
    let served = Served::saying(&[], &json!({"used_bytes": 1}));
    served.listed();
    let memory = served.env.state.join(disk_guard::state::MEMORY);
    let kept = |text: &str| std::fs::write(&memory, text).expect("the memory is kept");
    kept(r#"{"emptied": 1}"#);
    assert!(
        !served.looked(160.0),
        "a memory that owes nothing came and the look read the disk whole"
    );
    kept(r#"{"emptied": 2, "holders_owed": {"since": 150.5}}"#);
    assert!(
        served.looked(220.0),
        "a measure came to be owed and the next look read nothing"
    );
    kept(r#"{"emptied": 3, "more": "saved again", "holders_owed": {"since": 150.5}}"#);
    assert!(
        !served.looked(280.0),
        "the memory saved again, owing as it did, brought a whole read"
    );
    // Owed since another time is another measure owed: the one before
    // ended and a disk was pressed again between two looks.
    kept(r#"{"emptied": 4, "holders_owed": {"since": 300.25}}"#);
    assert!(
        served.looked(340.0),
        "a measure came to be owed since another time and the next look read nothing"
    );
    kept(r#"{"emptied": 5}"#);
    assert!(
        served.looked(400.0),
        "the measure owed ended and the next look read nothing"
    );
    assert!(
        !served.looked(460.0),
        "a look after each was taken in read the disk again"
    );
}

#[test]
fn a_tenth_of_a_gib_on_a_disk_or_in_swap_brings_a_whole_read() {
    let served = Served::saying(&[], &json!({"used_bytes": 1}));
    served.listed();
    let holding = |held: u64, now: f64| {
        served.set(|set| set.used = Some(held));
        served.looked(now)
    };
    let disk = [
        holding(HELD + MOVED - 1, 160.0),
        holding(HELD + MOVED, 220.0),
        // From what the read at the last look saw, not the first.
        holding(HELD + 1, 280.0),
        holding(HELD, 340.0),
    ];
    assert_eq!(
        disk,
        [false, true, false, true],
        "a disk was read whole under a tenth of a GiB from the last whole read, or \
         wasn't at one"
    );
    std::fs::create_dir_all(&served.env.processes).expect("the kernel's folder is made");
    let swapped = |kib: u64, now: f64| {
        let listed = format!(
            "Filename\t\t\t\tType\t\tSize\t\tUsed\t\tPriority\n\
             /swap/file file 1048576 {kib} -2\n\
             /dev/sda2 partition 1048576 999999 -3\n"
        );
        std::fs::write(served.env.processes.join("swaps"), listed).expect("swap is listed");
        served.looked(now)
    };
    // A tenth of a GiB is 104,857.6 KiB.
    let swap = [
        swapped(104_857, 400.0),
        swapped(104_858, 460.0),
        swapped(1, 520.0),
        swapped(0, 580.0),
    ];
    assert_eq!(
        swap,
        [false, true, false, true],
        "swap was read whole under a tenth of a GiB from the last whole read, or \
         wasn't at one"
    );
}

#[test]
fn a_whole_read_stands_until_a_file_or_a_tenth_of_a_gib_moves() {
    let mark = |seconds: u64, size: u64, inode: u64| {
        Some(Mark {
            modified: UNIX_EPOCH + Duration::from_secs(seconds),
            size,
            device: 1,
            inode,
        })
    };
    let none = || Err("is no mount now".to_owned());
    let read = Glance {
        files: vec![mark(10, 4, 7), None],
        used: vec![Ok(50 * MOVED), none()],
        swapped: 5 * MOVED,
        owed: None,
    };
    let holds = |used: Vec<Result<u64, String>>, swapped: u64| {
        let files = read.files.clone();
        read.moved_to(&Glance {
            files,
            used,
            swapped,
            owed: None,
        })
    };
    let stands = [
        holds(vec![Ok(50 * MOVED), none()], 5 * MOVED),
        holds(vec![Ok(51 * MOVED - 1), none()], 5 * MOVED),
        holds(vec![Ok(49 * MOVED + 1), none()], 5 * MOVED),
        holds(read.used.clone(), 6 * MOVED - 1),
        holds(read.used.clone(), 4 * MOVED + 1),
    ];
    assert_eq!(
        stands, [false; 5],
        "a read was made again with no file moved and under a tenth of a GiB either way"
    );
    let moved = [
        holds(vec![Ok(51 * MOVED), none()], 5 * MOVED),
        holds(vec![Ok(49 * MOVED), none()], 5 * MOVED),
        holds(vec![none(), none()], 5 * MOVED),
        holds(
            vec![Ok(50 * MOVED), Err("mount couldn't be checked".to_owned())],
            5 * MOVED,
        ),
        holds(vec![Ok(50 * MOVED), Ok(0)], 5 * MOVED),
        holds(read.used.clone(), 6 * MOVED),
        holds(read.used.clone(), 4 * MOVED),
    ];
    assert_eq!(
        moved, [true; 7],
        "a read stood though a tenth of a GiB moved on a disk or in swap, or a disk \
         began or stopped answering or gives nothing for another reason"
    );
    let marked = |files: Vec<Option<Mark>>| {
        read.moved_to(&Glance {
            files,
            ..read.clone()
        })
    };
    let elsewhere = mark(10, 4, 7).map(|mark| Mark { device: 2, ..mark });
    let files = [
        marked(vec![mark(11, 4, 7), None]),
        marked(vec![mark(10, 5, 7), None]),
        marked(vec![mark(10, 4, 8), None]),
        marked(vec![elsewhere, None]),
        marked(vec![None, None]),
        marked(vec![mark(10, 4, 7), mark(10, 0, 9)]),
    ];
    assert_eq!(
        files, [true; 6],
        "a read stood though a kept file's time, size or identity moved, or one came \
         or went"
    );
    let seen = Glance {
        used: vec![Ok(1), none()],
        ..Glance::default()
    };
    let why = Some("the case has it fail".to_owned());
    let unread = [
        seen.answers_past(&[None, why.clone()]),
        seen.answers_past(&[why.clone(), why]),
        read.answers_past(&[None, None]),
    ];
    assert_eq!(
        unread,
        [false, true, false],
        "a disk that says what it holds, and gave the last whole read no account, \
         isn't the one read again"
    );
}

// Since when a guard owes a measure is said beside the disks, so a
// read stands only while that figure does: one that came to be owed,
// ended, or is owed since another time reads again.
#[test]
fn a_whole_read_is_made_again_as_the_time_a_measure_is_owed_since_moves() {
    let read = Glance {
        used: vec![Ok(50 * MOVED), Err("is no mount now".to_owned())],
        swapped: 5 * MOVED,
        ..Glance::default()
    };
    let owing = |then: Option<f64>, now: Option<f64>| {
        let then = Glance {
            owed: then.map(f64::to_bits),
            ..read.clone()
        };
        then.moved_to(&Glance {
            owed: now.map(f64::to_bits),
            ..read.clone()
        })
    };
    assert_eq!(
        [
            owing(None, None),
            owing(Some(150.5), Some(150.5)),
            owing(None, Some(150.5)),
            owing(Some(150.5), None),
            owing(Some(150.5), Some(300.25)),
        ],
        [false, false, true, true, true],
        "a read stood though a measure came to be owed, ended, or is owed since another \
         time, or was made again with the same one owed"
    );
}

// A guard keeps its files whenever it likes, and a whole read takes a
// while. What the read is held against is a look taken before it began,
// so a file kept while it ran shows as moved at the next look, whether
// or not the read took it in; a look taken after would hide it until
// the guard wrote again.
#[test]
fn a_file_kept_while_the_disks_are_read_is_seen_at_the_next_look() {
    let served = Served::disks(&[]);
    served.set(|set| set.writes = Some(served.env.state.join("swap.json")));
    served.listed();
    assert_eq!(
        served.reads(),
        1,
        "the list read the case's disk whole once"
    );
    assert!(
        served.looked(160.0),
        "a file kept while the disk was read whole wasn't seen at the next look"
    );
    assert!(
        !served.looked(220.0),
        "a look after the read that followed it read the disk whole again"
    );
}

// A page opens and closes watches as its views come and go, and each
// wakes the loop. The look stays due when it was: were each wake to put
// it a pace on, a page busier than the pace would never be looked for.
#[test]
fn a_look_stays_due_while_watches_begin_and_end() {
    let served = Served::disks(&[]);
    let mut watching = served.client();
    watching.ask(&json!({"id": 7, "ask": "watch", "kind": "disk-account"}));
    let (holder, socket) = (Arc::clone(&served.holder), served.socket.clone());
    let Served {
        root: _root, wakes, ..
    } = served;
    // The loop goes on looking past the case's end, as its channel does.
    std::thread::spawn(move || looking(&holder, &wakes, Duration::from_millis(300)));
    let mut busy = Client::connect(&socket);
    let ends = Instant::now() + Duration::from_secs(10);
    let looked = loop {
        busy.ask(&json!({"id": 8, "ask": "watch", "kind": "disk-account"}));
        busy.ask(&json!({"id": 8, "ask": "unwatch"}));
        let health = busy.ask(&json!({"id": 9, "ask": "health"}));
        if !health["looked_at"].is_null() || Instant::now() > ends {
            break health["looked_at"].clone();
        }
    };
    assert_eq!(
        looked,
        json!(100.0),
        "no look came while watches began and ended more often than its pace"
    );
}
