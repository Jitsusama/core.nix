//! A disk held to the mount the kernel lists at its path: one hidden
//! under another mount, one that goes as it's read, a name that is no
//! text, a list that won't read as it starts, and what the log says of
//! a disk that gives nothing.

use super::*;

/// What health says of the disk at `disk`.
fn source(served: &Served, disk: &Path) -> Value {
    served.health()["sources"][disk.display().to_string()].clone()
}

/// What health says of a disk whose path reaches another mount than
/// the list names there.
fn parted() -> Value {
    json!({"state": "not answering", "reason": "isn't the mount at its path now"})
}

// The kernel lists a mount hidden under another still, and its path
// then reaches a folder of the one over it: read, the record keyed by
// this disk held that one's sizes, classes and budgets.
#[test]
fn a_disk_hidden_under_another_mount_has_no_record_until_its_path_reaches_it_again() {
    let (served, more, mut watching) = Served::of_two_watched();
    served.set(|set| set.elsewhere.push(more.clone()));
    assert!(
        served.looked(160.0),
        "a disk whose path reaches another mount now wasn't seen at the next look"
    );
    assert_eq!(
        watching.gone(),
        [json!(format!("disk-account:{}", more.display()))],
        "the watch wasn't told the record of the disk hidden is gone"
    );
    assert_eq!(
        (source(&served, &more), served.reads()),
        (parted(), 3),
        "a disk hidden under another mount should be said as that, and not read whole"
    );
    assert!(
        !served.looked(220.0),
        "a disk that is hidden still was read again at each look"
    );
    served.set(|set| set.elsewhere.clear());
    assert!(
        served.looked(280.0),
        "a disk its path reaches again wasn't read at the next look"
    );
    assert_eq!(
        served.listed().len(),
        2,
        "a disk its path reaches again should have a record from then on"
    );
}

// The list is read before the disks are, and a whole read of one takes
// as long as its disk does: a disk unmounted meanwhile was read from
// then on as the disk beneath, and said under its own key.
#[test]
fn a_disk_that_goes_as_it_is_read_has_no_record_of_that_read() {
    let served = Served::saying(&["more"], &json!({"used_bytes": 1}));
    let more = served.root.path().join("more");
    std::fs::create_dir(&more).expect("the second disk is there");
    served.set(|set| set.goes = Some(more.clone()));
    assert_eq!(
        (served.listed().len(), served.reads()),
        (1, 2),
        "a disk that went as it was read should be read, and leave no record"
    );
    assert_eq!(
        source(&served, &more),
        parted(),
        "health doesn't say the disk went: {}",
        served.health()
    );
    let logged = locked(&served.set).logged.clone();
    let went = format!(
        "disk-account: {}: isn't the mount at its path now: it went as it was read, so \
         what was read isn't kept",
        disk_guard::quoted(&more)
    );
    assert_eq!(logged, [went], "the log should say the disk went, once");
}

// A mount on top of another at one path is listed after it, and the
// path reaches the one on top. A kernel that won't say which mount a
// path reaches leaves nothing to hold the disk to.
#[test]
fn a_disk_is_held_to_the_last_mount_listed_at_its_path_by_the_number_its_path_reaches() {
    let list = Ok(b"\
5 1 0:1 / /mnt/data rw - ext4 /dev/sda1 rw
7 1 0:2 / /mnt/other rw - ext4 /dev/sdb1 rw
9 5 0:3 / /mnt/data rw - ext4 /dev/sdc1 rw
"
    .to_vec());
    let (data, root) = (Path::new("/mnt/data"), Path::new("/"));
    let held = |reached: io::Result<u64>, disk: &Path| {
        let reaches = move |_: &Path| match &reached {
            Ok(mount) => Ok(*mount),
            Err(why) => Err(io::Error::from(why.kind())),
        };
        mounts::held(&list, &reaches, disk).map_err(|silent| silent.said)
    };
    let parted = "isn't the mount at its path now".to_owned();
    let unchecked = "mount couldn't be checked".to_owned();
    let unsaid = || Err(io::ErrorKind::Unsupported.into());
    assert_eq!(
        [
            held(Ok(9), data),
            held(Ok(5), data),
            held(Ok(7), data),
            held(unsaid(), data),
            held(Ok(9), Path::new("/mnt")),
            held(unsaid(), root),
        ],
        [
            Ok(Some(9)),
            Err(parted.clone()),
            Err(parted.clone()),
            Err(unchecked),
            Err("is no mount now".to_owned()),
            Ok(None),
        ],
        "a disk should be the mount listed last at its path where its path reaches \
         that one, and the root a mount with no number asked"
    );
    let kept = |reached: io::Result<u64>, mount: Option<u64>| {
        let reaches = move |_: &Path| match &reached {
            Ok(mount) => Ok(*mount),
            Err(why) => Err(io::Error::from(why.kind())),
        };
        mounts::kept(&reaches, data, mount).map_err(|silent| silent.said)
    };
    assert_eq!(
        [
            kept(Ok(9), Some(9)),
            kept(Ok(5), Some(9)),
            kept(unsaid(), Some(9)),
            kept(unsaid(), None),
        ],
        [Ok(()), Err(parted.clone()), Err(parted), Ok(())],
        "a disk read whole is kept where its path reaches the same mount after, and \
         the root with nothing asked"
    );
}

