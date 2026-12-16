//! A disk counted by walking its classes' roots, over folders made up
//! here: what each class is laid, a clone's bytes once, and what
//! couldn't be read said and never counted as nothing.

use disk_guard::config::Class;
use disk_guard::walked::{Entry, Folders, Kind, ONCE, Walked, count, records};
use std::cell::Cell;
use std::collections::BTreeMap;
use std::ffi::{OsStr, OsString};
use std::io;
use std::path::{Path, PathBuf};

const WHO: &str = "the machine's guard";

/// Folders made up: each by its path, with the filesystem it is on and
/// its entries, or the error opening it gives.
#[derive(Default)]
struct Made {
    folders: BTreeMap<PathBuf, Result<(u64, Vec<Entry>), i32>>,
}

impl Made {
    fn entry(&mut self, path: &str, entry: Entry) {
        let within = Path::new(path).parent().unwrap();
        let Some(Ok((_, entries))) = self.folders.get_mut(within) else {
            panic!("{path} is laid in no folder made");
        };
        entries.push(entry);
    }

    /// A folder on the filesystem `device`, entered in the one it is in
    /// where that one is made.
    fn folder(&mut self, path: &str, device: u64) -> &mut Self {
        self.folders
            .insert(PathBuf::from(path), Ok((device, Vec::new())));
        let within = Path::new(path).parent().map(Path::to_owned);
        if within.is_some_and(|within| self.folders.contains_key(&within)) {
            self.entry(path, named(path, Kind::Folder, 0));
        }
        self
    }

    /// A folder that refuses its opening with `error`.
    fn refusing(&mut self, path: &str, error: i32) -> &mut Self {
        self.entry(path, named(path, Kind::Folder, 0));
        self.folders.insert(PathBuf::from(path), Err(error));
        self
    }

    fn file(&mut self, path: &str, allocated: u64) -> &mut Self {
        self.entry(path, named(path, Kind::File, allocated));
        self
    }

    /// A copy of the clone `clone` that holds `private` of its bytes
    /// alone.
    fn copy(&mut self, path: &str, allocated: u64, private: u64, clone: u64) -> &mut Self {
        let entry = Entry {
            private: Some(private),
            clone: Some(clone),
            ..named(path, Kind::File, allocated)
        };
        self.entry(path, entry);
        self
    }

    /// One name of the two the file numbered `id` has.
    fn name_of(&mut self, path: &str, allocated: u64, id: u64) -> &mut Self {
        let entry = Entry {
            id,
            links: 2,
            ..named(path, Kind::File, allocated)
        };
        self.entry(path, entry);
        self
    }
}

fn named(path: &str, kind: Kind, allocated: u64) -> Entry {
    Entry {
        name: Path::new(path).file_name().unwrap().to_owned(),
        kind,
        id: 0,
        links: 1,
        allocated,
        private: None,
        clone: None,
    }
}

impl Folders for Made {
    type Folder = PathBuf;

    fn root(&self, path: &Path) -> io::Result<PathBuf> {
        let no_folder = |within: &Path| {
            let entries = self.folders.get(within)?.as_ref().ok()?;
            let name = path.file_name()?;
            entries.1.iter().find(|entry| entry.name == name)
        };
        match self.folders.get(path) {
            Some(Ok(_)) => Ok(path.to_owned()),
            Some(Err(error)) => Err(io::Error::from_raw_os_error(*error)),
            None if path.parent().and_then(no_folder).is_some() => {
                Err(io::Error::from_raw_os_error(libc::ENOTDIR))
            }
            None => Err(io::Error::from_raw_os_error(libc::ENOENT)),
        }
    }

    fn open(&self, parent: &PathBuf, name: &OsStr) -> io::Result<PathBuf> {
        self.root(&parent.join(name))
    }

    fn device(&self, folder: &PathBuf) -> u64 {
        self.folders[folder].as_ref().unwrap().0
    }

    fn list(&self, folder: &PathBuf) -> io::Result<Vec<Entry>> {
        Ok(self.folders[folder].as_ref().unwrap().1.clone())
    }
}

