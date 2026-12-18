//! What a Mac's kernel tells of one process, where Linux's tells a
//! control group: the number it gave that process alone, whether
//! launchd itself started it, the program it runs and the label its
//! own memory holds as what launchd started it under.
//!
//! A Mac keeps no control groups, and a process whose starter ended
//! is given to launchd, so its forebears tell it as launchd's own.
//! The kernel keeps the pid version of a process's first parent
//! through that and through each program it takes up, and tells
//! launchd's own pid version to whoever asks, so the two tell what
//! launchd started from what another left behind. Both are read by
//! a flavour of `proc_pidinfo` that XNU's private header alone
//! names, so nothing binds them across an update but a case run on
//! a Mac.
//!
//! The label is no word of the kernel's: launchd lays it in the
//! environment of what it starts, and it is read back from the
//! process's own memory, which the process writes. So it says a
//! label only of a program trusted not to rewrite it, and whoever
//! judges by it proves the program first.
//!
//! The number the kernel gave a process alone is read by itself too
//! ([`unique`]), as a connection is taken up and again once its
//! asker is judged, so a process that took a dead asker's number is
//! told from the one that connected.
//!
//! The kernel keeps one mark more that an ending starter doesn't
//! move: the job a process runs in ([`job`]), the resource coalition
//! launchd started that job's first process in. Each process a
//! member starts is put in it too, whatever becomes of its starter,
//! and only launchd puts a process in another. So the processes of
//! a job that launchd itself started ([`begun_by_launchd`]) say
//! whose job it is, where Linux reads a control group
//! ([`super::agents_job`]).
//!
//! Under any root but a machine's own these are a stand-in's: a
//! file by the process's number in the folder `kernel` there, a
//! line a fact, so every case runs where no Mac is.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

/// The folder under a stand-in's root that holds what its kernel
/// tells, a file a process.
const KERNEL: &str = "kernel";

/// The number launchd's process bears on every Mac.
const LAUNCHD: i32 = 1;

/// What the kernel tells of one process, as it is read.
#[derive(Debug, Default)]
struct Read {
    /// The number the kernel gave this process alone.
    unique: u64,
    /// Its pid version, new as it began and at each program it took
    /// up.
    version: u32,
    /// The pid version its first parent bore as it began.
    first: u32,
    /// The number of the job it runs in.
    job: Option<u64>,
    /// The program it runs, a whole path.
    program: Option<PathBuf>,
    /// The label its own memory holds as what launchd started it
    /// under.
    label: Option<String>,
}

/// What a Mac's kernel tells of one process.
#[derive(Debug)]
pub(in crate::node::asker) struct Told {
    /// The number the kernel gave this process alone, kept through
    /// each program it takes up and given to no other while the
    /// machine runs.
    pub unique: u64,
    /// Whether launchd itself started it: none where the kernel
    /// tells nothing of launchd.
    pub launchds_own: Option<bool>,
    /// The program it runs, a whole path; none where that can't be
    /// read.
    pub program: Option<PathBuf>,
    /// The label its own memory holds as what launchd started it
    /// under; none where it holds none or it can't be read.
    pub label: Option<String>,
}

/// Whether the kernel of the machine whose tools are under `root`
/// tells these of a process: a Mac's does while it tells them of
/// the process that asks here, and so does a stand-in that lays the
/// folder of what its kernel tells. A Mac's is asked once: an
/// update that moves what it writes is read as nothing told of any
/// process, and a node that judged every asker by a number it can't
/// read would refuse them all.
pub(in crate::node) fn tells(root: &Path) -> bool {
    /// Whether this machine's kernel told of this very process.
    static OF_ITSELF: OnceLock<bool> = OnceLock::new();
    if root != Path::new("/") {
        return root.join(KERNEL).is_dir();
    }
    cfg!(target_os = "macos")
        && *OF_ITSELF.get_or_init(|| {
            let told =
                i32::try_from(std::process::id()).is_ok_and(|own| unique(root, own).is_some());
            if !told {
                said!("{UNTOLD_OF_ITSELF}");
            }
            told
        })
}

