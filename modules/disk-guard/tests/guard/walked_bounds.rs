//! What a walk keeps at once, over folders made up: past what it keeps
//! in mind, or has room to list, it lays nothing twice and says what
//! it left out.

use super::walked::{Made, WHO, classes, held, row};
use disk_guard::units::shown;
use disk_guard::walked::{MOST, Most, count};

#[test]
fn a_walk_lays_what_it_has_no_room_to_keep_in_mind_to_no_class() {
    let mut made = Made::default();
    made.folder("/w", 1)
        .unlisted("/w/0", libc::EACCES)
        .folder("/w/a", 1)
        .file("/w/a/x", 3)
        .copy("/w/b", 100, 40, 5)
        .name_of("/w/c1", 10, 7)
        .name_of("/w/c2", 10, 7)
        .copy("/w/d", 150, 40, 5)
        .copy("/w/e", 100, 40, 6)
        .folder("/w/f", 1)
        .file("/w/f/y", 4)
        .name_of("/w/g1", 30, 9)
        .name_of("/w/g2", 30, 9);
    let declared = classes(&[("w", &["/w"], false)]);
    let closed = std::io::Error::from_raw_os_error(libc::EACCES);
    let unread = |folders: u64, why: &str| {
        format!(
            "{folders} of what lies beneath w's roots weren't read by {WHO}, the first \
             /w/0: {why}: it holds more than is said"
        )
    };
    let walked = count(&made, &declared, &[], 1, WHO, &|| false).unwrap();
    assert_eq!(
        held(&walked),
        (
            vec![row("w", 337, &[])],
            vec![unread(1, &closed.to_string())]
        ),
        "a walk with room for all it met didn't lay each file once, a clone's copies \
         as the most any shares, and say the one folder it couldn't list"
    );
    // Two folders, a clone and a file of two names are in mind once
    // /w/c1 is met: a folder, a clone and a name each take a place.
    let most = Most { minded: 4, ..MOST };
    let walked = count(made.keeping(most), &declared, &[], 1, WHO, &|| false).unwrap();
    let mindful = "the walk had as many files of several names, clones and folders in mind \
                   as it keeps, and one it forgot could be counted twice";
    let forgot = format!(
        "3 times a file of several names or a clone's copy was met with 4 files, clones \
         and folders in mind, as many as a walk keeps: up to {} that such a file holds or \
         such a copy shares is laid to no class, since one forgotten could be counted \
         twice",
        shown(120)
    );
    let unwalked = format!(
        "1 of the folders beneath the roots weren't walked into, the first /w/f: {mindful}"
    );
    assert_eq!(
        held(&walked),
        (
            vec![row("w", 243, &[])],
            vec![forgot, unwalked, unread(2, &closed.to_string())]
        ),
        "a walk with four things in mind and room for no more didn't lay what it had in \
         mind as before (a second name nowhere, a known clone's larger copy as the more \
         it shares), or laid more than a new clone's copy holds alone, or walked into a \
         new folder, or didn't say the bound apart from the folder it couldn't list"
    );
}

#[test]
fn a_walk_lists_only_as_many_entries_at_once_as_it_has_room_for() {
    let mut made = Made::default();
    made.folder("/u", 1).folder("/v", 1).folder("/w", 1);
    for name in ["1", "2", "3", "4", "5"] {
        made.file(&format!("/u/{name}"), 1);
    }
    for name in ["1", "2", "3", "4", "5", "6", "7"] {
        made.file(&format!("/v/{name}"), 1);
    }
    made.file("/w/a", 10)
        .folder("/w/d", 1)
        .file("/w/d/x", 20)
        .folder("/w/d/deep", 1)
        .file("/w/d/deep/y", 40)
        .folder("/w/e", 1)
        .file("/w/e/p", 1)
        .file("/w/e/q", 1)
        .file("/w/e/r", 1)
        .folder("/w/g", 1)
        .file("/w/g/s", 100)
        .file("/w/g/t", 200);
    let declared = classes(&[
        ("u", &["/u"], false),
        ("v", &["/v"], false),
        ("w", &["/w"], false),
    ]);
    let most = Most { listed: 6, ..MOST };
    let walked = count(made.keeping(most), &declared, &[], 1, WHO, &|| false).unwrap();
    let wide = |room: u8| {
        format!("it holds more entries than the {room} a walk had room left to list at once")
    };
    assert_eq!(
        (held(&walked), walked.roots, walked.read),
        (
            (
                vec![row("u", 5, &[]), row("w", 330, &[])],
                vec![
                    format!("v's root /v wasn't read by {WHO}: {}", wide(6)),
                    "2 of the folders beneath the roots weren't listed, the first \
                     /w/d/deep: each holds more entries than the walk had room left to \
                     list at once, the folders above it held listed"
                        .to_owned(),
                    "v is left out, none of its roots read: what it holds is in what no \
                     class counted"
                        .to_owned(),
                    format!(
                        "2 of what lies beneath w's roots weren't read by {WHO}, the first \
                         /w/d/deep: {}: it holds more than is said",
                        wide(0)
                    ),
                ]
            ),
            3,
            2
        ),
        "with room for six entries at once, a root of seven wasn't said unread with the \
         room it had, or a root wasn't listed once the root before it was walked and let \
         go, or a folder was listed past the room its root and the folders above it \
         left, or one wasn't listed once the folders before it were walked and let go"
    );
}
