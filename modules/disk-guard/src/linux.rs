//! What Linux says about the machine.

mod pool;
mod procs;

use crate::band::{BtrfsSpace, Space};
use crate::pace::Settling;
pub use pool::{
    HeldDisk, Rooted, btrfs_sysfs, filesystem_read_only, held_disk, held_read_only, held_to_search,
    held_unlinked, is_btrfs, lies_where_counted, nearest_unlinked, placed, pool, pool_held, rooted,
    subvolume_beneath, subvolume_on_the_mount, subvolume_within,
};
use pool::{btrfs_fsid, btrfs_generation};
pub use procs::{hands, named, processes, started};
use std::os::fd::AsRawFd;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, mpsc};
use std::time::Duration;

/// Where sysfs keeps each Btrfs filesystem's directory.
pub const BTRFS_SYSFS: &str = "/sys/fs/btrfs";

/// When the machine booted, in wall seconds, and how many clock ticks a
/// second process start times count in.
pub fn boot(proc_stat: &std::path::Path) -> io::Result<crate::snapshots::Boot> {
    let text = fs::read_to_string(proc_stat)?;
    let wall: f64 = text
        .lines()
        .find_map(|line| line.strip_prefix("btime "))
        .and_then(|value| value.trim().parse().ok())
        .ok_or_else(|| io::Error::other("no boot time in the kernel's statistics"))?;
    // SAFETY: sysconf only reads a constant.
    let ticks = unsafe { libc::sysconf(libc::_SC_CLK_TCK) };
    let Some(ticks) = u64::try_from(ticks).ok().filter(|&ticks| ticks > 0) else {
        return Err(io::Error::last_os_error());
    };
    Ok(crate::snapshots::Boot {
        wall,
        ticks: crate::units::float(ticks),
    })
}

/// The space of the filesystem `path` is on: `free` is what an
/// unprivileged writer may still use. On Btrfs its allocation comes too,
/// unless there's no sysfs to read it from, as in a build sandbox.
pub fn space(path: &Path) -> io::Result<Space> {
    let vfs = rustix::fs::statvfs(path)?;
    let btrfs = if is_btrfs(&rustix::fs::statfs(path)?) && Path::new(BTRFS_SYSFS).exists() {
        Some(btrfs_allocation(
            &Path::new(BTRFS_SYSFS).join(btrfs_fsid(path)?),
        )?)
    } else {
        None
    };
    Ok(Space {
        total: vfs.f_blocks * vfs.f_frsize,
        free: vfs.f_bavail * vfs.f_frsize,
        btrfs,
    })
}

/// The mount a path reaches, as the kernel numbers it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Reached {
    /// Its number in the kernel's list of mounts, the first field of
    /// its line there, which the kernel gives again once it has gone.
    pub listed: u64,
    /// The number the kernel gives no mount twice
    /// (`STATX_MNT_ID_UNIQUE`, from Linux 6.8), none where it says
    /// none: by it a mount is told from one that took its number
    /// since.
    pub lasting: Option<u64>,
}

/// The mount `path` reaches, links followed: for whoever holds a path
/// to the mount a line of the kernel's list names, since the path of
/// a mount hidden under another, or of one that went, reaches a
/// folder of another disk.
///
/// # Errors
///
/// When the path isn't there, or the kernel doesn't say which mount a
/// path is on.
pub fn mount_reached(path: &Path) -> io::Result<Reached> {
    use rustix::fs::{AtFlags, Mode, OFlags, StatxFlags};
    // Opened once and asked twice, so both numbers are one mount's:
    // the kernel answers an ask with one number or the other, and a
    // path asked twice may reach another mount the second time.
    let reached = rustix::fs::open(path, OFlags::PATH | OFlags::CLOEXEC, Mode::empty())?;
    // A mount's numbers are the kernel's own, so the filesystem is
    // asked for nothing: one served over a network would be waited
    // on for what it has no part in.
    let how = AtFlags::EMPTY_PATH | AtFlags::STATX_DONT_SYNC;
    let number = |wanted: StatxFlags| -> io::Result<Option<u64>> {
        let found = rustix::fs::statx(&reached, "", how, wanted)?;
        Ok((found.stx_mask & wanted.bits() != 0).then_some(found.stx_mnt_id))
    };
    let listed = number(StatxFlags::MNT_ID)?.ok_or(io::ErrorKind::Unsupported)?;
    // A kernel before Linux 6.8 answers without it, a bit it doesn't
    // know being left unanswered and not refused: the mount then has
    // no lasting number to say, and the one its line says is all it's
    // held by. An ask that fails is no such answer, and fails this.
    let lasting = number(StatxFlags::from_bits_retain(libc::STATX_MNT_ID_UNIQUE))?;
    Ok(Reached { listed, lasting })
}

