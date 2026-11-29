//! Which processes hold a camera's node, and the programs they are, read
//! from /proc.
//!
//! Long because over half of it is the tests beside it, each over a /proc
//! of its own, which reach its private parts.

use std::cell::OnceCell;
use std::collections::{BTreeSet, HashSet};
use std::ffi::OsStr;
use std::fs;
use std::io::{self, Read};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::MetadataExt;
use std::path::Path;

/// Programs that run a script, so are named by the script instead.
const INTERPRETERS: [&str; 7] = ["bash", "sh", "dash", "perl", "ruby", "node", "python"];
/// How long a name may be, so a line stays a line a person reads.
const LONGEST: usize = 64;
/// The longest name the kernel keeps for a process, and one more for the
/// end it cuts at.
const COMM: usize = 15;

/// A name as a line can carry it: printable, trimmed, and not too long.
pub fn text(raw: &[u8]) -> String {
    String::from_utf8_lossy(raw)
        .trim()
        .chars()
        .map(|c| if c.is_control() { '?' } else { c })
        .take(LONGEST)
        .collect()
}

/// A name without the dot and -wrapped a Nix wrapper puts around it.
pub fn unwrapped(name: &str) -> String {
    name.strip_prefix('.')
        .and_then(|rest| rest.strip_suffix("-wrapped"))
        .unwrap_or(name)
        .to_owned()
}

fn base(path: &[u8]) -> &[u8] {
    Path::new(OsStr::from_bytes(path))
        .file_name()
        .map_or(path, OsStrExt::as_bytes)
}

fn arguments(proc: &Path) -> io::Result<Vec<Vec<u8>>> {
    let line = fs::read(proc.join("cmdline"))?;
    Ok(line
        .split(|byte| *byte == 0)
        .filter(|part| !part.is_empty())
        .map(<[u8]>::to_vec)
        .collect())
}

/// A process's program by its own name, or `?` for one that gives none,
/// since a blank line reads as nobody and its camera would read as off.
pub fn program(proc: &Path) -> io::Result<String> {
    let name = own_name(proc)?;
    Ok(if name.is_empty() {
        "?".to_owned()
    } else {
        name
    })
}

/// A process's program by its own name. The kernel cuts that name at 15
/// characters, so a Nix wrapper's, or one that long, is taken from the
/// executable or the name it was run by. An interpreter is named by the
/// script it runs.
fn own_name(proc: &Path) -> io::Result<String> {
    let name = text(&fs::read(proc.join("comm"))?);
    if INTERPRETERS.contains(&name.trim_end_matches(|c: char| c.is_ascii_digit() || c == '.')) {
        // Its script, the first argument that's a file: not an option, and
        // not the command a -c hands it.
        for argument in arguments(proc)?.iter().skip(1) {
            if argument.starts_with(b"-") {
                if argument == b"-c" {
                    break;
                }
                continue;
            }
            if Path::new(OsStr::from_bytes(argument)).is_file() {
                return Ok(unwrapped(&text(base(argument))));
            }
            break;
        }
        return Ok(name);
    }
    if !name.starts_with('.') && name.chars().count() < COMM {
        return Ok(name);
    }
    let exe = fs::read_link(proc.join("exe"))
        .map(|exe| text(base(exe.as_os_str().as_bytes())))
        .unwrap_or_default();
    // The executable only when it's the same program, not an interpreter.
    let start: String = name.trim_start_matches('.').chars().take(8).collect();
    if !exe.is_empty() && exe.trim_start_matches('.').starts_with(&start) {
        return Ok(unwrapped(&exe));
    }
    if name.starts_with('.') {
        return Ok(unwrapped(&name));
    }
    if let Some(first) = arguments(proc)?.first() {
        let called = unwrapped(&text(base(first)));
        if !called.is_empty() {
            return Ok(called);
        }
    }
    Ok(name)
}

/// Whether a process is in one of the system's units, by its cgroup.
/// A program can take any name, and a person's own manager can start a
/// unit of any name too, but only under user@UID.service; so the unit
/// counts only where the system's manager puts it, as the first part of
/// the path that isn't a slice. Only the unified hierarchy's line is read,
/// since a legacy hierarchy can be shaped by whoever it's delegated to,
/// and a process with no such line, or more than the one the kernel
/// writes, is never left out: naming the relay shows the camera on, while
/// leaving out a reader would show it off. The kernel refuses a newline in
/// a cgroup's name, so a second line is no more than a guard.
pub fn ignored(cgroup: &str, units: &[String]) -> bool {
    let mut unified = cgroup.lines().filter_map(|line| line.strip_prefix("0::/"));
    let (Some(path), None) = (unified.next(), unified.next()) else {
        return false;
    };
    path.split('/')
        .find(|part| {
            part.rsplit_once('.')
                .is_none_or(|(_, kind)| kind != "slice")
        })
        .is_some_and(|part| units.iter().any(|unit| unit == part))
}