fn classes(declared: &[(&str, &[&str], bool)]) -> BTreeMap<String, Class> {
    declared
        .iter()
        .map(|(name, roots, each)| {
            let class = Class {
                roots: roots.iter().map(PathBuf::from).collect(),
                each: *each,
                ..Class::default()
            };
            ((*name).to_owned(), class)
        })
        .collect()
}

/// A class counted: its name, what it holds, and each of its items.
type Row = (String, u64, Vec<(String, u64)>);

/// Each class counted, and the notes past the one every walk says.
fn held(walked: &Walked) -> (Vec<Row>, Vec<String>) {
    let classes = walked
        .classes
        .iter()
        .map(|class| {
            let items = class.items.iter().map(|item| (item.name.clone(), item.own));
            assert_eq!(class.shared, 0, "a walk says nothing as shared: {class:?}");
            (class.name.clone(), class.own, items.collect())
        })
        .collect();
    assert_eq!(walked.notes.first().map(String::as_str), Some(ONCE));
    (classes, walked.notes[1..].to_vec())
}

fn row(name: &str, own: u64, items: &[(&str, u64)]) -> Row {
    let items = items.iter().map(|(name, own)| ((*name).to_owned(), *own));
    (name.to_owned(), own, items.collect())
}

#[test]
fn a_file_is_laid_to_the_class_whose_root_is_nearest_above_it() {
    let mut made = Made::default();
    made.folder("/w", 1)
        .file("/w/a", 10)
        .file("/w/swap", 3)
        .folder("/w/trees", 1)
        .file("/w/trees/loose", 7)
        .folder("/w/trees/two", 1)
        .file("/w/trees/two/z", 500)
        .folder("/w/trees/one", 1)
        .file("/w/trees/one/x", 100)
        .folder("/w/trees/one/deep", 1)
        .file("/w/trees/one/deep/y", 5);
    let declared = classes(&[
        ("swap", &["/w/swap"], false),
        ("trees", &["/w/trees"], false),
        ("work", &["/w"], false),
    ]);
    let walked = count(&made, &declared, WHO, &|| false).unwrap();
    assert_eq!(
        (held(&walked), walked.files, walked.roots, walked.read),
        (
            (
                vec![
                    row("swap", 3, &[]),
                    row("trees", 612, &[]),
                    row("work", 10, &[]),
                ],
                Vec::new()
            ),
            6,
            3,
            3
        ),
        "a file wasn't laid once, to the class whose root is nearest above it; or a \
         root that is a file wasn't its class's"
    );
    let declared = classes(&[("trees", &["/w/trees"], true), ("work", &["/w"], false)]);
    let walked = count(&made, &declared, WHO, &|| false).unwrap();
    assert_eq!(
        held(&walked).0,
        [
            row("trees", 612, &[("two", 500), ("one", 105)]),
            row("work", 13, &[])
        ],
        "a class that counts each folder in its root apart didn't say each with \
         all beneath it, the one holding most first, and a file straight in the \
         root with none"
    );
}

#[test]
fn what_a_clone_s_copies_share_is_counted_once_where_the_first_copy_lies() {
    let mut made = Made::default();
    made.folder("/a", 1)
        .copy("/a/copy", 100, 0, 5)
        .name_of("/a/name", 40, 9)
        // One said to hold more alone than it takes holds what it takes.
        .copy("/a/odd", 30, 50, 8)
        .folder("/b", 1)
        .copy("/b/copy", 100, 10, 5)
        .copy("/b/larger", 120, 0, 5)
        .copy("/b/other", 30, 0, 6)
        .name_of("/b/name", 40, 9)
        // Listed out of their names' order, as a filesystem may.
        .folder("/c", 1)
        .folder("/c/two", 1)
        .copy("/c/two/copy", 10, 0, 7)
        .folder("/c/one", 1)
        .copy("/c/one/copy", 10, 0, 7);
    let declared = classes(&[
        ("a", &["/a"], false),
        ("b", &["/b"], false),
        ("c", &["/c"], true),
    ]);
    let walked = count(&made, &declared, WHO, &|| false).unwrap();
    assert_eq!(
        (held(&walked).0, walked.files),
        (
            vec![
                row("a", 190, &[]),
                row("b", 40, &[]),
                row("c", 10, &[("one", 10), ("two", 0)])
            ],
            8
        ),
        "the first copy's class wasn't laid the most any copy of its clone shares, \
         once; or a later copy was laid more than it holds alone; or another \
         clone's bytes weren't its own class's; or a file of two names was counted \
         at both; or the first copy wasn't the first by its folder's name"
    );
}

