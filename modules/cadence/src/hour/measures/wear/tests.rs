use super::*;

/// An hour on 1 December, in UTC.
const NOW: i64 = 1_796_140_800;

const DAY: i64 = 24 * 3600;

/// A made-up drive, so no real one is named here.
const SERIAL: &str = "SERIAL-ONE";

/// A made-up drive whose log UDisks2 read this hour.
fn drive(serial: &str, worn: f64, written: u64) -> Drive {
    Drive {
        serial: serial.to_owned(),
        worn,
        written,
        updated: NOW,
    }
}

/// The drives found when every health log read.
fn found(drives: Vec<Drive>) -> Found {
    Found {
        drives,
        missed: Vec::new(),
    }
}

/// A kept line, as an hour writes it.
fn kept(at: i64, written: &[(&str, u64)]) -> String {
    let written: BTreeMap<String, u64> =
        written.iter().map(|(s, n)| ((*s).to_owned(), *n)).collect();
    Reading { at, written }.line() + "\n"
}

#[test]
fn the_controllers_are_the_objects_with_an_nvme_controller_each_with_its_drives_serial() {
    let objects = json!({"type": "a{oa{sa{sv}}}", "data": [{
        "/org/freedesktop/UDisks2/drives/one": {
            CONTROLLER: {
                "State": {"type": "s", "data": "live"},
                "SmartUpdated": {"type": "t", "data": NOW},
            },
            DRIVE: {"Serial": {"type": "s", "data": SERIAL}},
        },
        "/org/freedesktop/UDisks2/drives/two": {
            CONTROLLER: {"State": {"type": "s", "data": "live"}},
            DRIVE: {"Serial": {"type": "s", "data": "SERIAL\nTWO"}},
        },
        "/org/freedesktop/UDisks2/drives/three": {
            CONTROLLER: {"SmartUpdated": {"type": "t", "data": NOW}},
            DRIVE: {"Serial": {"type": "s", "data": " "}},
        },
        "/org/freedesktop/UDisks2/drives/usb": {
            DRIVE: {"Serial": {"type": "s", "data": "SERIAL-USB"}},
        },
        "/org/freedesktop/UDisks2/block_devices/nvme0n1": {
            "org.freedesktop.UDisks2.Block": {},
        },
    }]});
    assert_eq!(
        controllers(&objects.to_string()),
        [
            (
                "/org/freedesktop/UDisks2/drives/one".to_owned(),
                SERIAL.to_owned(),
                NOW
            ),
            (
                "/org/freedesktop/UDisks2/drives/three".to_owned(),
                "/org/freedesktop/UDisks2/drives/three".to_owned(),
                NOW
            ),
            (
                "/org/freedesktop/UDisks2/drives/two".to_owned(),
                "SERIAL TWO".to_owned(),
                0
            )
        ],
        "a drive with no NVMe controller, or no drive at all, was read as one, \
         a blank serial wasn't its path, a serial's line break was kept, \
         or a log's time unsaid wasn't read as never"
    );
    assert!(
        controllers("not json").is_empty(),
        "an unreadable answer named a drive"
    );
}

#[test]
fn a_drives_health_is_its_share_used_and_its_bytes_written_or_none_without_both() {
    let said = json!({"type": "a{sv}", "data": [{
        "percent_used": {"type": "y", "data": 10},
        "total_data_written": {"type": "t", "data": 164_358_565_888_000_u64},
    }]});
    assert_eq!(
        health(&said.to_string(), SERIAL.to_owned(), NOW),
        Some(drive(SERIAL, 10.0, 164_358_565_888_000)),
        "the log's two figures weren't read"
    );
    let short = json!({"type": "a{sv}", "data": [{"percent_used": {"type": "y", "data": 10}}]});
    assert_eq!(
        health(&short.to_string(), SERIAL.to_owned(), NOW),
        None,
        "a log with no bytes written read as a drive"
    );
}

#[test]
fn drives_unread_leave_both_unread_and_keep_no_reading_of_this_hour() {
    let before = kept(NOW - 3600, &[(SERIAL, 1)]);
    for (drives, why) in [
        (None, "unread: UDisks2 didn't say which drives it holds"),
        (Some(&[][..]), "unread: UDisks2 holds no NVMe drive"),
    ] {
        let ([worn, written], keep) = judged(drives, &before, NOW);
        for m in [&worn, &written] {
            assert_eq!(m.target, None, "{} was judged from no drive", m.key);
            assert!(m.says.contains(why), "{}", m.says);
        }
        assert_eq!(
            keep, before,
            "an hour with no drive read changed what's kept"
        );
    }
}

