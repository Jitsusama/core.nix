//! What Linux says of each process, read from `/proc`: what it has in
//! hand as Nix reads its runtime roots, and what it runs, where it stands,
//! the files it holds and when it started.

use std::ffi::OsString;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// `PF_KTHREAD` in a process's flags: a kernel thread, which holds no files.
const PF_KTHREAD: u64 = 0x0020_0000;

/// What each process under `proc` has in hand, as Nix reads its runtime
/// roots: its program, its folder, its descriptors' files and its maps',
/// with its command line and environment whole. What can't be read is
/// left out, and nothing is when `proc` can't be listed.
pub fn hands(proc: &Path) -> Vec<crate::held::Hand> {
    let Ok(entries) = fs::read_dir(proc) else {
        return Vec::new();
    };
    let numbered = |name: &std::ffi::OsStr| {
        let name = name.to_string_lossy();
        !name.is_empty() && name.bytes().all(|byte| byte.is_ascii_digit())
    };
    entries
        .filter_map(Result::ok)
        .filter(|entry| numbered(&entry.file_name()))
        .map(|entry| hand(&entry.path()))
        .collect()
}

/// What the process at `process` has in hand.
fn hand(process: &Path) -> crate::held::Hand {
    let mut files: Vec<PathBuf> = ["exe", "cwd"]
        .iter()
        .filter_map(|link| fs::read_link(process.join(link)).ok())
        .collect();
    if let Ok(fds) = fs::read_dir(process.join("fd")) {
        files.extend(
            fds.filter_map(Result::ok)
                .filter_map(|fd| fs::read_link(fd.path()).ok()),
        );
    }
    // A mapping's file is the line's last field, after five others.
    if let Ok(maps) = fs::read_to_string(process.join("maps")) {
        files.extend(
            maps.lines()
                .filter_map(|line| line.splitn(6, ' ').nth(5).map(str::trim_start))
                .map(PathBuf::from),
        );
    }
    let texts = ["cmdline", "environ"]
        .iter()
        // One barred to this account, or gone since the listing, is left
        // out, as all that can't be read is.
        .filter_map(|text| fs::read(process.join(text)).ok())
        .collect();
    crate::held::Hand { files, texts }
}

/// Every process `/proc` shows, but kernel threads and zombies. A process
/// that exits mid-scan is left out. One whose cwd, files or maps are hidden,
/// as another account's are, reads as unreadable rather than as idle.
///
/// # Errors
///
/// `Interrupted` once a stop waits, since a scan of a busy desktop takes
/// seconds and systemd gives the guard five: what it was judging for is
/// then kept or put back, as anything whose use can't be judged is.
pub fn processes(proc: &Path) -> io::Result<Vec<crate::activity::Process>> {
    let mut all = Vec::new();
    for entry in fs::read_dir(proc)? {
        let entry = entry?;
        if crate::commands::stop_waiting() {
            return Err(io::Error::new(io::ErrorKind::Interrupted, "stopping"));
        }
        let Some(pid) = entry
            .file_name()
            .to_str()
            .and_then(|name| name.parse().ok())
        else {
            continue;
        };
        if let Some(process) = process(&entry.path(), pid) {
            all.push(process);
        }
    }
    Ok(all)
}

/// The processes among `pids` that `/proc` shows, read as `processes`
/// reads each. One that's gone, a kernel thread or a zombie is left out.
///
/// # Errors
///
/// `Interrupted` once a stop waits, as `processes` gives it.
pub fn named(proc: &Path, pids: &[u32]) -> io::Result<Vec<crate::activity::Process>> {
    let mut all = Vec::new();
    for &pid in pids {
        if crate::commands::stop_waiting() {
            return Err(io::Error::new(io::ErrorKind::Interrupted, "stopping"));
        }
        all.extend(process(&proc.join(pid.to_string()), pid));
    }
    Ok(all)
}

/// When process `pid` started, in clock ticks since boot, or none when it's
/// gone or a zombie, which holds no files. Its stat is anybody's to read.
pub fn started(proc: &Path, pid: u32) -> Option<u64> {
    let stat = told(proc.join(pid.to_string()).join("stat"))?;
    let (_, fields) = stat_fields(&stat)?;
    if fields.first() == Some(&"Z") {
        return None;
    }
    fields.get(19)?.parse().ok()
}

/// What `/proc` tells of a process in the file at `path`, or none when
/// it won't read. A process's name is any bytes it chose, cut at fifteen
/// wherever that falls, so the file is read as bytes: held to text, a
/// process named outside it would read as gone and hold nothing.
fn told(path: PathBuf) -> Option<String> {
    // Anybody may read a stat or a status, so one that won't read is its
    // process gone since it was listed or asked of.
    Some(String::from_utf8_lossy(&fs::read(path).ok()?).into_owned())
}

