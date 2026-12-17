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
///
/// It holds the watched disks, the folders a watch looks up, the
/// state and the places a watched disk left, and so no more than
/// the config names, one, and the mounts its folders lay on. A
/// path another program hands the guard is noted nowhere, though
/// the guard learns its disk as it is asked: noted, those would
/// grow for as long as the guard runs.
#[derive(Default)]
pub(in crate::daemon) struct Lay {
    /// The path each watched disk is watched at.
    disks: BTreeSet<PathBuf>,
    /// Each folder the last watch found, by its disk's path.
    folders: BTreeMap<PathBuf, PathBuf>,
    /// The guard's state and the path of its disk.
    state: Option<(PathBuf, PathBuf)>,
    /// The paths a disk was watched at and none is now. A disk
    /// watched at one again is said to be: its going was said, and
    /// unsaid, the log's last word on a place the status shows was
    /// that its disk is watched no longer.
    went: BTreeSet<PathBuf>,
}

impl Lay {
    /// Notes the folders this watch found `under` each watched
    /// disk, in place of what the watch before found. A watch
    /// looks up every folder, and holds one it can't look up
    /// under the disk it last lay on, so a folder it hands under
    /// no disk is one it found gone, or on a disk it watches no
    /// longer: kept as noted, that folder was said on a silent
    /// disk its lookup never reached. The state is no folder of
    /// a watch's, and is kept while its disk is watched still.
    /// Answers the places a disk is watched at again: those the
    /// watch before, or one before it, watched a disk at and the
    /// last watched none. A place one disk left as another came
    /// was never without one, and is none of them.
    pub(in crate::daemon) fn watched<'a>(
        &mut self,
        disks: impl Iterator<Item = (&'a Path, &'a BTreeSet<PathBuf>)>,
    ) -> Vec<PathBuf> {
        let before = std::mem::take(&mut self.disks);
        self.folders.clear();
        for (disk, under) in disks {
            self.disks.insert(disk.to_owned());
            let lay = under.iter().map(|folder| (folder.clone(), disk.to_owned()));
            self.folders.extend(lay);
        }
        let watched = &self.disks;
        self.state = (self.state.take()).filter(|(_, disk)| watched.contains(disk));
        let left = before.into_iter().filter(|disk| !watched.contains(disk));
        self.went.extend(left);
        let back: Vec<PathBuf> = self.went.intersection(watched).cloned().collect();
        self.went.retain(|disk| !watched.contains(disk));
        back
    }

    /// Notes that the guard's state lies on the watched disk at
    /// `disk`, or on none the guard watches.
    pub(in crate::daemon) fn lies_on(&mut self, state: &Path, disk: Option<&Path>) {
        self.state = disk.map(|disk| (state.to_owned(), disk.to_owned()));
    }

    /// The watched disk an asking of `path` is of, where that is
    /// known. A folder's or the state's is the disk it was noted
    /// on, and a watched disk's own path, looked up, is that
    /// disk's. A room is asked of a disk by the path it is
    /// watched at, which is its own whatever is noted of that
    /// path: a disk may be named by a folder since found on
    /// another.
    fn disk<'a>(&'a self, (path, asking): (&'a Path, Asking)) -> Option<&'a Path> {
        let watched = self.disks.contains(path).then_some(path);
        let state = (self.state.as_ref()).filter(|(state, _)| state == path);
        let noted = (self.folders.get(path)).or(state.map(|(_, disk)| disk));
        let noted = noted.map(PathBuf::as_path);
        if asking == Asking::Room {
            watched.or(noted)
        } else {
            noted.or(watched)
        }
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
    // link leads onto a disk is on it. A folder noted nowhere
    // is on no disk that is known, and a watched disk's own path,
    // looked up, is that disk's. A disk named by a folder since
    // found on another disk is measured as itself: read by the
    // folder's note, its measure was of the other disk.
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
        let (named, other) = (Path::new("/srv/a"), Path::new("/srv/b"));
        let mut by_folder = Lay::default();
        by_folder.watched([(named, &under(&["/srv/b"])), (data, &under(&["/srv/a"]))].into_iter());
        let named_by_a_folder = [
            by_folder.shared((named, space), (other, folder)).is_some(),
            by_folder.shared((named, folder), (data, space)).is_some(),
        ];
        assert_eq!(
            (
                [
                    shared(("/", space), ("/home/x", folder)),
                    shared(("/", space), ("/var/cache", folder)),
                    shared(("/data", space), ("/home/x", folder)),
                    shared(("/", space), ("/nix/store", space)),
                    shared(("/", space), ("/data", space)),
                    shared(("/", space), ("/srv/unseen", folder)),
                    shared(("/srv/unseen", folder), ("/srv/unseen", Asking::Write)),
                    shared(("/data", folder), ("/home/x", folder)),
                ],
                named_by_a_folder
            ),
            (
                [
                    None,
                    Some(PathBuf::from("/")),
                    Some(PathBuf::from("/data")),
                    Some(PathBuf::from("/")),
                    None,
                    None,
                    Some(PathBuf::from("/srv/unseen")),
                    Some(PathBuf::from("/data")),
                ],
                [true, true]
            ),
            "a folder was said on the root disk for lying under its path, or one \
             last found on a disk wasn't said on it; or a measure of a path found \
             on a disk wasn't of that disk; or two disks, or a folder found \
             nowhere, shared one; or two askings of one path didn't; or a watched \
             disk's own path, looked up, wasn't that disk's; or a disk named by a \
             folder since found on another wasn't measured as itself, or that \
             folder wasn't said on the disk it was found on"
        );
    }

    // A watch notes anew where each folder lies: one it found on
    // another disk is on that disk, and one it handed under none,
    // found gone, is on none. Kept as noted, a folder a link no
    // longer leads onto a disk was said on it for as long as the
    // disk was watched. The state a probe found is kept while
    // its disk is watched, let go when a probe finds it on a
    // disk watched nowhere, and when its disk is watched no
    // longer.
    #[test]
    fn a_watch_notes_each_folder_anew_and_keeps_the_state_of_a_disk_watched_still() {
        let (data, home) = (Path::new("/data"), Path::new("/home"));
        let state = Path::new("/data/state");
        let known = |lay: &Lay, path: &str, disk: &Path| {
            let asked = (Path::new(path), Asking::Write);
            lay.shared(asked, (disk, Asking::Room)).is_some()
        };
        let mut lay = Lay::default();
        let (builds, mine) = (under(&["/data/builds", "/srv/moved"]), under(&["/home/x"]));
        lay.watched([(data, &builds), (home, &mine)].into_iter());
        lay.lies_on(state, Some(data));
        let (left, moved) = (under(&[]), under(&["/home/x", "/srv/moved"]));
        lay.watched([(data, &left), (home, &moved)].into_iter());
        let after = [
            known(&lay, "/data/builds", data),
            known(&lay, "/srv/moved", data),
            known(&lay, "/srv/moved", home),
            known(&lay, "/data/state", data),
        ];
        lay.lies_on(state, None);
        let elsewhere = known(&lay, "/data/state", data);
        lay.lies_on(state, Some(data));
        lay.watched([(home, &moved)].into_iter());
        let unwatched = known(&lay, "/data/state", data);
        assert_eq!(
            (after, elsewhere, unwatched),
            ([false, false, true, true], false, false),
            "a watch kept a folder it found gone as on its old disk, or one it \
             found on another disk as on the old one, or didn't note it on the \
             new; or let go the state though its disk is watched still; or a \
             probe that found the state on no watched disk left it noted; or \
             the state was kept as on a disk no longer watched"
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

    // A place a disk left is answered as one is watched there again,
    // at that watch and at none after, however many watches it lay
    // unwatched: the log said its disk went, and says it is back. A
    // place watched all along is never answered, whichever disk of
    // the guard's answers there.
    #[test]
    fn a_place_a_disk_left_is_answered_once_as_one_is_watched_there_again() {
        let (data, home) = (Path::new("/data"), Path::new("/home"));
        let none = BTreeSet::new();
        let watches: [&[&Path]; 5] = [
            &[data, home],
            &[home],
            &[home],
            &[data, home],
            &[data, home],
        ];
        let mut lay = Lay::default();
        let back: Vec<Vec<PathBuf>> = watches
            .iter()
            .map(|disks| lay.watched(disks.iter().map(|disk| (*disk, &none))))
            .collect();
        let again: Vec<Vec<PathBuf>> = vec![
            Vec::new(),
            Vec::new(),
            Vec::new(),
            vec![data.to_owned()],
            Vec::new(),
        ];
        assert_eq!(
            back, again,
            "a place a disk left wasn't answered once, at the watch a disk was watched \
             there again, or a place watched all along was answered"
        );
    }
}
