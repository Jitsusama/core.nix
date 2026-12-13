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
        "disk-account: {}: isn't the mount at its path now: it went or was hidden as it was \
         read, so what was read isn't kept",
        disk_guard::quoted(&more)
    );
    assert_eq!(logged, [went], "the log should say the disk went, once");
}

/// The mount numbered `listed`, the first to bear its number.
fn mount(listed: u64) -> Reached {
    Reached {
        listed,
        lasting: Some(1),
    }
}

// Of two mounts listed at one path the path reaches the one on top,
// whichever was made first, so the path says which and the list's
// order doesn't. The path of a mount hidden under another reaches a
// folder of that one, or nothing where that one holds no such folder.
// A kernel that won't say which mount a path reaches leaves nothing
// to hold the disk to.
#[test]
fn a_disk_is_held_to_a_mount_listed_at_its_path_by_the_number_its_path_reaches() {
    let list = Ok(b"\
5 1 0:1 / /mnt/data rw - ext4 /dev/sda1 rw
7 1 0:2 / /mnt/other rw - ext4 /dev/sdb1 rw
9 5 0:3 / /mnt/data rw - ext4 /dev/sdc1 rw
"
    .to_vec());
    let (data, root) = (Path::new("/mnt/data"), Path::new("/"));
    let held = |reached: io::Result<Reached>, disk: &Path| {
        let reaches = move |_: &Path| match &reached {
            Ok(mount) => Ok(*mount),
            Err(why) => Err(io::Error::from(why.kind())),
        };
        mounts::held(&list, &reaches, disk).map_err(|silent| silent.said)
    };
    let parted = "isn't the mount at its path now".to_owned();
    let unchecked = "mount couldn't be checked".to_owned();
    let failed = |kind: io::ErrorKind| Err(kind.into());
    let unsaid = || failed(io::ErrorKind::Unsupported);
    assert_eq!(
        [
            held(Ok(mount(9)), data),
            held(Ok(mount(5)), data),
            held(Ok(mount(7)), data),
            held(failed(io::ErrorKind::NotFound), data),
            held(failed(io::ErrorKind::NotADirectory), data),
            held(unsaid(), data),
            held(failed(io::ErrorKind::PermissionDenied), data),
            held(Ok(mount(9)), Path::new("/mnt")),
            held(unsaid(), root),
        ],
        [
            Ok(Some(mount(9))),
            Ok(Some(mount(5))),
            Err(parted.clone()),
            Err(parted.clone()),
            Err(parted.clone()),
            Err(unchecked.clone()),
            Err(unchecked.clone()),
            Err("is no mount now".to_owned()),
            Ok(None),
        ],
        "a disk should be a mount listed at its path where its path reaches that one, \
         hidden where it reaches another or nothing, and the root a mount with no \
         number asked"
    );
    let kept = |reached: io::Result<Reached>, mount: Option<Reached>| {
        let reaches = move |_: &Path| match &reached {
            Ok(mount) => Ok(*mount),
            Err(why) => Err(io::Error::from(why.kind())),
        };
        mounts::kept(&reaches, data, mount).map_err(|silent| silent.said)
    };
    // A mount given the number of one that went, where the kernel
    // says which it is, and where it's one that says no such thing.
    let (again, old) = (
        Reached {
            lasting: Some(2),
            ..mount(9)
        },
        Reached {
            lasting: None,
            ..mount(9)
        },
    );
    assert_eq!(
        [
            kept(Ok(mount(9)), Some(mount(9))),
            kept(Ok(old), Some(old)),
            kept(Ok(mount(5)), Some(mount(9))),
            kept(Ok(again), Some(mount(9))),
            kept(failed(io::ErrorKind::NotFound), Some(mount(9))),
            kept(unsaid(), Some(mount(9))),
            kept(unsaid(), None),
        ],
        [
            Ok(()),
            Ok(()),
            Err(parted.clone()),
            Err(parted.clone()),
            Err(parted),
            Err(unchecked),
            Ok(()),
        ],
        "a disk read whole is kept where its path reaches the same mount after, by \
         the number no mount is given twice where the kernel says one, and the root \
         with nothing asked"
    );
}

// A drive unplugged and plugged back, or a mount's unit restarted, is
// given its old number in the list. One that did so while it was read
// was read, between the two, as the disk beneath.
#[test]
fn a_disk_mounted_again_as_it_is_read_has_no_record_of_that_read_and_one_of_the_next() {
    let served = Served::saying(&["more"], &json!({"used_bytes": 1}));
    let more = served.root.path().join("more");
    std::fs::create_dir(&more).expect("the second disk is there");
    served.set(|set| set.returns = Some(more.clone()));
    assert_eq!(
        (
            served.listed().len(),
            served.reads(),
            source(&served, &more)
        ),
        (1, 2, parted()),
        "a disk mounted again as it was read should be read, and leave no record"
    );
    let line = |what: &str| format!("disk-account: {}: {what}", disk_guard::quoted(&more));
    let went = line(
        "isn't the mount at its path now: it went and was mounted again as it was read, \
         so what was read isn't kept",
    );
    assert!(
        served.looked(160.0),
        "a disk that answers past a read that kept nothing of it wasn't read at the next look"
    );
    assert_eq!(
        (served.listed().len(), locked(&served.set).logged.clone()),
        (2, vec![went, line("answers again")]),
        "the mount it is now should be read as the disk, and the log say both"
    );
}

