//! A park the node can't judge or read just now: one whose marker
//! names its boot while this boot's id is unread, and one whose
//! marker a fault of the moment keeps shut.

use rustix::io::Errno;

use super::*;

/// A marker `name` under `park` saying `said`, and the folder opened.
fn marked_as(park: &Path, name: &str, said: &Value) -> Folder {
    fs::create_dir_all(park).expect("the parked folder");
    fs::write(park.join(name), said.to_string()).expect("a marker");
    Folder::open(park, &[]).expect("the parked folder opened")
}

// The harness lets a marker that names its boot stand while this
// boot's token can't be read, since nothing judges it then, and so
// wakes its session. A node that judged it by its file's time took it
// for an earlier boot's where the clock had stepped past it, and no
// message woke its session for as long as the id stayed unread.
#[test]
fn a_marker_naming_a_boot_stands_while_this_boots_id_is_unread() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let park = dir.path().join("park");
    let stepped = jiff::Timestamp::now().as_millisecond() + 60_000;
    let mut said = json!({"session": "s1", "addresses": ["SAK9FZ"], "wake": "/held/s1.wake"});

    said["boot"] = json!("a-boot");
    let folder = marked_as(&park, "s1.json", &said);
    let read = marker(&folder, "s1.json", Some(stepped), None).expect("a marker read");
    assert_eq!(
        read.map(|parked| parked.session).as_deref(),
        Some("s1"),
        "nothing judges the boot it names, so its park stands whatever its file's time"
    );

    said["boot"] = Value::Null;
    let folder = marked_as(&park, "s1.json", &said);
    let read = marker(&folder, "s1.json", Some(stepped), None).expect("a marker read");
    assert_eq!(
        read, None,
        "one that names no boot is still judged by its file's time"
    );
}

// The faults of the moment are the harness's six and no other: a
// process or a system out of open files or of memory, a read told to
// come again or interrupted, a file busy. Each says nothing of the
// marker it met. Taken as no marker, it read a parked session as not
// parked, and a message that gave it a turn woke nobody, unsaid.
#[test]
fn a_fault_of_the_moment_leaves_a_marker_unread_and_any_other_failure_none() {
    let read = |fault: Errno| unless_passing::<Parked>(Err(io::Error::from(fault)));
    let moments = [
        Errno::MFILE,
        Errno::NFILE,
        Errno::AGAIN,
        Errno::BUSY,
        Errno::INTR,
        Errno::NOMEM,
    ];
    for fault in moments {
        let read = read(fault).map_err(|why| Errno::from_io_error(&why));
        assert_eq!(
            read,
            Err(Some(fault)),
            "a fault of the moment is kept, to be counted as unread"
        );
    }
    for fault in [Errno::NOENT, Errno::ACCESS, Errno::LOOP, Errno::IO] {
        let read = read(fault).map_err(|why| Errno::from_io_error(&why));
        assert_eq!(read, Ok(None), "{fault:?} says there is no marker to read");
    }
    let unnumbered = unless_passing::<Parked>(Err(io::ErrorKind::InvalidData.into()));
    assert_eq!(
        unnumbered.map_err(|why| why.kind()),
        Ok(None),
        "a failure of no number says there is no marker to read"
    );
}

// A marker left unread is a wake that may be missed, so the log says
// how many were, for which message and by what fault, beside the
// parks that were read all the same; and says so too where it was
// their folder that couldn't be read, when no marker is counted.
#[test]
fn markers_a_fault_of_the_moment_keeps_shut_are_counted_for_the_log() {
    let shut = || unless_passing::<Parked>(Err(io::Error::from(Errno::MFILE)));
    let why = io::Error::from(Errno::MFILE);
    let one = Parked {
        session: "s1".to_owned(),
        addresses: vec!["SAK9FZ".to_owned()],
        wake: PathBuf::from("/held/s1.wake"),
    };

    let (parks, unread) = told([shut(), Ok(Some(one.clone())), Ok(None), shut()]);
    assert_eq!(parks, [one], "the marker that was read is a park still");
    assert_eq!(
        unread.map(|unread| unread.left("m2")),
        Some(format!(
            "left 2 parked, their markers unread, for m2: {why}"
        )),
        "each marker kept shut is counted, under the first fault met"
    );

    let folder = Unread { markers: 0, why };
    assert_eq!(
        folder.left("m2"),
        format!(
            "woke none parked for m2, their folder unread: {}",
            folder.why
        ),
        "a folder kept shut counts no marker"
    );
}
