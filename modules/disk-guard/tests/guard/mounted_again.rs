//! A build folder whose mark went with nothing said: made anew, or its
//! filesystem unmounted and mounted again, as an image of builds is let
//! go by night. The cases that mount run again in namespaces of their
//! own, where this account may; a bind stands in for the image, which
//! takes a new mount as an image does, though its filesystem stays.

use crate::daemon::{CALM, Home, tick, wall};
use crate::discover::file;
use crate::opens::watch;
use crate::replaced::build;
use disk_guard::clock::Tick;
use disk_guard::opens::{handle, mounted_again};
use disk_guard::replaced::Uses;
use std::ffi::{CStr, CString};
use std::fs;
use std::io;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Arc;

/// Set where a case runs again in namespaces of its own.
const WITHIN: &str = "DISK_GUARD_TEST_MOUNTS";

/// How a line ends that says a case proved nothing.
const PROVED_NOTHING: &str = "so a case that mounts proved nothing here";

/// Says `why` a case proved nothing here, on the error stream, where a
/// build's log keeps it, and answers the line.
fn proved_nothing(why: &str) -> String {
    let line = format!("disk-guard's tests: {why}, {PROVED_NOTHING}");
    disk_guard::tell(&mut io::stderr(), format_args!("{line}"));
    line
}

/// The id this kernel gives the mount `path` reaches and no other, none
/// where it gives none, asked of it apart from the guard's own asking,
/// so a guard that stopped asking for one isn't excused as a kernel
/// that has none.
pub(crate) fn own_id_of(path: &CStr) -> Option<u64> {
    // SAFETY: statx is plain data, and all zeroes is a value of it.
    let mut stat: libc::statx = unsafe { std::mem::zeroed() };
    // SAFETY: the path is a NUL-ended string, and statx fills the struct
    // it's given.
    let read = unsafe {
        libc::statx(
            libc::AT_FDCWD,
            path.as_ptr(),
            0,
            libc::STATX_MNT_ID_UNIQUE,
            &raw mut stat,
        )
    };
    (read == 0 && stat.stx_mask & libc::STATX_MNT_ID_UNIQUE != 0).then_some(stat.stx_mnt_id)
}

/// Whether this kernel gives a mount an id it gives no other.
fn gives_each_mount_its_own_id() -> bool {
    own_id_of(c"/").is_some()
}

/// Ends a case whose folder, mounted again, is named as it was: said
/// as proving nothing on a kernel that gives a mount no id of its own,
/// and failed on one that does.
fn named_as_it_was() {
    assert!(
        !gives_each_mount_its_own_id(),
        "a folder mounted again is named as it was, on a kernel that gives each mount its own id"
    );
    proved_nothing("this kernel gives a mount no id of its own");
}

/// Writes `text` to the file at `path`, by system calls alone, as a
/// forked child may.
fn put(path: &CStr, text: &[u8]) -> io::Result<()> {
    // SAFETY: path is a NUL-ended string, and open returns a new fd.
    let fd = unsafe { libc::open(path.as_ptr(), libc::O_WRONLY) };
    if fd < 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: text is that many bytes, and fd is this call's own.
    let wrote = unsafe { libc::write(fd, text.as_ptr().cast(), text.len()) };
    let failed = (wrote < 0).then(io::Error::last_os_error);
    // SAFETY: fd is this call's own descriptor.
    unsafe { libc::close(fd) };
    failed.map_or(Ok(()), Err)
}

