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
        .name_of("/w/a1", 10, 7)
        .name_of("/w/a2", 10, 7)
        .name_of("/w/b1", 20, 8)
        .name_of("/w/b2", 20, 8)
        .copy("/w/c1", 100, 40, 5)
        .copy("/w/c2", 100, 40, 5)
        .folder("/w/d", 1)
        .file("/w/d/x", 3)
        .folder("/w/e", 1)
        .file("/w/e/y", 4)
        .name_of("/w/f1", 30, 9)
        .name_of("/w/f2", 30, 9);
    let declared = classes(&[("w", &["/w"], false)]);
    let walked = count(&made, &declared, &[], 1, WHO, &|| false).unwrap();
    assert_eq!(
        held(&walked),
        (vec![row("w", 207, &[])], Vec::new()),
        "a walk with room for all it met didn't lay each file once and say nothing"
    );
    let most = Most { minded: 2, ..MOST };
    let walked = count(made.keeping(most), &declared, &[], 1, WHO, &|| false).unwrap();
    let forgot = format!(
        "4 files of several names or copies of a clone, holding up to {}, were met with \
         2 files, clones and folders in mind, as many as a walk keeps: they are laid to \
         no class, since one forgotten could be counted twice",
        shown(180)
    );
    let unread = format!(
        "2 of what lies beneath w's roots weren't read by {WHO}, the first /w/d: the walk \
         had as many files of several names, clones and folders in mind as it keeps, and \
         one it forgot could be counted twice: it holds more than is said"
    );
    assert_eq!(
        held(&walked),
        (vec![row("w", 110, &[])], vec![forgot, unread]),
        "a walk with two things in mind and room for no more didn't lay the two files \
         of several names it met first, each copy's own bytes and nothing else, or \
         didn't say the files and the folders it left out"
    );
}

#[test]
fn a_walk_lists_only_as_many_entries_at_once_as_it_has_room_for() {
    let mut made = Made::default();
    made.folder("/v", 1);
    for name in ["1", "2", "3", "4", "5", "6", "7"] {
        made.file(&format!("/v/{name}"), 1);
    }
    made.folder("/w", 1)
        .file("/w/a", 10)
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
    let declared = classes(&[("v", &["/v"], false), ("w", &["/w"], false)]);
    let most = Most { listed: 6, ..MOST };
    let walked = count(made.keeping(most), &declared, &[], 1, WHO, &|| false).unwrap();
    let wide = "it holds more entries than a walk lists at once";
    assert_eq!(
        (held(&walked), walked.roots, walked.read),
        (
            (
                vec![row("w", 330, &[])],
                vec![
                    format!("v's root /v wasn't read by {WHO}: {wide}"),
                    "v is left out, none of its roots read: what it holds is in what no \
                     class counted"
                        .to_owned(),
                    format!(
                        "2 of what lies beneath w's roots weren't read by {WHO}, the first \
                         /w/d/deep: {wide}: it holds more than is said"
                    ),
                ]
            ),
            2,
            1
        ),
        "with room for six entries at once, a root of seven wasn't said unread, or a \
         folder was listed past the room its root and the folders above it left, or \
         one wasn't listed once the folders before it were walked and let go"
    );
}