#[test]
fn a_root_that_cant_be_read_is_said_and_its_class_left_out() {
    let mut made = Made::default();
    made.folder("/", 1)
        .refusing("/locked", libc::EPERM)
        .folder("/open", 1)
        .file("/open/x", 8)
        .refusing("/open/shut", libc::EACCES)
        .folder("/open/mounted", 2)
        .file("/open/mounted/elsewhere", 1_000);
    made.entry(
        "/open/unsaid",
        named("/open/unsaid", Kind::Unread(libc::EIO), 0),
    );
    made.entry("/link", named("/link", Kind::Other, 0));
    let declared = classes(&[
        ("absent", &["/absent"], false),
        ("linked", &["/link"], false),
        ("locked", &["/locked"], false),
        ("open", &["/open"], false),
        ("rootless", &[], false),
    ]);
    let walked = count(&made, &declared, WHO, &|| false).unwrap();
    let denied = io::Error::from_raw_os_error(libc::EPERM);
    let shut = io::Error::from_raw_os_error(libc::EACCES);
    assert_eq!(
        (held(&walked), walked.roots, walked.read),
        (
            (
                vec![
                    row("absent", 0, &[]),
                    row("open", 8, &[]),
                    row("rootless", 0, &[])
                ],
                vec![
                    format!(
                        "linked's root /link wasn't read by {WHO}: it is a link or the \
                         like, and a count walks through none"
                    ),
                    format!("locked's root /locked wasn't read by {WHO}: {denied}"),
                    "linked is left out, none of its roots read: what it holds is in \
                     what no class counted"
                        .to_owned(),
                    "locked is left out, none of its roots read: what it holds is in \
                     what no class counted"
                        .to_owned(),
                    format!(
                        "2 of what lies beneath open's roots weren't read by {WHO}, the \
                         first /open/shut: {shut}: it holds more than is said"
                    ),
                ]
            ),
            4,
            2
        ),
        "a class whose root couldn't be read, or is a link, was said to hold nothing, \
         or wasn't said as left out with why; or one whose root isn't there, or that names \
         none, wasn't said as holding nothing; or what couldn't be read beneath a \
         root wasn't counted and named; or another filesystem's files were counted"
    );
}

#[test]
fn a_walk_told_to_stop_says_nothing() {
    let mut made = Made::default();
    made.folder("/a", 1).folder("/a/b", 1).file("/a/b/x", 1);
    let declared = classes(&[("a", &["/a"], false)]);
    let asked = Cell::new(0);
    let stop = || asked.replace(asked.get() + 1) == 1;
    assert_eq!(
        (count(&made, &declared, WHO, &stop), asked.get()),
        (None, 2),
        "a walk told to stop at its second folder went on, or said what it had \
         counted so far as the whole"
    );
}

#[test]
fn a_tree_deeper_than_a_walk_goes_is_said_and_not_walked() {
    let mut made = Made::default();
    let level = |deep: usize| format!("/d{}", "/d".repeat(deep));
    for deep in 0..=257 {
        made.folder(&level(deep), 1);
    }
    made.file(&format!("{}/within", level(256)), 5)
        .file(&format!("{}/beyond", level(257)), 9);
    let declared = classes(&[("deep", &["/d"], false)]);
    let walked = count(&made, &declared, WHO, &|| false).unwrap();
    assert_eq!(
        held(&walked),
        (
            vec![row("deep", 5, &[])],
            vec![format!(
                "1 of what lies beneath deep's roots weren't read by {WHO}, the first \
                 {}: too deep to walk: it holds more than is said",
                level(257)
            )]
        ),
        "a folder 257 beneath its root was walked, or one 256 beneath wasn't, or the \
         one left unwalked wasn't said"
    );
}

