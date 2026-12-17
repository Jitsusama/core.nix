use disk_guard::pool::{Named, apfs_container, mounts_of, pool, served};
use std::fs;
use std::os::fd::AsRawFd;
use std::os::unix::fs::MetadataExt;
use std::path::Path;

const BTRFS_SUPER_MAGIC: u64 = 0x9123_683e;
/// `BTRFS_IOC_SUBVOL_CREATE`, `_IOW(0x94, 14, struct btrfs_ioctl_vol_args)`,
/// which is 4096 bytes: a descriptor, then the name.
const BTRFS_IOC_SUBVOL_CREATE: libc::c_ulong = 0x5000_940e;

/// Whether `path` is on Btrfs, where subvolumes can be made.
pub(crate) fn on_btrfs(path: &Path) -> bool {
    // Signed on Linux and unsigned on a Mac, the type is widened to compare.
    i128::from(rustix::fs::statfs(path).unwrap().f_type) == i128::from(BTRFS_SUPER_MAGIC)
}

/// Fails, saying how to run it, unless `path` is on Btrfs, so a case run
/// with TMPDIR elsewhere doesn't read as the guard's failure. Every case
/// that needs it reads Linux's own handles.
#[cfg(target_os = "linux")]
pub(crate) fn assert_on_btrfs(path: &Path) {
    assert!(
        on_btrfs(path),
        "{} isn't on Btrfs; set TMPDIR to a Btrfs folder",
        path.display()
    );
}

/// `BTRFS_IOC_SUBVOL_SETFLAGS`, `_IOW(0x94, 26, __u64)`, and the flag it
/// sets to make a subvolume read-only, as a snapshot taken with `-r` is.
const BTRFS_IOC_SUBVOL_SETFLAGS: libc::c_ulong = 0x4008_941a;
const BTRFS_SUBVOL_RDONLY: u64 = 1 << 1;

/// Makes the subvolume at `path` read-only, or writable again, which its
/// owner may.
pub(crate) fn read_only(path: &Path, on: bool) {
    let file = fs::File::open(path).unwrap();
    let flags: u64 = if on { BTRFS_SUBVOL_RDONLY } else { 0 };
    // SAFETY: the kernel reads one u64, which outlives the call.
    let set = unsafe {
        libc::ioctl(
            file.as_raw_fd(),
            BTRFS_IOC_SUBVOL_SETFLAGS as _,
            &raw const flags,
        )
    };
    assert_eq!(set, 0, "{}", std::io::Error::last_os_error());
}

/// `FICLONE`, `_IOW(0x94, 9, int)`: makes a file share all another's
/// extents, as `cp --reflink` does.
const FICLONE: libc::c_ulong = 0x4004_9409;

/// Makes `to` a clone of `from`, sharing its blocks rather than copying.
pub(crate) fn clone_file(from: &Path, to: &Path) {
    let source = fs::File::open(from).unwrap();
    let target = fs::File::create(to).unwrap();
    // SAFETY: the kernel reads one descriptor, passed by value.
    let cloned = unsafe { libc::ioctl(target.as_raw_fd(), FICLONE as _, source.as_raw_fd()) };
    assert_eq!(cloned, 0, "{}", std::io::Error::last_os_error());
}

/// Makes the subvolume `name` in `dir`, which any account owning `dir` may.
pub(crate) fn subvolume(dir: &Path, name: &str) {
    let file = fs::File::open(dir).unwrap();
    let mut args = [0u8; 4096];
    args[8..8 + name.len()].copy_from_slice(name.as_bytes());
    // SAFETY: args is the size the kernel reads, and outlives the call.
    let made = unsafe {
        libc::ioctl(
            file.as_raw_fd(),
            BTRFS_IOC_SUBVOL_CREATE as _,
            args.as_ptr(),
        )
    };
    assert_eq!(made, 0, "{}", std::io::Error::last_os_error());
}

