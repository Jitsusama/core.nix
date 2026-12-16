//! A walk of a disk's classes over folders made up, where a folder or
//! a file has more than one name: each is counted once, in one class.

use super::walked::{Made, WHO, classes, held, row};
use disk_guard::walked::count;
use std::path::PathBuf;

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
        .file("/data/home/lone", 9)
        .file("/data/home/swapfile", 32)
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
        ("data", &["/data", "/data"], false),
        // Counted a folder apart: one it doesn't walk into is no item.
        ("home", &["/home"], true),
        ("lone", &["/home/other/lone"], false),
        ("renamed", &["/home/me/cache"], false),
        ("swapped", &["/data/swap"], false),
    ]);
    // The kernel names a swap file by the one name it was given.
    let swaps = ["/data/paging", "/data/swap", "/home/me/swapfile"].map(PathBuf::from);
    let walked = count(&made, &declared, &swaps, 1, WHO, &|| false).unwrap();
    assert_eq!(
        (held(&walked), walked.files, walked.roots, walked.read),
        (
            (
                vec![
                    row("cache", 0, &[]),
                    row("data", 133, &[]),
                    row("home", 1, &[]),
                    row("lone", 9, &[]),
                    row("renamed", 7, &[]),
                    row("swapped", 0, &[]),
                ],
                vec![
                    "cache's root /data/home/cache is /home/me/cache by another name, and \
                     is counted there: declare it once"
                        .to_owned(),
                    "data's root /data is declared twice, and is counted once".to_owned(),
                    "/data/swap is a swap file, so it is counted as that and not as the \
                     class that declares it: declare it in none"
                        .to_owned(),
                    "2 of the folders beneath the roots have the number of one walked \
                     before and weren't walked again, the first /home/me: a folder mounted \
                     at two places is counted where it was first met, and one that only \
                     shares a number is in no class"
                        .to_owned(),
                ]
            ),
            6,
            7,
            7
        ),
        "a folder mounted at a second place was walked at both; or a root come to by \
         another name, a folder or a file, was laid to the class above it; or a root \
         that is another's was counted again, or at the earlier of the two; or a root \
         declared twice was walked twice; or a folder mounted beneath itself was walked \
         round; or a swap file was laid to a class, by the kernel's name for it or \
         another; or a folder not walked into was said as an item"
    );
}

#[test]
fn a_root_is_the_folder_it_was_when_the_count_began() {
    let mut made = Made::default();
    made.folder("/", 1)
        .folder("/a", 1)
        .file("/a/mine", 5)
        .folder("/b", 1)
        .file("/b/another_s", 50)
        .put("/a", "/b");
    let declared = classes(&[("a", &["/a"], false)]);
    let walked = count(&made, &declared, &[], 1, WHO, &|| false).unwrap();
    assert_eq!(
        held(&walked),
        (vec![row("a", 5, &[])], Vec::new()),
        "a root was opened a second time, and what was put at its path since was walked \
         in its place"
    );
}
