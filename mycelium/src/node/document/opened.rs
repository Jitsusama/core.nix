//! One hypha's folder as a chemosense's look finds it on the disk:
//! the name of each document it reads, the stamp of each, and the
//! text of one.
//!
//! A look asks the stamp of every document of every hypha at every
//! ask, and a hypha's documents lie in few folders: its plans in
//! one, the days of its journey in another. Each name of a path is
//! opened from the folder holding it and never through a link
//! ([`folder_below`]), so a folder asked for by each document in it
//! is opened as often as it holds documents, and each folder above
//! it as often again. On a node of 4,354 hyphae one ask opened a
//! folder 24,000 times, 9,090 of them a hypha's attachments and
//! 8,647 a journey, of the 4,271 hyphae that had a folder.
//!
//! So a folder below a hypha's is opened once and held until the
//! look leaves the hypha ([`Opened`]), one that is not there held
//! as none. Nothing is held from one ask to the next: a folder made,
//! renamed or put in another's place between two asks is found as
//! it stands at the second.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use rustix::fs::{AtFlags, Dir, FileType};
use rustix::io::Errno;
use serde_json::Value;

use super::folders::{folder_below, if_there};
use super::pieces::MOST_WHOLE;
use super::{Text, attached, text_within};

/// The folder of a hypha's journey, a file a day.
const JOURNEY: &str = "attachments/journey";

/// The most entries of a journey's folder looked at.
const DAYS_MOST: usize = 4_096;

/// A document as last looked at: its length, and when it changed in
/// nanoseconds since the epoch.
pub(super) type Stamp = (u64, i128);

/// A time a file's stat says. The nanoseconds' type is each
/// platform's own, so it is taken as whatever widens without loss.
fn moment(seconds: i64, nanos: impl Into<i128>) -> i128 {
    i128::from(seconds) * 1_000_000_000 + nanos.into()
}

/// A hypha's folder and each folder below it one look opened, by
/// its path from the hypha's; none where it is no folder there.
pub(super) struct Opened<'folder> {
    folder: &'folder fs::File,
    below: BTreeMap<String, Option<fs::File>>,
}

impl<'folder> Opened<'folder> {
    /// The hypha in `folder`, nothing below it opened.
    pub(super) fn of(folder: &'folder fs::File) -> Self {
        Self {
            folder,
            below: BTreeMap::new(),
        }
    }

    /// The folder at `path` below the hypha's, opened where no name
    /// asked for it before.
    fn below(&mut self, path: &str) -> Result<Option<&fs::File>, Errno> {
        if !self.below.contains_key(path) {
            let opened = folder_below(self.folder, path)?;
            self.below.insert(path.to_owned(), opened);
        }
        Ok(self.below.get(path).and_then(Option::as_ref))
    }

    /// The name of each document of the hypha a chemosense reads:
    /// those its `record` names, and each day of its journey, by
    /// the name an ask for an attachment says.
    pub(super) fn names(&mut self, record: &Value) -> Result<Vec<String>, Errno> {
        let listed = record["documents"].as_array();
        let mut names: Vec<String> = (listed.into_iter().flatten())
            .filter_map(|document| document["name"].as_str().map(str::to_owned))
            .collect();
        let Some(journey) = self.below(JOURNEY)? else {
            return Ok(names);
        };
        // A listing takes the hold it reads through, and the folder
        // is asked of each day after: so it reads through a second
        // hold of the one opening, which opens nothing.
        let entries = Dir::new(rustix::io::fcntl_dupfd_cloexec(journey, 0)?)?;
        for entry in entries.take(DAYS_MOST) {
            let Some(entry) = if_there(entry)? else { break };
            let day = entry
                .file_name()
                .to_str()
                .ok()
                .map(|day| format!("{JOURNEY}/{day}"));
            let sent = |day: &String| {
                let marked = Path::new(day).extension().is_some_and(|kind| kind == "md");
                marked && attached::names_one(day)
            };
            names.extend(day.filter(sent));
        }
        Ok(names)
    }

    /// The stamp of the document `name` of the hypha, or none where
    /// it is no regular file there now.
    pub(super) fn stamp(&mut self, name: &str) -> Result<Option<Stamp>, Errno> {
        let (within, file) = match name.rsplit_once('/') {
            Some((path, file)) => match self.below(path)? {
                Some(below) => (below, file),
                None => return Ok(None),
            },
            None => (self.folder, name),
        };
        let stat = rustix::fs::statat(within, file, AtFlags::SYMLINK_NOFOLLOW);
        let Some(stat) = if_there(stat)? else {
            return Ok(None);
        };
        let regular = FileType::from_raw_mode(stat.st_mode) == FileType::RegularFile;
        let long = u64::try_from(stat.st_size).unwrap_or(0);
        let stamp = (long, moment(stat.st_mtime, stat.st_mtime_nsec));
        Ok(regular.then_some(stamp))
    }
}

/// The text of the document `name` of the hypha in `folder`, where
/// an ask for it by name would be answered with it.
pub(super) fn text_of(folder: &fs::File, name: &str) -> Option<String> {
    match text_within(folder, name, MOST_WHOLE) {
        Ok(Text::Said(text)) => Some(text),
        _ => None,
    }
}