#[test]
fn a_log_unread_for_an_hour_or_never_leaves_the_day_unread_and_the_share_from_the_rest() {
    let before = kept(NOW - DAY, &[(SERIAL, 1), ("SERIAL-TWO", 1)]);
    for updated in [NOW - FRESH_WITHIN, 0] {
        let drives = [
            drive("SERIAL-TWO", 1.0, 9),
            Drive {
                updated,
                ..drive(SERIAL, 10.0, 9)
            },
        ];
        let ([worn, written], keep) = judged(Some(&drives), &before, NOW);
        assert_eq!(
            (worn.now, worn.target),
            (1.0, Some(WORN_TARGET)),
            "the share used wasn't judged from the drive whose log is fresh"
        );
        assert_eq!(
            worn.behind,
            [
                "SERIAL-TWO: 1% used, 0.0 TB written in all",
                "SERIAL-ONE's health log not read again in the last hour, so the most used may be more"
            ]
        );
        assert_eq!(written.target, None, "the day was judged from a stale log");
        assert!(
            written
                .says
                .contains("unread: SERIAL-ONE's health log not read again"),
            "{}",
            written.says
        );
        assert_eq!(keep, before, "a stale log's reading was kept");
    }
}

#[test]
fn a_drive_whose_log_didnt_read_is_named_and_leaves_the_day_unread() {
    let path = "/org/freedesktop/UDisks2/drives/two".to_owned();
    let before = kept(NOW - DAY, &[(SERIAL, 1)]);
    let drives = [drive(SERIAL, 10.0, 9)];
    let missed = [path.clone()];
    let ([worn, written], keep) = judged_missing(Some(&drives), &missed, &before, NOW);
    assert_eq!((worn.now, worn.target), (10.0, Some(WORN_TARGET)));
    assert!(
        worn.behind.contains(&format!(
            "{path}'s health log didn't read, so the most used may be more"
        )),
        "{:?}",
        worn.behind
    );
    assert_eq!(
        written.target, None,
        "the day was judged with a drive left out"
    );
    assert!(
        written
            .says
            .contains(&format!("unread: {path}'s health log didn't read")),
        "{}",
        written.says
    );
    assert_eq!(keep, before, "an hour with a drive left out was kept");
    let ([worn, _], _) = judged_missing(Some(&[]), &missed, &before, NOW);
    assert_eq!(worn.target, None, "the share used was judged from no drive");
    assert!(
        worn.says.contains(&format!("unread: {path}'s")),
        "{}",
        worn.says
    );
}

#[test]
fn a_reading_is_dated_when_its_oldest_log_was_read_and_its_day_scaled_from_then() {
    let read = NOW - 1800;
    let drives = [
        drive("SERIAL-TWO", 1.0, 0),
        Drive {
            updated: read,
            ..drive(SERIAL, 10.0, 1_150_000_000_000)
        },
    ];
    let before = kept(read - 23 * 3600, &[(SERIAL, 0), ("SERIAL-TWO", 0)]);
    let ([_, written], keep) = judged(Some(&drives), &before, NOW);
    assert!(
        (written.now - 1.15 * 24.0 / 23.0).abs() < 1e-9,
        "the day wasn't scaled from when the log was read: {}",
        written.now
    );
    assert!(
        keep.ends_with(&kept(
            read,
            &[(SERIAL, 1_150_000_000_000), ("SERIAL-TWO", 0)]
        )),
        "the reading wasn't dated when its log was read: {keep}"
    );
}

#[test]
fn a_log_judged_again_before_it_is_read_again_is_kept_once() {
    let read = NOW - 1800;
    let drives = [Drive {
        updated: read,
        ..drive(SERIAL, 10.0, 7)
    }];
    let before = kept(read, &[(SERIAL, 7)]);
    let (_, keep) = judged(Some(&drives), &before, NOW);
    assert_eq!(keep, before, "a reading already kept was kept again");
}

#[test]
fn the_share_used_is_the_most_worn_drives_each_drive_behind_it() {
    let drives = [
        drive(SERIAL, 10.0, 164_000_000_000_000),
        drive("SERIAL-TWO", 81.0, 2_000_000_000_000),
    ];
    let ([worn, _], _) = judged(Some(&drives), "", NOW);
    assert_eq!((worn.now, worn.target), (81.0, Some(WORN_TARGET)));
    assert!(worn.past().is_some(), "a drive 81% used read within 80");
    assert_eq!(
        worn.behind,
        [
            "SERIAL-ONE: 10% used, 164.0 TB written in all",
            "SERIAL-TWO: 81% used, 2.0 TB written in all"
        ]
    );
}