#[test]
fn a_filesystem_of_one_volume_is_known_by_its_device() {
    let dir = tempfile::tempdir().unwrap();
    fs::create_dir(dir.path().join("inside")).unwrap();
    assert_eq!(
        pool(dir.path()).unwrap(),
        pool(&dir.path().join("inside")).unwrap()
    );
    // A Btrfs pool or an APFS container is known by a number of its own,
    // with the top bit set; anything else by its device.
    let known = pool(dir.path()).unwrap();
    if known & 1 << 63 == 0 {
        assert_eq!(known, fs::metadata(dir.path()).unwrap().dev());
    }
    // Another filesystem on both systems: a Mac has no /proc.
    let elsewhere = if cfg!(target_os = "macos") {
        "/dev"
    } else {
        "/proc"
    };
    assert_ne!(pool(Path::new(elsewhere)).unwrap(), known);
    assert!(pool(&dir.path().join("gone")).is_err());
}

/// Btrfs gives each subvolume a device number of its own, though all of
/// them share the pool's free space, so the pool is what's known.
#[test]
fn the_subvolumes_of_one_btrfs_pool_are_one_filesystem() {
    let dir = tempfile::tempdir().unwrap();
    if !on_btrfs(dir.path()) {
        eprintln!("skipped: {} isn't on Btrfs", dir.path().display());
        return;
    }
    subvolume(dir.path(), "sub");
    let sub = dir.path().join("sub");
    let device = |path: &Path| fs::metadata(path).unwrap().dev();
    assert_ne!(device(dir.path()), device(&sub), "a subvolume of its own");
    assert_eq!(pool(dir.path()).unwrap(), pool(&sub).unwrap());
    assert_ne!(
        pool(&sub).unwrap(),
        device(&sub),
        "no device number is a pool's"
    );
}

/// A pipe holds none of its disk's bytes, so its pool is its own device,
/// read without opening it, since an open of a pipe with no writer waits
/// for one: by its name, as any account may ask the machine's guard, and
/// through a link to it, as a process the guard weighs for a freeze holds
/// one, which the kernel follows rather than the name the link says, as
/// that may be gone. Only on Btrfs was a pipe ever opened, so only there
/// does this case fail on code that opens it, by waiting.
#[cfg(target_os = "linux")]
#[test]
fn a_pipe_with_no_writer_s_pool_is_its_own_device_read_without_opening_it() {
    use std::os::unix::ffi::OsStrExt;
    use std::os::unix::fs::OpenOptionsExt;
    use std::path::PathBuf;
    let dir = tempfile::tempdir().unwrap();
    let pipe = dir.path().join("pipe");
    let name = std::ffi::CString::new(pipe.as_os_str().as_bytes()).unwrap();
    // SAFETY: a plain system call on a name this test owns.
    assert_eq!(
        unsafe { libc::mkfifo(name.as_ptr(), 0o600) },
        0,
        "no pipe made"
    );
    let device = fs::metadata(&pipe).unwrap().dev();
    // Read within five seconds, on a thread of its own, since an open
    // would never end.
    let within = |path: PathBuf| {
        let (sent, heard) = std::sync::mpsc::channel();
        std::thread::spawn(move || sent.send(pool(&path).ok()));
        heard.recv_timeout(std::time::Duration::from_secs(5)).ok()
    };
    assert_eq!(
        within(pipe.clone()),
        Some(Some(device)),
        "a pipe's pool, read by its name within five seconds, as its own device"
    );
    // Held for reading only, without waiting, so it still has no writer.
    let held = fs::OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NONBLOCK)
        .open(&pipe)
        .unwrap();
    fs::remove_file(&pipe).unwrap();
    let link = Path::new("/proc/self/fd").join(held.as_raw_fd().to_string());
    assert_eq!(
        within(link),
        Some(Some(device)),
        "a held pipe's pool, read through its link within five seconds, as its own device"
    );
    drop(held);
}

/// A file its writer holds a lease on refuses the guard's reopen, and the
/// writer may lease it again after each break; so its pool is read as its
/// subvolume's, without waiting the lease out, or a writer could keep its
/// file off every disk and so out of every freeze.
#[cfg(target_os = "linux")]
#[test]
#[ignore = "needs TMPDIR on Btrfs, which the sandbox and the shell's tmpfs aren't, \
            and Linux 6.10 or later, before which a lease still refuses the read: \
            run with --ignored and TMPDIR on a Btrfs folder"]