/// What a node's log says once where a Mac's kernel tells nothing of
/// the node's own process.
const UNTOLD_OF_ITSELF: &str = "this machine's kernel tells nothing of this node's own process, \
                                so the node proves no surface here and takes each connection's \
                                process by its number alone";

/// The number the kernel of the machine whose tools are under `root`
/// gave process `pid` alone, kept through each program it takes up
/// and given to no other while the machine runs: none where it
/// tells nothing of it, as of one that has ended. A process's
/// program and label are not read for it.
pub(in crate::node) fn unique(root: &Path, pid: i32) -> Option<u64> {
    if root == Path::new("/") {
        kernels::unique(pid)
    } else {
        laid(&root.join(KERNEL).join(pid.to_string())).map(|read| read.unique)
    }
}

/// Whether the kernel of the machine whose tools are under `root`
/// tells whose job a process runs in: it does while it tells the
/// job of the process that asks here and the pid version launchd
/// bears. A Mac's is asked once, as [`tells`] asks it and for its
/// reason: a node that judged every asker by a job it can't read
/// would tell none as the person's.
pub(in crate::node::asker) fn tells_jobs(root: &Path) -> bool {
    /// Whether this machine's kernel told them of this very process.
    static OF_ITSELF: OnceLock<bool> = OnceLock::new();
    let told = || {
        let own = i32::try_from(std::process::id()).ok();
        own.is_some_and(|own| job(root, own).is_some()) && began(root, LAUNCHD).is_some()
    };
    if root != Path::new("/") {
        return told();
    }
    cfg!(target_os = "macos")
        && *OF_ITSELF.get_or_init(|| {
            let told = told();
            if !told {
                said!("{JOB_UNTOLD_OF_ITSELF}");
            }
            told
        })
}

/// What a node's log says once where a Mac's kernel tells no job of
/// the node's own process, or nothing of launchd.
const JOB_UNTOLD_OF_ITSELF: &str = "this machine's kernel tells no job of this node's own \
                                    process, or nothing of launchd, so the node tells an \
                                    agent's process here by its forebears alone";

/// The job process `pid` runs in, by the number the kernel of the
/// machine whose tools are under `root` gave that job: none where it
/// tells none of it, as of a process that has ended.
pub(in crate::node::asker) fn job(root: &Path, pid: i32) -> Option<u64> {
    if root == Path::new("/") {
        kernels::job(pid)
    } else {
        laid(&root.join(KERNEL).join(pid.to_string()))?.job
    }
}

/// Those of `pids` that run in the job process `pid` runs in and
/// that launchd itself started, as the kernel of the machine whose
/// tools are under `root` tells both of each: a job's first process,
/// and whatever else launchd put in that job since. None where it
/// tells no job of `pid`, or nothing of launchd. Neither a program
/// nor a label is read for it: the kernel names a program by
/// whichever of its file's names it was last found by, so what
/// judges by these tells each by its listed name.
pub(in crate::node::asker) fn begun_by_launchd(
    root: &Path,
    pid: i32,
    pids: impl IntoIterator<Item = i32>,
) -> Option<Vec<i32>> {
    let its = job(root, pid)?;
    let (launchds, _) = began(root, LAUNCHD)?;
    let begun = |one: &i32| {
        job(root, *one) == Some(its)
            && began(root, *one).is_some_and(|(_, first)| first == launchds)
    };
    Some(pids.into_iter().filter(begun).collect())
}

/// The pid version of process `pid` and the one its first parent
/// bore as it began, as the kernel of the machine whose tools are
/// under `root` tells them.
fn began(root: &Path, pid: i32) -> Option<(u32, u32)> {
    if root == Path::new("/") {
        kernels::began(pid)
    } else {
        laid(&root.join(KERNEL).join(pid.to_string())).map(|read| (read.version, read.first))
    }
}

