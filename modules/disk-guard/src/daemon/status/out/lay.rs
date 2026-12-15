//! Which watched disk each folder the step asks lay on at its last
//! watch, for what a step says as it goes out behind the
//! heartbeat's thread.

use super::Asking;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

/// The watched disk each folder lay on at the step's last watch,
/// by that disk's path, and the guard's state where a pass's probe
/// found its disk. A step that goes out behind the heartbeat's
/// thread says whether what it asks is of the disk that thread is
/// out on (`Out::followed`). Told by the two paths alone, every
/// folder was said to lie on a silent disk mounted at the root,
/// whichever disk held it, and none that a link led onto one was.
#[derive(Default)]
pub(in crate::daemon) struct Lay(BTreeMap<PathBuf, PathBuf>);

impl Lay {
    /// Notes the folders this watch found `under` each watched
    /// disk. What was noted of a path this watch didn't find is
    /// kept where its disk is watched still: a folder that can't
    /// be looked up is held to lie where it last did, and the
    /// guard's state is no source's folder.
    pub(in crate::daemon) fn watched<'a>(
        &mut self,
        disks: impl Iterator<Item = (&'a Path, &'a BTreeSet<PathBuf>)>,
    ) {
        let (mut lay, mut watched) = (BTreeMap::new(), BTreeSet::new());
        for (disk, under) in disks {
            watched.insert(disk);
            lay.extend(under.iter().map(|folder| (folder.clone(), disk.to_owned())));
        }
        for (folder, disk) in std::mem::take(&mut self.0) {
            if watched.contains(disk.as_path()) {
                lay.entry(folder).or_insert(disk);
            }
        }
        self.0 = lay;
    }

    /// Notes that `path` lies on the watched disk at `disk`.
    pub(in crate::daemon) fn lies_on(&mut self, path: &Path, disk: &Path) {
        self.0.insert(path.to_owned(), disk.to_owned());
    }

    /// The watched disk an asking of `path` is of, where that is
    /// known: the disk the path was noted on, or the path itself
    /// where its room is asked, as a disk's is by its own path.
    fn disk<'a>(&'a self, (path, asking): (&'a Path, Asking)) -> Option<&'a Path> {
        let noted = self.0.get(path).map(PathBuf::as_path);
        noted.or((asking == Asking::Room).then_some(path))
    }

    /// The disk two askings are both of, where they are known to
    /// be of one: the path itself where they ask the same, and
    /// nothing where either's disk is unknown, as a folder's is
    /// before the guard's first watch ends. Unknown is said as
    /// beside, which holds whichever disk the folder lies on.
    pub(in crate::daemon) fn shared<'a>(
        &'a self,
        one: (&'a Path, Asking),
        other: (&'a Path, Asking),
    ) -> Option<&'a Path> {
        if one.0 == other.0 {
            return Some(one.0);
        }
        let disk = self.disk(one)?;
        (self.disk(other) == Some(disk)).then_some(disk)
    }
}

#[cfg(test)]
mod tests {
    use super::{Asking, Lay};
    use crate::daemon::status::out::By;
    use std::collections::BTreeSet;
    use std::path::{Path, PathBuf};

    fn under(folders: &[&str]) -> BTreeSet<PathBuf> {
        folders.iter().map(PathBuf::from).collect()
    }

    // Two askings are of one disk by where the step last found
    // each, not by their paths: with the root disk silent a
    // folder on a disk of its own is beside it, and a folder a
    // link leads onto a disk is on it. The room of a path noted
    // nowhere is that path's own, and a folder noted nowhere is
    // on no disk that is known.
    #[test]
    fn two_askings_share_a_disk_by_where_each_was_last_found() {
        let (root, data) = (Path::new("/"), Path::new("/data"));
        let (on_root, on_data) = (under(&["/var/cache", "/nix/store"]), under(&["/home/x"]));
        let mut lay = Lay::default();
        lay.watched([(root, &on_root), (data, &on_data)].into_iter());
        let (folder, space) = (Asking::Place, Asking::Room);
        let shared = |one: (&str, Asking), other: (&str, Asking)| {
            let shared = lay.shared((Path::new(one.0), one.1), (Path::new(other.0), other.1));
            shared.map(Path::to_owned)
        };
        assert_eq!(
            [
                shared(("/", space), ("/home/x", folder)),
                shared(("/", space), ("/var/cache", folder)),
                shared(("/data", space), ("/home/x", folder)),
                shared(("/", space), ("/nix/store", space)),
                shared(("/", space), ("/data", space)),
                shared(("/", space), ("/srv/unseen", folder)),
                shared(("/srv/unseen", folder), ("/srv/unseen", Asking::Write)),
            ],
            [
                None,
                Some(PathBuf::from("/")),
                Some(PathBuf::from("/data")),
                Some(PathBuf::from("/")),
                None,
                None,
                Some(PathBuf::from("/srv/unseen")),
            ],
            "a folder was said on the root disk for lying under its path, or one \
             last found on a disk wasn't said on it; or a measure of a path found \
             on a disk wasn't of that disk; or two disks, or a folder found \
             nowhere, shared one; or two askings of one path didn't"
        );
    }

    // A watch keeps what was noted of a path it didn't find,
    // where that path's disk is watched still, and lets go what
    // lay on a disk watched no longer. Let go at every watch, the
    // state a probe had found, and a folder that failed its
    // lookup, were of no known disk from the next step on.
    #[test]
    fn a_watch_keeps_what_it_didnt_find_only_of_disks_watched_still() {
        let (data, home) = (Path::new("/data"), Path::new("/home"));
        let (builds, mine) = (under(&["/data/builds"]), under(&["/home/x"]));
        let mut lay = Lay::default();
        lay.watched([(data, &builds), (home, &mine)].into_iter());
        lay.lies_on(Path::new("/data/state"), data);
        lay.watched([(data, &under(&[]))].into_iter());
        let noted = [
            ("/data/builds", data),
            ("/data/state", data),
            ("/home/x", home),
        ];
        let known = noted.map(|(path, disk)| {
            let asked = (Path::new(path), Asking::Write);
            lay.shared(asked, (disk, Asking::Room)).is_some()
        });
        assert_eq!(
            known,
            [true, true, false],
            "a watch that didn't find a folder, or the state, let go what was \
             noted of it though its disk is watched still; or kept a folder as \
             on a disk no longer watched"
        );
    }

    // What the step says as it goes out behind the heartbeat's
    // thread is told by what the guard itself noted at its watch.
    // Told by a note nothing wrote into, a folder on the silent
    // disk was said beside it for as long as the guard ran.
    #[test]
    fn a_step_out_behind_the_heartbeats_thread_is_told_by_what_the_guard_noted() {
        let home = tempfile::tempdir().unwrap();
        let mut guard = crate::daemon::tests::watching(home.path());
        let tick = crate::clock::Tick {
            wall: 0.0,
            monotonic: 0.0,
            suspended: 0.0,
            boot: String::new(),
        };
        guard.watch(&tick);
        let (disk, folder) = (guard.watched.values())
            .find_map(|disk| Some((disk.path.clone(), disk.under.first()?.clone())))
            .unwrap();
        let mut beaten = guard.beaten.lock().unwrap();
        let out = beaten.begins(&disk, 100.0, By::Heartbeat);
        let said = beaten.steps((&folder, Asking::Place), 110.0);
        assert!(
            out && said.as_ref().is_some_and(|said| {
                said.contains(&format!(" looks up {} on it: ", folder.display()))
            }),
            "a step that looks up a folder its watch found on the disk the heartbeat's \
             thread is out on didn't say the folder is on it: {said:?}"
        );
    }
}