// The one equality every disk named by hand stands on, by the kernel's
// own list and its own answer: the number a mount's path reaches is
// the first field of a line whose fifth is that path.
#[test]
fn the_kernels_own_list_and_its_own_answer_agree_on_a_mount_and_on_a_folder_of_one() {
    let list = std::fs::read("/proc/self/mountinfo");
    let reaches = disk_guard::linux::mount_reached;
    let held = |disk: &Path| mounts::held(&list, &reaches, disk).map_err(|silent| silent.said);
    let folder = tempfile::tempdir().expect("the case has a folder");
    let folder = folder.path().canonicalize().expect("its folder is there");
    let proc = Path::new("/proc");
    assert_eq!(
        (held(proc), held(&folder)),
        (
            reaches(proc).map(Some).map_err(|why| why.to_string()),
            Err("is no mount now".to_owned())
        ),
        "the mount the list is read from should be held as the one its path reaches, \
         and a folder made within a mount as no mount"
    );
    // The mount the case's folder is on, where it isn't the root,
    // which is held to no line.
    let on = reaches(&folder).expect("the folder reaches a mount");
    let listed = list.as_ref().expect("the list reads");
    let point = listed
        .split(|byte| *byte == b'\n')
        .filter(|line| {
            line.split(|byte| *byte == b' ').next() == Some(on.listed.to_string().as_bytes())
        })
        .filter_map(|line| line.split(|byte| *byte == b' ').nth(4))
        .map(|point| PathBuf::from(disk_guard::accounting::unescaped(point)))
        .find(|point| folder.starts_with(point))
        .expect("the mount the folder is on is listed above it");
    if point != Path::new("/") {
        assert_eq!(
            held(&point),
            Ok(Some(on)),
            "the mount the case's folder is on, {point:?}, isn't held as that mount"
        );
    }
}

// Under a watch alone nothing asks, so only a look sees a disk: one
// that gave nothing for one reason and now gives nothing for another
// kept the first on health, and the log said no second.
#[test]
fn a_disk_that_gives_nothing_for_another_reason_is_read_whole_at_the_next_look() {
    let (served, more, _watching) = Served::of_two_watched();
    served.set(|set| set.mounts.retain(|disk| *disk != more));
    let unmounted = json!({"state": "not answering", "reason": "is no mount now"});
    assert_eq!(
        (served.looked(160.0), source(&served, &more)),
        (true, unmounted),
        "a disk unmounted wasn't seen at the next look"
    );
    served.set(|set| set.mounts.push(more.clone()));
    served.set(|set| set.elsewhere.push(more.clone()));
    assert_eq!(
        (served.looked(220.0), source(&served, &more)),
        (true, parted()),
        "a disk mounted again and hidden should be read whole at the next look, and \
         said as hidden"
    );
    let line = |what: &str| format!("disk-account: {}: {what}", disk_guard::quoted(&more));
    assert_eq!(
        (served.looked(280.0), locked(&served.set).logged.clone()),
        (
            false,
            vec![
                line("is no mount now: what's read there is the disk beneath"),
                line(
                    "isn't the mount at its path now: what's read there is a folder of \
                     another mount"
                ),
            ]
        ),
        "each reason should be logged as a look found it, and a disk that gives \
         nothing for the same reason not read again"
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
    let reaches = |_: &Path| Ok(mount(4));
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
    // The guard's own words, which may name a file, are a reason as
    // one of the mount's is: said once, however often it's read.
    served.set(|set| set.fails = true);
    let failed = |disk: &Path| {
        let why = "/hidden/kept.json: the case has it fail";
        format!("disk-account: {}: {why}", disk_guard::quoted(disk))
    };
    assert_eq!(
        (read_at(340.0), read_at(370.0), read_at(400.0), logged()),
        (0, 0, 0, vec![failed(served.root.path()), failed(&more)]),
        "a disk the guard's code fails to read should be logged in its words, once"
    );
}

// A whole read that unwinds at a later disk has said the lines of the
// disks before it: kept only once it ended, they were said again at
// each read until one did.
#[test]
fn a_reason_said_in_a_read_that_unwinds_isnt_said_again_at_the_next() {
    let served = Served::saying(&["more"], &json!({"used_bytes": 1}));
    let here = served.root.path().to_owned();
    std::fs::create_dir(here.join("more")).expect("the second disk is there");
    served.set(|set| set.mounts.retain(|disk| *disk != here));
    served.set(|set| set.panics = true);
    let unwinds = |now: f64| {
        served.at(now);
        let holder = Arc::clone(&served.holder);
        std::thread::spawn(move || holder.read()).join().is_err()
    };
    let unmounted = format!(
        "disk-account: {}: is no mount now: what's read there is the disk beneath",
        disk_guard::quoted(&here)
    );
    assert_eq!(
        (
            unwinds(130.0),
            unwinds(160.0),
            locked(&served.set).logged.clone()
        ),
        (true, true, vec![unmounted.clone()]),
        "two reads that unwound at the second disk should say the first's reason once"
    );
    // The same of a disk that answers again: its line is said before
    // the later disk's read unwinds, and is kept as said.
    served.set(|set| set.mounts.push(here.clone()));
    served.set(|set| set.spared.push(here.clone()));
    let again = format!("disk-account: {}: answers again", disk_guard::quoted(&here));
    assert_eq!(
        (
            unwinds(190.0),
            unwinds(220.0),
            locked(&served.set).logged.clone()
        ),
        (true, true, vec![unmounted, again]),
        "two more that unwound there should say once that the first answers again"
    );
}
