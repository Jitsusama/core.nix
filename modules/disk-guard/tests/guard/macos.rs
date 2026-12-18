//! How the guard reads macOS: a process through libproc, the one it knows
//! best being itself, and memory's room through the kernel's sysctls.

use disk_guard::accounting::Counted;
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

// The reading asks `pmset` through the runner that bounds it, in a
// process group of its own, with no input, and takes only an answer
// that exits clean: this Mac's own, asked so, says where power comes
// from. Refused, a guard that never read its power takes the machine
// as on the charger for good.
#[test]
fn this_mac_s_pmset_says_where_its_power_comes_from() {
    let power = disk_guard::macos::power(Path::new("/sys/class/power_supply"));
    assert!(
        power.is_ok(),
        "this Mac's pmset, asked as the guard asks it, didn't say where power comes from: {power:?}"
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

/// What a walk of this Mac's disk counts beneath `dir`, each of
/// `roots` the one root of the class it names.
fn walked(dir: &Path, roots: &[(&str, &Path)]) -> Counted {
    let class = |root: &Path| Class {
        roots: vec![root.to_owned()],
        ..Class::default()
    };
    let classes: BTreeMap<_, _> = (roots.iter())
        .map(|&(name, root)| (name.to_owned(), class(root)))
        .collect();
    let asked = fs::File::open(dir).unwrap().into();
    let state = tempfile::tempdir().unwrap();
    let said = "this case";
    let never: (&dyn Fn() -> bool, &dyn Fn() -> bool) = (&|| false, &|| false);
    let counted = disk_guard::walked::disk(&asked, dir, &classes, &[], state.path(), said, never);
    counted.unwrap().unwrap()
}

/// What each class of `counted` holds alone, by its name.
fn own(counted: &Counted) -> Vec<(&str, u64)> {
    let classes = counted.classes.iter();
    classes
        .map(|class| (class.name.as_str(), class.own))
        .collect()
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
    let counted = walked(&dir, &[("a", &first), ("b", &second)]);
    let whole = fs::metadata(first.join("file")).unwrap().blocks() * 512;
    let held = own(&counted);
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
    let (alone, within) = (
        written(&outer.join("own")),
        written(&outer.join("Inner/file")),
    );
    let counted = walked(&dir, &[("inner", &spelled), ("outer", &outer)]);
    let held = own(&counted);
    assert!(
        alone > 0 && within > 0,
        "the files take {alone} and {within} bytes"
    );
    assert_eq!(
        held,
        [("inner", within), ("outer", alone)],
        "a root declared by another spelling than the disk's own was counted in \
         the class around it too, or not in its own: {:?}",
        counted.notes
    );
}

/// A folder made for a case, named as the disk spells it, with a root
/// in it that holds one file and a link to that root beside it.
fn rooted() -> (tempfile::TempDir, std::path::PathBuf, std::path::PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let real = fs::canonicalize(dir.path()).unwrap();
    let (root, link) = (real.join("root"), real.join("link"));
    fs::create_dir(&root).unwrap();
    fs::write(root.join("file"), b"held").unwrap();
    std::os::unix::fs::symlink(&root, &link).unwrap();
    (dir, root, link)
}

/// One class, of everything under `roots`.
fn all_of(roots: &[&Path]) -> BTreeMap<String, Class> {
    let class = Class {
        roots: roots.iter().map(|root| root.to_path_buf()).collect(),
        ..Class::default()
    };
    BTreeMap::from([("all of it".to_owned(), class)])
}

// The one count the command and the night ask walks a Mac's disk, and
// takes no path whoever owns a folder on the way could aim elsewhere.
#[test]
fn this_mac_s_one_count_walks_a_disk_and_takes_no_path_through_a_link() {
    use disk_guard::counting::said::{Answer, answer};
    let (_dir, root, link) = rooted();
    let classes = all_of(&[&root]);
    let state = tempfile::tempdir().unwrap();
    let count = |path: &Path| {
        disk_guard::counting::of_any_kind(path, &classes, &[], state.path(), &|| false)
    };
    let counted = count(&root).unwrap().unwrap();
    let above = counted.walked_of.as_deref();
    assert_eq!(
        (
            above.is_some_and(|of| root.starts_with(of)),
            counted.subvolumes
        ),
        (true, 1),
        "the disk wasn't walked through the root it was asked of, or its count isn't \
         kept under a folder above that root: {:?}",
        counted.notes
    );
    let (through, gone) = (link.join("file"), root.join("never made"));
    // A pipe nobody writes: opened to read and waited on, it would
    // never answer.
    let pipe = link.with_file_name("pipe");
    let named = CString::new(pipe.as_os_str().as_bytes()).unwrap();
    // SAFETY: it reads a path that ends in a nought, and makes a pipe
    // there.
    assert_eq!(unsafe { libc::mkfifo(named.as_ptr(), 0o600) }, 0, "no pipe");
    let none = [&link, &through, &gone, &pipe, Path::new("/dev/null")];
    let answered = none.map(|path| answer(&count(path).unwrap_err()));
    assert_eq!(
        answered,
        [Some(Answer::NoRoot); 5],
        "a link, a path through one, one that isn't there, a pipe and a device"
    );
}

// A night places each root by one look that follows no link, so a link
// in a root's place names no disk.
#[test]
fn this_mac_places_a_root_through_no_link() {
    let (_dir, root, link) = rooted();
    let placed = |path: &Path| disk_guard::pool::placed(path);
    let here = disk_guard::pool::pool(&root).unwrap();
    let found = (
        placed(&root).ok(),
        placed(&link).ok(),
        placed(&root.join("never made")).is_err(),
    );
    assert_eq!(
        found,
        (Some(Some(here)), Some(None), true),
        "a root on its disk, a link on none, and one that isn't there refused"
    );
}

// A Mac's guard asks for no boot token, of its tick's word or of a
// kernel's file, so a park's marker is judged there by its time alone.
#[test]
fn this_mac_s_guard_asks_for_no_boot_token() {
    use disk_guard::parks::Token;
    assert_eq!(
        (Token::said("boot-a"), Token::of(Path::new("/proc"))),
        (Token::Unasked, Token::Unasked),
        "a Mac's guard was given a token to judge a marker by"
    );
}

// macOS says 1 of a thread in the background band and 0 of one that
// isn't, and says the same of a process whole. The night's count
// lowers its own thread, and the process is left as it was: lowered
// whole, the guard's passes would slow with the count.
#[test]
fn a_thread_of_this_mac_s_guard_lowers_itself_alone() {
    // SAFETY: each reads a band of the caller's own and nothing else.
    let band = || unsafe { libc::getpriority(libc::PRIO_DARWIN_THREAD, 0) };
    let whole = || unsafe { libc::getpriority(libc::PRIO_DARWIN_PROCESS, 0) };
    let process = whole();
    let lowers = std::thread::spawn(move || {
        let before = band();
        disk_guard::commands::idle_thread();
        (before, band())
    });
    assert_eq!(
        (lowers.join().unwrap(), whole() == process),
        ((0, 1), true),
        "the thread that asked wasn't lowered, or the process was with it"
    );
}

// A walk opens a root a folder at a time from the top, and an open of
// a mount whose server is gone waits as long as the mount does. The
// kernel's own list says which mounts are served from elsewhere, and
// asks nothing of them. Most Macs mount homes kept on a network under
// their data volume when one is first opened, which is such a mount;
// a Mac with none has nothing here to refuse.
#[test]
fn this_mac_s_walk_opens_no_root_under_a_mount_served_from_elsewhere() {
    let (_dir, root, _link) = rooted();
    let mounts = disk_guard::pool::mounts().unwrap();
    let own = |at: &str| {
        let found = mounts.iter().rev().find(|(on, _)| on == Path::new(at));
        found.map(|(_, own)| *own)
    };
    assert_eq!(
        (own("/"), own("/dev")),
        (Some(true), Some(true)),
        "the root's filesystem and the devices' weren't read as this Mac's own"
    );
    let said = "which is served from elsewhere, and the guard opens no such mount";
    let refused = |path: &Path| {
        let as_away = |error: io::Error| error.to_string().ends_with(said);
        let listed = disk_guard::pool::unserved(path).is_err_and(as_away);
        listed && disk_guard::pool::placed(path).is_err_and(as_away)
    };
    let away = mounts.iter().filter(|(_, own)| !own);
    let away: Vec<_> = away.map(|(on, _)| on.join("anyone")).collect();
    if away.is_empty() {
        eprintln!("no mount of this Mac's is served from elsewhere: not run");
    }
    assert_eq!(
        (away.iter().find(|path| !refused(path)), refused(&root)),
        (None, false),
        "a path under a mount served from elsewhere wasn't refused as that, or this \
         disk's was"
    );
    let mut roots = vec![root.as_path()];
    roots.extend(away.iter().map(std::path::PathBuf::as_path));
    let classes = all_of(&roots);
    let state = tempfile::tempdir().unwrap();
    let counted = disk_guard::counting::of_any_kind(&root, &classes, &[], state.path(), &|| false);
    let counted = counted.unwrap().unwrap();
    // What is served from elsewhere is no disk of this Mac's, so its
    // root is left out without a word, as another disk's is.
    assert_eq!(
        (counted.subvolumes, counted.read),
        (1, 1),
        "a root under such a mount was counted among this disk's: {:?}",
        counted.notes
    );
}

unsafe extern "C" {
    /// macOS's own call, which the `libc` crate doesn't declare: reads
    /// one policy of the kernel's for a process or a thread.
    fn getiopolicy_np(kind: libc::c_int, scope: libc::c_int) -> libc::c_int;
}

// macOS says 1 of a thread it fetches nothing kept elsewhere for. A
// count asks that of its own thread before it opens a root, and of no
// other thread.
#[test]
fn a_count_on_this_mac_has_its_own_thread_fetch_nothing() {
    // SAFETY: it takes two numbers and reads the calling thread's own
    // policy of fetching, in its scope of one thread.
    let fetches_nothing = || unsafe { getiopolicy_np(3, 1) } == 1;
    let (_dir, root, _link) = rooted();
    let counts = std::thread::spawn(move || {
        let before = fetches_nothing();
        let state = tempfile::tempdir().unwrap();
        let classes = all_of(&[&root]);
        let counted =
            disk_guard::counting::of_any_kind(&root, &classes, &[], state.path(), &|| false);
        (before, counted.is_ok(), fetches_nothing())
    });
    // A root is placed with nothing fetched, and its thread left as it
    // was.
    let placed = disk_guard::pool::placed(Path::new("/")).is_ok();
    assert_eq!(
        (counts.join().unwrap(), placed, fetches_nothing()),
        ((false, true, true), true, false),
        "the thread fetched nothing before it counted, the count failed, it still \
         fetches after; or a root wasn't placed, or its thread fetches nothing since"
    );
}