/// Whether a process is left out, by what reading its cgroup file gave.
/// It's read as bytes, since a person can name a cgroup of their own with
/// any byte but a slash or a newline; and a file that can't be read names
/// the process rather than leaving it out, as one that has ended fails to
/// be named anyway.
pub fn left_out(cgroup: &io::Result<Vec<u8>>, units: &[String]) -> bool {
    cgroup
        .as_ref()
        .is_ok_and(|text| ignored(&String::from_utf8_lossy(text), units))
}

/// Whether a process's maps still hold the node's buffers, as a reader
/// that closed its descriptor and kept streaming would.
pub fn maps(mapped: &[u8], node: &Path, inode: u64) -> bool {
    mapped.split(|byte| *byte == b'\n').any(|line| {
        let mut fields = line
            .splitn(6, u8::is_ascii_whitespace)
            .filter(|f| !f.is_empty());
        let inode_field = fields.nth(4);
        let path = fields.next().map(<[u8]>::trim_ascii);
        inode_field.and_then(|f| std::str::from_utf8(f).ok()?.parse::<u64>().ok()) == Some(inode)
            && path == Some(node.as_os_str().as_bytes())
    })
}

/// A number an open file's fdinfo gives on the line its label begins,
/// such as `mnt_id:` for the mount it's on or `ino:` for its inode.
fn fdinfo_field(fdinfo: &[u8], label: &[u8]) -> Option<u64> {
    fdinfo
        .split(|byte| *byte == b'\n')
        .find_map(|line| line.strip_prefix(label))
        .and_then(|value| std::str::from_utf8(value).ok()?.trim().parse().ok())
}

/// The most of a process's mountinfo read. A person can make tens of
/// thousands of mounts in a namespace of their own, megabytes of lines,
/// and every process holding a file outside /dev has its mounts looked
/// at on every look, so each read stops here. A desktop's mounts, a
/// sandboxed app's included, take a few kilobytes.
const MOUNTS_MOST: u64 = 256 * 1024;

/// A process's mountinfo, as much of it as the bound reads, cut at its
/// last whole line, so a type cut short is never read as another.
fn mounts_of(proc: &Path) -> Option<Vec<u8>> {
    let mut mounts = Vec::new();
    // A process gone since its descriptors were listed holds no camera
    // now; one alive whose mounts can't be read has its descriptors judged
    // as on mounts it doesn't show, by their inodes (outside_dev).
    fs::File::open(proc.join("mountinfo"))
        .and_then(|file| file.take(MOUNTS_MOST).read_to_end(&mut mounts))
        .ok()?;
    if mounts.len() as u64 == MOUNTS_MOST {
        let whole = mounts
            .iter()
            .rposition(|byte| *byte == b'\n')
            .map_or(0, |end| end + 1);
        mounts.truncate(whole);
    }
    Some(mounts)
}

/// The filesystem type of a mount, by its id, as a process's mountinfo
/// says: the id is a line's first field, and the type is the first field
/// after the lone dash that ends the optional ones, before the source,
/// which whoever mounts it names as they like. A path there has its
/// spaces escaped, so splitting at spaces never cuts one.
fn mount_type(mountinfo: &[u8], id: u64) -> Option<&[u8]> {
    mountinfo.split(|byte| *byte == b'\n').find_map(|line| {
        let mut fields = line.split(|byte| *byte == b' ');
        let own: u64 = std::str::from_utf8(fields.next()?).ok()?.parse().ok()?;
        if own != id {
            return None;
        }
        fields.skip_while(|field| *field != b"-").nth(1)
    })
}

/// Whether a link names a file the kernel made for itself on a mount no
/// process shows: a memfd or shared memory segment, which the kernel says
/// is deleted, or a dma-buf. Its inode is counted apart from devtmpfs's,
/// so it may match the node's while being nothing like it, and a long-lived
/// one would name a compositor or a browser the camera's holder for good.
/// A camera's node is never deleted short of root, who could hide a reader
/// anyway, so no bound node is taken for one.
fn kernels_own(link: &[u8]) -> bool {
    link.ends_with(b" (deleted)") || link.starts_with(b"/dmabuf:")
}

