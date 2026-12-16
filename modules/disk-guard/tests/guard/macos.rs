//! How the guard reads macOS: a process through libproc, the one it knows
//! best being itself, and memory's room through the kernel's sysctls.

use disk_guard::config::Class;
use disk_guard::macos::processes;
use std::collections::BTreeMap;
use std::ffi::CString;
use std::fs;
use std::io::{self, Write};
use std::os::fd::AsRawFd;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::MetadataExt;
use std::path::Path;
use std::process::{Command, Stdio};
use std::ptr;

#[test]
fn this_mac_s_kernel_says_its_memory_s_room() {
    let read = disk_guard::macos::pressure(Path::new("/proc/pressure"));
    assert!(
        matches!(&read, Ok(read) if read.memory_room.is_some()),
        "the kernel refused its memory reading, or answered a value it never gives: {read:?}"
    );
}

// A harness's shell carries a runtime folder of its own, while launchd
// gives the account's guard the folder macOS keeps. The case runs again
// with that variable set, so it holds whatever its runner carries: run
// as it stood, it passed without the system's folder being asked for
// wherever the runner's TMPDIR was the account's own. An account macOS
// names no folder for, as one a build runs as may be, goes by the
// variable, as the guard does: taken as a failure, that answer left
// the guard unbuilt there.
#[test]
fn this_mac_s_command_looks_for_the_account_s_status_where_macos_keeps_it() {
    const RUNTIME: &str = "XDG_RUNTIME_DIR";
    let harness = Path::new("/harness/run");
    if std::env::var_os(RUNTIME).as_deref() != Some(harness.as_os_str()) {
        let case = "macos::this_mac_s_command_looks_for_the_account_s_status_where_macos_keeps_it";
        crate::said_in(case, RUNTIME, "/harness/run");
        return;
    }
    let named = disk_guard::macos::account_temp();
    let kept = named.clone().filter(|kept| kept.is_absolute());
    let status = disk_guard::cli::Env::from_environment().status;
    assert_eq!(
        status,
        kept.as_deref()
            .unwrap_or(harness)
            .join("disk-guard/status.json"),
        "with a harness's runtime folder in its environment, the command looks for the \
         account's status at {status:?}: not in the folder macOS keeps for the account's \
         temporary files, or not by the variable where macOS names none: {named:?}"
    );
}

#[test]
fn this_process_reads_as_itself() {
    let mut mapped = tempfile::NamedTempFile::new().unwrap();
    mapped.write_all(&[0; 4096]).unwrap();
    // SAFETY: a fresh read-only mapping of a file this test holds open,
    // unmapped below and never read through.
    let region = unsafe {
        libc::mmap(
            ptr::null_mut(),
            4096,
            libc::PROT_READ,
            libc::MAP_PRIVATE,
            mapped.as_file().as_raw_fd(),
            0,
        )
    };
    assert_ne!(region, libc::MAP_FAILED);
    let all = processes(Path::new("/proc")).unwrap();
    // SAFETY: region is the 4096 bytes mapped above.
    unsafe { libc::munmap(region, 4096) };
    let me = all
        .iter()
        .find(|p| p.pid == std::process::id())
        .expect("not among the processes");
    assert!(me.readable, "its own files, cwd or maps couldn't be read");
    // Resolved, as libproc gives it, since TMPDIR lies under a link.
    let held_at = fs::canonicalize(mapped.path()).unwrap();
    assert!(me.files.contains(&held_at), "{:?}", me.files);
    assert!(me.maps.contains(&held_at), "{:?}", me.maps);
    let program = fs::canonicalize(std::env::current_exe().unwrap()).unwrap();
    assert!(me.maps.contains(&program), "{:?}", me.maps);
    // What holds a build's folder on a Mac is its maker's name and when
    // it began, as libproc gives them: a folder that appears now is this
    // process's, and one an hour older than now was another's.
    let called = program.file_name().unwrap().to_string_lossy();
    let boot = disk_guard::macos::boot(Path::new("/proc/stat")).unwrap();
    let folder = |born: f64| disk_guard::snapshots::Snapshot {
        path: Path::new("/nix/var/nix/builds/nix-1-1").to_owned(),
        pid: me.pid,
        born,
    };
    let now = crate::survey::now();
    let orphaned =
        |born: f64| disk_guard::snapshots::orphaned(&folder(born), &all, &[called.as_ref()], boot);
    assert!(
        !orphaned(now),
        "a folder that appeared now isn't held by this process, named {called}: its \
         program read as {:?}, its first argument as {:?} and its start as {}",
        me.exe,
        me.cmdline.first(),
        me.start_ticks
    );
    assert!(
        orphaned(now - 3_600.0),
        "a folder an hour older than now is held by this process, begun since: its \
         start read as {}",
        me.start_ticks
    );
}