/// `BTRFS_IOC_START_SYNC`, `_IOR(0x94, 24, __u64)`: starts committing the
/// running transaction and says which one it is.
const BTRFS_IOC_START_SYNC: libc::c_ulong = 0x8008_9418;

/// `BTRFS_IOC_WAIT_SYNC`, `_IOW(0x94, 22, __u64)`: waits for that commit.
const BTRFS_IOC_WAIT_SYNC: libc::c_ulong = 0x4008_9416;

/// Hands the allocator's free memory back to the system. A pass builds and
/// drops tens of thousands of small things, the names of a store's garbage
/// among them, and glibc keeps that memory for the daemon's whole life
/// otherwise: 22 MiB of batching 80,000 dead paths, held between passes
/// hours apart.
pub fn give_back() {
    #[cfg(target_env = "gnu")]
    // SAFETY: malloc_trim only returns free pages; nothing in use moves.
    unsafe {
        libc::malloc_trim(0);
    }
}

/// Waits until what was deleted on `path`'s filesystem shows as free.
/// Btrfs frees extents only when its transaction commits, within its
/// commit interval of 30 s. A patient pass waits for that commit and asks
/// nothing sooner, since a commit asked for is a commit of everyone's
/// writes that every save on the disk then waits behind. A hurried one
/// asks for it at once (`commit_now`). Anywhere else, `syncfs` does it.
pub fn settle(path: &Path, settling: Settling) -> io::Result<()> {
    let flags = rustix::fs::OFlags::RDONLY | rustix::fs::OFlags::CLOEXEC;
    let fd = rustix::fs::open(path, flags, rustix::fs::Mode::empty())?;
    if !is_btrfs(&rustix::fs::fstatfs(&fd)?) {
        return sync_filesystem(&fd);
    }
    match settling {
        Settling::Patient => wait_for_commit(path, &fd),
        Settling::Hurried => commit_now(&fd, || sync_filesystem(&fd)),
    }
}

/// How often a patient settle reads the commit count, and looks for a stop.
const COMMIT_LOOK: Duration = Duration::from_millis(200);

/// The longest a patient settle waits, three of Btrfs's 30 s commit
/// intervals: with nothing left to commit, the count never moves, and
/// what was deleted shows at the next commit anyway.
const COMMIT_LONGEST: Duration = Duration::from_secs(90);

/// Waits for the transaction running now to commit in its own time, by
/// reading the filesystem's commit count rather than waiting in the
/// kernel. A thread waiting in `BTRFS_IOC_WAIT_SYNC` can't be ended, and a
/// process can't exit while one of its threads is in it: a stop at a
/// switch was taken at once and still held the unit 23 s, until Btrfs
/// committed under load. A kernel without the count (before 6.0) waits
/// in the kernel as before.
fn wait_for_commit(path: &Path, fd: &rustix::fd::OwnedFd) -> io::Result<()> {
    let stats = Path::new(BTRFS_SYSFS)
        .join(btrfs_fsid(path)?)
        .join("commit_stats");
    if !stats.exists() {
        return wait_in_the_kernel(fd);
    }
    committed(
        || commits(&stats),
        crate::commands::stop_waiting,
        COMMIT_LOOK,
        COMMIT_LONGEST,
    )
}

/// What a Btrfs filesystem's `commit_stats` says of its commits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Commits {
    /// How many have finished since it was mounted.
    pub done: u64,
    /// Whether one is under way.
    pub underway: bool,
}