#[test]
fn the_first_day_reads_the_days_writes_unread_never_nought_and_keeps_its_reading() {
    let drives = [drive(SERIAL, 10.0, 164_000_000_000_000)];
    let ([_, written], keep) = judged(Some(&drives), "", NOW);
    assert_eq!(
        written.target, None,
        "a day's writes were judged with no day before"
    );
    assert!(
        written
            .says
            .contains("unread: no reading 23 to 25 hours old"),
        "{}",
        written.says
    );
    assert!(
        unread_alone(&written.key),
        "the card would print an unread day as nought"
    );
    assert_eq!(keep, kept(NOW, &[(SERIAL, 164_000_000_000_000)]));
}

#[test]
fn a_days_writes_are_read_against_the_reading_nearest_a_day_old_and_held_to_the_target() {
    let drives = [drive(SERIAL, 10.0, 165_200_000_000_000)];
    let before = [
        kept(NOW - DAY - 1800, &[(SERIAL, 163_000_000_000_000)]),
        kept(NOW - DAY, &[(SERIAL, 164_000_000_000_000)]),
        kept(NOW - DAY + 1800, &[(SERIAL, 164_500_000_000_000)]),
        kept(NOW - 3600, &[(SERIAL, 165_100_000_000_000)]),
    ]
    .concat();
    let ([_, written], _) = judged(Some(&drives), &before, NOW);
    assert_eq!(written.target, Some(WRITTEN_TARGET));
    assert!(
        (written.now - 1.2).abs() < 1e-9,
        "the day's 1.2 TB read as {}, so it wasn't the reading nearest a day old",
        written.now
    );
    assert!(written.past().is_some(), "1.2 TB in a day read within 0.9");
    assert_eq!(written.behind, ["1.2 TB in the 24.0 hours since"]);
}

#[test]
fn a_day_read_an_hour_either_side_is_scaled_to_a_day_and_one_further_off_is_unread() {
    let drives = [drive(SERIAL, 10.0, 1_200_000_000_000)];
    let at = |age: i64| {
        let before = kept(NOW - age, &[(SERIAL, 0)]);
        judged(Some(&drives), &before, NOW).0[1].clone()
    };
    let late = at(25 * 3600);
    assert!(
        (late.now - 1.2 * 24.0 / 25.0).abs() < 1e-9,
        "25 hours' writes weren't scaled to a day: {}",
        late.now
    );
    assert!(
        at(23 * 3600).target.is_some(),
        "a reading 23 hours old wasn't judged against"
    );
    for age in [22 * 3600, 25 * 3600 + 1] {
        assert_eq!(
            at(age).target,
            None,
            "a reading {age} s old was judged against"
        );
    }
}

#[test]
fn a_drive_new_since_a_day_ago_or_one_saying_less_written_leaves_the_day_unread() {
    let before = kept(NOW - DAY, &[(SERIAL, 5)]);
    let new = [drive(SERIAL, 10.0, 9), drive("SERIAL-TWO", 1.0, 9)];
    let ([_, written], _) = judged(Some(&new), &before, NOW);
    assert!(
        written.says.contains("SERIAL-TWO unread a day ago"),
        "{}",
        written.says
    );
    let fewer = [drive(SERIAL, 10.0, 4)];
    let ([_, written], _) = judged(Some(&fewer), &before, NOW);
    assert!(
        written.says.contains("says less written"),
        "{}",
        written.says
    );
    assert_eq!(written.target, None);
}

#[test]
fn what_is_kept_is_the_last_days_readings_and_this_hours_and_no_torn_line() {
    let drives = [drive(SERIAL, 10.0, 9)];
    let before = [
        kept(NOW - 26 * 3600 - 1, &[(SERIAL, 1)]),
        "{\"at\": torn\n".to_owned(),
        kept(NOW - DAY, &[(SERIAL, 2)]),
    ]
    .concat();
    let (_, keep) = judged(Some(&drives), &before, NOW);
    assert_eq!(
        keep,
        [kept(NOW - DAY, &[(SERIAL, 2)]), kept(NOW, &[(SERIAL, 9)])].concat(),
        "a reading past 26 hours or a torn line was kept"
    );
}