fn a_leased_file_s_pool_is_its_subvolume_s_read_without_waiting_out_the_lease() {
    let dir = tempfile::tempdir().unwrap();
    assert_on_btrfs(dir.path());
    says_subvolumes(dir.path());
    let expected = pool(dir.path()).unwrap();
    let file = dir.path().join("leased");
    let held = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&file)
        .unwrap();
    // SAFETY: plain system calls; a broken lease signals SIGIO, whose
    // default would end the test, so it's ignored.
    let leased = unsafe {
        libc::signal(libc::SIGIO, libc::SIG_IGN);
        libc::fcntl(held.as_raw_fd(), libc::F_SETLEASE, libc::F_WRLCK)
    };
    assert_eq!(leased, 0, "no lease: {}", std::io::Error::last_os_error());
    let (sent, heard) = std::sync::mpsc::channel();
    std::thread::spawn(move || sent.send(pool(&file).ok()));
    assert_eq!(
        heard.recv_timeout(std::time::Duration::from_secs(5)).ok(),
        Some(Some(expected)),
        "a leased file's pool, read within five seconds, as its subvolume's"
    );
    drop(held);
}

/// A writer may give its file a mode that lets nobody read it, which a
/// reading open would meet; so its pool is read without one, or a writer
/// could keep its file off every disk and so out of every freeze.
#[cfg(target_os = "linux")]
#[test]
#[ignore = "needs TMPDIR on Btrfs, which the sandbox and the shell's tmpfs aren't, \
            and Linux 6.10 or later, before which a mode still refuses the read \
            of an account without CAP_DAC_OVERRIDE: run with --ignored, as such an \
            account, and TMPDIR on a Btrfs folder"]
fn a_file_nobody_may_read_s_pool_is_its_subvolume_s() {
    use std::os::unix::fs::PermissionsExt;
    let dir = tempfile::tempdir().unwrap();
    assert_on_btrfs(dir.path());
    says_subvolumes(dir.path());
    let expected = pool(dir.path()).unwrap();
    let file = dir.path().join("unreadable");
    fs::write(&file, "written").unwrap();
    fs::set_permissions(&file, fs::Permissions::from_mode(0o000)).unwrap();
    // Root, or an account with CAP_DAC_OVERRIDE or CAP_DAC_READ_SEARCH,
    // may read it whatever its mode, and there a reading open would pass.
    assert!(
        fs::File::open(&file).is_err(),
        "{} opened for reading despite its mode, so this account can't show a mode \
         refusing the guard: run as one without CAP_DAC_OVERRIDE",
        file.display()
    );
    assert_eq!(
        pool(&file).ok(),
        Some(expected),
        "a file nobody may read, on its subvolume's pool"
    );
}

/// Fails, saying so, unless this kernel says which subvolume a file in
/// `dir` is in, as Linux 6.10 and later do, so a case that needs it
/// doesn't fail on an older kernel as if the guard were wrong.
#[cfg(target_os = "linux")]
fn says_subvolumes(dir: &Path) {
    // STATX_SUBVOL, which rustix doesn't name.
    const SUBVOLUME: u32 = 0x8000;
    let read = rustix::fs::statx(
        rustix::fs::CWD,
        dir,
        rustix::fs::AtFlags::empty(),
        rustix::fs::StatxFlags::from_bits_retain(SUBVOLUME),
    )
    .unwrap();
    assert_ne!(
        read.stx_mask & SUBVOLUME,
        0,
        "this kernel doesn't say a file's subvolume, which Linux 6.10 and later do"
    );
}

#[test]
fn the_volumes_of_one_apfs_container_share_its_pool() {
    let data = apfs_container("apfs", "/dev/disk3s5").unwrap();
    // The sealed system volume mounts a snapshot of its own slice.
    assert_eq!(apfs_container("apfs", "/dev/disk3s1s1"), Some(data));
    assert_eq!(apfs_container("apfs", "/dev/disk3s2"), Some(data));
    let other = apfs_container("apfs", "/dev/disk10s1").unwrap();
    assert_ne!(other, data);
    assert_ne!(data & 1 << 63, 0, "no device number is a pool's");
}