/// Nothing in the run of this file's case `name` where it may mount: in a mount
/// namespace of its own, in a user namespace where the account is root.
/// Any other run starts that one, alone, since a process enters those
/// with one thread, fails as it failed, and answers what it said on its
/// error stream, said here too. A kernel that gives this account no
/// such namespaces, as a build's sandbox may not, is said and the case
/// proves nothing there, rather than failing a build for what the
/// machine building it lacks; any other failure fails it.
fn elsewhere(name: &str) -> Option<String> {
    if std::env::var_os(WITHIN).is_some() {
        return None;
    }
    // Root there is the account here, and its group the account's.
    let as_root = |id: u32| format!("0 {id} 1");
    // SAFETY: getuid and getgid only read the caller's ids.
    let (account, group) = unsafe { (as_root(libc::getuid()), as_root(libc::getgid())) };
    let case = format!("mounted_again::{name}");
    let mut again = Command::new(std::env::current_exe().unwrap());
    again
        .args(["--exact", "--test-threads=1", case.as_str()])
        .env(WITHIN, "1")
        .stdin(Stdio::null());
    // SAFETY: between fork and exec, only system calls that are safe in
    // a forked child, touching nothing of the parent's.
    unsafe {
        again.pre_exec(move || {
            if libc::unshare(libc::CLONE_NEWUSER | libc::CLONE_NEWNS) != 0 {
                return Err(io::Error::last_os_error());
            }
            put(c"/proc/self/setgroups", b"deny")?;
            put(c"/proc/self/uid_map", account.as_bytes())?;
            put(c"/proc/self/gid_map", group.as_bytes())
        });
    }
    match again.output() {
        Ok(ran) => {
            let said = String::from_utf8_lossy(&ran.stderr).into_owned();
            disk_guard::tell(&mut io::stderr(), format_args!("{}", said.trim_end()));
            let told = String::from_utf8_lossy(&ran.stdout);
            assert!(ran.status.success(), "{told}");
            assert!(
                told.contains("1 passed"),
                "the case didn't run there: {told}"
            );
            Some(said)
        }
        // What a kernel answers that gives this account none: not
        // allowed, none left of the count it may make, or none at all.
        Err(error)
            if matches!(
                error.raw_os_error(),
                Some(libc::EPERM | libc::EACCES | libc::ENOSPC | libc::EINVAL | libc::ENOSYS)
            ) =>
        {
            Some(proved_nothing(&format!(
                "this account is given no namespaces of its own ({error})"
            )))
        }
        Err(error) => panic!("running the case in namespaces of its own: {error}"),
    }
}

/// A folder bound at another, as an image is mounted at its folder, and
/// let go as this is dropped, so what holds both can be removed.
struct Bound {
    from: PathBuf,
    at: PathBuf,
}

impl Bound {
    /// Binds `from` at `at`, or nothing, said, where the kernel refuses
    /// this account the mount, as under a fence that allows none.
    fn new(from: &Path, at: &Path) -> Option<Bound> {
        let bound = Bound {
            from: from.to_owned(),
            at: at.to_owned(),
        };
        match bound.mount() {
            Ok(()) => Some(bound),
            Err(error) if matches!(error.raw_os_error(), Some(libc::EPERM | libc::EACCES)) => {
                std::mem::forget(bound);
                proved_nothing(&format!("this account may not mount ({error})"));
                None
            }
            Err(error) => panic!("binding {}: {error}", from.display()),
        }
    }

    fn mount(&self) -> io::Result<()> {
        let text = |path: &Path| CString::new(path.as_os_str().as_bytes()).unwrap();
        let (from, at) = (text(&self.from), text(&self.at));
        // SAFETY: each path is a NUL-ended string the call only reads.
        let done = unsafe {
            libc::mount(
                from.as_ptr(),
                at.as_ptr(),
                std::ptr::null(),
                libc::MS_BIND,
                std::ptr::null(),
            )
        };
        if done == 0 {
            Ok(())
        } else {
            Err(io::Error::last_os_error())
        }
    }

    fn unmount(&self) -> io::Result<()> {
        let at = CString::new(self.at.as_os_str().as_bytes()).unwrap();
        // SAFETY: the path is a NUL-ended string the call only reads.
        if unsafe { libc::umount(at.as_ptr()) } == 0 {
            Ok(())
        } else {
            Err(io::Error::last_os_error())
        }
    }

    /// Lets the folder go and binds it again, as a night's let-go and
    /// the next build do with an image.
    fn again(&self) {
        self.unmount().unwrap();
        self.mount().unwrap();
    }
}

impl Drop for Bound {
    fn drop(&mut self) {
        // One a failed case left unmounted has nothing to let go.
        let _ = self.unmount();
    }
}