/// What the kernel of the machine whose tools are under `root`
/// tells of process `pid`: none where it tells nothing of it, as of
/// one that has ended.
pub(in crate::node::asker) fn told(root: &Path, pid: i32) -> Option<Told> {
    let its = read(root, pid)?;
    let launchds_own = read(root, LAUNCHD).map(|launchd| launchd.version == its.first);
    Some(Told {
        unique: its.unique,
        launchds_own,
        program: its.program,
        label: its.label,
    })
}

/// What is read of process `pid`: of the kernel on a machine itself,
/// and of a stand-in's file under any other `root`.
fn read(root: &Path, pid: i32) -> Option<Read> {
    if root == Path::new("/") {
        kernels::read(pid)
    } else {
        laid(&root.join(KERNEL).join(pid.to_string()))
    }
}

/// What a stand-in's `file` tells of its process, a line a fact,
/// its name and then its value: none where there is no such file or
/// a line of it is no fact read here.
fn laid(file: &Path) -> Option<Read> {
    // A stand-in lays a file for each process its kernel tells of,
    // so one that can't be read stands for a process that has ended,
    // which a kernel tells nothing of: a failed read is that nothing.
    let said = fs::read_to_string(file).ok()?;
    let mut read = Read::default();
    for line in said.lines() {
        let (fact, value) = line.split_once(' ')?;
        match fact {
            "unique" => read.unique = value.parse().ok()?,
            "version" => read.version = value.parse().ok()?,
            "first" => read.first = value.parse().ok()?,
            "job" => read.job = Some(value.parse().ok()?),
            "program" => read.program = Some(value.into()),
            "label" => read.label = Some(value.to_owned()),
            _ => return None,
        }
    }
    Some(read)
}

#[cfg(not(target_os = "macos"))]
mod kernels {
    //! No kernel but a Mac's tells these.

    use super::Read;

    /// Nothing, of any process.
    pub(super) const fn read(_pid: i32) -> Option<Read> {
        None
    }

    /// No number, of any process.
    pub(super) const fn unique(_pid: i32) -> Option<u64> {
        None
    }

    /// No job, of any process.
    pub(super) const fn job(_pid: i32) -> Option<u64> {
        None
    }

    /// No pid version, of any process.
    pub(super) const fn began(_pid: i32) -> Option<(u32, u32)> {
        None
    }
}

#[cfg(target_os = "macos")]
mod kernels {
    //! What a Mac's kernel tells of a process, through the calls
    //! [`crate::open_files::macs`] makes of it.

    use std::ffi::{OsString, c_int};
    use std::os::unix::ffi::OsStringExt;
    use std::path::PathBuf;

    use super::Read;
    use crate::open_files::macs;

    /// `PROC_PIDUNIQIDENTIFIERINFO`, the flavour of `proc_pidinfo`
    /// that tells a process's own numbers, of any process.
    const UNIQUE: c_int = 17;

    /// How many bytes `struct proc_uniqidentifierinfo` takes, as XNU
    /// lays it.
    const UNIQUE_SIZE: usize = 56;

    /// `PROC_PIDCOALITIONINFO`, the flavour of `proc_pidinfo` that
    /// tells the coalitions a process runs in, of any process.
    const COALITIONS: c_int = 20;

    /// How many bytes `struct proc_pidcoalitioninfo` takes, as XNU
    /// lays it: the number of the resource coalition, that of the
    /// jetsam coalition and three numbers kept for later.
    const COALITIONS_SIZE: usize = 40;

    /// The longest path `proc_pidpath` writes, and the most it takes
    /// a buffer of: `PROC_PIDPATHINFO_MAXSIZE`.
    const PATH_MOST: usize = 4096;

    /// The most a process's arguments and environment take: a Mac's
    /// `ARG_MAX`.
    const AREA_MOST: usize = 1 << 20;

    /// How the line of a process's environment that holds its label
    /// begins.
    const LABELLED: &[u8] = b"XPC_SERVICE_NAME=";