#[test]
fn what_isnt_an_apfs_volume_has_no_container() {
    assert_eq!(apfs_container("hfs", "/dev/disk4s2"), None);
    assert_eq!(apfs_container("apfs", "/dev/disk4"), None);
    assert_eq!(apfs_container("apfs", "disk3s5"), None);
    assert_eq!(apfs_container("autofs", "map auto_home"), None);
    assert_eq!(apfs_container("apfs", "/dev/diskXs1"), None);
}

// A network's share and a folder mounted when first opened are served
// from elsewhere, and an open of either may wait for a server that is
// gone.
#[test]
fn a_path_on_or_under_a_mount_served_from_elsewhere_is_found_by_its_mount() {
    let mount = |on: &str, own: bool| (std::path::PathBuf::from(on), own);
    let mounts = [
        mount("/", true),
        mount("/Volumes/Share", false),
        mount("/System/Volumes/Data/home", false),
        mount("/nix", true),
        mount("/Volumes/Café", false),
    ];
    let served = |path: &str| {
        let found = disk_guard::pool::served(&mounts, Path::new(path), Named::Mac);
        found.map(|on| on.to_str().unwrap())
    };
    let asked = [
        "/Volumes/Share",
        "/volumes/share/deep/in",
        "/System/Volumes/Data/home/anyone",
        "/home/anyone",
        "/system/volumes/data/Volumes/Share/in",
        "/Volumes/CAFé/in",
        "/Volumes/CAFÉ/in",
        "/System/Volumes/Data",
        "/Volumes/Shared",
        "/Volumes",
        "/nix/store",
        "/Users/someone",
    ];
    assert_eq!(
        asked.map(served),
        [
            Some("/Volumes/Share"),
            Some("/Volumes/Share"),
            Some("/System/Volumes/Data/home"),
            Some("/System/Volumes/Data/home"),
            Some("/Volumes/Share"),
            Some("/Volumes/Café"),
            None,
            None,
            None,
            None,
            None,
            None
        ],
        "the mount itself, a path under it in another case, a path under one mounted \
         when opened, that folder by its name from the root, a share by its name on \
         the data volume, and a name whose letters from A to Z are in another case; \
         then one whose other letter is, the data volume itself, a folder named \
         alike, the folder above, the machine's own mount and its root's"
    );
    let all = [mount("/", false)];
    assert_eq!(
        disk_guard::pool::served(&all, Path::new("/anywhere"), Named::Mac),
        Some(Path::new("/")),
        "a machine whose root is served from elsewhere has nothing of its own"
    );
    // A Linux machine's disks tell every letter's case apart, and it
    // has no second name for a folder.
    let spelled = ["/volumes/share/in", "/System/Volumes/Data/Volumes/Share/in"];
    assert_eq!(
        spelled.map(|path| disk_guard::pool::served(&mounts, Path::new(path), Named::Linux)),
        [None, None],
        "a Linux machine matched a mount in another case, or by a Mac's second name"
    );
}

