//! What a disk first watched is named by, and what backs it: each
//! worked out from looks handed in, so the step that makes them
//! holds each as out under the name it asks.

use crate::WARNING_LEVEL;
use std::io;
use std::path::{Path, PathBuf};

/// The pool the image `file` lies on, which the disk of the pool
/// `device` that lives in it, watched through the folder `path`,
/// frees as it frees its own, as `lookup` says it of the file:
/// none where that is the disk's own pool. An image that can't be
/// looked up backs nothing the guard counts for as long as the
/// disk is watched, and the line to say of it is the error:
/// unsaid, the disk's passes freed a disk the guard never weighed,
/// with nothing to tell why.
pub(super) fn backed_by(
    (path, file): (&Path, &Path),
    device: u64,
    lookup: impl Fn(&Path) -> io::Result<u64>,
) -> Result<Option<u64>, String> {
    let backing = lookup(file).map_err(|error| {
        format!(
            "{WARNING_LEVEL}disk-guard: the image {} that the disk of {} lives in couldn't \
             be looked up, so for as long as that disk is watched what it frees is counted \
             for it alone: {error}",
            crate::quoted(file),
            crate::said(path)
        )
    })?;
    Ok((backing != device).then_some(backing))
}

/// Where the filesystem holding the folder `real`, the pool
/// `device`, is mounted: the highest directory above it still on
/// that pool as `lookup` says each, which is how a person knows the
/// disk, so a Btrfs pool is named by its topmost mount rather than
/// by whichever subvolume a source lies in. `real` names the folder
/// with every link in its path followed.
fn mounted(real: &Path, device: u64, lookup: impl Fn(&Path) -> io::Result<u64>) -> PathBuf {
    let mut top = real.to_owned();
    while let Some(above) = top.parent()
        && lookup(above).is_ok_and(|above| above == device)
    {
        top = above.to_owned();
    }
    top
}

/// What the disk `device` of the folder `path` is named by, where
/// `real` is that folder with its links followed, and the line to
/// say where that name may lie below the disk's mount: the name
/// stays for as long as the disk is watched, and what the guard
/// remembers of the disk is kept under it.
///
/// It is where the disk is mounted (`mounted`), walked up from
/// where the links lead, which is asked first where it isn't the
/// folder itself: links followed twice may lead to two places,
/// and a walk up from the second names the disk by a directory
/// of another. The folder names its own disk, and that is said,
/// where its links can't be followed, where what they lead to
/// can't be looked up or isn't on the disk, and where the walk
/// ends at a name no line says as it is (`crate::sayable`) though
/// the folder's own can be said: that name is whoever made the
/// link's to give. A look above that fails ends the walk below
/// the mount, which is said too, whichever names the disk.
pub(super) fn named(
    path: &Path,
    real: io::Result<PathBuf>,
    device: u64,
    lookup: impl Fn(&Path) -> io::Result<u64>,
) -> (PathBuf, Option<String>) {
    let below = |name: &Path, why: String| {
        let name = crate::said(name);
        format!(
            "{WARNING_LEVEL}disk-guard: {name} names its disk, whose mount may lie above it: {why}"
        )
    };
    let unread = |asked: &Path, error: &io::Error| {
        format!("{} couldn't be looked up: {error}", crate::said(asked))
    };
    let by_folder = |why: String| (path.to_owned(), Some(below(path, why)));
    let real = match real {
        Ok(real) => real,
        Err(error) => return by_folder(format!("its links couldn't be followed: {error}")),
    };
    let led = (real != path).then(|| lookup(&real));
    match led {
        None => {}
        Some(Ok(on)) if on == device => {}
        Some(Ok(_)) => {
            let leads = crate::said(&real);
            return by_folder(format!("its links lead to {leads}, which isn't on it"));
        }
        Some(Err(error)) => return by_folder(unread(&real, &error)),
    }
    let failed = std::cell::Cell::new(None);
    let at = mounted(&real, device, |above| {
        let looked = lookup(above);
        if let Err(error) = &looked {
            failed.set(Some(unread(above, error)));
        }
        looked
    });
    if crate::sayable(path) && !crate::sayable(&at) {
        let ended = crate::quoted(&at);
        let failed = failed.take().map(|failed| format!(": {failed}"));
        return by_folder(format!(
            "the walk up from where its links lead ended at {ended}, a name no line says \
             as it is{}",
            failed.unwrap_or_default()
        ));
    }
    let line = failed.take().map(|failed| below(&at, failed));
    (at, line)
}

