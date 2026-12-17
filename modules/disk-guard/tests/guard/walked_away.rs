//! What a walk never opens: a folder kept elsewhere, and a folder
//! something is mounted on, each known by what its listing says.

use super::walked::{ERROR, Made, WHO, classes, held, record, row};
use disk_guard::walked::records;
use disk_guard::walked::{Entry, Folders, Kind, count};
use std::ffi::OsStr;
use std::io;
use std::path::{Path, PathBuf};

/// Folders made up on a machine that lists a mount served from
/// elsewhere at the place named: no root on or under it opens.
struct Sharing(Made, &'static str);

impl Folders for Sharing {
    type Folder = PathBuf;

    fn root(&self, path: &Path) -> io::Result<PathBuf> {
        if path.starts_with(self.1) {
            return Err(disk_guard::pool::away(Path::new(self.1)));
        }
        self.0.root(path)
    }

    fn open(&self, parent: &PathBuf, name: &OsStr) -> io::Result<PathBuf> {
        self.0.open(parent, name)
    }

    fn device(&self, folder: &PathBuf) -> u64 {
        self.0.device(folder)
    }

    fn id(&self, folder: &PathBuf) -> u64 {
        self.0.id(folder)
    }

    fn disk(&self, folder: &PathBuf) -> io::Result<u64> {
        self.0.disk(folder)
    }

    fn list(&self, folder: &PathBuf, room: usize) -> io::Result<Vec<Entry>> {
        self.0.list(folder, room)
    }
}

// A share's root that opened was found on another disk and left out
// without a word. One never opened lies where it was declared, which
// is the disk of the folder its share is mounted in: so it is known
// by its refusal for another disk's, and not said each night as bytes
// of this one that no class counted.
#[test]
fn a_root_on_a_mount_served_from_elsewhere_is_another_disk_s_and_left_out_unsaid() {
    let mut made = Made::default();
    made.folder("/w", 1).file("/w/x", 3);
    let sharing = Sharing(made, "/w/share");
    let declared = classes(&[
        ("share", &["/w/share", "/w/share/media"], false),
        ("w", &["/w"], false),
    ]);
    let walked = count(&sharing, &declared, &[], 1, WHO, &|| false).unwrap();
    assert_eq!(
        (held(&walked), walked.roots, walked.read),
        ((vec![row("w", 3, &[])], vec![]), 1, 1),
        "a root on or under a mount served from elsewhere was counted among this \
         disk's roots, or its class said as left out"
    );
}

#[test]
fn a_walk_asks_after_what_is_mounted_on_a_folder_and_never_opens_it() {
    let mut made = Made::default();
    made.folder("/w", 1)
        .file("/w/x", 3)
        .mounted_on("/w/data")
        .mounted_on("/w/other")
        .mounted_on("/w/share")
        .folder("/v", 1)
        .file("/v/y", 5)
        .mounted_on("/v/unlisted");
    // A volume of the disk counted, a volume of another disk, a mount
    // on a disk of its own, and one the machine lists no mount at.
    made.over.insert("/w/data".into(), Some(1));
    made.over.insert("/w/other".into(), Some(2));
    made.over.insert("/w/share".into(), None);
    let declared = classes(&[("v", &["/v"], false), ("w", &["/w"], false)]);
    let walked = count(&made, &declared, &[], 1, WHO, &|| false).unwrap();
    let unlisted = std::io::Error::from_raw_os_error(libc::ENOENT);
    let unread = |class: &str, path: &str, why: &str| {
        format!(
            "1 of what lies beneath {class}'s roots weren't read by {WHO}, the first \
             {path}: {why}: it holds more than is said"
        )
    };
    let volume = "it is on another volume of this disk, which a walk doesn't cross: \
                  declare it as a root";
    assert_eq!(
        held(&walked),
        (
            vec![row("v", 5, &[]), row("w", 3, &[])],
            vec![
                unread("v", "/v/unlisted", &unlisted.to_string()),
                unread("w", "/w/data", volume)
            ]
        ),
        "a folder something is mounted on was opened, which none of these can be; or \
         another disk's mount was said unread, in a container or in none; or a \
         volume of this disk wasn't said with the word to declare it, or a mount \
         the machine doesn't list wasn't said with why"
    );
}

#[test]
fn a_folder_s_record_says_whether_it_is_kept_elsewhere_or_mounted_on() {
    let returned = [records::COMMON & !ERROR, 0, records::FOLDERS, 0, 0];
    let folder = |name: &str, flags: u32, mounts: u32| {
        let rest: [&[u8]; 4] = [
            &2_u32.to_ne_bytes(),
            &flags.to_ne_bytes(),
            &7_u64.to_ne_bytes(),
            &mounts.to_ne_bytes(),
        ];
        record(returned, None, name, &rest)
    };
    // A file kept elsewhere takes what it says it takes, as any file.
    let file = record(
        [returned[0], 0, 0, records::FILE, 0],
        None,
        "file",
        &[
            &1_u32.to_ne_bytes(),
            &0x4000_0000_u32.to_ne_bytes(),
            &8_u64.to_ne_bytes(),
            &1_u32.to_ne_bytes(),
            &4096_i64.to_ne_bytes(),
        ],
    );
    // A folder that says more of itself says it after its mount
    // status, a folder's own group being packed before the last.
    let more = record(
        [returned[0], 0, records::FOLDERS, 0, 0x100],
        None,
        "mounted-more",
        &[
            &2_u32.to_ne_bytes(),
            &0_u32.to_ne_bytes(),
            &7_u64.to_ne_bytes(),
            &1_u32.to_ne_bytes(),
            &9_u64.to_ne_bytes(),
        ],
    );
    let answer = [
        folder("plain", 0, 0),
        folder("away", 0x4000_0000, 0),
        folder("mounted", 0, 1),
        folder("mounted-away", 0x4000_0000, 3),
        folder("waits", 0, 2),
        // Flags a walk reads nothing from.
        folder("hidden", 0x8000, 0),
        file,
        more,
    ]
    .concat();
    let read = records::read(&answer, 8).unwrap();
    let kinds: Vec<_> = read
        .iter()
        .map(|entry| (entry.name.to_str().unwrap(), entry.kind, entry.allocated))
        .collect();
    assert_eq!(
        kinds,
        [
            ("plain", Kind::Folder, 0),
            ("away", Kind::Other, 0),
            ("mounted", Kind::Mounted, 0),
            ("mounted-away", Kind::Mounted, 0),
            ("waits", Kind::Other, 0),
            ("hidden", Kind::Folder, 0),
            ("file", Kind::File, 4096),
            ("mounted-more", Kind::Mounted, 0),
        ],
        "a folder kept elsewhere, or one a filesystem is mounted at its first \
         opening, was read as a folder to walk; or one something is mounted on \
         wasn't read as mounted on; or a flag that says neither kept a folder \
         from its walk; or a file kept elsewhere wasn't read as the file it is; \
         or a folder's mount status was looked for past what it says after it"
    );
}