#[test]
fn a_reading_a_day_before_a_log_read_late_is_kept_until_it_is_judged() {
    let read = NOW - 1800;
    let drives = [Drive {
        updated: read,
        ..drive(SERIAL, 10.0, 1_200_000_000_000)
    }];
    let before = kept(read - DAY_TO, &[(SERIAL, 0)]);
    let ([_, written], keep) = judged(Some(&drives), &before, NOW);
    assert!(
        written.target.is_some(),
        "a reading 25 hours before the log was read wasn't judged: {}",
        written.says
    );
    assert!(
        keep.starts_with(&before),
        "a reading still to be judged against was dropped: {keep}"
    );
}

#[test]
fn a_kept_file_that_cant_be_read_is_set_aside_and_the_day_starts_again() {
    let folder = tempfile::tempdir().expect("a scratch folder");
    let file = folder.path().join(KEPT);
    let torn = b"{\"at\": 1, \"written\": {\xff}}\n";
    fs::write(&file, torn).expect("a kept file that isn't text");
    let drives = || Some(found(vec![drive(SERIAL, 10.0, 5)]));
    let _ = hour_of(folder.path(), NOW, true, drives);
    let aside = folder.path().join(format!("{SET_ASIDE}.{NOW}"));
    assert_eq!(
        fs::read(&aside).expect("the file set aside, named for the hour"),
        torn,
        "a kept file that couldn't be read wasn't set aside as it was"
    );
    assert_eq!(
        fs::read_to_string(&file).expect("a new kept file"),
        kept(NOW, &[(SERIAL, 5)]),
        "the day didn't start again after a kept file was set aside"
    );
}

#[test]
fn a_look_by_hand_leaves_a_kept_file_that_cant_be_read_where_it_is() {
    let folder = tempfile::tempdir().expect("a scratch folder");
    let file = folder.path().join(KEPT);
    let torn = b"{\xff}\n";
    fs::write(&file, torn).expect("a kept file that isn't text");
    let _ = hour_of(folder.path(), NOW, false, || None);
    assert_eq!(fs::read(&file).expect("the kept file"), torn);
    assert!(
        !folder.path().join(format!("{SET_ASIDE}.{NOW}")).exists(),
        "a look by hand moved the kept file"
    );
}

#[test]
fn a_kept_file_that_errs_but_is_text_is_left_unwritten_and_the_day_says_why() {
    let folder = tempfile::tempdir().expect("a scratch folder");
    // A folder where the file should be: it errs, and isn't bad text.
    fs::create_dir(folder.path().join(KEPT)).expect("a folder in the way");
    let drives = || Some(found(vec![drive(SERIAL, 10.0, 5)]));
    let [_, written] = hour_of(folder.path(), NOW, true, drives);
    assert!(
        folder.path().join(KEPT).is_dir(),
        "what was in the kept file's place was moved or written over"
    );
    assert!(
        !folder.path().join(format!("{SET_ASIDE}.{NOW}")).exists(),
        "a kept file that only erred was set aside"
    );
    assert!(
        written.says.contains("unread: its kept file didn't read"),
        "{}",
        written.says
    );
}

#[test]
fn a_kept_file_that_cant_be_set_aside_is_left_unwritten_and_the_day_says_why() {
    let folder = tempfile::tempdir().expect("a scratch folder");
    let file = folder.path().join(KEPT);
    let torn = b"{\xff}\n";
    fs::write(&file, torn).expect("a kept file that isn't text");
    // A folder with a file in it where the set-aside would go, so the
    // rename fails whoever runs it.
    let aside = folder.path().join(format!("{SET_ASIDE}.{NOW}"));
    fs::create_dir(&aside).expect("a folder in the set-aside's way");
    fs::write(aside.join("in-the-way"), "").expect("a file in that folder");
    let drives = || Some(found(vec![drive(SERIAL, 10.0, 5)]));
    let [_, written] = hour_of(folder.path(), NOW, true, drives);
    assert_eq!(
        fs::read(&file).expect("the kept file"),
        torn,
        "a kept file that didn't move aside was written over"
    );
    assert!(
        written
            .says
            .contains("unread: its kept file isn't text and didn't move aside"),
        "{}",
        written.says
    );
}

#[test]
fn a_second_unreadable_kept_file_keeps_the_first_set_aside() {
    let folder = tempfile::tempdir().expect("a scratch folder");
    let file = folder.path().join(KEPT);
    let drives = || Some(found(vec![drive(SERIAL, 10.0, 5)]));
    for (hour, torn) in [(NOW, &b"{\xff}\n"[..]), (NOW + 3600, &b"{\xfe}\n"[..])] {
        fs::write(&file, torn).expect("a kept file that isn't text");
        let _ = hour_of(folder.path(), hour, true, drives);
        assert_eq!(
            fs::read(folder.path().join(format!("{SET_ASIDE}.{hour}")))
                .expect("each file set aside under its own hour"),
            torn
        );
    }
}