/// One record as the kernel packs it: its length, what it returned,
/// what reading it failed with where it says, its name's place, the
/// attributes in their order, then the name.
fn record(returned: [u32; 5], error: Option<u32>, name: &str, rest: &[&[u8]]) -> Vec<u8> {
    let mut body: Vec<u8> = returned
        .iter()
        .flat_map(|word| word.to_ne_bytes())
        .collect();
    body.extend(error.into_iter().flat_map(u32::to_ne_bytes));
    let rest: Vec<u8> = rest.concat();
    // The name lies after every attribute, so many bytes on from its
    // own reference.
    let offset = u32::try_from(8 + rest.len()).unwrap();
    let length = u32::try_from(name.len() + 1).unwrap();
    body.extend(offset.to_ne_bytes());
    body.extend(length.to_ne_bytes());
    body.extend(rest);
    body.extend(name.as_bytes());
    body.push(0);
    body.resize(body.len().next_multiple_of(4), 0);
    let length = u32::try_from(body.len() + 4).unwrap();
    [length.to_ne_bytes().to_vec(), body].concat()
}

#[test]
fn a_folder_s_answer_is_read_by_what_each_record_says_it_returned() {
    let (common, file, extended) = (records::COMMON, records::FILE, records::EXTENDED);
    let no_error = common & !0x2000_0000;
    let cloned = record(
        [no_error, 0, 0, file, extended],
        None,
        "copy",
        &[
            &1_u32.to_ne_bytes(),
            &77_u64.to_ne_bytes(),
            &1_u32.to_ne_bytes(),
            &4096_i64.to_ne_bytes(),
            &96_i64.to_ne_bytes(),
            &5_u64.to_ne_bytes(),
            &2_u32.to_ne_bytes(),
        ],
    );
    // The one copy of its clone, on a filesystem that says so.
    let alone = record(
        [no_error, 0, 0, file, extended],
        None,
        "alone",
        &[
            &1_u32.to_ne_bytes(),
            &78_u64.to_ne_bytes(),
            &3_u32.to_ne_bytes(),
            &8192_i64.to_ne_bytes(),
            &8192_i64.to_ne_bytes(),
            &6_u64.to_ne_bytes(),
            &1_u32.to_ne_bytes(),
        ],
    );
    // A folder says nothing of a file's own, nor of clones.
    let folder = record(
        [no_error, 0, 0, 0, 0],
        None,
        "inner",
        &[&2_u32.to_ne_bytes(), &79_u64.to_ne_bytes()],
    );
    // An entry that failed still names itself, after its error.
    let named_and_failed = 0x8000_0000 | 0x2000_0000 | 0x1;
    let failed = record([named_and_failed, 0, 0, 0, 0], Some(13), "bad", &[]);
    let answer = [cloned, alone, folder.clone(), failed].concat();
    let entry = |name: &str, kind, id, links, allocated, private, clone| Entry {
        name: OsString::from(name),
        kind,
        id,
        links,
        allocated,
        private,
        clone,
    };
    assert_eq!(
        records::read(&answer, 4).unwrap(),
        [
            entry("copy", Kind::File, 77, 1, 4096, Some(96), Some(5)),
            entry("alone", Kind::File, 78, 3, 8192, Some(8192), None),
            entry("inner", Kind::Folder, 79, 1, 0, None, None),
            entry("bad", Kind::Unread(13), 0, 1, 0, None, None),
        ],
        "a record wasn't read by the attributes it says it returned, in the \
         kernel's order"
    );
    // Whole but for its length, which says four bytes more than came.
    let mut long = folder.clone();
    long[..4].copy_from_slice(&u32::try_from(folder.len() + 4).unwrap().to_ne_bytes());
    let cut = records::read(&long, 1).map_err(|error| error.kind());
    assert_eq!(
        cut,
        Err(io::ErrorKind::InvalidData),
        "a record that runs past its answer was read"
    );
}
