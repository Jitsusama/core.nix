use disk_guard::activity::Process;
use disk_guard::vouch::{Answer, answer, merge, reached_by};
use std::ffi::OsString;
use std::path::{Path, PathBuf};

const ASKER: u32 = 1000;

// An asker from before reads a path that isn't UTF-8 as one naming
// nothing, so an answer holding one anywhere is kept from it: one open
// file so named is the likeliest, with the folder sat in named plainly.
#[test]
fn an_answer_is_plain_only_while_every_path_it_holds_is_utf8() {
    let told = |process: Process| Answer {
        vouched: vec![],
        touching: vec![process],
    };
    assert!(told(root_process()).plain(), "an answer of UTF-8 paths");
    let odd = crate::odd(b"/home/u/src/caf\xe9");
    for place in ["exe", "cwd", "open file", "mapped file"] {
        let mut process = root_process();
        match place {
            "exe" => process.exe = Some(odd.clone()),
            "cwd" => process.cwd = Some(odd.clone()),
            "open file" => process.files.push(odd.clone()),
            _ => process.maps.push(odd.clone()),
        }
        assert!(!told(process).plain(), "an odd {place} passed as plain");
    }
}

fn mine(path: &Path) -> bool {
    !path.starts_with("/home/u/src/shared")
}

fn root_process() -> Process {
    Process {
        pid: 300,
        uid: 0,
        start_ticks: 77,
        start_unread: false,
        name: "rustc".into(),
        exe: Some(PathBuf::from("/nix/store/abc-rustc/bin/rustc")),
        cwd: Some(PathBuf::from("/home/u/src/app")),
        cmdline: vec![
            OsString::from("rustc"),
            OsString::from("--crate-name"),
            OsString::from("app"),
            OsString::from("--secret=hunter2"),
        ],
        env: vec![
            (
                OsString::from("CARGO_TARGET_DIR"),
                OsString::from("/home/u/src/app/target"),
            ),
            (
                OsString::from("CARGO_BUILD_BUILD_DIR"),
                OsString::from("/var/build"),
            ),
            (
                OsString::from("CARGO_HOME"),
                OsString::from("/home/u/src/cargo-home"),
            ),
        ],
        files: vec![
            PathBuf::from("/home/u/src/app/target/debug/.cargo-lock"),
            PathBuf::from("/root/.bash_history"),
            PathBuf::from("/home/u/src/shared/notes"),
        ],
        maps: vec![
            PathBuf::from("/nix/store/abc-glibc/lib/libc.so.6"),
            PathBuf::from("/home/u/src/app/target/debug/deps/libserde.so"),
        ],
        readable: true,
        write_bytes: Some(9),
        cgroup: Some("0::/system.slice/x.service".into()),
    }
}

fn elsewhere() -> Process {
    Process {
        pid: 301,
        uid: 0,
        start_ticks: 78,
        name: "sshd".into(),
        exe: Some(PathBuf::from("/nix/store/abc-openssh/bin/sshd")),
        cwd: Some(PathBuf::from("/")),
        cmdline: vec![OsString::from("sshd: listener")],
        files: vec![PathBuf::from("/var/log/auth.log")],
        readable: true,
        ..Default::default()
    }
}

fn asked() -> Answer {
    answer(
        &[root_process(), elsewhere()],
        &[PathBuf::from("/home/u/src")],
        mine,
    )
}

#[test]
fn a_process_touching_the_askers_roots_is_told_of_only_there() {
    let told = asked();
    assert_eq!(told.touching.len(), 1);
    let seen = &told.touching[0];
    assert_eq!((seen.pid, seen.start_ticks, seen.uid), (300, 77, 0));
    assert_eq!(seen.cwd.as_deref(), Some(Path::new("/home/u/src/app")));
    assert_eq!(
        seen.files,
        [PathBuf::from("/home/u/src/app/target/debug/.cargo-lock")]
    );
    assert_eq!(
        seen.maps,
        [PathBuf::from(
            "/home/u/src/app/target/debug/deps/libserde.so"
        )]
    );
    assert_eq!(
        seen.env,
        [
            (
                OsString::from("CARGO_TARGET_DIR"),
                OsString::from("/home/u/src/app/target")
            ),
            (
                OsString::from("CARGO_HOME"),
                OsString::from("/home/u/src/cargo-home")
            )
        ]
    );
    assert_eq!(
        seen.exe.as_deref(),
        Some(Path::new("rustc")),
        "its name, from elsewhere"
    );
    assert_eq!(
        seen.cmdline,
        [OsString::from("rustc")],
        "only the name it was called by"
    );
    assert!(seen.readable, "told of, yet not read");
    assert_eq!((seen.write_bytes, seen.cgroup.as_deref()), (None, None));
}