/// Reads a Btrfs filesystem's `commit_stats`. Btrfs counts a commit once
/// its superblocks are written, and shows a commit under way as the time it
/// has taken so far, and nothing between commits.
///
/// # Errors
///
/// When it can't be read, or doesn't say how many commits finished.
pub fn commits(stats: &Path) -> io::Result<Commits> {
    let text = fs::read_to_string(stats)?;
    let field = |name: &str| {
        text.lines()
            .find_map(|line| line.strip_prefix(name)?.trim().parse::<u64>().ok())
    };
    let done = field("commits ")
        .ok_or_else(|| io::Error::other(format!("{} doesn't count commits", stats.display())))?;
    Ok(Commits {
        done,
        underway: field("cur_commit_ms ").is_some_and(|pending| pending > 0),
    })
}

/// Waits, reading `read` every `look`, until the transaction running when
/// it's called has committed: the next commit to finish, or the one after
/// it when one was under way, since that one may have closed before what
/// was deleted. A stop, which `stopping` says of, ends it at the next look;
/// past `longest` it ends as settled.
///
/// # Errors
///
/// `Interrupted` when a stop came first, and whatever `read` fails with.
pub fn committed(
    mut read: impl FnMut() -> io::Result<Commits>,
    stopping: impl Fn() -> bool,
    look: Duration,
    longest: Duration,
) -> io::Result<()> {
    let start = read()?;
    let wanted = start.done + if start.underway { 2 } else { 1 };
    let began = std::time::Instant::now();
    loop {
        if stopping() {
            return Err(io::Error::new(io::ErrorKind::Interrupted, "stopping"));
        }
        if began.elapsed() >= longest {
            return Ok(());
        }
        std::thread::sleep(look);
        if read()?.done >= wanted {
            return Ok(());
        }
    }
}

/// Waits in the kernel for the transaction running now to commit. Only
/// `BTRFS_IOC_START_SYNC` makes Btrfs commit early; `BTRFS_IOC_WAIT_SYNC`
/// on a transaction's id only waits for it, and on one already committed
/// returns at once. The filesystem's generation names either the running
/// transaction or the last committed, so the one after it is waited for
/// first, and when Btrfs knows no such transaction, the generation itself.
fn wait_in_the_kernel(fd: &rustix::fd::OwnedFd) -> io::Result<()> {
    let generation = btrfs_generation(fd)?;
    for transaction in [generation + 1, generation] {
        // SAFETY: WAIT_SYNC only reads the u64, which outlives the call.
        let waited =
            unsafe { libc::ioctl(fd.as_raw_fd(), BTRFS_IOC_WAIT_SYNC as _, &transaction) } == 0;
        if waited {
            return Ok(());
        }
        let error = io::Error::last_os_error();
        if error.raw_os_error() != Some(libc::EINVAL) {
            return Err(error);
        }
    }
    // Nothing by either id is waiting, so nothing deleted is.
    Ok(())
}

/// Asks Btrfs to commit now and waits for it. That took 6 to 10 ms on a
/// laptop's NVMe disk under a 3 GB write, against 33 ms for `syncfs`.
///
/// Btrfs's commit is begun by its transaction thread, and a request that
/// reaches the thread while it's busy with another commit can wait out
/// the whole commit interval: two settling at once waited 10 to 30 s in
/// half of ten runs, in `btrfs_commit_transaction_async`. So a commit not
/// back within a second gives way to `late`: `syncfs` for a pass, which
/// commits in the caller's own time and so frees the one waiting too.
pub(crate) fn commit_now(
    fd: &rustix::fd::OwnedFd,
    late: impl FnOnce() -> io::Result<()>,
) -> io::Result<()> {
    let committing = rustix::io::fcntl_dupfd_cloexec(fd, 0)?;
    patiently(
        &COMMITTING,
        COMMIT_PATIENCE,
        move || {
            let mut transaction: u64 = 0;
            // SAFETY: the kernel writes one u64 into transaction, which
            // outlives the call; WAIT_SYNC only reads it.
            let done = unsafe {
                libc::ioctl(
                    committing.as_raw_fd(),
                    BTRFS_IOC_START_SYNC as _,
                    &mut transaction,
                ) == 0
                    && libc::ioctl(
                        committing.as_raw_fd(),
                        BTRFS_IOC_WAIT_SYNC as _,
                        &transaction,
                    ) == 0
            };
            if done {
                Ok(())
            } else {
                Err(io::Error::last_os_error())
            }
        },
        late,
    )
}

