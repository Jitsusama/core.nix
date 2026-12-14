//! A quest's attachments, read as its documents are. The name
//! `attachments` reads as the list of what that folder of the quest
//! holds: a text made as it is asked and never kept, a line a file,
//! each line a JSON object, so it is sent whole where it fits one
//! answer and a piece an ask where it doesn't, as any text is. A name
//! below it, `attachments/NAME` or `attachments/FOLDER/NAME`, reads as
//! that file, on every term a document is sent on. Nothing is reached
//! through a link, and no folder deeper than one below is walked or
//! opened.

use std::collections::BTreeMap;
use std::ffi::CStr;
use std::fs;
use std::os::fd::AsFd;

use rustix::fs::{AtFlags, Dir, FileType, Mode};
use rustix::io::Errno;
use serde_json::Value;

use super::folders::{AS_FOLDER, folder_in, if_there};
use super::pieces::MOST_WHOLE;
use super::{Missing, Text, shape_of};
use crate::carry::secrets::names_a_secret;

/// The name the list is asked by, which is the folder it lists.
pub(super) const LISTED: &str = "attachments";

/// How many entries of the folder and of the folders in it are looked
/// at, each to see what it is and how long: 4,096, some fourteen times
/// the 292 the fullest quest of the one store measured holds.
const LOOKED_MOST: usize = 4_096;

/// How many entries are read in all. Those past [`LOOKED_MOST`] are
/// counted and not looked at, and at this many the count stops, so a
/// folder holds a read no longer for having more.
const COUNTED_MOST: usize = 2 * LOOKED_MOST;

/// The most bytes one part of a file's name holds, as the longest name
/// a folder holds does.
const PART_MOST: usize = 255;

/// The most bytes one line of the list holds; a file whose line would
/// be longer is not said. A name of two parts of 255 plain bytes makes
/// a line of 564, so only a name most of whose letters JSON writes as
/// two is past it.
const LINE_MOST: usize = 1_000;

// Every line of a list at its longest, with the last, is a text a node
// sends in pieces.
const _: () = assert!(
    (LOOKED_MOST * LINE_MOST + 64) as u64 <= MOST_WHOLE,
    "a list at its longest stands within what a text is sent in"
);

/// What a walk of the folder found.
#[derive(Default)]
struct Walked {
    /// Each file that is said, by its name from the quest's folder,
    /// with how many bytes it holds.
    files: BTreeMap<String, u64>,
    /// How many files that were looked at are not said.
    unsaid: usize,
    /// How many entries were looked at.
    looked: usize,
    /// How many entries were read past those, and only counted.
    past: usize,
}

impl Walked {
    /// Reads the entries of `folder`, whose files are said under
    /// `under`, its name from the quest's folder with the `/` after
    /// it, or not said where its own name isn't; the folders in it are
    /// walked too where `deeper`. Whether the count reached
    /// [`COUNTED_MOST`], where every read stops. A folder or a file
    /// that went since it was read of is passed over.
    fn walk(
        &mut self,
        folder: &impl AsFd,
        under: Option<&str>,
        deeper: bool,
    ) -> Result<bool, Errno> {
        let Some(entries) = if_there(Dir::read_from(folder))? else {
            return Ok(false);
        };
        for entry in entries {
            let Some(entry) = if_there(entry)? else {
                break;
            };
            let name = entry.file_name();
            if matches!(name.to_bytes(), b"." | b"..") {
                continue;
            }
            if self.looked == LOOKED_MOST {
                self.past += 1;
                if self.looked + self.past == COUNTED_MOST {
                    return Ok(true);
                }
                continue;
            }
            self.looked += 1;
            let looked = rustix::fs::statat(folder, name, AtFlags::SYMLINK_NOFOLLOW);
            let Some(stat) = if_there(looked)? else {
                continue;
            };
            match FileType::from_raw_mode(stat.st_mode) {
                FileType::RegularFile => {
                    self.file(under, name, u64::try_from(stat.st_size).unwrap_or(0));
                }
                FileType::Directory if deeper => {
                    let opened = rustix::fs::openat(folder, name, AS_FOLDER, Mode::empty());
                    let said = name
                        .to_str()
                        .ok()
                        .filter(|part| says(part))
                        .zip(under)
                        .map(|(part, under)| format!("{under}{part}/"));
                    if let Some(inner) = if_there(opened)?
                        && self.walk(&inner, said.as_deref(), false)?
                    {
                        return Ok(true);
                    }
                }
                _ => {}
            }
        }
        Ok(false)
    }