#[test]
fn a_build_in_a_folder_made_anew_since_its_mark_is_unwatched_until_marked_again() {
    let root = tempfile::tempdir().unwrap();
    let deps = root.path().join("deps");
    fs::create_dir(&deps).unwrap();
    let mut uses = Uses::default();
    uses.watching(&deps, 100.0);
    let build = build(&deps, 50.0);
    assert_eq!(
        uses.last_used(&build),
        Some(100.0),
        "a guard with no mark there, as `plan` has none, reads what was watched"
    );
    uses.marked(&deps, 100.0, handle(&deps).unwrap());
    assert_eq!(
        uses.last_used(&build),
        Some(100.0),
        "marked and still there"
    );
    fs::remove_dir(&deps).unwrap();
    assert_eq!(uses.last_used(&build), None, "its folder gone");
    fs::create_dir(&deps).unwrap();
    assert_eq!(
        uses.last_used(&build),
        None,
        "a folder made anew passed as watched through the old one's mark"
    );
    let now = handle(&deps).unwrap();
    assert_eq!(
        uses.mounted_again(&[(deps.clone(), 200.0, now.clone())]),
        None,
        "a folder made anew was said as mounted again"
    );
    uses.marked(&deps, 200.0, now);
    assert_eq!(uses.last_used(&build), Some(100.0), "marked again");
}

// Folded in as a date, what is no number loses to every other, or
// is no floor at all: the build was dated by its write and by opens
// heard before anything watched, where the guard started next reads
// the folder as forgotten.
#[test]
fn a_build_in_a_folder_watched_since_no_number_is_unwatched() {
    let deps = Path::new("/t/target/debug/deps");
    for never in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let mut uses = Uses::default();
        uses.watched.insert(deps.to_owned(), never);
        uses.opened(&deps.join("libalpha-1111111111111111.rlib"), 70.0);
        assert_eq!(
            uses.last_used(&build(deps, 50.0)),
            None,
            "a build in a folder watched since {never} was dated all the same"
        );
    }
}

#[test]
fn a_folder_mounted_again_is_forgotten_and_unwatched_until_it_is_marked_again() {
    let case = "a_folder_mounted_again_is_forgotten_and_unwatched_until_it_is_marked_again";
    if elsewhere(case).is_some() {
        return;
    }
    let root = tempfile::tempdir().unwrap();
    let (image, at) = (root.path().join("image"), root.path().join("at"));
    file(&image.join("deps/libalpha-1111111111111111.rlib"), "built");
    fs::create_dir(&at).unwrap();
    let Some(bound) = Bound::new(&image, &at) else {
        return;
    };
    let deps = at.join("deps");
    let watch = watch();
    let marked = watch.watch(&deps).unwrap();
    let mut uses = Uses::default();
    uses.watching(&deps, 100.0);
    uses.marked(&deps, 100.0, marked.clone());
    let build = build(&deps, 50.0);
    let heard = |uses: &Uses| uses.heard_since(std::slice::from_ref(&deps));
    assert_eq!(
        (heard(&uses), uses.last_used(&build)),
        (Some(100.0), Some(100.0)),
        "heard and watched from its mark"
    );

    bound.again();
    let now = handle(&deps).unwrap();
    if now == marked {
        // Before Linux 6.8 a mount takes the id the one let go had.
        return named_as_it_was();
    }
    assert!(
        mounted_again(&marked, &now),
        "a folder mounted again isn't named as it was but for its mount"
    );
    // Until the hour's walk comes, a survey reads what the guard holds.
    assert_eq!(
        (heard(&uses), uses.last_used(&build)),
        (None, None),
        "a folder mounted again passed as heard, or watched, by a mark an unmount drops"
    );
    // The walk's tidy finds it gone, and its mark lands anew.
    assert_eq!(
        watch.tidy(),
        std::slice::from_ref(&deps),
        "a folder mounted again wasn't forgotten"
    );
    assert!(!watch.holds(&marked), "its old mark was still held");
    assert_eq!(watch.watch(&deps).unwrap(), now, "marked as it is now");
    assert!(watch.holds(&now), "its new mark wasn't held");
    assert!(watch.tidy().is_empty(), "forgotten twice");
    let said = uses
        .mounted_again(&[(deps.clone(), 200.0, now.clone())])
        .expect("a folder mounted again is said");
    let named = disk_guard::quoted(&deps);
    assert!(
        said.contains("1 build folders were mounted again") && said.contains(&named),
        "{said}"
    );

    // Mounted again and marked before any tidy, as a walk marks first.
    bound.again();
    let third = watch.watch(&deps).unwrap();
    assert!(mounted_again(&now, &third), "mounted a third time");
    assert_eq!(
        watch.tidy(),
        std::slice::from_ref(&deps),
        "a folder marked again through another mount passed as heard throughout"
    );
    assert!(
        watch.holds(&third) && !watch.holds(&now),
        "held by another mark than its last"
    );
}

