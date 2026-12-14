use crate::procs::text;
use disk_guard::writers::{Writers, descendants, described, sample};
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
    writers.observe(sample(proc), 1_000.0);
    process(proc, 10, 1, "dd", 3 * GIB);
    process(proc, 11, 1, "cargo", GIB / 2);
    std::fs::remove_dir_all(proc.join("12")).unwrap();
    writers.observe(sample(proc), 1_030.0);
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

// A process names itself in up to fifteen bytes of its own choosing,
// and `stat` says them as they are. Read as text, a name that is none
// failed the read, and the process went unseen: never the top writer,
// never named in a notice and never frozen.
#[test]
fn a_writer_whose_name_isnt_text_is_sampled_all_the_same() {
    let proc = tempfile::tempdir().unwrap();
    process(proc.path(), 10, 1, "dd", 3 * GIB);
    let stat = proc.path().join("10/stat");
    let text = std::fs::read(&stat).unwrap();
    let at = text.iter().position(|byte| *byte == b'(').unwrap();
    let mut raw = text[..=at].to_vec();
    raw.extend_from_slice(b"d\xffd");
    raw.extend_from_slice(&text[at + 3..]);
    std::fs::write(&stat, raw).unwrap();
    let read = sample(proc.path());
    let seen = read
        .iter()
        .map(|one| (one.pid, one.name.as_str(), one.written));
    assert_eq!(
        seen.collect::<Vec<_>>(),
        [(10, "d\u{fffd}d", 3 * GIB)],
        "a process whose name isn't text went unsampled, or its name's bytes that are \
         no text weren't said as the mark that stands for one"
    );
}

#[test]
fn no_one_writer_of_an_even_split_is_dominant() {
    let proc = tempfile::tempdir().unwrap();
    let proc = proc.path();
    let mut writers = Writers::default();
    process(proc, 10, 1, "one", 0);
    process(proc, 11, 1, "other", 0);
    writers.observe(sample(proc), 1_000.0);
    process(proc, 10, 1, "one", GIB);
    process(proc, 11, 1, "other", GIB);
    writers.observe(sample(proc), 1_030.0);
    assert_eq!(writers.dominant(60.0, 1_030.0), None);
}

#[test]
fn writes_before_the_window_count_for_nothing() {
    let proc = tempfile::tempdir().unwrap();
    let proc = proc.path();
    let mut writers = Writers::default();
    process(proc, 10, 1, "dd", 0);
    writers.observe(sample(proc), 1_000.0);
    process(proc, 10, 1, "dd", 5 * GIB);
    writers.observe(sample(proc), 1_010.0);
    // Then nothing more for long past the window.
    writers.observe(sample(proc), 1_200.0);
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
    let mut found = descendants(&sample(proc), 10);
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
