use crate::procs::text;
use disk_guard::writers::{Sample, Writers, descendants, described, sample, sample_of};
use std::path::Path;

/// A process in a fake `/proc`: its parent, start, cgroup and what it has
/// written so far.
fn process(proc: &Path, pid: u32, parent: u32, name: &str, written: u64) {
    let mut fields = vec!["0".to_string(); 49];
    fields[0] = "S".into();
    fields[1] = parent.to_string();
    fields[19] = "500".into();
    text(
        proc,
        &format!("{pid}/stat"),
        &format!("{pid} ({name}) {}\n", fields.join(" ")),
    );
    text(
        proc,
        &format!("{pid}/io"),
        &format!("rchar: 0\nwchar: {written}\nread_bytes: 0\nwrite_bytes: {written}\n"),
    );
    text(
        proc,
        &format!("{pid}/cgroup"),
        "0::/user.slice/user-1000.slice/user@1000.service/app.slice/app-kitty.scope\n",
    );
}

const GIB: u64 = 1 << 30;

#[test]
fn the_writer_of_more_than_half_the_recent_writes_is_found() {
    let proc = tempfile::tempdir().unwrap();
    let proc = proc.path();
    let mut writers = Writers::default();
    process(proc, 10, 1, "dd", 0);
    process(proc, 11, 1, "cargo", 0);
    process(proc, 12, 1, "gone-soon", 0);
    writers.observe(seen(proc), 1_000.0);
    process(proc, 10, 1, "dd", 3 * GIB);
    process(proc, 11, 1, "cargo", GIB / 2);
    std::fs::remove_dir_all(proc.join("12")).unwrap();
    writers.observe(seen(proc), 1_030.0);
    let top = writers.dominant(60.0, 1_030.0).expect("dd wrote most");
    assert_eq!(
        (top.pid, top.name.as_str(), top.written),
        (10, "dd", 3 * GIB)
    );
    assert!(
        (top.rate - 3.0 * disk_guard::units::float(GIB) / 30.0).abs() < 1.0,
        "{}",
        top.rate
    );
    assert_eq!(
        top.cgroup.as_deref(),
        Some("/user.slice/user-1000.slice/user@1000.service/app.slice/app-kitty.scope")
    );
}

/// What a fake `/proc` samples as, which reads.
fn seen(proc: &Path) -> Vec<Sample> {
    sample(proc).expect("a fake /proc whose every stat reads")
}

/// Names process `pid` in the bytes of `name`, as the kernel writes a
/// name into `stat`: between the first `(` and the last `)`, as it is.
fn named(proc: &Path, pid: u32, name: &[u8]) {
    let stat = proc.join(format!("{pid}/stat"));
    let text = std::fs::read(&stat).unwrap();
    let open = text.iter().position(|byte| *byte == b'(').unwrap();
    let close = text.iter().rposition(|byte| *byte == b')').unwrap();
    let raw = [&text[..=open], name, &text[close..]].concat();
    std::fs::write(&stat, raw).unwrap();
}

// A process names itself in up to fifteen bytes of its own choosing,
// and `stat` says them as they are. Read as text, a name that is none
// failed the read, and the process went unseen: never the top writer,
// never named in a notice and never frozen. The kernel cuts a name at
// fifteen bytes wherever that falls, so the commonest such name is an
// ordinary one cut inside a character.
#[test]
fn a_writer_whose_name_isnt_text_is_sampled_all_the_same() {
    let proc = tempfile::tempdir().unwrap();
    process(proc.path(), 10, 1, "dd", 3 * GIB);
    process(proc.path(), 11, 1, "dd", 2 * GIB);
    process(proc.path(), 12, 1, "dd", GIB);
    process(proc.path(), 13, 1, "dd", GIB);
    named(proc.path(), 10, b"d\xffd");
    named(proc.path(), 11, b"caf\xc3");
    named(proc.path(), 12, b"d\xe2\x82");
    named(proc.path(), 13, b"d\xff\xfe");
    let mut read = seen(proc.path());
    read.sort_by_key(|one| one.pid);
    let seen = read
        .iter()
        .map(|one| (one.pid, one.name.as_str(), one.written));
    assert_eq!(
        seen.collect::<Vec<_>>(),
        [
            (10, "d\u{fffd}d", 3 * GIB),
            (11, "caf\u{fffd}", 2 * GIB),
            (12, "d\u{fffd}", GIB),
            (13, "d\u{fffd}\u{fffd}", GIB)
        ],
        "a process whose name isn't text went unsampled, or a character cut short \
         or a byte that begins none wasn't said as one mark each"
    );
}