#[test]
fn a_guard_takes_no_build_from_a_folder_mounted_again_until_it_has_watched_it_anew() {
    let case = "a_guard_takes_no_build_from_a_folder_mounted_again_until_it_has_watched_it_anew";
    if let Some(said) = elsewhere(case) {
        assert!(
            said.contains(PROVED_NOTHING) || said.contains("2 build folders were mounted again"),
            "a guard said nothing of the folders mounted again: {said}"
        );
        return;
    }
    let home = Home::new();
    let (config, deps) = home.replaced_build("100%");
    let src = home.root.join("src");
    let Some(bound) = Bound::new(&src, &src) else {
        return;
    };
    let before = handle(&deps).unwrap();
    // Watched by an earlier guard for half an hour short of the day and
    // an hour a filling disk keeps a replaced build.
    let began = wall();
    let watched_since = began - (24.5 * 3600.0);
    let mut uses = Uses::default();
    uses.watching(&deps, watched_since);
    // Enough opens kept that a change beside them is a line's worth:
    // each of a build of its own crate that is there, since a guard
    // forgets an open of what is gone as it starts.
    for file in 0..200 {
        let kept = deps.join(format!("libkept{file}-1111111111111111.rlib"));
        fs::write(&kept, "x").unwrap();
        uses.opened(&kept, watched_since);
    }
    let whole = home.root.join("state/uses.json");
    disk_guard::state::save(&whole, &uses).unwrap();
    let mut guard = home.guard(config);
    guard.listen(Arc::new(watch()));
    let older = deps.join("libapp-1111111111111111.rlib");
    let mut step = |after: f64| {
        let tick = Tick {
            wall: began + after,
            monotonic: tick().monotonic + after,
            ..tick()
        };
        guard.step(&tick, &CALM).unwrap();
        // The whole alone, as a guard that reads no line does: one
        // from before the lines were kept, or one whose lines won't
        // read.
        let kept: Uses = disk_guard::state::load(&whole).unwrap().unwrap();
        // Half of what was seeded, and ten times what the size
        // needs: a guard that rightly forgets a few of them fails
        // for what it took, not here for a whole too small.
        assert!(
            kept.opened.len() >= 100,
            "the whole keeps {} opens, so a change beside them is written whole for \
             its size alone and this case tells no line from a whole",
            kept.opened.len()
        );
        kept.watched.get(&deps).copied()
    };
    assert_eq!(step(0.0), Some(watched_since), "watched as it was kept");
    // Where the changes' file can't be begun every save is whole, and
    // this case would tell no line from a whole that way either.
    let lines = fs::read_to_string(home.root.join("state/uses.changed.jsonl"));
    assert!(
        lines
            .as_ref()
            .is_ok_and(|lines| lines.starts_with("{\"of\":1}\n")),
        "the guard's first save began no file of changes that names its whole: {lines:?}"
    );
    assert!(older.exists(), "taken before its day and an hour");

    bound.again();
    if handle(&deps).unwrap() == before {
        return named_as_it_was();
    }
    // Fifty minutes on its day and an hour are up, and the hour's walk
    // hasn't come: what was opened in it since the unmount went unheard.
    step(3000.0);
    assert!(
        older.exists(),
        "a build was taken as unopened from a folder whose mark an unmount dropped"
    );
    let again = step(3700.0).expect("the folder mounted again, watched again");
    assert!(
        again > began,
        "a folder mounted again counted as watched throughout: {again}"
    );
    assert!(older.exists(), "taken as the walk marked its folder again");
}