    /// Counts the file named `name`, `bytes` long, of a folder said as
    /// `under`: among the files said where the folder is said, its own
    /// name is, the two together are shaped like no token and its line
    /// is no longer than [`LINE_MOST`]; and else among those unsaid.
    fn file(&mut self, under: Option<&str>, name: &CStr, bytes: u64) {
        let said = name
            .to_str()
            .ok()
            .filter(|part| says(part))
            .zip(under)
            .map(|(part, under)| format!("{under}{part}"))
            .filter(|path| shape_of(path).is_none() && line(path, bytes).len() <= LINE_MOST);
        match said {
            Some(path) => {
                self.files.insert(path, bytes);
            }
            None => self.unsaid += 1,
        }
    }
}

/// Whether `part`, the name of a file or of a folder, is one a list
/// says: no control letter in it, so a line is one line on any
/// terminal, and no word that says it holds a secret.
fn says(part: &str) -> bool {
    !part.chars().any(char::is_control) && !names_a_secret(part)
}

/// The line of the list for the file `name`, `bytes` long: one JSON
/// object, so a reader takes a key it knows and passes over one it
/// doesn't, and a name is said whole by JSON's own escapes.
fn line(name: &str, bytes: u64) -> String {
    format!("{{\"name\":{},\"bytes\":{bytes}}}\n", Value::from(name))
}

/// The list of what the folder `attachments` of the quest in `folder`
/// holds, and one folder below: a line a file that is said, by name,
/// byte for byte in order, and a last line saying how many files
/// looked at are not said and how many entries lie past those looked
/// at. A quest with no such folder, or one that is a link, lists
/// none. Kept as too long where it is past `most` bytes.
pub(super) fn listed(folder: &fs::File, most: u64) -> Result<Text, Missing> {
    let mut walked = Walked::default();
    if let Some(top) = folder_in(folder, LISTED)? {
        walked.walk(&top, Some(&format!("{LISTED}/")), true)?;
    }
    let each = |(name, bytes): (&String, &u64)| line(name, *bytes);
    let mut lines: Vec<String> = walked.files.iter().map(each).collect();
    lines.push(format!(
        "{{\"unsaid\":{},\"past\":{}}}\n",
        walked.unsaid, walked.past
    ));
    let text = lines.concat();
    let long = u64::try_from(text.len()).is_ok_and(|long| long > most);
    Ok(if long { Text::Long } else { Text::Said(text) })
}

/// Whether `name` is one a file of the folder is asked by:
/// `attachments/NAME` or `attachments/FOLDER/NAME`, each part a name
/// of 255 bytes at the most with no control letter, that is no
/// folder's own `.` or `..`, the whole shaped like no token. The list
/// says no name that isn't so, and none that isn't is opened.
pub(super) fn names_one(name: &str) -> bool {
    let plain = |part: &str| {
        !matches!(part, "" | "." | "..")
            && part.len() <= PART_MOST
            && !part.chars().any(char::is_control)
    };
    name.strip_prefix(LISTED)
        .and_then(|below| below.strip_prefix('/'))
        .is_some_and(|below| below.split('/').count() <= 2 && below.split('/').all(plain))
        && shape_of(name).is_none()
}

/// Whether `name` asks for a quest's attachments: their list, or a
/// file of them by a name their list could give. For a node that
/// holds no such quest, which asks another machine for no name that
/// no node answers for.
pub(in crate::node) fn names_attached(name: &str) -> bool {
    name == LISTED || names_one(name)
}