/// `syncfs`, or nothing where it isn't offered: a seccomp filter may answer
/// it with ENOSYS, as core's build daemon did until 4 November, and a
/// scenario settling there failed its pass whenever a Btrfs commit took
/// past its second. Unsettled, the frees show at the filesystem's next
/// commit instead.
pub(crate) fn sync_filesystem(fd: &rustix::fd::OwnedFd) -> io::Result<()> {
    match rustix::fs::syncfs(fd) {
        Err(rustix::io::Errno::NOSYS) => Ok(()),
        other => Ok(other?),
    }
}

/// Whether a Btrfs commit this process asked for hasn't come back.
static COMMITTING: std::sync::LazyLock<Arc<AtomicBool>> =
    std::sync::LazyLock::new(|| Arc::new(AtomicBool::new(false)));

/// How long a Btrfs commit is waited for, against the 6 to 45 ms one takes.
const COMMIT_PATIENCE: Duration = Duration::from_secs(1);

/// Runs `commit` on a thread of its own and waits `patience` for it,
/// running `fallback` instead once that's past, or at once while an
/// earlier commit is still out, which `stuck` says. A commit given up on
/// finishes in its own time and clears `stuck`.
pub fn patiently(
    stuck: &Arc<AtomicBool>,
    patience: Duration,
    commit: impl FnOnce() -> io::Result<()> + Send + 'static,
    fallback: impl FnOnce() -> io::Result<()>,
) -> io::Result<()> {
    if stuck
        .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
        .is_err()
    {
        return fallback();
    }
    let (sender, answer) = mpsc::channel();
    let out = Arc::clone(stuck);
    let spawned = std::thread::Builder::new()
        .name("settle".to_owned())
        .spawn(move || {
            let done = commit();
            out.store(false, Ordering::SeqCst);
            // Nobody hears a commit that came back too late.
            let _ = sender.send(done);
        });
    if spawned.is_err() {
        stuck.store(false, Ordering::SeqCst);
        return fallback();
    }
    match answer.recv_timeout(patience) {
        Ok(done) => done,
        Err(_) => fallback(),
    }
}

/// One reading of a clock, in seconds.
fn clock(id: libc::clockid_t) -> io::Result<f64> {
    let mut time = libc::timespec {
        tv_sec: 0,
        tv_nsec: 0,
    };
    // SAFETY: time is a valid timespec the kernel fills in.
    if unsafe { libc::clock_gettime(id, &raw mut time) } != 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(crate::units::wall(time.tv_sec, time.tv_nsec))
}

/// The clocks awake time is counted from. Monotonic time stops while the
/// machine sleeps and boot time doesn't, so suspended time is the gap
/// between them; the boot id tells one boot from the next.
pub fn tick() -> io::Result<crate::clock::Tick> {
    let monotonic = clock(libc::CLOCK_MONOTONIC)?;
    let boottime = clock(libc::CLOCK_BOOTTIME)?;
    let wall = clock(libc::CLOCK_REALTIME)?;
    let boot = fs::read_to_string("/proc/sys/kernel/random/boot_id")?;
    Ok(crate::clock::Tick {
        wall,
        monotonic,
        suspended: (boottime - monotonic).max(0.0),
        boot: boot.trim().to_owned(),
    })
}

