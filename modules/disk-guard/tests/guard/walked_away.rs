//! What a walk never opens: a folder kept elsewhere, and a folder
//! something is mounted on, each known by what its listing says.

use super::walked::{Made, WHO, classes, held, record, row};
use disk_guard::walked::records;
use disk_guard::walked::{Kind, count};

#[test]
fn a_walk_asks_after_what_is_mounted_on_a_folder_and_never_opens_it() {
    let mut made = Made::default();
    made.folder("/w", 1)
        .file("/w/x", 3)
        .mounted_on("/w/share")
        .mounted_on("/w/unlisted")
        .mounted_on("/w/volume");
    // One mount on a disk of its own, one on a volume of the disk
    // counted, and one the machine lists no mount at.
    made.over.insert("/w/share".into(), None);
    made.over.insert("/w/volume".into(), Some(1));
    let declared = classes(&[("w", &["/w"], false)]);
    let walked = count(&made, &declared, &[], 1, WHO, &|| false).unwrap();
    let unlisted = std::io::Error::from_raw_os_error(libc::ENOENT);
    assert_eq!(
        held(&walked),
        (
            vec![row("w", 3, &[])],
            vec![format!(
                "2 of what lies beneath w's roots weren't read by {WHO}, the first \
                 /w/unlisted: {unlisted}: it holds more than is said"
            )]
        ),
        "a folder something is mounted on was opened, which none of these can be; or \
         another disk's mount was said unread; or a volume of this disk, or a mount \
         the machine doesn't list, wasn't"
    );
}

#[test]
fn a_folder_s_record_says_whether_it_is_kept_elsewhere_or_mounted_on() {
    let returned = [records::COMMON & !0x2000_0000, 0, records::FOLDERS, 0, 0];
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
    let answer = [
        folder("plain", 0, 0),
        folder("away", 0x4000_0000, 0),
        folder("mounted", 0, 1),
        folder("mounted-away", 0x4000_0000, 3),
        folder("waits", 0, 2),
        // Flags a walk reads nothing from.
        folder("hidden", 0x8000, 0),
        file,
    ]
    .concat();
    let read = records::read(&answer, 7).unwrap();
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
        ],
        "a folder kept elsewhere, or one a filesystem is mounted at its first \
         opening, was read as a folder to walk; or one something is mounted on \
         wasn't read as mounted on; or a flag that says neither kept a folder \
         from its walk; or a file kept elsewhere wasn't read as the file it is"
    );
}
