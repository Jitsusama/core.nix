//! What a Btrfs tree search's items say, read from buffers built as the
//! kernel builds them: a header in the machine's own order, then the
//! item as the disk keeps it. The searches themselves, which ask the
//! kernel, are the VM test's to prove.

use disk_guard::runs::Part;
use disk_guard::tree_search::{
    EXTENT_DATA, INODE_EXTREF, INODE_REF, Item, Key, Lies, MOVES, ROOT_BACKREF, ROOT_ITEM, Root,
    commit_ended, items, late_commit,
};
use std::ffi::OsString;

fn key(objectid: u64, kind: u32, offset: u64) -> Key {
    Key {
        objectid,
        kind,
        offset,
    }
}

/// One result as the kernel writes it: the transaction, the key's
/// object and offset, its type and the body's length, then the body.
fn result(key: Key, body: &[u8]) -> Vec<u8> {
    let mut result = Vec::new();
    result.extend(7u64.to_ne_bytes());
    result.extend(key.objectid.to_ne_bytes());
    result.extend(key.offset.to_ne_bytes());
    result.extend(key.kind.to_ne_bytes());
    result.extend(u32::try_from(body.len()).unwrap().to_ne_bytes());
    result.extend(body);
    result
}

/// A file's part: the kind of part it is, and the run it's kept in.
fn part(kind: u8, at: u64, bytes: u64) -> Vec<u8> {
    let mut body = vec![0u8; 53];
    body[20] = kind;
    body[21..29].copy_from_slice(&at.to_le_bytes());
    body[29..37].copy_from_slice(&bytes.to_le_bytes());
    // What the part reads of its run: less than the run, as after a
    // rewrite in part.
    body[45..53].copy_from_slice(&4096u64.to_le_bytes());
    body
}

/// A file's part kept in a run of `kept` bytes that is `of` long once
/// read, of which the part reads `bytes` from `from`.
fn reading(kept: u64, of: u64, from: u64, bytes: u64) -> Vec<u8> {
    let mut body = part(1, 13 << 30, kept);
    // Kept compressed where it is shorter kept than read.
    body[16] = u8::from(kept < of);
    body[8..16].copy_from_slice(&of.to_le_bytes());
    body[37..45].copy_from_slice(&from.to_le_bytes());
    body[45..53].copy_from_slice(&bytes.to_le_bytes());
    body
}

/// A subvolume's root as the tree of roots keeps one.
fn root(generation: u64, at: u64, tree_bytes: u64, references: u32) -> Vec<u8> {
    let mut body = vec![0u8; 439];
    body[160..168].copy_from_slice(&generation.to_le_bytes());
    body[176..184].copy_from_slice(&at.to_le_bytes());
    body[192..200].copy_from_slice(&tree_bytes.to_le_bytes());
    body[216..220].copy_from_slice(&references.to_le_bytes());
    body
}

/// The one item `bytes` holds.
fn only(bytes: &[u8]) -> Item<'_> {
    let found = items(bytes, 1);
    assert_eq!(found.len(), 1, "one result holds one item");
    found[0]
}

#[test]
fn a_buffers_items_are_read_in_order_and_one_cut_short_ends_them() {
    let first = key(257, INODE_REF, 256);
    let second = key(257, EXTENT_DATA, 0);
    let mut buffer = result(first, b"\0\0\0\0\0\0\0\0\x01\0a");
    buffer.extend(result(second, &part(1, 1 << 30, 8192)));
    let found = items(&buffer, 2);
    let keys: Vec<Key> = found.iter().map(|item| item.key).collect();
    assert_eq!(keys, [first, second], "each with its key");
    assert_eq!(found[1].body.len(), 53, "and its body, as long as it says");
    assert_eq!(
        items(&buffer, 1).len(),
        1,
        "no more than the kernel counted"
    );
    assert_eq!(
        items(&buffer[..buffer.len() - 1], 2).len(),
        1,
        "a body the buffer ends within isn't read as a shorter one"
    );
    assert_eq!(
        items(&buffer, 3).len(),
        2,
        "nor one counted that isn't there"
    );
    assert!(items(&[], 1).is_empty(), "an empty buffer holds none");
}