/// The stalls PSI reports (`/proc/pressure`), each over its last ten
/// seconds, and all tasks' over its last minute too. A resource whose file
/// is missing, or a line an older kernel doesn't write, reads as no stall.
pub fn pressure(proc_pressure: &Path) -> io::Result<crate::moments::Pressure> {
    let stall = |resource: &str| -> io::Result<crate::moments::Stall> {
        let text = match fs::read_to_string(proc_pressure.join(resource)) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                return Ok(crate::moments::Stall::default());
            }
            other => other?,
        };
        let mut stall = crate::moments::Stall::default();
        for line in text.lines() {
            let mut words = line.split_whitespace();
            let which = words.next();
            let words: Vec<&str> = words.collect();
            let average = |over: &str| {
                words
                    .iter()
                    .find_map(|word| word.strip_prefix(over))
                    .and_then(|value| value.parse().ok())
            };
            match which {
                Some("some") => stall.some = average("avg10=").unwrap_or(0.0),
                Some("full") => {
                    stall.full = average("avg10=").unwrap_or(0.0);
                    stall.full_minute = average("avg60=").unwrap_or(0.0);
                }
                _ => {}
            }
        }
        Ok(stall)
    };
    Ok(crate::moments::Pressure {
        io: stall("io")?,
        memory: stall("memory")?,
        cpu: stall("cpu")?,
        memory_room: None,
    })
}

/// Whether `error`, from reading a file of a supply that was listed,
/// says the supply has left since: its file is gone, or it was open
/// as its device went, which the kernel answers as no such device.
pub fn supply_left(error: &io::Error) -> bool {
    error.kind() == io::ErrorKind::NotFound || error.raw_os_error() == Some(libc::ENODEV)
}

/// Where power comes from, by the supplies in `/sys/class/power_supply`.
/// Supplies scoped to a device, such as a mouse's battery, say nothing
/// about the machine. A battery's status can read Discharging while the
/// charger is online, so only the supplies' own online state counts: 1,
/// or the 2 a USB supply reads on a contract whose voltage is
/// programmed, since routine work waits for a charger and one misread
/// would leave it waiting for good. A machine with no battery is a
/// desktop, on the charger whatever its supplies read: a USB port that
/// can give power reads offline on one for good. A supply gone since
/// it was listed, as a headset's battery goes, says nothing; a battery
/// whose charge won't read is a battery still, so a laptop is never
/// taken for a desktop by it; and a supply whose kind won't read for
/// any other reason fails the reading, which then says nothing new.
pub fn power(supplies: &Path) -> io::Result<crate::moments::Power> {
    let read = |path: PathBuf| fs::read_to_string(path).map(|text| text.trim().to_owned());
    let (mut batteries, mut online, mut charges) = (0, false, Vec::new());
    for supply in fs::read_dir(supplies)? {
        let supply = supply?.path();
        if read(supply.join("scope")).is_ok_and(|scope| scope == "Device") {
            continue;
        }
        let kind = match read(supply.join("type")) {
            Ok(kind) => kind,
            Err(error) if supply_left(&error) => continue,
            Err(error) => return Err(error),
        };
        if kind == "Battery" {
            batteries += 1;
            let charge = read(supply.join("capacity")).ok();
            charges.extend(charge.and_then(|charge| charge.parse::<u8>().ok()));
        } else {
            online |= read(supply.join("online")).is_ok_and(|state| state == "1" || state == "2");
        }
    }
    // The mean of charges each under 256 is under 256 too, so it fits.
    let total: usize = charges.iter().map(|&charge| usize::from(charge)).sum();
    let battery = total
        .checked_div(charges.len())
        .and_then(|mean| u8::try_from(mean).ok());
    Ok(crate::moments::Power {
        on_charger: online || batteries == 0,
        battery,
    })
}

/// The processes waiting on locks the guard (`me`) holds on these inodes,
/// by `/proc/locks`, where an OFD lock's pid reads -1. Its lines name a
/// device by numbers stat doesn't give on Btrfs (00:23 where stat says 0:52),
/// so the device is taken from the guard's own lock's line.
pub fn lock_waiters(proc_locks: &Path, me: u32, inodes: &[u64]) -> io::Result<Vec<i32>> {
    // The kernel prints a held lock and its waiters as one record, but
    // lists the records a page at a time, letting go of them in between,
    // so locks coming and going elsewhere can print a record twice or skip
    // one. A listing missing one of the guard's own locks is read again,
    // and one that keeps missing it can't say who waits.
    for _ in 0..LISTING_TRIES {
        if let Some(waiters) = waiters_in(&fs::read_to_string(proc_locks)?, me, inodes) {
            return Ok(waiters);
        }
    }
    Err(io::Error::other(
        "the lock listing keeps missing a lock the guard holds",
    ))
}