// A Linux machine lists its mounts in the order they were made, each
// with its filesystem's kind, and a place's name with its spaces
// written as a backslash and three digits.
#[test]
fn a_linux_machine_s_mounts_are_its_own_but_those_a_server_or_a_program_serves() {
    let listed = "\
22 1 259:2 / / rw,relatime shared:1 - ext4 /dev/nvme0n1p2 rw
30 22 0:26 / /home/me/My\\040Share rw - nfs4 server:/export rw,vers=4.2
31 22 0:27 / /boot rw,relatime - autofs systemd-1 rw,fd=40
32 31 259:1 / /boot rw - vfat /dev/nvme0n1p1 rw
33 22 0:28 / /net rw - autofs /etc/auto.net rw
34 22 0:29 / /run/user/1000/doc rw,nosuid master:9 - fuse.portal portal rw
35 22 8:1 / /mnt/usb rw - fuseblk /dev/sda1 rw
36 22 0:30 / /nix/store ro - overlay overlay rw,lowerdir=/nix/.ro-store
37 22 0:31 / /mnt/plain rw - fuse plain rw
38 22 0:32 / /mnt/smb rw - cifs //server/share rw
39 22 259:3 / /x rw - ext4 /dev/nvme0n1p3 rw
40 39 0:33 / /x rw - nfs4 server:/x rw
41 22 0:34 / /auto rw - autofs systemd-1 rw
42 41 0:35 / /auto rw - nfs4 server:/auto rw
a line that is none
";
    let mounts = mounts_of(listed);
    let read: Vec<_> = mounts
        .iter()
        .map(|(on, own)| (on.to_str().unwrap(), *own))
        .collect();
    assert_eq!(
        read,
        [
            ("/", true),
            ("/home/me/My Share", false),
            ("/boot", false),
            ("/boot", true),
            ("/net", false),
            ("/run/user/1000/doc", false),
            ("/mnt/usb", true),
            ("/nix/store", true),
            ("/mnt/plain", false),
            ("/mnt/smb", false),
            ("/x", true),
            ("/x", false),
            ("/auto", false),
            ("/auto", false)
        ],
        "a mount wasn't read by where it is and whether a server or a program serves it"
    );
    let asked = [
        "/home/me/My Share/in",
        "/net/host/export",
        "/run/user/1000/doc",
        "/boot/loader",
        "/home/me",
        "/mnt/usb/in",
        "/nix/store/path",
        "/mnt/plain/in",
        "/mnt/smb",
        "/x/in",
        "/auto/in",
        "/srv/../net/host",
        "/net/../srv/in",
    ];
    assert_eq!(
        asked.map(|path| served(&mounts, Path::new(path), Named::Linux)),
        [
            Some(Path::new("/home/me/My Share")),
            Some(Path::new("/net")),
            Some(Path::new("/run/user/1000/doc")),
            None,
            None,
            None,
            None,
            Some(Path::new("/mnt/plain")),
            Some(Path::new("/mnt/smb")),
            Some(Path::new("/x")),
            Some(Path::new("/auto")),
            Some(Path::new("/net")),
            None
        ],
        "a share, a folder mounted when first opened and a program's mount; then a \
         folder whose disk is mounted over what waited for it, the folder above a \
         share, a disk read through a program, and a store laid over another; then a \
         program's mount of no kind of its own, a share of another kind, a share \
         mounted over a disk and one over what waited for it, a path spelled out of \
         one folder into a share, and one spelled into a share and out again"
    );
}

// The kernel writes a place's name as it is but for its spaces, so one
// that is no text is in its list as bytes: read as text, one such
// mount left every mount unread, and every count on the machine
// failed.
#[test]
fn a_mount_at_a_name_that_is_no_text_is_read_with_every_other() {
    use std::os::unix::ffi::OsStrExt;
    let listed = b"22 1 259:2 / / rw - ext4 /dev/nvme0n1p2 rw\n\
                   30 22 0:26 / /mnt/\xff\\040x rw - nfs4 server:/export rw\n";
    let mounts = mounts_of(listed);
    let read: Vec<_> = mounts
        .iter()
        .map(|(on, own)| (on.as_os_str().as_bytes(), *own))
        .collect();
    assert_eq!(
        read,
        [(b"/".as_slice(), true), (b"/mnt/\xff x".as_slice(), false)],
        "a list with a mount at a name that is no text wasn't read whole"
    );
}

/// A folder made for a case, by its real path, with a folder `real` in
/// it and a link `link` to that.
#[cfg(target_os = "linux")]
fn linked() -> (tempfile::TempDir, std::path::PathBuf) {
    let made = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).unwrap();
    let at = fs::canonicalize(made.path()).unwrap();
    fs::create_dir_all(at.join("real/below")).unwrap();
    std::os::unix::fs::symlink(at.join("real"), at.join("link")).unwrap();
    (made, at)
}

