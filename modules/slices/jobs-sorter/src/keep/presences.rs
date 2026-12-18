//! Reads the mesh's presence folder, one file for each session, reading
//! again only the files written since the last look.
//!
//! Every look once read and parsed every file of the folder, which holds
//! one for each session there has been since the harness last cleared it:
//! on 18 December that was a twelfth of the sorter's time, for a folder
//! where a few files change in a minute. Each file is kept as it read
//! while it stands as it did.
//!
//! Finding which were written was then the cost: the folder listed and
//! each file asked when it was written, 533 of them on 18 December, at
//! every look. So the folder is watched (`src/wrote.rs`), and a look asks
//! only the files the kernel named since the last. The folder is listed
//! whole when it is first read, where the kernel can't name them, as with
//! a folder that can't be watched, and every [`LISTED`] looks, so a file
//! the kernel never named is found that many looks on at most.

use std::collections::{BTreeMap, HashSet};
use std::ffi::{OsString, c_int};
use std::fs;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};

use super::{Presence, presence};
use crate::wrote::Wrote;

/// What says a file stands as it was read: when it was last written, in
/// seconds and the nanoseconds past them, how long it is, and which file
/// it is, since one written beside it and moved over it is another.
type Stands = (i64, i64, u64, u64);

/// The presences as they were last read, so a look reads only the files
/// written since.
#[derive(Debug)]
pub struct Presences {
    /// Each file as it stood when read, with what it read as, in the
    /// order of their paths, so two that name one process are always
    /// said in the same order.
    files: BTreeMap<PathBuf, (Stands, Option<Presence>)>,
    /// What the kernel names of the folder, or none where it gives no
    /// watch.
    wrote: Option<Wrote>,
    /// The folder watched, and what its names are taken by.
    watched: Option<(PathBuf, c_int)>,
    /// How many looks are left before the folder is listed whole.
    due: u32,
}

/// How many looks go by before the folder is listed whole whatever the
/// kernel named: a minute of them, at one every fifth pass.
pub const LISTED: u32 = 12;

impl Default for Presences {
    fn default() -> Self {
        Self {
            files: BTreeMap::new(),
            wrote: Wrote::new(),
            watched: None,
            due: 0,
        }
    }
}

impl Presences {
    /// Every presence in `dir`, passing over what isn't one: each file as
    /// an earlier look read it while it stands as it did then, and read
    /// now otherwise. One that has gone is forgotten.
    pub fn read(&mut self, dir: &Path) -> Vec<Presence> {
        let said = self.named(dir);
        self.due = self.due.saturating_sub(1);
        match said {
            Some(names) if self.due > 0 => {
                for name in names {
                    self.ask(dir.join(name));
                }
            }
            _ => {
                // A folder that can't be listed, as one not made yet,
                // holds no presence.
                let listed: HashSet<PathBuf> = fs::read_dir(dir)
                    .into_iter()
                    .flatten()
                    .filter_map(Result::ok)
                    .map(|entry| entry.path())
                    .collect();
                self.files.retain(|path, _| listed.contains(path));
                for path in listed {
                    self.ask(path);
                }
                self.due = LISTED;
            }
        }
        self.files
            .values()
            .filter_map(|(_, read)| read.clone())
            .collect()
    }

    /// The files the kernel named in `dir` since the last look, or none
    /// where it can't name them all: the folder is newly watched, can't
    /// be, or was removed, or the kernel dropped what it had to say.
    fn named(&mut self, dir: &Path) -> Option<HashSet<OsString>> {
        let wrote = self.wrote.as_mut()?;
        wrote.drain();
        let names = self
            .watched
            .as_ref()
            .filter(|(folder, _)| folder == dir)
            .and_then(|(_, watched)| wrote.take(*watched));
        if names.is_none() {
            // Watched before it is listed, so a file written as it is
            // listed is named at the next look.
            self.watched = wrote.watch(dir).map(|watched| (dir.to_owned(), watched));
            if let Some((_, watched)) = &self.watched {
                wrote.take(*watched);
            }
        }
        names
    }