#[test]
fn busctl_asks_udisks_as_json_on_the_system_bus_and_never_for_a_prompt() {
    let path = "/org/freedesktop/UDisks2/drives/one";
    assert_eq!(
        busctl_args(&smart_call(path)),
        [
            "--system",
            "--json=short",
            "--allow-interactive-authorization=no",
            "call",
            UDISKS,
            path,
            CONTROLLER,
            "SmartGetAttributes",
            "a{sv}",
            "1",
            "auth.no_user_interaction",
            "b",
            "true",
        ],
        "the health log's call could ask for a prompt or read off the system bus"
    );
}

#[test]
fn the_drives_are_each_controllers_health_or_none_when_one_call_fails() {
    let objects = json!({"type": "a{oa{sa{sv}}}", "data": [{
        "/org/freedesktop/UDisks2/drives/a": {
            CONTROLLER: {"SmartUpdated": {"type": "t", "data": NOW}},
            DRIVE: {"Serial": {"type": "s", "data": SERIAL}},
        },
        "/org/freedesktop/UDisks2/drives/b": {
            CONTROLLER: {"SmartUpdated": {"type": "t", "data": NOW}},
            DRIVE: {"Serial": {"type": "s", "data": "SERIAL-TWO"}},
        },
    }]})
    .to_string();
    let log = json!({"type": "a{sv}", "data": [{
        "percent_used": {"type": "y", "data": 10},
        "total_data_written": {"type": "t", "data": 5},
    }]})
    .to_string();
    let answer = |fails: &'static str| {
        let (objects, log) = (objects.clone(), log.clone());
        move |call: &[&str]| match call {
            ["/org/freedesktop/UDisks2", ..] => Some(objects.clone()),
            [path, CONTROLLER, "SmartGetAttributes", ..] if *path != fails => Some(log.clone()),
            _ => None,
        }
    };
    assert_eq!(
        read_with(answer("none")),
        Some(found(vec![
            drive(SERIAL, 10.0, 5),
            drive("SERIAL-TWO", 10.0, 5)
        ])),
        "each controller's health log wasn't read as its drive"
    );
    assert_eq!(
        read_with(answer("/org/freedesktop/UDisks2/drives/b")),
        Some(Found {
            drives: vec![drive(SERIAL, 10.0, 5)],
            missed: vec!["/org/freedesktop/UDisks2/drives/b".to_owned()],
        }),
        "a drive whose call failed wasn't named as missed"
    );
    assert_eq!(
        read_with(|_: &[&str]| None),
        None,
        "UDisks2 saying nothing read as no drive"
    );
}

#[test]
fn a_serial_reads_as_one_plain_line() {
    assert_eq!(plain(" SER\u{202e}IAL\u{2028}ONE\t"), "SER IAL ONE");
    assert_eq!(
        plain("\u{200b}"),
        "",
        "a serial of nothing seen wasn't blank"
    );
}

#[test]
fn two_drives_saying_one_serial_are_kept_by_their_paths() {
    let objects = json!({"type": "a{oa{sa{sv}}}", "data": [{
        "/org/freedesktop/UDisks2/drives/a": {
            CONTROLLER: {"SmartUpdated": {"type": "t", "data": NOW}},
            DRIVE: {"Serial": {"type": "s", "data": SERIAL}},
        },
        "/org/freedesktop/UDisks2/drives/b": {
            CONTROLLER: {"SmartUpdated": {"type": "t", "data": NOW}},
            DRIVE: {"Serial": {"type": "s", "data": SERIAL}},
        },
        "/org/freedesktop/UDisks2/drives/c": {
            CONTROLLER: {"SmartUpdated": {"type": "t", "data": NOW}},
            DRIVE: {"Serial": {"type": "s", "data": "SERIAL-TWO"}},
        },
    }]});
    let keys: Vec<String> = controllers(&objects.to_string())
        .into_iter()
        .map(|(_, key, _)| key)
        .collect();
    assert_eq!(
        keys,
        [
            "/org/freedesktop/UDisks2/drives/a",
            "/org/freedesktop/UDisks2/drives/b",
            "SERIAL-TWO"
        ],
        "two drives saying one serial were kept as one, or a drive sharing \
         its serial with none lost it"
    );
}