#[cfg(test)]
mod tests {
    use super::{backed_by, mounted, named};
    use std::io;
    use std::path::{Path, PathBuf};

    // A disk is named by the topmost directory above its folder
    // still on it, each asked once and in turn: the walk ends
    // below the first on another disk, below the first that
    // can't be looked up, and at the root, past which nothing is
    // asked. Run on past another disk's directory, a pool was
    // named by a mount of another's.
    #[test]
    fn a_disk_is_named_by_the_topmost_directory_above_its_folder_still_on_it() {
        let real = Path::new("/mnt/pool/home/cache");
        let walk = |answers: &dyn Fn(&Path) -> io::Result<u64>| {
            let asked = std::cell::RefCell::new(Vec::new());
            let top = mounted(real, 7, |above| {
                asked.borrow_mut().push(above.to_owned());
                answers(above)
            });
            (top, asked.into_inner())
        };
        let other = walk(&|above| Ok(if above == Path::new("/mnt") { 8 } else { 7 }));
        let failed = walk(&|above| match above.to_str() {
            Some("/mnt/pool") => Err(io::Error::other("stale")),
            _ => Ok(7),
        });
        let paths = |paths: &[&str]| paths.iter().map(PathBuf::from).collect::<Vec<_>>();
        let above = paths(&["/mnt/pool/home", "/mnt/pool", "/mnt", "/"]);
        assert_eq!(
            [other, failed, walk(&|_| Ok(7))],
            [
                (PathBuf::from("/mnt/pool"), above[..3].to_vec()),
                (PathBuf::from("/mnt/pool/home"), above[..2].to_vec()),
                (PathBuf::from("/"), above.clone()),
            ],
            "a disk wasn't named by the directory below the first above its folder \
             that lies on another disk, or that can't be looked up, or by the root \
             where every directory above is on it; or a directory was asked twice, \
             out of turn, or past where the walk ends"
        );
    }

    // A disk that lives in an image frees the disk its image
    // lies on, which is asked of the image and no other path. One
    // on the disk's own pool backs nothing, and one that can't be
    // looked up backs nothing that is counted, with a line that
    // names it and the folder its disk is watched through, and
    // says for how long and why: swallowed, the guard freed a
    // disk it never weighed and nothing told of it.
    #[test]
    fn a_disks_image_backs_it_by_the_pool_the_image_itself_lies_on() {
        let (folder, image) = (Path::new("/builds"), Path::new("/var/lib/builds\n.img"));
        let asked = std::cell::RefCell::new(Vec::new());
        let backs = |answer: io::Result<u64>| {
            let answer = std::cell::Cell::new(Some(answer));
            backed_by((folder, image), 7, |file| {
                asked.borrow_mut().push(file.to_owned());
                answer.take().unwrap()
            })
        };
        let unread = backs(Err(io::Error::other("stale")));
        let warns = crate::WARNING_LEVEL;
        assert_eq!(
            (unread, backs(Ok(8)), backs(Ok(7)), asked.into_inner()),
            (
                Err(format!(
                    "{warns}disk-guard: the image \"/var/lib/builds\\n.img\" that the disk \
                     of /builds lives in couldn't be looked up, so for as long as that \
                     disk is watched what it frees is counted for it alone: stale"
                )),
                Ok(Some(8)),
                Ok(None),
                vec![image.to_owned(); 3]
            ),
            "an image that couldn't be looked up wasn't said as one, by its name on \
             one line, with the folder its disk is watched through, for how long and \
             why; or one on another pool didn't back its disk by that pool, or one on \
             the disk's own did; or another path than the image was asked"
        );
    }