// The kernel writes a mount's name as its bytes are. Read as text, a
// name that is no text came back with U+FFFD in the place of each
// such byte, which a mount named in text can hold: any account that
// may mount a folder of its own could so stand in for a disk served.
#[test]
fn a_mount_whose_name_is_no_text_is_no_mount_named_in_text() {
    let list = b"4 1 0:1 / /mnt/\xff rw - tmpfs tmpfs rw\n".to_vec();
    let named = "/mnt/\u{fffd}";
    assert_eq!(
        mounts::mounted(&list, named),
        None,
        "a mount at bytes that are no text was taken for one named in text"
    );
    let reaches = |_: &Path| Ok(4);
    let held = mounts::held(&Ok(list), &reaches, Path::new(named));
    assert_eq!(
        held.map_err(|silent| silent.said),
        Err("is no mount now".to_owned()),
        "a disk served was held to a mount at bytes that are no text"
    );
}

// At its start a list that won't read was read as an empty one, and
// each mount named was refused as no mount, for the usage of whoever
// named it. The unit's daemon names none, and asks for no list.
#[test]
fn a_list_that_wont_read_as_it_starts_is_said_as_that_and_asked_for_only_where_a_mount_is_named() {
    let times = Arc::new(Mutex::new(0));
    let counted = Arc::clone(&times);
    let unread = move || {
        *locked(&counted) += 1;
        Err(io::Error::from_raw_os_error(13))
    };
    let asked = || *locked(&times);
    let serves = |named: &[&str]| {
        let named: Vec<String> = named.iter().map(|&word| word.to_owned()).collect();
        mounts::served(&named, &unread)
    };
    let root = vec![PathBuf::from("/")];
    assert_eq!(
        (serves(&[]), serves(&["/", "/"]), asked()),
        (Ok(root.clone()), Ok(root), 0),
        "a line that names no mount but the root should serve it and ask for no list"
    );
    let refused = serves(&["/", "/srv"]).err();
    let said = refused.map(|failure| (failure.exit, failure.what, failure.why));
    let what = "the kernel's list of mounts won't read, so no mount named can be checked";
    let why = io::Error::from_raw_os_error(13).to_string();
    assert_eq!(
        (said, asked()),
        (Some((Exit::Failed, what.to_owned(), Some(why))), 1),
        "a list that won't read should fail the start with the read's own failure, \
         asked for once"
    );
}

// An external drive left unplugged is an ordinary thing that lasts
// days, and a page asking in a loop has the disks read whole about
// once a second: the log said the drive at each read.
#[test]
fn why_a_disk_gives_nothing_is_logged_when_it_moves_and_not_at_each_read() {
    let served = Served::saying(&["more"], &json!({"used_bytes": 1}));
    let more = served.root.path().join("more");
    std::fs::create_dir(&more).expect("the second disk is there");
    let logged = || std::mem::take(&mut locked(&served.set).logged);
    let read_at = |now: f64| {
        served.at(now);
        served.listed().len()
    };
    let line = |what: &str| format!("disk-account: {}: {what}", disk_guard::quoted(&more));
    assert_eq!(
        (read_at(130.0), logged()),
        (2, Vec::new()),
        "two disks that answer should be two records, and nothing logged"
    );
    served.set(|set| set.mounts.retain(|disk| *disk != more));
    let unmounted = line("is no mount now: what's read there is the disk beneath");
    assert_eq!(
        (read_at(160.0), logged()),
        (1, vec![unmounted.clone()]),
        "a disk unmounted should be logged as that at the read that found it"
    );
    assert_eq!(
        (read_at(190.0), read_at(220.0), logged()),
        (1, 1, Vec::new()),
        "a disk that gives nothing for the same reason was logged again"
    );
    served.set(|set| set.elsewhere.push(more.clone()));
    served.set(|set| set.mounts.push(more.clone()));
    let hidden = "isn't the mount at its path now: what's read there is a folder of another mount";
    assert_eq!(
        (read_at(250.0), logged()),
        (1, vec![line(hidden)]),
        "another reason a disk gives nothing should be logged as it comes"
    );
    served.set(|set| set.elsewhere.clear());
    assert_eq!(
        (read_at(280.0), logged()),
        (2, vec![line("answers again")]),
        "a disk that answers again should be logged as that, once"
    );
    assert_eq!(
        (read_at(310.0), logged()),
        (2, Vec::new()),
        "a disk that goes on answering was logged again"
    );
}
