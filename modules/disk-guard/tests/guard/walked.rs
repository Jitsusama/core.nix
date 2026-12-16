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
    /// The folders that open and whose listing fails, with its error.
    unlisted: BTreeMap<PathBuf, i32>,
    /// The filesystems that share another's disk, and whose: every
    /// other is a disk of its own.
    volumes: BTreeMap<u64, u64>,
    /// The places a folder is mounted at besides its own, and the
    /// folder each is.
    mounts: BTreeMap<PathBuf, PathBuf>,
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

    /// The folder `of`, mounted at `path` too.
    fn mounted(&mut self, path: &str, of: &str) -> &mut Self {
        self.entry(path, named(path, Kind::Folder, 0));
        self.mounts.insert(PathBuf::from(path), PathBuf::from(of));
        self
    }

    /// The folder `path` names, past any place one is mounted at.
    fn real(&self, path: &Path) -> PathBuf {
        let mounted = path.ancestors().find_map(|above| {
            let rest = path.strip_prefix(above).ok()?;
            Some(self.mounts.get(above)?.join(rest))
        });
        mounted.unwrap_or_else(|| path.to_owned())
    }

    /// A folder that refuses its opening with `error`.
    fn refusing(&mut self, path: &str, error: i32) -> &mut Self {
        self.entry(path, named(path, Kind::Folder, 0));
        self.folders.insert(PathBuf::from(path), Err(error));
        self
    }

    /// A folder that opens and refuses its listing with `error`.
    fn unlisted(&mut self, path: &str, error: i32) -> &mut Self {
        self.unlisted.insert(PathBuf::from(path), error);
        self.folder(path, 1)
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

    /// A copy written to since, which holds `private` alone and is no
    /// copy of any clone that stands.
    fn written(&mut self, path: &str, allocated: u64, private: u64) -> &mut Self {
        let entry = Entry {
            private: Some(private),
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
        let path = &self.real(path);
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

    /// Each filesystem numbers its folders by itself.
    fn id(&self, folder: &PathBuf) -> u64 {
        let device = self.device(folder);
        let beside = self.folders.iter().filter(|(_, made)| {
            let on = made.as_ref().map(|made| made.0);
            on == Ok(device)
        });
        let place = beside.map(|(path, _)| path).position(|path| path == folder);
        u64::try_from(place.unwrap()).unwrap()
    }

    fn disk(&self, folder: &PathBuf) -> io::Result<u64> {
        let device = self.device(folder);
        Ok(*self.volumes.get(&device).unwrap_or(&device))
    }

    fn list(&self, folder: &PathBuf) -> io::Result<Vec<Entry>> {
        if let Some(error) = self.unlisted.get(folder) {
            return Err(io::Error::from_raw_os_error(*error));
        }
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
    let walked = count(&made, &declared, &[], 1, WHO, &|| false).unwrap();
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
    let walked = count(&made, &declared, &[], 1, WHO, &|| false).unwrap();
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
fn a_folder_reached_by_two_names_is_counted_once() {
    let mut made = Made::default();
    made.folder("/", 1)
        .folder("/data", 1)
        .folder("/data/home", 1)
        .file("/data/home/f", 100)
        .folder("/data/home/cache", 1)
        .file("/data/home/cache/c", 7)
        .folder("/data/home/kept", 1)
        .file("/data/home/kept/k", 3)
        .file("/data/paging", 16)
        .file("/data/swap", 64)
        .file("/data/t", 30)
        .folder("/home", 1)
        .file("/home/own", 1)
        .mounted("/home/me", "/data/home")
        .mounted("/home/other", "/data/home")
        // A folder mounted beneath itself is its own root again.
        .mounted("/data/home/kept/whole", "/data");
    let declared = classes(&[
        ("cache", &["/data/home/cache"], false),
        ("data", &["/data"], false),
        ("home", &["/home"], false),
        ("renamed", &["/home/me/cache"], false),
        ("swapped", &["/data/swap"], false),
    ]);
    let swaps = ["/data/paging", "/data/swap"].map(PathBuf::from);
    let walked = count(&made, &declared, &swaps, 1, WHO, &|| false).unwrap();
    assert_eq!(
        (held(&walked), walked.files),
        (
            (
                vec![
                    row("cache", 7, &[]),
                    row("data", 133, &[]),
                    row("home", 1, &[]),
                    row("renamed", 0, &[]),
                    row("swapped", 0, &[]),
                ],
                vec![
                    "renamed's root /home/me/cache is the folder /data/home/cache by \
                     another name, and is counted there: declare it once"
                        .to_owned(),
                    "/data/swap is a swap file, so it is counted as that and not as the \
                     class that declares it: declare it in none"
                        .to_owned(),
                    "2 of what lies beneath the roots was reached a second time by \
                     another name, the first /home/me: each is counted where it was \
                     first met"
                        .to_owned(),
                ]
            ),
            5
        ),
        "a folder mounted at a second place was walked at both; or a root come to by \
         another name was walked as the class's above it; or a root that is another's \
         folder was counted again; or a folder mounted beneath itself was walked \
         round; or a swap file was laid to a class"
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
        .written("/a/written", 40, 10)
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
        .copy("/c/one/copy", 10, 0, 7)
        // Another filesystem of the disk numbers its clones and its
        // files by itself.
        .folder("/d", 2)
        .copy("/d/copy", 100, 0, 5)
        .name_of("/d/name", 40, 9);
    made.volumes.insert(2, 1);
    let declared = classes(&[
        ("a", &["/a"], false),
        ("b", &["/b"], false),
        ("c", &["/c"], true),
        ("d", &["/d"], false),
    ]);
    let walked = count(&made, &declared, &[], 1, WHO, &|| false).unwrap();
    assert_eq!(
        (held(&walked), walked.files),
        (
            (
                vec![
                    row("a", 200, &[]),
                    row("b", 40, &[]),
                    row("c", 10, &[("one", 10), ("two", 0)]),
                    row("d", 140, &[])
                ],
                vec![
                    "up to 30 B more of a is shared with files that are no copies of one \
                     clone any more, as a copy written to since isn't: it is laid to no class"
                        .to_owned()
                ]
            ),
            11
        ),
        "the first copy's class wasn't laid the most any copy of its clone shares, \
         once; or a later copy was laid more than it holds alone; or another \
         clone's bytes weren't its own class's; or a file of two names was counted \
         at both; or the first copy wasn't the first by its folder's name; or a \
         clone or a file of another filesystem was taken for this one's by its \
         number; or what a copy written to shares was laid, or left unsaid"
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
        .unlisted("/open/tacit", libc::EIO)
        .folder("/open/mounted", 2)
        .file("/open/mounted/elsewhere", 1_000)
        // As a reader says a link, or what lies past one.
        .refusing("/linked", libc::ELOOP)
        .unlisted("/mute", libc::EIO);
    made.entry(
        "/open/unsaid",
        named("/open/unsaid", Kind::Unread(libc::EIO), 0),
    );
    made.entry("/socket", named("/socket", Kind::Other, 0));
    // There, and no folder, under a name its folder lists otherwise.
    let spelled = PathBuf::from("/Spelled");
    made.folders.insert(spelled, Err(libc::ENOTDIR));
    let declared = classes(&[
        ("absent", &["/absent"], false),
        ("linked", &["/linked"], false),
        ("locked", &["/locked"], false),
        ("mute", &["/mute"], false),
        ("open", &["/open"], false),
        ("rootless", &[], false),
        ("socket", &["/socket"], false),
        ("spelled", &["/Spelled"], false),
    ]);
    let walked = count(&made, &declared, &[], 1, WHO, &|| false).unwrap();
    let denied = io::Error::from_raw_os_error(libc::EPERM);
    let shut = io::Error::from_raw_os_error(libc::EACCES);
    let failed = io::Error::from_raw_os_error(libc::EIO);
    let left_out = |class: &str| {
        format!(
            "{class} is left out, none of its roots read: what it holds is in what no \
             class counted"
        )
    };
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
                        "linked's root /linked wasn't read by {WHO}: it is a link or \
                         reached through one, and a count walks through none: declare \
                         the path the link leads to"
                    ),
                    format!("locked's root /locked wasn't read by {WHO}: {denied}"),
                    format!("mute's root /mute wasn't read by {WHO}: {failed}"),
                    format!(
                        "socket's root /socket wasn't read by {WHO}: it is neither a \
                         folder nor a file"
                    ),
                    format!(
                        "spelled's root /Spelled wasn't read by {WHO}: the folder it is \
                         in lists no such name, though something is there: declare it \
                         as the disk spells it"
                    ),
                    left_out("linked"),
                    left_out("locked"),
                    left_out("mute"),
                    format!(
                        "3 of what lies beneath open's roots weren't read by {WHO}, the \
                         first /open/shut: {shut}: it holds more than is said"
                    ),
                    left_out("socket"),
                    left_out("spelled"),
                ]
            ),
            7,
            2
        ),
        "a class whose root couldn't be opened or listed, is a link or neither a file \
         nor a folder, or is spelled as its folder doesn't list it, was said to hold \
         nothing, or wasn't said as left out with why; or one whose root isn't there, \
         or that names none, wasn't said as holding nothing; or what couldn't be \
         opened, listed or read beneath a root wasn't counted and named; or another \
         disk's files were counted"
    );
}

#[test]
fn a_root_on_another_disk_is_that_disk_s_to_count() {
    let mut made = Made::default();
    made.folder("/", 1)
        .folder("/here", 1)
        .file("/here/x", 5)
        .folder("/here/far", 9)
        .file("/here/far/z", 1_000)
        // Another filesystem of the disk counted.
        .folder("/here/volume", 3)
        .file("/here/volume/v", 70)
        .folder("/far", 9)
        .file("/far/y", 1_000)
        .refusing("/far/link", libc::ELOOP)
        .folder("/further", 9)
        .folder("/lone", 9)
        .file("/lone/f", 300);
    made.volumes.insert(3, 1);
    let declared = classes(&[
        ("away", &["/far"], false),
        // A link, and one not there: each lies where it was declared,
        // beneath /far.
        ("linked", &["/far/link"], false),
        ("never", &["/far/never/made"], false),
        // Past the link, which doesn't open on the way to where it lies.
        ("past", &["/far/link/inner"], false),
        ("one", &["/lone/f"], false),
        ("split", &["/further", "/here"], false),
    ]);
    let walked = count(&made, &declared, &[], 1, WHO, &|| false).unwrap();
    assert_eq!(
        (held(&walked), walked.roots, walked.read),
        (
            (
                vec![row("split", 5, &[])],
                vec![format!(
                    "1 of what lies beneath split's roots weren't read by {WHO}, the \
                     first /here/volume: it is on another volume of this disk, which a \
                     walk doesn't cross: declare it as a root: it holds more than is said"
                )]
            ),
            1,
            1
        ),
        "a class whose every root is on another disk was said, or said as left out; \
         or a root on another disk, a folder, a file, a link or one never made, \
         was walked or counted among those given; or a folder on another disk was \
         walked into; or one on another filesystem of this disk was walked into, \
         or passed over without a word"
    );
    let walked = count(&made, &declared, &[], 9, WHO, &|| false).unwrap();
    assert_eq!(
        (held(&walked), walked.roots, walked.read),
        (
            (
                vec![
                    row("away", 1_000, &[]),
                    row("never", 0, &[]),
                    row("one", 300, &[]),
                    row("past", 0, &[]),
                    row("split", 0, &[])
                ],
                vec![
                    format!(
                        "linked's root /far/link wasn't read by {WHO}: it is a link or \
                         reached through one, and a count walks through none: declare \
                         the path the link leads to"
                    ),
                    "linked is left out, none of its roots read: what it holds is in what \
                     no class counted"
                        .to_owned()
                ]
            ),
            6,
            5
        ),
        "the other disk's count didn't say what lies on it, its root that is a link \
         among it"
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
        (count(&made, &declared, &[], 1, WHO, &stop), asked.get()),
        (None, 2),
        "a walk told to stop at its second folder went on, or said what it had \
         counted so far as the whole"
    );
}

#[test]
fn a_tree_deeper_than_a_walk_goes_is_said_and_not_walked() {
    let mut made = Made::default();
    let level = |deep: usize| format!("/d{}", "/d".repeat(deep));
    for deep in 0..=129 {
        made.folder(&level(deep), 1);
    }
    made.file(&format!("{}/within", level(128)), 5)
        .file(&format!("{}/beyond", level(129)), 9);
    let declared = classes(&[("deep", &["/d"], false)]);
    let walked = count(&made, &declared, &[], 1, WHO, &|| false).unwrap();
    assert_eq!(
        held(&walked),
        (
            vec![row("deep", 5, &[])],
            vec![format!(
                "1 of what lies beneath deep's roots weren't read by {WHO}, the first \
                 {}: too deep to walk: it holds more than is said",
                level(129)
            )]
        ),
        "a folder 129 beneath its root was walked, or one 128 beneath wasn't, or the \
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
    // One that read says so with an error of nought, and the rest.
    let read = record(
        [common, 0, 0, file, 0],
        Some(0),
        "read",
        &[
            &1_u32.to_ne_bytes(),
            &80_u64.to_ne_bytes(),
            &1_u32.to_ne_bytes(),
            &512_i64.to_ne_bytes(),
        ],
    );
    // A file that doesn't say what it takes can't be counted.
    let sizeless = record(
        [no_error, 0, 0, 0x1, 0],
        None,
        "sizeless",
        &[
            &1_u32.to_ne_bytes(),
            &81_u64.to_ne_bytes(),
            &1_u32.to_ne_bytes(),
        ],
    );
    let answer = [cloned, alone, folder, failed, read, sizeless].concat();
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
        records::read(&answer, 6).unwrap(),
        [
            entry("copy", Kind::File, 77, 1, 4096, Some(96), Some(5)),
            entry("alone", Kind::File, 78, 3, 8192, Some(8192), None),
            entry("inner", Kind::Folder, 79, 1, 0, None, None),
            entry("bad", Kind::Unread(13), 0, 1, 0, None, None),
            entry("read", Kind::File, 80, 1, 512, None, None),
            entry(
                "sizeless",
                Kind::Unread(libc::ENOTSUP),
                81,
                1,
                0,
                None,
                None
            ),
        ],
        "a record wasn't read by the attributes it says it returned, in the \
         kernel's order; or one that read with an error of nought was said \
         unread; or a file that doesn't say what it takes was said to take nothing"
    );
}

#[test]
fn a_record_that_isnt_whole_fails_its_folder_s_answer() {
    let (file, no_error) = (records::FILE, records::COMMON & !0x2000_0000);
    let folder = record(
        [no_error, 0, 0, 0, 0],
        None,
        "inner",
        &[&2_u32.to_ne_bytes(), &79_u64.to_ne_bytes()],
    );
    // Whole but for its length, which says four bytes more than came.
    let mut long = folder.clone();
    long[..4].copy_from_slice(&u32::try_from(folder.len() + 4).unwrap().to_ne_bytes());
    // Its name's place, the first thing after what it returned, aimed
    // past its end and before its start.
    let aimed = |offset: i32| {
        let mut aimed = folder.clone();
        aimed[24..28].copy_from_slice(&offset.to_ne_bytes());
        aimed
    };
    // Says it returned what a file holds alone, and ends at its name,
    // which is too short to be read as that.
    let short = record(
        [no_error, 0, 0, file, 0x8],
        None,
        "c",
        &[
            &1_u32.to_ne_bytes(),
            &82_u64.to_ne_bytes(),
            &1_u32.to_ne_bytes(),
            &512_i64.to_ne_bytes(),
        ],
    );
    let slashed = record(
        [no_error, 0, 0, 0, 0],
        None,
        "a/b",
        &[&2_u32.to_ne_bytes(), &83_u64.to_ne_bytes()],
    );
    let refused = [
        (long, 1, "runs past its answer"),
        (aimed(4096), 1, "names itself from past its end"),
        (aimed(-8), 1, "names itself from before its start"),
        (short, 1, "ends before what it says it returned"),
        (slashed, 1, "is named by more than one name"),
        (
            folder,
            2,
            "isn't there, the answer holding fewer than were said",
        ),
    ];
    for (answer, count, what) in refused {
        let cut = records::read(&answer, count).map_err(|error| error.kind());
        assert_eq!(
            cut,
            Err(io::ErrorKind::InvalidData),
            "a record that {what} was read"
        );
    }
}