    /// What a disk numbered 7 is named by through the folder
    /// `path` whose links lead to `real`, or can't be followed
    /// where that is none, each look answered by `answers`: its
    /// name, the line said of it past its opening words, and each
    /// path looked up, in turn.
    fn naming(
        path: &str,
        real: Option<&str>,
        answers: fn(&str) -> io::Result<u64>,
    ) -> (String, Option<String>, Vec<String>) {
        let asked = std::cell::RefCell::new(Vec::new());
        let real = real
            .map(PathBuf::from)
            .ok_or_else(|| io::Error::other("looped"));
        let (at, line) = named(Path::new(path), real, 7, |look| {
            let look = look.to_str().unwrap();
            asked.borrow_mut().push(look.to_owned());
            answers(look)
        });
        let opens = format!("{}disk-guard: ", crate::WARNING_LEVEL);
        let past = |line: String| match line.strip_prefix(&opens) {
            Some(past) => past.to_owned(),
            None => panic!("{line:?} doesn't open as a warning of the guard's"),
        };
        let line = line.map(past);
        (at.to_str().unwrap().to_owned(), line, asked.into_inner())
    }

    /// What `naming` answers for a disk named `at`, with `line`
    /// said of it, after the looks `asked`.
    fn read(at: &str, line: Option<&str>, asked: &[&str]) -> (String, Option<String>, Vec<String>) {
        let asked = asked.iter().map(|look| (*look).to_owned()).collect();
        (at.to_owned(), line.map(str::to_owned), asked)
    }

    // A folder with no link in its path is asked once, by the
    // watch, and never again here: the walk begins above it. One
    // with links has the place they lead to asked before the walk
    // above that, since links followed twice may lead to two
    // places. And the name is judged where the walk ends: judged
    // where it begins, a folder whose links lead through a name
    // no line says, on a disk mounted above it, lost its mount's
    // name for its own. A folder whose own name no line says has
    // no better name to fall back to, so its mount names its disk
    // whatever the mount's name: fallen back all the same, a
    // folder with no link was said to have links that lead off.
    #[test]
    fn a_disk_is_named_by_its_mount_walked_up_from_where_its_folders_links_lead() {
        let all = |_: &str| Ok(7);
        let mount = |look: &str| Ok(if look == "/" { 8 } else { 7 });
        assert_eq!(
            [
                naming("/data/scratch", Some("/data/scratch"), mount),
                naming("/home/link", Some("/data/led"), mount),
                naming("/home/link", Some("/data/o\ndd/led"), mount),
                naming("/data/o\ndd", Some("/data/o\ndd"), all),
                naming("/da\nta/x", Some("/da\nta/x"), mount)
            ],
            [
                read("/data", None, &["/data", "/"]),
                read("/data", None, &["/data/led", "/data", "/"]),
                read(
                    "/data",
                    None,
                    &["/data/o\ndd/led", "/data/o\ndd", "/data", "/"]
                ),
                read("/", None, &["/data", "/"]),
                read("/da\nta", None, &["/da\nta", "/"])
            ],
            "a disk wasn't named by its mount with nothing said: through a folder with \
             no link, asked again or not walked above; through one whose links lead \
             onto the disk, that place not asked before the walk; through one whose \
             links lead through a name holding a line break, below a mount a line can \
             say; or through a folder whose own name holds a line break, whether its \
             mount's does or not"
        );
    }