#[test]
#[cfg(target_os = "linux")]
fn a_root_is_placed_by_one_look_that_follows_no_link() {
    use disk_guard::linux::placed;
    let (_made, at) = linked();
    let below = at.join("real/below");
    assert_eq!(
        placed(&below).unwrap(),
        Some(pool(&below).unwrap()),
        "a folder reached through no link is on its own disk"
    );
    assert_eq!(placed(&at.join("link")).unwrap(), None, "a link");
    let through = at.join("link/below");
    assert_eq!(placed(&through).unwrap(), None, "a path through one");
    // The kernel stops at the link: followed and found out after, what
    // lay beyond it was asked after, which on a share waits for its
    // server, and a name not there beyond it failed the look.
    let beyond = at.join("link/never made");
    assert_eq!(placed(&beyond).unwrap(), None, "nothing beyond one");
    assert!(placed(&at.join("never made")).is_err(), "a path not there");
}

#[test]
#[cfg(target_os = "linux")]
fn a_root_that_isnt_there_lies_where_the_nearest_folder_above_it_does_and_no_link_leads() {
    use disk_guard::linux::{lies_where_counted, nearest_unlinked};
    let (_made, at) = linked();
    // Which folder a root lies by, whatever disk the case runs on.
    let nearest = |root: &Path| nearest_unlinked(root).map(|held| inode_of(&held));
    let within = Some(inode_at(&at));
    let real = Some(inode_at(&at.join("real")));
    assert_eq!(nearest(&at.join("real/never/made")), real, "the nearest");
    assert_eq!(nearest(&at.join("real")), real, "itself, where it is there");
    assert_eq!(nearest(&at.join("link")), within, "not a link");
    assert_eq!(
        nearest(&at.join("link/below/never")),
        within,
        "nor a folder that is there beyond one"
    );
    // With no folder above it that answers, as a path from no folder
    // has none, a root is taken as lost and not as lying elsewhere.
    let unplaced = Path::new("never made by any case/below");
    assert_eq!(nearest(unplaced), None, "none answers");
    // Where a night walks, the one disk no count reads is a Btrfs
    // one whose trees are out of reach, as where no sysfs is there:
    // so with none.
    let none = at.join("no sysfs");
    let lies = |root: &Path| lies_where_counted(root, &none, true);
    assert!(lies(unplaced), "so the night isn't a silent one");
    // Whatever disk the case runs on: only a VM's is sure to be Btrfs.
    let walked = !on_btrfs(&at);
    let never = at.join("real/never/made");
    assert_eq!(lies(&never), walked, "by the folder above it");
    // A link above it aimed at a disk a count walks isn't followed:
    // the root lies where the link does.
    std::os::unix::fs::symlink("/proc", at.join("aimed")).unwrap();
    let aimed = at.join("aimed/never/made");
    assert_eq!(lies(&aimed), walked, "not where a link leads");
    assert_eq!(lies(&at.join("aimed")), walked, "nor a link itself");
    let nowhere = Path::new("/proc/never/made");
    assert!(lies(nowhere), "/proc is no Btrfs disk, and is walked");
    // Where no night walks, no disk of another kind is one a count
    // reads, and a Btrfs disk is by its trees being in reach.
    assert!(
        !lies_where_counted(nowhere, &at, false),
        "/proc where the machine asks for no walk"
    );
    assert_eq!(
        (
            lies_where_counted(&never, &at, false),
            lies_where_counted(&never, &none, false),
        ),
        (on_btrfs(&at), false),
        "by its kind and its trees, whatever disk the case runs on"
    );
    // With its trees in reach, a Btrfs disk is read as any other is.
    assert!(
        lies_where_counted(&never, &at, true),
        "a disk whose sysfs is there"
    );
}

#[test]
#[cfg(target_os = "linux")]
fn a_root_that_is_a_link_is_said_to_be_one() {
    use disk_guard::linux::{Rooted, rooted};
    let (_made, at) = linked();
    assert_eq!(rooted(&at.join("link")).unwrap(), Rooted::Linked);
}