    /// What the kernel tells of process `pid`: none where it writes
    /// any other count of bytes than the struct takes, so a layout
    /// that moved is read as nothing told.
    pub(super) fn read(pid: i32) -> Option<Read> {
        let (unique, version, first) = numbers(pid)?;
        Some(Read {
            unique,
            version,
            first,
            job: job(pid),
            program: program(pid),
            label: label(pid),
        })
    }

    /// The number the kernel gave process `pid` alone.
    pub(super) fn unique(pid: i32) -> Option<u64> {
        numbers(pid).map(|(unique, ..)| unique)
    }

    /// The pid version of process `pid` and the one its first parent
    /// bore as it began.
    pub(super) fn began(pid: i32) -> Option<(u32, u32)> {
        numbers(pid).map(|(_, version, first)| (version, first))
    }

    /// The job process `pid` runs in, by the number of its resource
    /// coalition, the one launchd makes for each job it starts: none
    /// where the kernel writes any other count of bytes than the
    /// struct takes, so a layout that moved is read as nothing told.
    pub(super) fn job(pid: i32) -> Option<u64> {
        let mut told = [0_u8; COALITIONS_SIZE];
        if macs::told(pid, COALITIONS, &mut told)? != COALITIONS_SIZE {
            return None;
        }
        let (resource, _rest) = told.split_first_chunk::<8>()?;
        Some(u64::from_ne_bytes(*resource))
    }

    /// The numbers the kernel tells of process `pid`: the one it gave
    /// that process alone, its pid version and the pid version its
    /// first parent bore as it began. None where it writes any other
    /// count of bytes than the struct takes.
    fn numbers(pid: i32) -> Option<(u64, u32, u32)> {
        let mut told = [0_u8; UNIQUE_SIZE];
        if macs::told(pid, UNIQUE, &mut told)? != UNIQUE_SIZE {
            return None;
        }
        // The UUID of its main program, the number the kernel gave
        // this process alone, that number of its parent as it last
        // took a program up, its pid version, the pid version its
        // first parent bore as it began, and 16 bytes kept for later.
        let (_uuid, rest) = told.split_first_chunk::<16>()?;
        let (unique, rest) = rest.split_first_chunk::<8>()?;
        let (_parents, rest) = rest.split_first_chunk::<8>()?;
        let (version, rest) = rest.split_first_chunk::<4>()?;
        let (first, _kept) = rest.split_first_chunk::<4>()?;
        Some((
            u64::from_ne_bytes(*unique),
            u32::from_ne_bytes(*version),
            u32::from_ne_bytes(*first),
        ))
    }

    /// The program process `pid` runs, a whole path.
    fn program(pid: i32) -> Option<PathBuf> {
        let mut path = vec![0_u8; PATH_MOST];
        let wrote = macs::program(pid, &mut path)?;
        path.truncate(wrote);
        Some(PathBuf::from(OsString::from_vec(path)))
    }

    /// The label the memory of process `pid` holds as what launchd
    /// started it under.
    fn label(pid: i32) -> Option<String> {
        let mut area = vec![0_u8; AREA_MOST];
        let wrote = macs::named(&[libc::CTL_KERN, libc::KERN_PROCARGS2, pid], &mut area)?;
        area.truncate(wrote);
        labelled(&area)
    }

    /// The label in `area`, a process's arguments and environment as
    /// the kernel copies them out: the count of its arguments, the
    /// path it was started by, the zeros that fill the word, each
    /// argument and then each line of its environment, a zero after
    /// each.
    fn labelled(area: &[u8]) -> Option<String> {
        let (count, rest) = area.split_first_chunk::<4>()?;
        let arguments = usize::try_from(c_int::from_ne_bytes(*count)).ok()?;
        let mut words = rest.split(|byte| *byte == 0);
        words.next()?;
        let mut words = words.skip_while(|word| word.is_empty());
        for _ in 0..arguments {
            words.next()?;
        }
        words
            .take_while(|line| !line.is_empty())
            .find_map(|line| line.strip_prefix(LABELLED))
            .and_then(|label| String::from_utf8(label.to_vec()).ok())
    }
}