// macOS gives a process's environment only to root, which the store's
// pass runs as: on macOS 26 a user's `KERN_PROCARGS2` of its own child
// ends after the arguments. So a test, run as a user, proves the
// arguments, and the environment is proven on Linux alone.
#[test]
fn a_process_holds_the_store_paths_its_command_line_names() {
    let dir = tempfile::tempdir().unwrap();
    let store = dir.path().join("store");
    // A writer handed its payload by path, with no file of it open: a
    // shell waiting on its input, its arguments naming two store paths.
    // Spawning returns once it has started, so its arguments are
    // already its own.
    let mut writer = Command::new("/bin/sh")
        .args(["-c", "read -r _"])
        .arg(format!("--payload={}/fff-payload/boot", store.display()))
        .arg(store.join("ggg-image.raw"))
        .stdin(Stdio::piped())
        .spawn()
        .unwrap();
    let held = disk_guard::garbage::runtime_roots(Path::new("/proc"), &store);
    // Its input closing ends it.
    drop(writer.stdin.take());
    writer.wait().unwrap();
    let mut roots: Vec<String> = held.paths.into_iter().collect();
    roots.sort_unstable();
    let named = |name: &str| store.join(name).to_string_lossy().into_owned();
    assert_eq!(
        roots,
        [named("fff-payload"), named("ggg-image.raw")],
        "the writer's arguments weren't read as holding them"
    );
}