/// A stat's name and its fields from the state (the third) on, so field n
/// is at n - 3. The name sits in parentheses and may hold any of them.
fn stat_fields(stat: &str) -> Option<(&str, Vec<&str>)> {
    let (open, close) = (stat.find('(')?, stat.rfind(')')?);
    Some((
        stat.get(open + 1..close)?,
        stat.get(close + 1..)?.split_whitespace().collect(),
    ))
}

/// One process, or none when it's gone, a kernel thread or a zombie.
fn process(dir: &Path, pid: u32) -> Option<crate::activity::Process> {
    use std::os::unix::ffi::OsStrExt;
    let stat = told(dir.join("stat"))?;
    let (name, fields) = stat_fields(&stat)?;
    let name = name.to_owned();
    let flags: u64 = fields.get(6)?.parse().ok()?;
    if fields.first() == Some(&"Z") || flags & PF_KTHREAD != 0 {
        return None;
    }
    let start_ticks = fields.get(19)?.parse().ok()?;
    let status = told(dir.join("status"))?;
    let uid = status
        .lines()
        .find_map(|line| line.strip_prefix("Uid:"))
        .and_then(|ids| ids.split_whitespace().next())
        .and_then(|id| id.parse().ok())?;

    let words = |bytes: Vec<u8>| -> Vec<OsString> {
        bytes
            .split(|&byte| byte == 0)
            .filter(|word| !word.is_empty())
            .map(|word| std::ffi::OsStr::from_bytes(word).to_owned())
            .collect()
    };
    // Without words is one gone since its stat was read, whose folder
    // then won't read either, so it counts as unreadable below.
    let cmdline = fs::read(dir.join("cmdline")).map(words).unwrap_or_default();
    // Barred where the folder, files and maps are, which `readable` says.
    let env = fs::read(dir.join("environ"))
        .map(words)
        .unwrap_or_default()
        .into_iter()
        .filter_map(|pair| {
            let bytes = pair.as_bytes();
            let equals = bytes.iter().position(|&byte| byte == b'=')?;
            let key = std::ffi::OsStr::from_bytes(&bytes[..equals]);
            crate::activity::kept(key.as_bytes()).then(|| {
                (
                    key.to_owned(),
                    std::ffi::OsStr::from_bytes(&bytes[equals + 1..]).to_owned(),
                )
            })
        })
        .collect();

    let cwd = fs::read_link(dir.join("cwd"));
    let exe = fs::read_link(dir.join("exe")).ok();
    let files = fs::read_dir(dir.join("fd")).map(|fds| {
        let mut files: Vec<PathBuf> = fds
            .filter_map(|fd| fs::read_link(fd.ok()?.path()).ok())
            .filter(|target| target.is_absolute())
            .collect();
        files.sort();
        files.dedup();
        files
    });
    // Sorted to drop repeats, as the files are: a browser maps thousands of
    // regions of hundreds of files, and looking each up in what was kept
    // so far took a third of a scan of 1,900 processes on 12 November.
    let maps = fs::read_to_string(dir.join("maps")).map(|text| {
        let mut maps: Vec<PathBuf> = text.lines().filter_map(mapped_path).collect();
        maps.sort();
        maps.dedup();
        maps
    });
    let readable = cwd.is_ok() && files.is_ok() && maps.is_ok();
    // Barred as the files are, or gone: what it wrote is then not known,
    // which isn't nought.
    let write_bytes = fs::read_to_string(dir.join("io")).ok().and_then(|io| {
        io.lines()
            .find_map(|line| line.strip_prefix("write_bytes:")?.trim().parse().ok())
    });
    // Gone since its stat was read, it's in no group that's known.
    let cgroup = fs::read_to_string(dir.join("cgroup"))
        .ok()
        .and_then(|text| {
            text.lines()
                .find_map(|line| line.strip_prefix("0::").map(str::to_owned))
        });
    Some(crate::activity::Process {
        pid,
        uid,
        start_ticks,
        name,
        exe,
        cwd: cwd.ok(),
        cmdline,
        env,
        files: files.unwrap_or_default(),
        maps: maps.unwrap_or_default(),
        readable,
        write_bytes,
        cgroup,
    })
}

/// The file a line of `/proc/<pid>/maps` maps, if it maps one. The path is
/// everything after the fifth field, spaces and all, less the kernel's
/// " (deleted)" for a file since unlinked.
fn mapped_path(line: &str) -> Option<PathBuf> {
    let mut rest = line;
    for _ in 0..5 {
        rest = rest.trim_start();
        rest = &rest[rest.find(' ')?..];
    }
    let path = rest.trim_start();
    let path = path.strip_suffix(" (deleted)").unwrap_or(path);
    path.starts_with('/').then(|| PathBuf::from(path))
}