// A control group is a folder an account's processes may name within
// what their manager hands them, in any bytes. The guard only asks a
// group whether it starts, ends or holds plain words, so one that
// isn't text is read as a name is: with its group unknown, its writer
// was counted and named and never frozen.
#[test]
fn a_writer_whose_group_isnt_text_is_sampled_with_its_group_as_a_name_is_said() {
    let proc = tempfile::tempdir().unwrap();
    process(proc.path(), 10, 1, "dd", 3 * GIB);
    std::fs::write(
        proc.path().join("10/cgroup"),
        b"0::/user.slice/\xff.scope\n",
    )
    .unwrap();
    let read = seen(proc.path());
    let seen = read
        .iter()
        .map(|one| (one.pid, one.written, one.cgroup.as_deref()));
    assert_eq!(
        seen.collect::<Vec<_>>(),
        [(10, 3 * GIB, Some("/user.slice/\u{fffd}.scope"))],
        "a process whose group isn't text went unsampled, or with no group"
    );
}

// The listing is the scan's first open, so descriptors run out there
// as likely as at any one stat, and a listing unread would say every
// writer gone at once. A guard with no such folder at all has nobody
// to sample.
#[test]
fn a_listing_that_wont_read_fails_the_sample_and_one_that_isnt_there_lists_nobody() {
    let dir = tempfile::tempdir().unwrap();
    let absent = dir.path().join("absent");
    assert_eq!(sample(&absent).ok(), Some(Vec::new()), "no folder, nobody");
    // A file where the folder belongs lists nothing and isn't gone.
    let file = dir.path().join("file");
    std::fs::write(&file, "").unwrap();
    let unread = sample(&file).map_err(|error| error.to_string());
    assert!(
        matches!(&unread, Err(why) if why.starts_with(&format!("{}: ", file.display()))),
        "a listing that wouldn't read didn't fail the sample by its name: {unread:?}"
    );
}

// A folder holds its entries until one won't list, and no folder of
// files does that on asking: so the listing is handed in, cut short
// after the processes it told. Left at those, every process listed
// after the cut read as gone at once.
#[test]
fn a_listing_cut_short_fails_the_sample_rather_than_say_the_rest_gone() {
    let proc = tempfile::tempdir().unwrap();
    process(proc.path(), 10, 1, "dd", GIB);
    let cut = std::io::Error::from_raw_os_error(libc::EIO);
    let entries = std::fs::read_dir(proc.path()).unwrap().chain([Err(cut)]);
    let unread = sample_of(proc.path(), entries).map_err(|error| error.to_string());
    assert!(
        matches!(&unread, Err(why) if why.starts_with(&format!("{}: ", proc.path().display()))),
        "a listing cut short didn't fail the sample by its folder's name: {unread:?}"
    );
}

/// The pid and group of each process `proc` lists, in pid order.
fn groups(proc: &Path) -> Result<Vec<(u32, Option<String>)>, String> {
    let all = sample(proc).map_err(|error| error.to_string())?;
    let mut groups: Vec<_> = all.into_iter().map(|one| (one.pid, one.cgroup)).collect();
    groups.sort();
    Ok(groups)
}