/// What a link outside /dev may be, by what the kernel says of its
/// descriptor and of the process's mounts, never by the file.
enum Outside {
    /// On a devtmpfs mount, so it may be the node bound there, which its
    /// device says.
    Devtmpfs,
    /// On a mount the process doesn't show, with the node's inode.
    Unshown,
    /// Not the node.
    Not,
}

/// What a link outside /dev may be. The mounts are read the first time a
/// process needs them, and kept for its other descriptors.
///
/// A descriptor on a mount the process's mountinfo doesn't show, past the
/// bound or not there at all, was opened on a mount the process can't
/// see: one it unmounted lazily once it had the node open, or one in
/// another namespace whose process handed the descriptor on over a
/// socket. Either is how a reader would hide a camera it holds, so such a
/// descriptor counts as the node whenever its fdinfo's inode is the
/// node's, failing closed: a held camera never reads as off, and the
/// worst a stray file whose inode happens to match can do is say a camera
/// held that isn't. Its device isn't asked, since that asks its
/// filesystem, and one on a FUSE mount whose server hangs would hang the
/// watch for good, its camera's file then never naming a reader again;
/// the inode in fdinfo is the kernel's own, asked of nobody.
fn outside_dev(
    proc: &Path,
    fd: &OsStr,
    inode: u64,
    mountinfo: &OnceCell<Option<Vec<u8>>>,
) -> Outside {
    // A descriptor closed or a process gone since its link was read holds
    // no camera now, just as one skipped for its link is.
    let Some(fdinfo) = fs::read(proc.join("fdinfo").join(fd)).ok() else {
        return Outside::Not;
    };
    let Some(id) = fdinfo_field(&fdinfo, b"mnt_id:") else {
        return Outside::Not;
    };
    let kind = mountinfo
        .get_or_init(|| mounts_of(proc))
        .as_deref()
        .and_then(|mounts| mount_type(mounts, id));
    match kind {
        Some(b"devtmpfs") => Outside::Devtmpfs,
        None if fdinfo_field(&fdinfo, b"ino:") == Some(inode) => Outside::Unshown,
        Some(_) | None => Outside::Not,
    }
}

/// Whether a process has the node open, under any name: a by-id link,
/// /dev/videoN, or the node bound anywhere else. A process in a mount
/// namespace of its own, as a sandboxed app is, still reads as /dev, its
/// own namespace's path. A link outside /dev is followed only when the
/// kernel puts its descriptor on a devtmpfs mount, as a bind of the node
/// is: a user namespace can't make a device node, and a tmpfs it mounts
/// can't hold one that opens, so devtmpfs is the one place a camera's
/// node comes from. Which mount it is comes from the descriptor's fdinfo
/// and the process's mountinfo, read only for such a link, rather than
/// from the file itself, since one on a network or FUSE filesystem that
/// hangs would hang the watch for every camera; one on a mount the
/// process doesn't show counts by its inode, as `outside_dev` says. A
/// socket, pipe or other link that isn't a path can't be a bound node, so
/// it's never asked, which keeps a process holding thousands of them as
/// cheap to walk as before; nor is a file the kernel made for itself, as
/// `kernels_own` says. A link too long for the kernel to say is still a
/// path, so a reader binding the node deeper than that is judged by its
/// mount as any other is. A descriptor whose fdinfo can't be read is
/// skipped, as one that's closed is.
fn holds(proc: &Path, device: u64, inode: u64) -> io::Result<bool> {
    let mountinfo = OnceCell::new();
    for fd in fs::read_dir(proc.join("fd"))? {
        let fd = fd?;
        let path = fd.path();
        let by_mount = match fs::read_link(&path) {
            Ok(link) => {
                let link = link.as_os_str().as_bytes();
                if link.starts_with(b"/dev/") {
                    false
                } else if link.starts_with(b"/") && !kernels_own(link) {
                    true
                } else {
                    continue;
                }
            }
            Err(error) if error.kind() == io::ErrorKind::InvalidFilename => true,
            Err(_) => continue,
        };
        if by_mount {
            match outside_dev(proc, &fd.file_name(), inode, &mountinfo) {
                Outside::Devtmpfs => {}
                Outside::Unshown => return Ok(true),
                Outside::Not => continue,
            }
        }
        if fs::metadata(&path).is_ok_and(|status| status.rdev() == device) {
            return Ok(true);
        }
    }
    Ok(false)
}