const LISTING_TRIES: usize = 3;

/// Which of `files` the kernel's list of locks, as `listing` reads,
/// says is locked now: the first a held lock names, where one does.
/// Each file is given as the list names one, by its device's two
/// numbers and its own, as stat says them; a file on Btrfs is so
/// never found, the list naming its device by numbers stat doesn't
/// give. A waiter's line holds nothing, and neither does a lease, nor
/// a lock the process `me` took: a count holds its own disk's lock and
/// its readers' while it reads, and one that rested for either would
/// rest for itself. A lock whose taker has ended keeps the taker's
/// number, so a count handed that number anew reads beside it, and
/// an account that starts processes enough before the count's hour
/// can bring that number round. The list is read by root outside
/// every namespace of processes: read from inside one it leaves out a
/// lock whose taker has ended, as the program that took a lock for
/// all it then started has.
#[must_use]
pub fn locked(listing: &str, files: &[(u32, u32, u64)], me: u32) -> Option<usize> {
    // Each line: id, an arrow for a waiter, kind, mode, access, pid,
    // then major:minor:inode, the first two in hex.
    let named = |line: &str| -> Option<(u32, u32, u64)> {
        let mut words = line.split_whitespace().skip(1);
        let kind = words.next()?;
        if !["FLOCK", "POSIX", "OFDLCK"].contains(&kind) {
            return None;
        }
        if words.nth(2)?.parse() == Ok(me) {
            return None;
        }
        let mut numbers = words.next()?.split(':');
        let major = u32::from_str_radix(numbers.next()?, 16).ok()?;
        let minor = u32::from_str_radix(numbers.next()?, 16).ok()?;
        Some((major, minor, numbers.next()?.parse().ok()?))
    };
    let mut held = listing.lines().filter_map(named);
    held.find_map(|held| files.iter().position(|file| *file == held))
}

fn waiters_in(text: &str, me: u32, inodes: &[u64]) -> Option<Vec<i32>> {
    // Each line: id, an arrow for a waiter, kind, mode, access, pid, then
    // major:minor:inode.
    let parse = |line: &str| -> Option<(bool, String, i32, String)> {
        let mut words = line.split_whitespace().skip(1).peekable();
        let waiting = words.next_if_eq(&"->").is_some();
        let kind = words.next()?.to_owned();
        let pid = words.nth(2)?.parse().ok()?;
        Some((waiting, kind, pid, words.next()?.to_owned()))
    };
    let lines: Vec<_> = text.lines().filter_map(parse).collect();
    let held: Vec<&str> = lines
        .iter()
        .filter(|(waiting, kind, pid, file)| {
            let mine = *pid == me.cast_signed() || (kind == "OFDLCK" && *pid == -1);
            let inode = file.rsplit(':').next().and_then(|inode| inode.parse().ok());
            !waiting && mine && inode.is_some_and(|inode: u64| inodes.contains(&inode))
        })
        .map(|(_, _, _, file)| file.as_str())
        .collect();
    let shown = |inode: &u64| {
        held.iter()
            .any(|file| file.rsplit(':').next() == Some(inode.to_string().as_str()))
    };
    if !inodes.iter().all(shown) {
        return None;
    }
    let mut waiters = Vec::new();
    for (waiting, _, pid, file) in &lines {
        if *waiting && held.contains(&file.as_str()) && !waiters.contains(pid) {
            waiters.push(*pid);
        }
    }
    Some(waiters)
}

/// `FS_IOC_FIEMAP`, `_IOWR('f', 11, struct fiemap)`, whose header is 32
/// bytes, and the size of each `struct fiemap_extent` after it.
const FS_IOC_FIEMAP: libc::c_ulong = 0xc020_660b;
const FIEMAP_HEADER: usize = 32;
const FIEMAP_EXTENT: usize = 56;
/// How many extents one call asks for.
const FIEMAP_BATCH: u32 = 64;
const FIEMAP_EXTENT_LAST: u32 = 0x1;
const FIEMAP_EXTENT_SHARED: u32 = 0x2000;