// What a process wrote is a file of its own beside its stat, opened
// apart: there and unread it fails the sample as the stat does, where
// one gone since its stat was read is only a process gone.
#[test]
fn what_a_process_wrote_that_wont_read_fails_the_sample_and_one_gone_doesnt() {
    let proc = tempfile::tempdir().unwrap();
    process(proc.path(), 10, 1, "dd", GIB);
    process(proc.path(), 11, 1, "cp", GIB);
    let at = proc.path().join("11/io");
    std::fs::remove_file(&at).unwrap();
    let pids: Vec<u32> = seen(proc.path()).iter().map(|one| one.pid).collect();
    assert_eq!(pids, [10], "a process whose io is gone is one gone");
    // A folder where the file belongs reads as neither text nor gone.
    std::fs::create_dir(&at).unwrap();
    let unread = sample(proc.path()).map_err(|error| error.to_string());
    assert!(
        matches!(&unread, Err(why) if why.starts_with(&format!("{}: ", at.display()))),
        "io there and unread didn't fail the sample by its name: {unread:?}"
    );
}

// A process can nest its own group until the kernel refuses to tell a
// path that long, and its group then won't read for as long as it
// lives. Failing the sample for it, one idle process ended every
// freeze: so it is counted, with no group known, and the rest are
// sampled as they were.
#[test]
fn a_group_that_wont_read_is_a_process_of_no_known_group_and_fails_no_sample() {
    let proc = tempfile::tempdir().unwrap();
    process(proc.path(), 10, 1, "dd", GIB);
    process(proc.path(), 11, 1, "cp", GIB);
    let its_group = groups(proc.path()).unwrap().remove(0).1;
    let at = proc.path().join("11/cgroup");
    std::fs::remove_file(&at).unwrap();
    let gone = groups(proc.path());
    assert_eq!(
        gone,
        Ok(vec![(10, its_group.clone())]),
        "a process whose group is gone is one gone"
    );
    // A folder where the file belongs reads as neither text nor gone.
    std::fs::create_dir(&at).unwrap();
    let unread = groups(proc.path());
    assert_eq!(
        unread,
        Ok(vec![(10, its_group), (11, None)]),
        "a group there and unread"
    );
}

// A process refuses its stat and what it wrote where it is another
// account's, where `/proc` is mounted to hide it, and where it is the
// account's own and has made itself undumpable, as this one stands
// for: a folder this account owns, with a file closed to it. The
// guard can't tell these apart by the refusal, and the last is
// routine, so failing the sample for one refused would leave a guard
// that never names a writer: it is left out, and the rest are
// sampled. A group refused is a group that won't read.
#[test]
fn a_process_whose_files_are_refused_is_left_out_and_the_rest_are_sampled() {
    use std::os::unix::fs::PermissionsExt;
    // Root opens what is closed to everyone, so it shows nothing here.
    // SAFETY: geteuid only reads the process's own credentials.
    if unsafe { libc::geteuid() } == 0 {
        return;
    }
    for (name, sampled) in [("stat", false), ("io", false), ("cgroup", true)] {
        let proc = tempfile::tempdir().unwrap();
        process(proc.path(), 10, 1, "dd", GIB);
        process(proc.path(), 11, 1, "hidden", GIB);
        let its_group = groups(proc.path()).unwrap().remove(0).1;
        let at = proc.path().join("11").join(name);
        std::fs::set_permissions(&at, std::fs::Permissions::from_mode(0o000)).unwrap();
        let mut left = vec![(10, its_group)];
        left.extend(sampled.then_some((11, None)));
        assert_eq!(groups(proc.path()), Ok(left), "with its {name} refused");
    }
}

// A stat that is there and won't read is of a process that may run
// still: descriptors run out part way through a scan. Left out of the
// list, it read as gone, so its writes left the whole and whoever
// remembered it forgot it.
#[test]
fn a_stat_that_is_there_and_wont_read_fails_the_sample_and_one_gone_doesnt() {
    let proc = tempfile::tempdir().unwrap();
    process(proc.path(), 10, 1, "dd", GIB);
    // A folder where the file belongs reads as neither text nor gone.
    std::fs::create_dir_all(proc.path().join("11/stat")).unwrap();
    let unread = sample(proc.path()).map_err(|error| error.to_string());
    let at = proc.path().join("11/stat");
    assert!(
        matches!(&unread, Err(why) if why.starts_with(&format!("{}: ", at.display()))),
        "a stat there and unread didn't fail the sample by its name: {unread:?}"
    );
    // Gone since it was listed: its folder is there and its stat isn't.
    std::fs::remove_dir(&at).unwrap();
    let pids: Vec<u32> = seen(proc.path()).iter().map(|one| one.pid).collect();
    assert_eq!(
        pids,
        [10],
        "a process gone since it was listed isn't one unread"
    );
}