    /// Reads the file at `path` where it is a presence's and doesn't
    /// stand as it was last read, and forgets one that has gone.
    fn ask(&mut self, path: PathBuf) {
        if path.extension().is_none_or(|ext| ext != "json") {
            return;
        }
        // One that can't be asked has gone since it was named or listed.
        let Ok(file) = fs::metadata(&path) else {
            self.files.remove(&path);
            return;
        };
        let stands = (file.mtime(), file.mtime_nsec(), file.size(), file.ino());
        if self
            .files
            .get(&path)
            .is_some_and(|(stood, _)| *stood == stands)
        {
            return;
        }
        // One that can't be read, or holds no presence, is passed over
        // until it is written again.
        let read = fs::read_to_string(&path)
            .ok()
            .and_then(|text| presence(&text));
        self.files.insert(path, (stands, read));
    }
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, SystemTime};

    use super::*;

    /// A presence file's text for a session at `address`.
    fn written(address: &str) -> String {
        format!(r#"{{"addresses":["{address}"],"owner":{{"pid":7,"bootId":"3c4d23d2"}}}}"#)
    }

    /// A folder of presences under the temporary folder, named for the
    /// case.
    fn folder(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("keep-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// The addresses the presences in `dir` hold, in order.
    fn addresses(presences: &mut Presences, dir: &Path) -> Vec<String> {
        let mut found: Vec<String> = presences
            .read(dir)
            .into_iter()
            .flat_map(|session| session.addresses)
            .collect();
        found.sort();
        found
    }

    fn written_at(path: &Path) -> SystemTime {
        fs::metadata(path).unwrap().modified().unwrap()
    }

    fn write_at(path: &Path, when: SystemTime) {
        let file = fs::File::options().write(true).open(path).unwrap();
        file.set_modified(when).unwrap();
    }

    #[test]
    fn every_presence_in_the_folder_is_read_and_what_isnt_one_is_passed_over() {
        let dir = folder("read");
        fs::write(dir.join("a.json"), written("AAAAAA")).unwrap();
        fs::write(dir.join("b.json"), written("BBBBBB")).unwrap();
        fs::write(dir.join("c.json"), "not json").unwrap();
        fs::write(dir.join("d.lock"), written("DDDDDD")).unwrap();
        let mut presences = Presences::default();
        let found = addresses(&mut presences, &dir);
        let again = addresses(&mut presences, &dir);
        let none = addresses(&mut presences, &dir.join("gone"));
        fs::remove_dir_all(&dir).unwrap();
        assert_eq!(found, ["AAAAAA", "BBBBBB"]);
        assert_eq!(again, found);
        assert!(none.is_empty(), "a folder that isn't there holds none");
    }

    #[test]
    fn a_file_that_stands_as_it_was_read_is_not_read_again() {
        let dir = folder("stands");
        let file = dir.join("a.json");
        fs::write(&file, written("AAAAAA")).unwrap();
        let wrote = written_at(&file);
        let mut presences = Presences::default();
        addresses(&mut presences, &dir);
        // The same file, as long as it was and written when it was: only
        // reading it would find it says another address.
        fs::write(&file, written("BBBBBB")).unwrap();
        write_at(&file, wrote);
        let kept = addresses(&mut presences, &dir);
        write_at(&file, wrote + Duration::from_secs(1));
        let read = addresses(&mut presences, &dir);
        fs::remove_dir_all(&dir).unwrap();
        assert_eq!(kept, ["AAAAAA"]);
        assert_eq!(read, ["BBBBBB"], "written since, it is read");
    }

    #[test]
    fn a_file_another_was_moved_over_is_read_though_written_when_it_was() {
        let dir = folder("moved");
        let file = dir.join("a.json");
        let beside = dir.join("a.json.tmp");
        fs::write(&file, written("AAAAAA")).unwrap();
        let wrote = written_at(&file);
        let mut presences = Presences::default();
        addresses(&mut presences, &dir);
        fs::write(&beside, written("BBBBBB")).unwrap();
        write_at(&beside, wrote);
        fs::rename(&beside, &file).unwrap();
        let read = addresses(&mut presences, &dir);
        fs::remove_dir_all(&dir).unwrap();
        assert_eq!(read, ["BBBBBB"]);
    }

    #[test]
    fn a_file_that_grew_is_read_and_one_that_has_gone_is_forgotten() {
        let dir = folder("grew");
        let file = dir.join("a.json");
        fs::write(&file, written("AAAAAA")).unwrap();
        let wrote = written_at(&file);
        let mut presences = Presences::default();
        addresses(&mut presences, &dir);
        fs::write(&file, written("BBBBBBB")).unwrap();
        write_at(&file, wrote);
        let grown = addresses(&mut presences, &dir);
        fs::remove_file(&file).unwrap();
        let gone = addresses(&mut presences, &dir);
        fs::remove_dir_all(&dir).unwrap();
        assert_eq!(grown, ["BBBBBBB"]);
        assert_eq!(gone, Vec::<String>::new());
    }

    #[test]
    fn a_file_made_written_or_removed_after_a_look_is_found_at_the_next() {
        let dir = folder("named");
        fs::write(dir.join("a.json"), written("AAAAAA")).unwrap();
        let mut presences = Presences::default();
        addresses(&mut presences, &dir);
        fs::write(dir.join("b.json"), written("BBBBBB")).unwrap();
        fs::write(dir.join("a.json"), written("AAAAAAA")).unwrap();
        let made = addresses(&mut presences, &dir);
        fs::remove_file(dir.join("a.json")).unwrap();
        let removed = addresses(&mut presences, &dir);
        fs::remove_dir_all(&dir).unwrap();
        assert_eq!(made, ["AAAAAAA", "BBBBBB"]);
        assert_eq!(removed, ["BBBBBB"]);
    }

    #[test]
    fn a_file_the_kernel_named_nothing_of_is_not_asked_until_the_folder_is_listed_whole() {
        let dir = folder("unnamed");
        let other = folder("unnamed-other");
        fs::write(dir.join("a.json"), written("AAAAAA")).unwrap();
        let mut presences = Presences::default();
        addresses(&mut presences, &dir);
        // Written through another name of it, in another folder, so the
        // kernel says nothing of it to who watches this one.
        fs::hard_link(dir.join("a.json"), other.join("a")).unwrap();
        fs::write(other.join("a"), written("BBBBBBB")).unwrap();
        let looks = (1..=LISTED).find(|_| addresses(&mut presences, &dir) == ["BBBBBBB"]);
        fs::remove_dir_all(&dir).unwrap();
        fs::remove_dir_all(&other).unwrap();
        assert_eq!(
            looks,
            Some(LISTED),
            "it was asked before the folder was due"
        );
    }

    #[test]
    fn a_folder_made_after_the_first_look_is_read_and_then_watched() {
        let above = folder("late");
        let dir = above.join("presence");
        let mut presences = Presences::default();
        let none = addresses(&mut presences, &dir);
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("a.json"), written("AAAAAA")).unwrap();
        let found = addresses(&mut presences, &dir);
        fs::write(dir.join("b.json"), written("BBBBBB")).unwrap();
        let named = addresses(&mut presences, &dir);
        fs::remove_dir_all(&above).unwrap();
        assert!(none.is_empty(), "no folder was there yet");
        assert_eq!(found, ["AAAAAA"]);
        assert_eq!(named, ["AAAAAA", "BBBBBB"]);
    }
}