#[test]
fn a_files_part_gives_the_whole_run_it_names_and_data_kept_in_the_tree_gives_none() {
    let at = key(300, EXTENT_DATA, 4096);
    let regular = result(at, &part(1, 13 << 30, 128 << 10));
    assert_eq!(
        only(&regular).run(),
        Some((13 << 30, 128 << 10)),
        "the run's whole length on the disk, whatever the part reads of it"
    );
    let reserved = result(at, &part(2, 5 << 30, 1 << 30));
    assert_eq!(
        only(&reserved).run(),
        Some((5 << 30, 1 << 30)),
        "room reserved and not yet written is held all the same"
    );
    let inline = result(at, &part(0, 0x006f_6c6c_6568, 5));
    assert_eq!(only(&inline).run(), None, "data kept in the tree itself");
    let hole = result(at, &part(1, 0, 0));
    assert_eq!(only(&hole).run(), None, "a hole is kept nowhere");
    let other = result(key(300, INODE_REF, 256), &part(1, 13 << 30, 4096));
    assert_eq!(only(&other).run(), None, "only a file's part names a run");
    let short = result(at, &part(1, 13 << 30, 4096)[..30]);
    assert_eq!(only(&short).run(), None, "nor one that ends before it does");
}

#[test]
fn a_files_part_says_what_it_reads_of_its_run_only_where_that_is_less_than_all_of_it() {
    let at = key(300, EXTENT_DATA, 4096);
    let read = |body: &[u8]| only(&result(at, body)).part();
    let block = 4096;
    assert_eq!(
        read(&reading(32 * 4096, 32 * 4096, 0, 32 * 4096)),
        None,
        "a fresh file's part reads its whole run"
    );
    let middle = Part {
        from: 8 * block,
        bytes: 4 * block,
        of: 32 * block,
    };
    assert_eq!(
        read(&reading(32 * 4096, 32 * 4096, 8 * 4096, 4 * 4096)),
        Some(middle),
        "one left by a rewrite around it reads a stretch of the run"
    );
    let head = Part {
        from: 0,
        bytes: 4 * block,
        of: 32 * block,
    };
    assert_eq!(
        read(&reading(3 * 4096, 32 * 4096, 0, 4 * 4096)),
        Some(head),
        "from its start too, and of a run kept compressed in the bytes it is once read"
    );
    assert_eq!(
        read(&reading(3 * 4096, 32 * 4096, 0, 32 * 4096)),
        None,
        "a compressed run read whole is read whole, however short it is kept"
    );
    assert_eq!(
        read(&reading(1 << 33, 1 << 33, 4096, 4096)),
        None,
        "a run longer than any a file is written in is taken as read whole"
    );
    let start = Part {
        from: 0,
        bytes: block,
        of: 8 * block,
    };
    assert_eq!(
        read(&reading(8 * 4096, 4096, 0, 4096)),
        Some(start),
        "a run kept as written is as long as it is kept, though its item says it shorter \
         read: taken at the item's word, a file that reads its first block read it whole"
    );
    let mut longer = reading(8 * 4096, 8 * 4096, 0, 8 * 4096);
    longer[8..16].copy_from_slice(&(16u64 * 4096).to_le_bytes());
    assert_eq!(
        read(&longer),
        None,
        "nor is it longer where its item says it longer read: a part as long as the run is \
         kept reads it whole"
    );
    assert_eq!(
        read(&part(1, 13 << 30, 4096)[..50]),
        None,
        "as is one cut short"
    );
}

#[test]
fn a_files_name_gives_the_folder_it_lies_in() {
    let mut body = vec![0u8; 8];
    body.extend(9u16.to_le_bytes());
    body.extend(b"notes.txtsecond");
    let beside = result(key(300, INODE_REF, 280), &body);
    assert_eq!(
        only(&beside).named(),
        Some((280, OsString::from("notes.txt"))),
        "the key's offset is the folder, and the first name is taken"
    );
    let mut body = Vec::new();
    body.extend(281u64.to_le_bytes());
    body.extend(3u64.to_le_bytes());
    body.extend(4u16.to_le_bytes());
    body.extend(b"long");
    let apart = result(key(300, INODE_EXTREF, 0xdead_beef), &body);
    assert_eq!(
        only(&apart).named(),
        Some((281, OsString::from("long"))),
        "a name kept apart says its folder itself"
    );
    let cut = result(
        key(300, INODE_REF, 280),
        &[0, 0, 0, 0, 0, 0, 0, 0, 9, 0, b'n'],
    );
    assert_eq!(only(&cut).named(), None, "a name the item ends within");
    let part = result(key(300, EXTENT_DATA, 0), &part(1, 4096, 4096));
    assert_eq!(only(&part).named(), None, "only a name names a folder");
}

#[test]
fn a_root_is_a_subvolume_that_stands_with_its_stamp_and_its_trees_size() {
    let stands = result(key(257, ROOT_ITEM, 0), &root(88, 5 << 30, 3 << 20, 1));
    assert_eq!(
        only(&stands).root(),
        Some(Root {
            id: 257,
            generation: 88,
            at: 5 << 30,
            tree_bytes: 3 << 20
        })
    );
    let first = result(key(5, ROOT_ITEM, 0), &root(9, 4096, 16_384, 1));
    assert_eq!(only(&first).root().map(|root| root.id), Some(5));
    let going = result(key(258, ROOT_ITEM, 0), &root(88, 5 << 30, 3 << 20, 0));
    assert_eq!(only(&going).root(), None, "one being deleted holds no name");
    for own in [2, 7, 255, u64::MAX - 8] {
        let tree = result(key(own, ROOT_ITEM, 0), &root(88, 5 << 30, 3 << 20, 1));
        assert_eq!(
            only(&tree).root(),
            None,
            "tree {own} is the filesystem's own"
        );
    }
    let short = result(key(257, ROOT_ITEM, 0), &root(88, 4096, 4096, 1)[..200]);
    assert_eq!(only(&short).root(), None, "one that ends before its count");
}