#[test]
fn a_process_touching_nothing_of_the_askers_is_vouched_for_and_no_more() {
    let told = asked();
    let vouched = &told.vouched;
    assert!(vouched.contains(&(301, 78)), "{vouched:?}");
    assert!(vouched.contains(&(300, 77)), "{vouched:?}");
    let told_of: Vec<u32> = told.touching.iter().map(|seen| seen.pid).collect();
    assert!(!told_of.contains(&301), "sshd was told of: {told_of:?}");
}

#[test]
fn the_proc_macro_server_keeps_the_word_that_says_so() {
    let mut server = root_process();
    server.name = "rust-analyzer".into();
    server.cmdline = vec![
        OsString::from("rust-analyzer"),
        OsString::from("proc-macro"),
    ];
    let told = answer(&[server], &[PathBuf::from("/home/u/src")], mine);
    assert_eq!(
        told.touching[0].cmdline,
        [
            OsString::from("rust-analyzer"),
            OsString::from("proc-macro")
        ]
    );
}

#[test]
fn a_process_the_system_could_not_read_is_not_vouched_for() {
    let mut hidden = elsewhere();
    hidden.readable = false;
    let told = answer(&[hidden], &[PathBuf::from("/home/u/src")], mine);
    assert_eq!(told.vouched, Vec::<(u32, u64)>::new());
}

fn unreadable(pid: u32, start_ticks: u64) -> Process {
    Process {
        pid,
        uid: 0,
        start_ticks,
        name: "?".into(),
        readable: false,
        ..Default::default()
    }
}

#[test]
fn what_the_system_vouches_for_replaces_what_the_asker_could_not_read() {
    let mut mine = Process {
        pid: 500,
        uid: ASKER,
        readable: true,
        ..Default::default()
    };
    mine.cwd = Some(PathBuf::from("/home/u"));
    let local = vec![
        mine.clone(),
        unreadable(300, 77),
        unreadable(301, 78),
        unreadable(302, 79),
    ];
    let merged = merge(local, &asked());
    assert_eq!(merged[0], mine, "what the asker read itself stands");
    assert_eq!(
        merged[1].files,
        [PathBuf::from("/home/u/src/app/target/debug/.cargo-lock")]
    );
    assert!(merged[1].readable, "told of, yet still unread");
    assert!(merged[2].readable, "vouched for, touching nothing");
    let bare = &merged[2];
    assert!(
        bare.files.is_empty() && bare.cwd.is_none(),
        "vouched for, but gained files or a folder: {bare:?}"
    );
    assert!(!merged[3].readable, "never asked about, still unknown");
}

#[test]
fn a_reused_pid_is_not_what_the_system_vouched_for() {
    let merged = merge(vec![unreadable(300, 999)], &asked());
    assert!(!merged[0].readable, "vouched for a pid since reused");
}

// The asker has no start to hold such a process to, so no answer was
// ever about it, and it kept every candidate for as long as it lived.
#[test]
fn a_process_whose_start_the_asker_never_read_is_vouched_for_by_its_pid() {
    let unread = |pid: u32| Process {
        start_unread: true,
        ..unreadable(pid, 0)
    };
    let merged = merge(vec![unread(300), unread(301), unread(302)], &asked());
    let starts: Vec<(bool, bool, u64)> = merged
        .iter()
        .map(|process| (process.readable, process.start_unread, process.start_ticks))
        .collect();
    let vouched = [(true, false, 77), (true, false, 78), (false, true, 0)];
    assert_eq!(starts, vouched, "told of, vouched for, never asked about");
    assert!(
        !merged[0].files.is_empty(),
        "told of, with no file it holds"
    );
}

#[test]
fn a_path_is_the_askers_to_hear_of_beneath_anything_it_owns() {
    let me = unsafe { libc::geteuid() };
    if me == 0 {
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("target/debug/.cargo-lock");
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(&file, "").unwrap();
    assert!(
        reached_by(&file, me),
        "a file beneath its own directory wasn't its"
    );
    let gone = dir.path().join("gone (deleted)");
    assert!(
        reached_by(&gone, me),
        "gone, it wasn't judged by what it lay in"
    );
    assert!(
        !reached_by(&file, me + 1),
        "nothing on the way is another's"
    );
    let hostname = Path::new("/etc/hostname");
    assert!(!reached_by(hostname, me), "root's file was taken as its");
    assert!(
        !reached_by(Path::new("src/vouch.rs"), me),
        "a relative path means nothing to the system daemon"
    );
}