/// A file's extents shared with other files, each as where it lies on the
/// disk and its length. A file cloned from another, as a tree cloned with
/// its builds inside is, shares the other's extents, and they're freed
/// only once the last goes. A filesystem that won't map a file shares
/// nothing of it.
pub fn shared_extents(file: &std::os::fd::OwnedFd) -> Vec<(u64, u64)> {
    let mut shared = Vec::new();
    let mut start: u64 = 0;
    loop {
        let mut map = vec![0u8; FIEMAP_HEADER + FIEMAP_BATCH as usize * FIEMAP_EXTENT];
        map[0..8].copy_from_slice(&start.to_ne_bytes());
        map[8..16].copy_from_slice(&u64::MAX.to_ne_bytes());
        map[24..28].copy_from_slice(&FIEMAP_BATCH.to_ne_bytes());
        // SAFETY: map is the header and as many extents as it asks for,
        // and outlives the call.
        if unsafe { libc::ioctl(file.as_raw_fd(), FS_IOC_FIEMAP as _, map.as_mut_ptr()) } != 0 {
            return shared;
        }
        let field = |at: usize| u64::from_ne_bytes(map[at..at + 8].try_into().unwrap());
        let flags = |at: usize| u32::from_ne_bytes(map[at..at + 4].try_into().unwrap());
        let mapped = flags(20) as usize;
        if mapped == 0 {
            return shared;
        }
        for extent in 0..mapped.min(FIEMAP_BATCH as usize) {
            let at = FIEMAP_HEADER + extent * FIEMAP_EXTENT;
            let (logical, physical, length) = (field(at), field(at + 8), field(at + 16));
            let flags = flags(at + 40);
            if flags & FIEMAP_EXTENT_SHARED != 0 {
                shared.push((physical, length));
            }
            if flags & FIEMAP_EXTENT_LAST != 0 {
                return shared;
            }
            start = logical + length;
        }
    }
}
use std::fs;
use std::io;
use std::path::Path;

/// One number from sysfs.
fn number(path: &Path) -> io::Result<u64> {
    let text = fs::read_to_string(path)?;
    text.trim().parse().map_err(|_| {
        let what = format!("{} isn't a number: {text:?}", path.display());
        io::Error::new(io::ErrorKind::InvalidData, what)
    })
}

/// A count newer kernels give and older ones don't, which is then none.
fn number_or_none(path: &Path) -> io::Result<u64> {
    match number(path) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(0),
        other => other,
    }
}

/// What a Btrfs filesystem has left to allocate, from its sysfs directory
/// (`/sys/fs/btrfs/<fsid>`), which any account may read.
pub fn btrfs_allocation(sysfs: &Path) -> io::Result<BtrfsSpace> {
    let allocation = sysfs.join("allocation");
    let mut devices = 0;
    for device in fs::read_dir(sysfs.join("devices"))? {
        // The block device's size, in 512-byte sectors whatever its own.
        devices += number(&device?.path().join("size"))? * 512;
    }
    let mut allocated = 0;
    for kind in ["data", "metadata", "system"] {
        allocated += number(&allocation.join(kind).join("disk_total"))?;
    }
    let metadata = allocation.join("metadata");
    let total = number(&metadata.join("total_bytes"))?;
    let copies = (number(&metadata.join("disk_total"))? / total.max(1)).max(1);
    // bytes_may_use is room promised to writes in flight, which Btrfs
    // overcommits and hands back, so it isn't taken from what's free.
    let mut taken = 0;
    for count in [
        "bytes_used",
        "bytes_reserved",
        "bytes_pinned",
        "bytes_readonly",
    ] {
        taken += number(&metadata.join(count))?;
    }
    taken += number_or_none(&metadata.join("bytes_zone_unusable"))?;
    Ok(BtrfsSpace {
        unallocated: devices.saturating_sub(allocated),
        metadata_chunk: number(&metadata.join("chunk_size"))? * copies,
        metadata_free: total.saturating_sub(taken),
        global_reserve: number(&allocation.join("global_rsv_size"))?,
    })
}