#[test]
fn a_step_whose_sample_wouldnt_read_leaves_who_was_seen_and_is_said_once() {
    let proc = tempfile::tempdir().unwrap();
    let proc = proc.path();
    let mut writers = Writers::default();
    process(proc, 10, 1, "dd", 0);
    writers.observe(seen(proc), 1_000.0);
    process(proc, 10, 1, "dd", GIB);
    writers.observe(seen(proc), 1_030.0);
    let said: Vec<bool> = (0..3).map(|_| writers.went_unread()).collect();
    assert_eq!(
        said,
        [true, false, false],
        "said at the first step unread alone"
    );
    let still = writers.dominant(60.0, 1_060.0).map(|top| top.pid);
    assert_eq!(
        still,
        Some(10),
        "a writer unread for a step is no writer gone"
    );
    writers.observe(seen(proc), 1_090.0);
    assert!(
        writers.went_unread(),
        "once a sample read, the next unread is said anew"
    );
}

#[test]
fn no_one_writer_of_an_even_split_is_dominant() {
    let proc = tempfile::tempdir().unwrap();
    let proc = proc.path();
    let mut writers = Writers::default();
    process(proc, 10, 1, "one", 0);
    process(proc, 11, 1, "other", 0);
    writers.observe(seen(proc), 1_000.0);
    process(proc, 10, 1, "one", GIB);
    process(proc, 11, 1, "other", GIB);
    writers.observe(seen(proc), 1_030.0);
    assert_eq!(writers.dominant(60.0, 1_030.0), None);
}

#[test]
fn writes_before_the_window_count_for_nothing() {
    let proc = tempfile::tempdir().unwrap();
    let proc = proc.path();
    let mut writers = Writers::default();
    process(proc, 10, 1, "dd", 0);
    writers.observe(seen(proc), 1_000.0);
    process(proc, 10, 1, "dd", 5 * GIB);
    writers.observe(seen(proc), 1_010.0);
    // Then nothing more for long past the window.
    writers.observe(seen(proc), 1_200.0);
    assert_eq!(writers.dominant(60.0, 1_200.0), None);
}

#[test]
fn a_writers_descendants_are_its_children_and_theirs() {
    let proc = tempfile::tempdir().unwrap();
    let proc = proc.path();
    process(proc, 10, 1, "make", 0);
    process(proc, 11, 10, "cc", 0);
    process(proc, 12, 11, "as", 0);
    process(proc, 13, 1, "elsewhere", 0);
    let mut found = descendants(&seen(proc), 10);
    found.sort_unstable();
    assert_eq!(found, [10, 11, 12]);
}

// A process names itself, and the scope it is frozen in is described
// by that name: one holding a line break and an escape wrote, in what
// `systemctl status` draws of the scope, a line that read as systemd's
// own.
#[test]
fn a_frozen_writer_s_scope_is_described_by_its_name_quoted() {
    assert_eq!(
        described("dd", 700, Path::new("/builds")),
        "\"dd\" (pid 700), frozen by disk-guard for filling /builds",
        "a frozen writer's scope was described otherwise"
    );
    assert_eq!(
        described("dd\nActive: \u{1b}[2J", 700, Path::new("/")),
        "\"dd\\nActive: \\u{1b}[2J\" (pid 700), frozen by disk-guard for filling /",
        "a frozen writer's name broke the line its scope is described in"
    );
    // systemd reads a `%` in a unit file as a specifier; a description
    // handed over D-Bus is the manager's to escape, and this pins what
    // the guard hands it: the name as it is.
    assert_eq!(
        described("%n%H", 700, Path::new("/")),
        "\"%n%H\" (pid 700), frozen by disk-guard for filling /",
        "a frozen writer's name holding a percent sign was described otherwise"
    );
}