// Only a Mac's own filesystem says what a clone's copies share, so the
// walk's reading of it is held here, on clones and a second name made
// for the case. Each file is written through to the disk first: until
// then the filesystem says it takes nothing. The folder is named as the
// disk spells it, since TMPDIR lies under a link and a walk goes through
// none.
#[test]
fn this_mac_s_walk_counts_a_clone_and_a_second_name_once() {
    let dir = tempfile::tempdir().unwrap();
    let dir = fs::canonicalize(dir.path()).unwrap();
    let (first, second) = (dir.join("a"), dir.join("b"));
    // More names than one answer of the kernel's holds.
    fs::create_dir_all(first.join("inner")).unwrap();
    for number in 0..2_000 {
        fs::File::create(first.join(format!("inner/{number}"))).unwrap();
    }
    fs::create_dir(&second).unwrap();
    let mut file = fs::File::create(first.join("file")).unwrap();
    file.write_all(&vec![7; 1 << 20]).unwrap();
    file.sync_all().unwrap();
    let named = |path: &Path| CString::new(path.as_os_str().as_bytes()).unwrap();
    for copy in ["copy", "written"] {
        let (from, to) = (named(&first.join("file")), named(&second.join(copy)));
        // SAFETY: both paths are nul-ended strings that outlive the call.
        let cloned = unsafe { libc::clonefile(from.as_ptr(), to.as_ptr(), 0) };
        let refused = io::Error::last_os_error();
        assert_eq!(cloned, 0, "this Mac's filesystem made no clone: {refused}");
    }
    // A copy written to is a clone of its own from then on.
    let mut written = fs::OpenOptions::new();
    let mut written = written.write(true).open(second.join("written")).unwrap();
    written.write_all(&vec![9; 1 << 16]).unwrap();
    written.sync_all().unwrap();
    fs::hard_link(first.join("file"), second.join("name")).unwrap();
    let class = |root: &Path| Class {
        roots: vec![root.to_owned()],
        ..Class::default()
    };
    let classes = BTreeMap::from([
        ("a".to_owned(), class(&first)),
        ("b".to_owned(), class(&second)),
    ]);
    let asked = fs::File::open(&dir).unwrap().into();
    let state = tempfile::tempdir().unwrap();
    let counted = disk_guard::walked::disk(
        &asked,
        &dir,
        &classes,
        &[],
        state.path(),
        "this case",
        &|| false,
    );
    let counted = counted.unwrap().unwrap();
    let whole = fs::metadata(first.join("file")).unwrap().blocks() * 512;
    let held: Vec<_> = counted
        .classes
        .iter()
        .map(|class| (class.name.as_str(), class.own))
        .collect();
    let unlaid = counted
        .notes
        .iter()
        .filter(|note| note.contains("960.0 KiB"));
    assert!(whole >= 1 << 20, "the file takes {whole} bytes of the disk");
    assert_eq!(
        (
            held,
            unlaid.count(),
            counted.runs,
            counted.subvolumes,
            counted.read
        ),
        (vec![("a", whole), ("b", 1 << 16)], 1, 2_003, 2, 2),
        "a clone's bytes weren't laid once, to the class its first copy lies in; or \
         a copy written to wasn't laid what it holds alone, the rest said as laid \
         nowhere; or a file's second name was counted again; or a folder of more \
         names than one answer holds wasn't read whole: {:?}",
        counted.notes
    );
}

// A filesystem that tells no case apart names one folder by many
// spellings, and a root declared by another than the disk's own is
// the same folder: known by its number, it is counted once, in the
// class that declares it.
#[test]
fn this_mac_s_walk_counts_a_root_spelled_otherwise_once() {
    let dir = tempfile::tempdir().unwrap();
    let dir = fs::canonicalize(dir.path()).unwrap();
    let outer = dir.join("outer");
    fs::create_dir_all(outer.join("Inner")).unwrap();
    let spelled = outer.join("INNER");
    if fs::metadata(&spelled).is_err() {
        eprintln!("this filesystem tells case apart, so a folder has one spelling: not run");
        return;
    }
    let written = |path: &Path| {
        let mut file = fs::File::create(path).unwrap();
        file.write_all(&vec![7; 1 << 16]).unwrap();
        file.sync_all().unwrap();
        fs::metadata(path).unwrap().blocks() * 512
    };
    let (own, within) = (
        written(&outer.join("own")),
        written(&outer.join("Inner/file")),
    );
    let class = |root: &Path| Class {
        roots: vec![root.to_owned()],
        ..Class::default()
    };
    let classes = BTreeMap::from([
        ("inner".to_owned(), class(&spelled)),
        ("outer".to_owned(), class(&outer)),
    ]);
    let asked = fs::File::open(&dir).unwrap().into();
    let state = tempfile::tempdir().unwrap();
    let counted = disk_guard::walked::disk(
        &asked,
        &dir,
        &classes,
        &[],
        state.path(),
        "this case",
        &|| false,
    );
    let counted = counted.unwrap().unwrap();
    let held: Vec<_> = counted
        .classes
        .iter()
        .map(|class| (class.name.as_str(), class.own))
        .collect();
    assert!(
        own > 0 && within > 0,
        "the files take {own} and {within} bytes"
    );
    assert_eq!(
        held,
        [("inner", within), ("outer", own)],
        "a root declared by another spelling than the disk's own was counted in \
         the class around it too, or not in its own: {:?}",
        counted.notes
    );
}