#[test]
fn the_tree_runs_are_moved_through_gives_its_stamp_and_no_other_tree_does() {
    let moves = result(key(MOVES, ROOT_ITEM, 0), &root(88, 5 << 30, 16_384, 1));
    let stamp = only(&moves).moves();
    assert_eq!(stamp, Some((88, 5 << 30)), "its transaction and its top");
    let subvolume = result(key(257, ROOT_ITEM, 0), &root(88, 5 << 30, 16_384, 1));
    assert_eq!(
        only(&subvolume).moves(),
        None,
        "a subvolume is no such tree"
    );
    let short = result(key(MOVES, ROOT_ITEM, 0), &root(88, 4096, 4096, 1)[..170]);
    assert_eq!(only(&short).moves(), None, "one that ends before its top");
}

#[test]
fn where_a_subvolume_lies_is_the_subvolume_and_folder_that_hold_it_and_its_name() {
    let mut body = Vec::new();
    body.extend(301u64.to_le_bytes());
    body.extend(12u64.to_le_bytes());
    body.extend(6u16.to_le_bytes());
    body.extend(b"tree-a");
    let lies = result(key(260, ROOT_BACKREF, 257), &body);
    assert_eq!(
        only(&lies).lies_in(),
        Some(Lies {
            tree: 257,
            folder: 301,
            name: OsString::from("tree-a")
        }),
        "the key's offset is the subvolume that holds it"
    );
    let root = result(key(260, ROOT_ITEM, 0), &root(1, 4096, 4096, 1));
    assert_eq!(only(&root).lies_in(), None, "only that item says where");
}

#[test]
fn keys_order_by_object_then_type_then_offset_and_the_next_carries() {
    assert!(key(1, 200, u64::MAX) < key(2, 0, 0), "the object first");
    assert!(key(2, 12, u64::MAX) < key(2, 108, 0), "then the type");
    assert!(key(2, 108, 1) < key(2, 108, 2), "then the offset");
    assert_eq!(key(2, 108, 1).next(), Some(key(2, 108, 2)));
    assert_eq!(
        key(2, 108, u64::MAX).next(),
        Some(key(2, 109, 0)),
        "past the last offset the type steps"
    );
    assert_eq!(
        key(2, 255, u64::MAX).next(),
        Some(key(3, 0, 0)),
        "a type is a byte on the disk, so past 255 the object steps"
    );
    assert_eq!(Key::MOST.next(), None, "nothing follows the last key");
    assert_eq!(Key::LEAST, key(0, 0, 0));
}

#[test]
fn a_late_commit_is_left_by_a_count_at_idle_priority_and_synced_by_any_other() {
    let asked = std::cell::Cell::new(0);
    let sync = || {
        asked.set(asked.get() + 1);
        Err(std::io::Error::from_raw_os_error(libc::EIO))
    };
    assert_eq!(late_commit(true, sync).ok(), Some(()), "left to land");
    assert_eq!(asked.get(), 0, "at idle priority no sync is asked");
    let failed = late_commit(false, sync).unwrap_err();
    assert_eq!(asked.get(), 1, "by hand it is, once");
    assert_eq!(
        failed.raw_os_error(),
        Some(libc::EIO),
        "and its failure is the count's"
    );
    let said = commit_ended(Err(failed)).unwrap_err().to_string();
    assert!(said.contains("committing the disk's trees"), "{said}");
    assert_eq!(late_commit(false, || Ok(())).ok(), Some(()), "a sync made");
}

#[test]
fn a_commit_a_read_only_disk_refuses_is_as_one_made_and_any_other_failure_is_said_as_its() {
    let failed = |errno| Err(std::io::Error::from_raw_os_error(errno));
    assert_eq!(commit_ended(Ok(())).ok(), Some(()), "a commit made");
    // Nothing is pending on a disk the kernel has made read-only, so
    // its stamp can't move under the count.
    assert_eq!(commit_ended(failed(libc::EROFS)).ok(), Some(()));
    let said = commit_ended(failed(libc::EIO)).unwrap_err().to_string();
    assert!(
        said.starts_with("committing the disk's trees before it is counted: "),
        "said as the commit's: {said}"
    );
}