#[test]
#[cfg(target_os = "linux")]
fn a_root_reached_through_a_link_is_said_to_be_linked() {
    use disk_guard::linux::{Rooted, rooted};
    let (_made, at) = linked();
    assert_eq!(rooted(&at.join("link/below")).unwrap(), Rooted::Linked);
}

#[test]
#[cfg(target_os = "linux")]
fn a_root_by_its_real_path_isnt_linked_whether_or_not_it_ends_in_a_slash() {
    use disk_guard::linux::{Rooted, rooted};
    let (_made, at) = linked();
    let plain = rooted(&at.join("real/below")).unwrap();
    assert_ne!(plain, Rooted::Linked);
    let slashed = format!("{}/real/below/", at.display());
    assert_eq!(rooted(Path::new(&slashed)).unwrap(), plain);
}

#[test]
#[cfg(target_os = "linux")]
fn a_root_that_isnt_there_is_an_error_that_says_so() {
    use disk_guard::linux::rooted;
    let (_made, at) = linked();
    let error = rooted(&at.join("real/absent")).unwrap_err();
    assert_eq!(error.kind(), std::io::ErrorKind::NotFound);
}

#[test]
#[cfg(target_os = "linux")]
fn a_disk_isnt_held_through_a_link_past_one_or_where_nothing_is_and_each_is_no_root() {
    use disk_guard::counting::said::{Answer, answer};
    use disk_guard::linux::held_disk;
    let (_made, at) = linked();
    for through in ["link", "link/below"] {
        let asked = at.join(through);
        let refused = held_disk(&asked).map(|_| ()).unwrap_err();
        let said = refused.to_string();
        let named = format!("{} is reached through a link", asked.display());
        assert!(said.starts_with(&named), "{through} refused: {said}");
        // What a night goes by: the disk is left to its next root.
        assert_eq!(answer(&refused), Some(Answer::NoRoot), "{through}");
    }
    // A root removed between a night's look and its count: none to
    // count through, and still not found to whoever asks by hand.
    let absent = at.join("real/absent");
    let refused = held_disk(&absent).map(|_| ()).unwrap_err();
    assert_eq!(answer(&refused), Some(Answer::NoRoot), "{refused}");
    assert_eq!(refused.kind(), std::io::ErrorKind::NotFound, "{refused}");
    let named = format!("{} isn't there", absent.display());
    assert!(refused.to_string().starts_with(&named), "{refused}");
}

/// The device and inode of what `held` is a handle on.
#[cfg(target_os = "linux")]
fn inode_of(held: &impl std::os::fd::AsFd) -> (u64, u64) {
    let found = rustix::fs::fstat(held).unwrap();
    (found.st_dev, found.st_ino)
}

/// The device and inode of what is at `path`, a link itself where it
/// is one.
#[cfg(target_os = "linux")]
fn inode_at(path: &Path) -> (u64, u64) {
    use std::os::unix::fs::MetadataExt;
    let found = fs::symlink_metadata(path).unwrap();
    (found.dev(), found.ino())
}

#[test]
#[cfg(target_os = "linux")]
fn a_path_is_searched_through_itself_where_a_folder_and_the_folder_it_was_found_in_otherwise() {
    use disk_guard::linux::held_to_search;
    let (_made, at) = linked();
    let below = at.join("real/below");
    fs::write(below.join("file"), "").unwrap();
    for (plain, folder) in [
        ("real/below", "real/below"),
        ("real/below/", "real/below"),
        ("real/below/file", "real/below"),
        ("real", "real"),
    ] {
        let path = at.join(plain);
        let (held, searched) = held_to_search(&path).unwrap().expect("not a link");
        assert_eq!(inode_of(&held), inode_at(&path), "{plain} is what is held");
        let through = inode_at(&at.join(folder));
        assert_eq!(inode_of(&searched), through, "{plain} is searched there");
        // Opened to read, as a search asks of the handle it is given.
        let listed = rustix::fs::Dir::read_from(&searched).map(Iterator::count);
        assert!(listed.is_ok(), "{plain}'s folder lists: {listed:?}");
    }
    std::os::unix::fs::symlink(below.join("file"), below.join("aimed")).unwrap();
    for linked in ["link", "link/below", "link/below/file", "real/below/aimed"] {
        let held = held_to_search(&at.join(linked)).unwrap();
        assert!(held.is_none(), "{linked} is a link or past one");
    }
    let absent = held_to_search(&below.join("absent"))
        .map(|_| ())
        .unwrap_err();
    assert_eq!(absent.kind(), std::io::ErrorKind::NotFound, "{absent}");
}