/// The programs holding the node, and their processes. It fails when the
/// node has gone, or when it or /proc can't be read; a process can end at
/// any point while it's read, and whatever it does, it costs only itself.
pub fn holders(
    node: &Path,
    units: &[String],
    before: &HashSet<u32>,
) -> io::Result<(BTreeSet<String>, HashSet<u32>)> {
    holders_in(Path::new("/proc"), node, units, before)
}

/// The programs holding the node, and their processes, as the process
/// folder given has them, so a test can walk a folder it made.
fn holders_in(
    proc_root: &Path,
    node: &Path,
    units: &[String],
    before: &HashSet<u32>,
) -> io::Result<(BTreeSet<String>, HashSet<u32>)> {
    let status = fs::metadata(node)?;
    let own = std::process::id();
    let mut names = BTreeSet::new();
    let mut pids = HashSet::new();
    for entry in fs::read_dir(proc_root)?.flatten() {
        let Some(pid) = entry
            .file_name()
            .to_str()
            .and_then(|n| n.parse::<u32>().ok())
        else {
            continue;
        };
        if pid == own {
            continue;
        }
        let proc = entry.path();
        let found = (|| -> io::Result<Option<String>> {
            let mut held = holds(&proc, status.rdev(), status.ino())?;
            if !held && before.contains(&pid) {
                held = maps(&fs::read(proc.join("maps"))?, node, status.ino());
            }
            if !held || left_out(&fs::read(proc.join("cgroup")), units) {
                return Ok(None);
            }
            program(&proc).map(Some)
        })();
        if let Ok(Some(name)) = found {
            names.insert(name);
            pids.insert(pid);
        }
    }
    Ok((names, pids))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_is_one_printable_line_of_a_readable_length() {
        assert_eq!(text(b" zoom\n"), "zoom");
        assert_eq!(text(b"a\nb\xff"), "a?b\u{fffd}");
        assert_eq!(text(&[b'x'; 100]).len(), LONGEST);
    }

    #[test]
    fn a_nix_wrapper_is_named_for_what_it_wraps() {
        assert_eq!(unwrapped(".firefox-wrapped"), "firefox");
        assert_eq!(unwrapped("firefox-wrapped"), "firefox-wrapped");
        assert_eq!(unwrapped(".hidden"), ".hidden");
    }

    /// Holds each cgroup file to whether its process is left out, with
    /// the relay's unit ignored.
    fn each_left_out(cases: &[(&str, bool)]) {
        each_left_out_of(&["stand-in.service"], cases);
    }

    /// Holds each cgroup file, read as the watch reads it, to whether its
    /// process is left out with these units ignored.
    fn each_left_out_of(units: &[&str], cases: &[(&str, bool)]) {
        let units: Vec<String> = units.iter().map(|&unit| unit.to_owned()).collect();
        for (cgroup, out) in cases {
            assert_eq!(
                left_out(&Ok(cgroup.as_bytes().to_vec()), &units),
                *out,
                "whether {cgroup:?} is left out"
            );
        }
    }

    #[test]
    fn only_a_system_unit_in_the_cgroup_path_is_ignored() {
        each_left_out(&[
            ("0::/system.slice/stand-in.service\n", true),
            ("0::/system.slice/stand-in.service/relay\n", true),
            ("0::/a.slice/a-b.slice/stand-in.service\n", true),
            ("0::/user.slice/user-1000.slice/app.slice/x.scope\n", false),
            ("0::/system.slice/stand-in.service.d\n", false),
        ]);
    }

    #[test]
    fn a_unit_a_person_starts_by_the_same_name_is_not_ignored() {
        // Anyone can run systemd-run --user --unit=stand-in.service, or
        // make a cgroup by that name in the subtree their manager is given.
        let user = "0::/user.slice/user-1000.slice/user@1000.service";
        each_left_out(&[
            (&format!("{user}/app.slice/stand-in.service\n"), false),
            (&format!("{user}/stand-in.service\n"), false),
            (
                &format!("{user}/app.slice/x.service/stand-in.service\n"),
                false,
            ),
            ("0::/system.slice/x.service/stand-in.service\n", false),
        ]);
    }

    #[test]
    fn only_the_unified_hierarchy_says_a_unit() {
        each_left_out(&[
            ("1:name=systemd:/system.slice/stand-in.service\n", false),
            (
                "1:name=systemd:/user.slice\n0::/system.slice/stand-in.service\n",
                true,
            ),
            // The kernel writes one unified line, so a file with two
            // says nothing trustworthy, whichever way round they are.
            (
                "0::/user.slice/x.scope\n0::/system.slice/stand-in.service\n",
                false,
            ),
            (
                "0::/system.slice/stand-in.service\n0::/user.slice/x.scope\n",
                false,
            ),
        ]);
    }

    #[test]
    fn a_process_in_no_unit_is_never_left_out() {
        // Only root can put a process straight in a slice, or at the root,
        // but either has no unit to leave out, even with its slice named.
        let slices = ["stand-in.service", "system.slice", "user-1000.slice"];
        each_left_out_of(
            &slices,
            &[
                ("0::/system.slice/x.service\n", false),
                ("0::/\n", false),
                ("0::/system.slice\n", false),
                ("0::/user.slice/user-1000.slice\n", false),
                ("", false),
            ],
        );
    }

    #[test]
    fn a_cgroup_file_that_isnt_text_or_cant_be_read_leaves_out_only_the_relay() {
        let units = ["stand-in.service".to_owned()];
        let user = b"0::/user.slice/user-1000.slice/user@1000.service";
        let odd = Ok([&user[..], b"/\xff/stand-in.service\n"].concat());
        assert!(
            !left_out(&odd, &units),
            "a cgroup named with a byte that isn't text is named"
        );
        let gone = Err(io::Error::from(io::ErrorKind::NotFound));
        assert!(
            !left_out(&gone, &units),
            "a cgroup file that can't be read is named"
        );
        let relay = Ok(b"0::/system.slice/stand-in.service/\xff\n".to_vec());
        assert!(
            left_out(&relay, &units),
            "a relay's own odd cgroup is still left out"
        );
    }

    #[test]
    fn a_mapping_counts_only_by_the_nodes_inode_and_path() {
        let maps_text = b"7f00-7f10 rw-s 00000000 00:06 812 /dev/video0\n\
            7f10-7f20 r-xp 00000000 103:02 55 /usr/lib/libc.so\n";
        assert!(
            maps(maps_text, Path::new("/dev/video0"), 812),
            "a mapping of the node by its path and inode wasn't counted"
        );
        assert!(
            !maps(maps_text, Path::new("/dev/video0"), 55),
            "a mapping with the node's path but another inode was counted"
        );
        assert!(
            !maps(maps_text, Path::new("/dev/video1"), 812),
            "a mapping with the node's inode but another path was counted"
        );
    }

    #[test]
    fn this_process_is_named_by_its_own_program() {
        let named = program(Path::new("/proc/self")).unwrap();
        assert_ne!(named, "");
        assert!(
            !named.contains('\n'),
            "the program's name kept its newline: {named:?}"
        );
    }

    #[test]
    fn a_process_that_gives_no_name_is_still_named() {
        let proc = std::env::temp_dir().join(format!("holders-nameless-{}", std::process::id()));
        fs::create_dir_all(&proc).unwrap();
        for comm in ["\n", " \n"] {
            fs::write(proc.join("comm"), comm).unwrap();
            fs::write(proc.join("cmdline"), "").unwrap();
            assert_eq!(program(&proc).unwrap(), "?", "a comm of {comm:?}");
        }
        fs::remove_dir_all(&proc).unwrap();
    }

    /// An empty process folder of the test's own, named by its case, so
    /// tests that run at once never share one. One a failed run left is
    /// cleared first.
    fn fake_proc(case: &str) -> std::path::PathBuf {
        let name = format!("holders-{case}-{}", std::process::id());
        let root = std::env::temp_dir().join(name);
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        root
    }

    /// A process named reader in the fake folder, whose descriptor 3 links
    /// to what it holds, and whose cgroup file holds the bytes given, or is
    /// missing when there are none.
    fn fake_process(root: &Path, pid: u32, held: &Path, cgroup: Option<&[u8]>) {
        let proc = root.join(pid.to_string());
        fs::create_dir_all(proc.join("fd")).unwrap();
        fs::write(proc.join("comm"), "reader\n").unwrap();
        fs::write(proc.join("cmdline"), "").unwrap();
        std::os::unix::fs::symlink(held, proc.join("fd/3")).unwrap();
        if let Some(cgroup) = cgroup {
            fs::write(proc.join("cgroup"), cgroup).unwrap();
        }
    }

    /// The inode of /dev/null, which stands in for the camera's node.
    fn nodes_inode() -> u64 {
        fs::metadata("/dev/null").unwrap().ino()
    }

    /// What a fake process's fdinfo says of its descriptor 3: the mount
    /// it's on, by id, and its inode.
    fn fake_fdinfo(root: &Path, pid: u32, mount: u64, inode: u64) {
        let proc = root.join(pid.to_string());
        fs::create_dir_all(proc.join("fdinfo")).unwrap();
        let fdinfo = format!("pos:\t0\nflags:\t0100000\nmnt_id:\t{mount}\nino:\t{inode}\n");
        fs::write(proc.join("fdinfo/3"), fdinfo).unwrap();
    }

    /// The mount a fake process's descriptor 3 is on, mount 42, with an
    /// inode that isn't the node's, and the process's mountinfo saying that
    /// mount is of the kind given, or no mountinfo when there's none. A
    /// devtmpfs mount whose id starts with the same digits comes first, so
    /// only the whole id finds it. Each mount's source differs from its
    /// type, and mount 42's names devtmpfs unless it is one, as anyone
    /// mounting a tmpfs may name it, so only the type is read as the kind.
    fn fake_mount(root: &Path, pid: u32, kind: Option<&str>) {
        fake_fdinfo(root, pid, 42, nodes_inode() + 1);
        if let Some(kind) = kind {
            let source = if kind == "devtmpfs" {
                "udev"
            } else {
                "devtmpfs"
            };
            let mounts = format!(
                "421 1 0:5 / /dev rw,nosuid shared:2 - devtmpfs udev rw,mode=755\n\
                 42 421 0:5 /video0 /home/someone/v rw,nosuid shared:2 - {kind} {source} rw\n"
            );
            let proc = root.join(pid.to_string());
            fs::write(proc.join("mountinfo"), mounts).unwrap();
        }
    }

    /// A link outside /dev, in the fake folder, that leads to /dev/null, so
    /// following it finds the camera's device as a bind of its node would.
    fn bound(root: &Path) -> std::path::PathBuf {
        let outside = root.join("video0");
        std::os::unix::fs::symlink("/dev/null", &outside).unwrap();
        outside
    }

    /// What a walk of the fake folder names as holding /dev/null, with the
    /// stand-in unit the one left out. The folder is removed after, even
    /// when the walk fails. The walk follows descriptor links and compares
    /// devices, so /dev/null stands in for a camera and none is ever opened.
    fn walked(root: &Path) -> (BTreeSet<String>, HashSet<u32>) {
        walked_after(root, &HashSet::new())
    }

    /// What a walk of the fake folder names, as walked does, when the
    /// processes given held the camera at the walk before, so their maps
    /// are read too.
    fn walked_after(root: &Path, before: &HashSet<u32>) -> (BTreeSet<String>, HashSet<u32>) {
        let units = ["stand-in.service".to_owned()];
        let found = holders_in(root, Path::new("/dev/null"), &units, before);
        fs::remove_dir_all(root).unwrap();
        found.unwrap()
    }

    #[test]
    fn a_process_whose_cgroup_file_isnt_text_is_named() {
        // A person can name a cgroup of their own with a byte that isn't
        // text, and skipping its reader would show a camera in use as off.
        let root = fake_proc("not-text");
        let user = b"0::/user.slice/user-1000.slice/user@1000.service";
        let cgroup = [&user[..], b"/\xff/stand-in.service\n"].concat();
        fake_process(&root, 4_000_001, Path::new("/dev/null"), Some(&cgroup));
        let (names, pids) = walked(&root);
        assert_eq!(
            names,
            BTreeSet::from(["reader".to_owned()]),
            "a reader whose cgroup file isn't text is named"
        );
        assert_eq!(pids, HashSet::from([4_000_001]), "its process is seen");
    }

    #[test]
    fn a_process_with_no_cgroup_file_is_named() {
        let root = fake_proc("no-cgroup");
        fake_process(&root, 4_000_001, Path::new("/dev/null"), None);
        let (names, pids) = walked(&root);
        assert_eq!(
            names,
            BTreeSet::from(["reader".to_owned()]),
            "a reader whose cgroup file can't be read is named"
        );
        assert_eq!(pids, HashSet::from([4_000_001]), "its process is seen");
    }

    #[test]
    fn a_process_in_a_left_out_unit_is_not_named() {
        // A reader beside it shows the walk saw the folder, so the relay's
        // absence is its unit's doing.
        let root = fake_proc("left-out");
        let null = Path::new("/dev/null");
        let relay = b"0::/system.slice/stand-in.service\n";
        let reader = b"0::/user.slice/user-1000.slice\n";
        fake_process(&root, 4_000_001, null, Some(relay));
        fake_process(&root, 4_000_002, null, Some(reader));
        let (_, pids) = walked(&root);
        assert_eq!(
            pids,
            HashSet::from([4_000_002]),
            "only the process outside the stand-in unit is seen"
        );
    }

    #[test]
    fn a_node_bound_outside_dev_from_devtmpfs_is_named() {
        // A person can bind the camera's node anywhere in a mount namespace
        // of their own, and missing its reader would show a camera in use
        // as off.
        let root = fake_proc("bound");
        let outside = bound(&root);
        let cgroup = b"0::/user.slice/user-1000.slice\n";
        fake_process(&root, 4_000_001, &outside, Some(cgroup));
        fake_mount(&root, 4_000_001, Some("devtmpfs"));
        let (names, pids) = walked(&root);
        assert_eq!(
            names,
            BTreeSet::from(["reader".to_owned()]),
            "a reader of a node bound outside /dev is named"
        );
        assert_eq!(pids, HashSet::from([4_000_001]), "its process is seen");
    }

    #[test]
    fn a_link_outside_dev_on_another_kind_of_mount_is_not_named() {
        // The link leads to /dev/null, so the device alone would match; only
        // its mount's kind leaves it out. A reader beside it shows the walk
        // saw the folder.
        let root = fake_proc("other-mount");
        let outside = bound(&root);
        let cgroup = b"0::/user.slice/user-1000.slice\n";
        fake_process(&root, 4_000_001, &outside, Some(cgroup));
        fake_mount(&root, 4_000_001, Some("tmpfs"));
        fake_process(&root, 4_000_002, Path::new("/dev/null"), Some(cgroup));
        let (_, pids) = walked(&root);
        assert_eq!(
            pids,
            HashSet::from([4_000_002]),
            "only the process whose link is under /dev is seen"
        );
    }

    #[test]
    fn a_descriptor_whose_mount_cant_be_read_is_skipped_without_failing_the_walk() {
        // Each link leads to /dev/null, so following one would name its
        // process. The odd processes have no fdinfo, the even ones no
        // mountinfo and an inode that isn't the node's; the ones that held
        // the camera before still map it, and are named only if skipping
        // the link left their walk going.
        let root = fake_proc("unreadable-mount");
        let outside = bound(&root);
        let cgroup = b"0::/user.slice/user-1000.slice\n";
        let inode = fs::metadata("/dev/null").unwrap().ino();
        let mapped = format!("7f00-7f10 rw-s 00000000 00:06 {inode} /dev/null\n");
        for pid in 4_000_001..=4_000_004 {
            fake_process(&root, pid, &outside, Some(cgroup));
        }
        fake_mount(&root, 4_000_002, None);
        fake_mount(&root, 4_000_004, None);
        for pid in [4_000_003, 4_000_004] {
            fs::write(root.join(pid.to_string()).join("maps"), &mapped).unwrap();
        }
        let (_, pids) = walked_after(&root, &HashSet::from([4_000_003, 4_000_004]));
        assert_eq!(
            pids,
            HashSet::from([4_000_003, 4_000_004]),
            "only the processes that still map the camera are seen"
        );
    }

    #[test]
    fn a_descriptor_that_isnt_a_path_is_never_asked_its_mount() {
        // The descriptor reads as a pipe's, as most of a process's do, not
        // as a path, on a devtmpfs mount. In the fake folder that name leads
        // on, through a folder beside the descriptors that isn't one, to
        // /dev/null, so following it would name the process. Only leaving a
        // link that isn't a path unasked keeps it out.
        let root = fake_proc("not-a-path");
        let cgroup = b"0::/user.slice/user-1000.slice\n";
        fake_process(&root, 4_000_001, Path::new("pipe:[1]/x"), Some(cgroup));
        fake_mount(&root, 4_000_001, Some("devtmpfs"));
        let beside = root.join("4000001/fd/pipe:[1]");
        fs::create_dir(&beside).unwrap();
        std::os::unix::fs::symlink("/dev/null", beside.join("x")).unwrap();
        fake_process(&root, 4_000_002, Path::new("/dev/null"), Some(cgroup));
        let (_, pids) = walked(&root);
        assert_eq!(
            pids,
            HashSet::from([4_000_002]),
            "only the process whose link is under /dev is seen"
        );
    }

    #[test]
    fn a_descriptor_on_a_mount_its_process_doesnt_show_counts_by_its_inode() {
        // A reader that lazily unmounted the node it bound, or was handed
        // it from another namespace, holds it on a mount its mountinfo
        // doesn't show. Each link leads nowhere, so asking its device would
        // name neither; only the inode in fdinfo names the first, and the
        // second, with another inode, shows an unshown mount alone isn't
        // taken for the camera.
        let root = fake_proc("unshown-mount");
        let gone = root.join("gone/video0");
        let cgroup = b"0::/user.slice/user-1000.slice\n";
        let mounts = "421 1 0:5 / /dev rw,nosuid shared:2 - devtmpfs udev rw,mode=755\n";
        for (pid, inode) in [(4_000_001, nodes_inode()), (4_000_002, nodes_inode() + 1)] {
            fake_process(&root, pid, &gone, Some(cgroup));
            fake_fdinfo(&root, pid, 7, inode);
            fs::write(root.join(pid.to_string()).join("mountinfo"), mounts).unwrap();
        }
        let (names, pids) = walked(&root);
        assert_eq!(
            names,
            BTreeSet::from(["reader".to_owned()]),
            "a reader holding the node on a mount it doesn't show wasn't named"
        );
        assert_eq!(
            pids,
            HashSet::from([4_000_001]),
            "only the process whose descriptor has the node's inode is seen"
        );
    }

    #[test]
    fn a_file_the_kernel_made_for_itself_isnt_taken_for_the_node() {
        // A memfd, a shared memory segment and a dma-buf each sit on a
        // mount no process shows, with inodes counted apart from
        // devtmpfs's, so each here carries the node's. Their links say what
        // they are, so none is taken for the camera.
        let root = fake_proc("kernels-own");
        let cgroup = b"0::/user.slice/user-1000.slice\n";
        let mounts = "421 1 0:5 / /dev rw,nosuid shared:2 - devtmpfs udev rw,mode=755\n";
        let links = [
            "/memfd:wayland-shm (deleted)",
            "/SYSV00000000 (deleted)",
            "/dmabuf:",
        ];
        for (pid, link) in (4_000_011..).zip(links) {
            fake_process(&root, pid, Path::new(link), Some(cgroup));
            fake_fdinfo(&root, pid, 7, nodes_inode());
            fs::write(root.join(pid.to_string()).join("mountinfo"), mounts).unwrap();
        }
        let (names, _) = walked(&root);
        assert!(
            names.is_empty(),
            "a file the kernel made for itself was taken for the camera: {names:?}"
        );
    }

    #[test]
    fn a_mountinfo_is_read_only_up_to_its_bound() {
        use std::fmt::Write as _;
        // Both descriptors are on a devtmpfs mount, mount 42, whose line
        // comes past the bound, and both links lead to /dev/null, so a read
        // of the whole mountinfo would name both by their device. Cut at the
        // bound, the mount isn't shown, so only the first, with the node's
        // inode, is named.
        let root = fake_proc("bounded-mounts");
        let outside = bound(&root);
        let cgroup = b"0::/user.slice/user-1000.slice\n";
        let mut mounts = String::new();
        let mut id = 100_000;
        while mounts.len() as u64 <= MOUNTS_MOST {
            writeln!(
                mounts,
                "{id} 421 0:9 / /home/someone/m{id} rw shared:9 - tmpfs none rw"
            )
            .unwrap();
            id += 1;
        }
        mounts.push_str("42 421 0:5 /video0 /home/someone/v rw shared:2 - devtmpfs udev rw\n");
        for (pid, inode) in [(4_000_001, nodes_inode()), (4_000_002, nodes_inode() + 1)] {
            fake_process(&root, pid, &outside, Some(cgroup));
            fake_fdinfo(&root, pid, 42, inode);
            fs::write(root.join(pid.to_string()).join("mountinfo"), &mounts).unwrap();
        }
        let (_, pids) = walked(&root);
        assert_eq!(
            pids,
            HashSet::from([4_000_001]),
            "a mount past the bound of its process's mountinfo was read"
        );
    }
}