    // The folder names its own disk wherever the walk can't be
    // trusted to end at the disk's mount, and each is said, since
    // the name stays for as long as the disk is watched and what
    // the guard remembers of the disk is kept under it: links
    // that can't be followed, a place they lead to that can't be
    // looked up or lies off the disk, and a walk that ends at a
    // name whoever made the link chose that no line says as it
    // is. Walked up all the same, the disk was named by a
    // directory of another, or a name holding a line break wrote
    // a line of its own; and unsaid, a disk began without its
    // rest and nothing told why.
    #[test]
    fn a_folder_names_its_own_disk_and_says_so_where_its_links_lead_nowhere_sure() {
        let by_folder = |why: &str, asked: &[&str]| {
            let below = "/home/link names its disk, whose mount may lie above it: ";
            read("/home/link", Some(&format!("{below}{why}")), asked)
        };
        let stale = |_: &str| Err(io::Error::other("stale"));
        let broken = |look: &str| Ok(if look == "/" { 8 } else { 7 });
        assert_eq!(
            [
                naming("/home/link", None, |_| Ok(7)),
                naming("/home/link", Some("/data/led"), stale),
                naming("/home/link", Some("/data/led"), |_| Ok(8)),
                naming("/home/link", Some("/da\nta/led"), broken)
            ],
            [
                by_folder("its links couldn't be followed: looped", &[]),
                by_folder("/data/led couldn't be looked up: stale", &["/data/led"]),
                by_folder(
                    "its links lead to /data/led, which isn't on it",
                    &["/data/led"]
                ),
                by_folder(
                    "the walk up from where its links lead ended at \"/da\\nta\", a name no \
                     line says as it is",
                    &["/da\nta/led", "/da\nta", "/"]
                )
            ],
            "a folder didn't name its own disk, or didn't say so with why, or asked \
             more than it needed: where its links couldn't be followed, where the \
             place they lead to couldn't be looked up, where that place lies off the \
             disk, or where the walk ended at a name holding a line break"
        );
    }

    // Each name a line of a disk's naming says is another's to
    // give: the folder's by whoever wrote the settings, and where
    // its links lead by whoever made them. One holding a line
    // break is quoted wherever it is said: the folder that names
    // its disk, the place that isn't on it, the place or the
    // directory that failed its lookup, and where a walk ended.
    // Said as it is, any of them wrote a line of its own. A look
    // that fails before a walk ends at such a name is said with
    // it, since the name alone doesn't tell why the walk ended
    // there.
    #[test]
    fn each_name_a_line_of_a_disks_naming_says_is_quoted_where_it_holds_a_line_break() {
        let below = "names its disk, whose mount may lie above it:";
        let stale = |_: &str| Err(io::Error::other("stale"));
        let ended = |look: &str| match look {
            "/" => Err(io::Error::other("stale")),
            _ => Ok(7),
        };
        assert_eq!(
            [
                naming("/ho\nme/link", None, stale).1,
                naming("/home/link", Some("/da\nta/led"), |_| Ok(8)).1,
                naming("/home/link", Some("/da\nta/led"), stale).1,
                naming("/home/link", Some("/da\nta/led"), ended).1
            ]
            .map(Option::unwrap_or_default),
            [
                format!("\"/ho\\nme/link\" {below} its links couldn't be followed: looped"),
                format!("/home/link {below} its links lead to \"/da\\nta/led\", which isn't on it"),
                format!("/home/link {below} \"/da\\nta/led\" couldn't be looked up: stale"),
                format!(
                    "/home/link {below} the walk up from where its links lead ended at \
                     \"/da\\nta\", a name no line says as it is: / couldn't be looked up: stale"
                )
            ],
            "a name holding a line break was said as it is, or not at all: a folder \
             that names its own disk, a place its links lead to that isn't on the \
             disk or that failed its lookup, or where a walk ended; or a look that \
             failed before a walk ended at such a name went unsaid"
        );
    }

    // A look above that fails ends the walk below the mount, and
    // the line names where the walk ended, which is the disk's
    // name from then on, and the directory that failed: named by
    // the folder, or by where its links lead, the line pointed at
    // a place the status doesn't show.
    #[test]
    fn a_walk_a_failed_look_ends_is_said_by_where_it_ended_and_what_failed() {
        let ended = naming(
            "/home/link",
            Some("/mnt/pool/home/cache"),
            |look| match look {
                "/mnt" => Err(io::Error::other("stale")),
                _ => Ok(7),
            },
        );
        let line = "/mnt/pool names its disk, whose mount may lie above it: /mnt couldn't be \
                    looked up: stale";
        let asked = [
            "/mnt/pool/home/cache",
            "/mnt/pool/home",
            "/mnt/pool",
            "/mnt",
        ];
        assert_eq!(
            ended,
            read("/mnt/pool", Some(line), &asked),
            "a walk that climbed two directories and then failed didn't name the disk \
             by the last that answered, or didn't say so with the directory that \
             failed and why, or asked on past it"
        );
    }
}