#[test]
#[cfg(target_os = "linux")]
fn a_disk_is_read_only_by_its_own_options_and_not_by_the_mounts_it_is_reached_through() {
    use disk_guard::linux::{filesystem_read_only, held_read_only};
    // A writable disk, a read-only view of it as a Nix store is mounted,
    // a disk read-only itself, a mount point with a space in it, a disk
    // the kernel made read-only under a mount still writable, and a
    // subvolume whose name ends as the option would.
    let mountinfo = "\
        29 1 0:27 /@ / rw,relatime shared:1 - btrfs /dev/mapper/system rw,compress=zstd:1\n\
        61 29 0:27 /@nix/store /nix/store ro,relatime shared:9 - btrfs /dev/mapper/system rw,ssd\n\
        88 29 7:1 / /mnt/read-only ro,relatime - btrfs /dev/loop1 ro,discard=async\n\
        90 29 7:2 / /mnt/a\\040-\\040b rw - ext4 /dev/loop2 rw,errors=remount-ro\n\
        92 29 7:3 / /mnt/aborted rw,relatime - btrfs /dev/loop3 ro,ssd\n\
        94 29 0:27 /a,ro /mnt/named rw - btrfs /dev/mapper/system rw,subvolid=260,subvol=/a,ro\n";
    let asked = |mount: u64| filesystem_read_only(mountinfo, mount);
    assert_eq!(asked(29), Some(false), "a disk that can be written");
    assert_eq!(
        asked(61),
        Some(false),
        "the same disk through a read-only mount"
    );
    assert_eq!(asked(88), Some(true), "a disk read-only itself");
    assert_eq!(
        asked(90),
        Some(false),
        "an option that only holds `ro`, past a spaced name"
    );
    assert_eq!(asked(92), Some(true), "a disk made read-only, mounted rw");
    assert_eq!(asked(94), Some(false), "a name that ends in the option");
    assert_eq!(asked(2), None, "a mount with no line");
    assert_eq!(
        filesystem_read_only("29 1 0:27 / / rw", 29),
        None,
        "a line cut short"
    );
    // The folder cases are made in is written to, so its disk isn't.
    let made = tempfile::tempdir().unwrap();
    let flags = rustix::fs::OFlags::RDONLY | rustix::fs::OFlags::DIRECTORY;
    let held = rustix::fs::open(made.path(), flags, rustix::fs::Mode::empty()).unwrap();
    assert!(!held_read_only(&held), "a folder a case just made");
}

#[test]
#[cfg(target_os = "linux")]
fn a_disk_held_by_its_real_path_is_the_one_its_sysfs_folder_names() {
    use disk_guard::linux::{btrfs_sysfs, held_disk};
    let (_made, at) = linked();
    fs::write(at.join("real/below/file"), "").unwrap();
    if btrfs_sysfs(&at).unwrap().is_none() {
        // Said as its neighbours say it: the VM test counts every disk
        // through this, a file root among them.
        eprintln!(
            "held only to answer none: {} has no Btrfs sysfs folder",
            at.display()
        );
    }
    for plain in ["real/below", "real/below/", "real/below/file"] {
        let path = at.join(plain);
        let held = held_disk(&path).unwrap();
        // None off Btrfs, as the folder's own read says, and the same
        // folder of sysfs on it.
        let named = btrfs_sysfs(&at).unwrap();
        assert_eq!(held.as_ref().map(|disk| disk.sysfs.clone()), named);
        if let Some(disk) = held {
            assert_eq!(disk.pool, pool(&path).unwrap(), "{plain}'s pool");
        }
    }
}
