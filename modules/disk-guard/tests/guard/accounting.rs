//! A disk's account: its own lines read from a made-up sysfs directory
//! holding what a real Btrfs disk said of itself on 9 December, the swap
//! files the kernel lists, and what `disk-guard account` says of any
//! disk. The lines of a mounted Btrfs disk are the VM test's to prove.

use disk_guard::accounting::{
    Account, Chunks, Class, Counted, Item, Pool, SWAP, Swap, keep, kept, pool, swap_files,
    unescaped,
};
use std::fs;
use std::path::{Path, PathBuf};

/// A Btrfs disk's sysfs directory as the kernel wrote one: 1,023 GB with
/// data kept once and metadata twice, 75 GB of it in no chunk.
pub(crate) fn sysfs(root: &Path) -> PathBuf {
    let sysfs = root.join("0f1e2d3c-4b5a-6978-8796-a5b4c3d2e1f0");
    let write = |file: &str, number: u64| {
        let path = sysfs.join(file);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, format!("{number}\n")).unwrap();
    };
    write("devices/nvme0n1p2/size", 1_998_276_608);
    write("allocation/data/disk_total", 844_846_071_808);
    write("allocation/data/disk_used", 651_766_779_904);
    write("allocation/metadata/disk_total", 103_079_215_104);
    write("allocation/metadata/disk_used", 46_582_661_120);
    write("allocation/metadata/total_bytes", 51_539_607_552);
    write("allocation/metadata/bytes_used", 23_291_330_560);
    write("allocation/system/disk_total", 16_777_216);
    write("allocation/system/disk_used", 327_680);
    sysfs
}

/// The account of that disk as the guard would read it: 268 GB free for
/// files, and a 128 GiB swap file.
pub(crate) fn account(pool: Pool) -> Account {
    Account {
        path: PathBuf::from("/"),
        size: 1_023_117_623_296,
        free: 268_253_802_496,
        pool: Some(pool),
        swap: vec![Swap {
            path: PathBuf::from("/swap/swapfile"),
            bytes: 137_438_949_376,
            used: 34_726_125_568,
        }],
        classes: vec![Class {
            name: SWAP.to_owned(),
            own: 137_438_949_376,
            roots: vec![PathBuf::from("/swap/swapfile")],
            ..Class::default()
        }],
        between: 0,
        unread: None,
        counted_at: None,
        notes: Vec::new(),
    }
}

#[test]
fn a_btrfs_disks_lines_sum_to_its_size_with_each_chunks_empty_room_apart() {
    let dir = tempfile::tempdir().unwrap();
    let pool = pool(&sysfs(dir.path())).unwrap();
    assert_eq!(pool.devices, 1_023_117_623_296, "sectors are 512 bytes");
    assert_eq!(
        pool.metadata,
        Chunks {
            cut: 103_079_215_104,
            stored: 46_582_661_120
        },
        "metadata is counted with both its copies, as it lies on the disk"
    );
    assert_eq!(pool.unallocated(), 75_175_559_168, "what no chunk holds");
    let lines = account(pool).lines();
    assert_eq!(
        lines,
        [
            ("data stored", 651_766_779_904),
            ("data chunks' empty room", 193_079_291_904),
            ("metadata stored", 46_582_661_120),
            ("metadata chunks' empty room", 56_496_553_984),
            ("system chunks", 16_777_216),
            ("unallocated", 75_175_559_168),
        ],
        "each kind's stored and empty bytes, then what's unallocated"
    );
    let whole: u64 = lines.iter().map(|(_, bytes)| bytes).sum();
    assert_eq!(whole, pool.devices, "the lines leave none of the disk out");
}

#[test]
fn a_disk_whose_sysfs_lacks_a_line_has_no_account_rather_than_a_wrong_one() {
    let dir = tempfile::tempdir().unwrap();
    let sysfs = sysfs(dir.path());
    fs::remove_file(sysfs.join("allocation/metadata/disk_used")).unwrap();
    let error = pool(&sysfs).unwrap_err();
    assert_eq!(
        error.kind(),
        std::io::ErrorKind::NotFound,
        "a line that can't be read isn't taken as nothing stored: {error}"
    );
}

#[test]
fn what_no_class_counted_is_the_data_stored_less_every_class() {
    let dir = tempfile::tempdir().unwrap();
    let account = account(pool(&sysfs(dir.path())).unwrap());
    assert_eq!(account.divided(), 651_766_779_904, "the data stored");
    assert_eq!(
        account.uncounted(),
        651_766_779_904 - 137_438_949_376,
        "the swap file's bytes are counted, the rest said as not yet"
    );
    assert_eq!(
        account.used(),
        754_863_820_800,
        "as the guard's bands count"
    );
    let said = account.json();
    assert_eq!(said["schema"], "disk-guard.account/2", "{said}");
    assert!(said["counted_at"].is_null(), "no count was kept: {said}");
    assert_eq!(said["uncounted_bytes"], 514_327_830_528_u64, "{said}");
    assert_eq!(said["classes"][0]["name"], "swap files", "{said}");
    assert_eq!(
        said["classes"][0]["own_bytes"], 137_438_949_376_u64,
        "{said}"
    );
    assert_eq!(said["classes"][0]["roots"][0], "/swap/swapfile", "{said}");
    assert_eq!(
        said["btrfs"]["metadata"]["empty_bytes"], 56_496_553_984_u64,
        "{said}"
    );
    assert_eq!(
        said["btrfs"]["unallocated_bytes"], 75_175_559_168_u64,
        "{said}"
    );
    assert_eq!(
        said["lines"][3]["name"], "metadata chunks' empty room",
        "{said}"
    );
    assert_eq!(
        said["swap_files"][0]["used_bytes"], 34_726_125_568_u64,
        "{said}"
    );
}

pub(crate) const GIB: u64 = 1 << 30;

/// A class as the machine's guard counts one that counts each folder
/// in its root apart: `trees` work trees, the first holding most.
pub(crate) fn trees(trees: u64) -> Class {
    Class {
        name: "work trees".to_owned(),
        own: 40 * GIB,
        shared: 6 * GIB,
        unread: Some(7 * GIB),
        roots: vec![PathBuf::from("/home/u/trees")],
        made_by: "the harness".to_owned(),
        what_for: "one for each session's work".to_owned(),
        items: (1..=trees)
            .map(|tree| Item {
                name: format!("tree-{tree}"),
                own: (trees + 1 - tree) * GIB,
                shared: GIB,
                unread: Some(tree * GIB / 4),
            })
            .collect(),
    }
}

/// A count of the disk `root` is on, ended at `at`, with `root` among
/// its work trees' roots: a count kept of a disk that isn't Btrfs is
/// said only where a root of a class it counted lies on that disk, and
/// a case's own folder is on whatever disk its machine gives it.
pub(crate) fn counted_on(root: &Path, at: f64) -> Counted {
    let mut counted = counted(disk_guard::pool::pool(root).unwrap(), at);
    counted.classes[0].roots.push(root.to_path_buf());
    counted
}

/// A count of the disk numbered `disk`, ended at `at`.
pub(crate) fn counted(disk: u64, at: f64) -> Counted {
    Counted {
        disk,
        at,
        classes: vec![trees(7)],
        between: 2 * GIB,
        unread: Some(9 * GIB),
        runs: 1_000,
        subvolumes: 9,
        read: 3,
        seconds: 1.5,
        disk_read: Some(4096),
        kept_bytes: 2_000,
        notes: Vec::new(),
    }
}

#[test]
fn what_classes_share_between_them_is_counted_once_and_isnt_said_as_uncounted() {
    let dir = tempfile::tempdir().unwrap();
    let mut account = account(pool(&sysfs(dir.path())).unwrap());
    account.classes.push(trees(2));
    account.between = 2 * GIB;
    account.counted_at = Some(1_796_850_000.0);
    assert_eq!(
        account.uncounted(),
        651_766_779_904 - 137_438_949_376 - 42 * GIB,
        "each class's own and, once, what they share between them"
    );
    let said = account.json();
    assert_eq!(said["counted_at"], 1_796_850_000.0, "{said}");
    assert_eq!(said["shared_between_classes_bytes"], 2 * GIB, "{said}");
    let class = &said["classes"][1];
    assert_eq!(class["shared_bytes"], 6 * GIB, "{said}");
    assert_eq!(class["made_by"], "the harness", "{said}");
    assert_eq!(class["for"], "one for each session's work", "{said}");
    assert_eq!(class["items"][0]["name"], "tree-1", "{said}");
    assert_eq!(class["items"][0]["own_bytes"], 2 * GIB, "{said}");
    assert_eq!(class["items"][1]["shared_bytes"], GIB, "{said}");
    account.between = u64::MAX / 2;
    assert_eq!(
        account.uncounted(),
        0,
        "a count older than the disk's lines never says less than nothing"
    );
}

#[test]
fn a_count_is_kept_for_any_account_to_read_in_place_of_the_last_of_its_disk() {
    let dir = tempfile::tempdir().unwrap();
    let state = dir.path().join("state");
    assert_eq!(kept(&state), [], "a guard that never counted kept none");
    fs::create_dir_all(&state).unwrap();
    keep(&state, counted(1, 10.0)).unwrap();
    keep(&state, counted(2, 20.0)).unwrap();
    keep(&state, counted(1, 30.0)).unwrap();
    let all = kept(&state);
    let read: Vec<(u64, f64)> = all.iter().map(|count| (count.disk, count.at)).collect();
    assert_eq!(
        read,
        [(2, 20.0), (1, 30.0)],
        "one for each disk, the latest"
    );
    assert_eq!(all[1], counted(1, 30.0), "kept whole");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = fs::metadata(state.join("account.json"))
            .unwrap()
            .permissions();
        assert_eq!(
            mode.mode() & 0o777,
            0o644,
            "the machine's guard writes it and any account reads it"
        );
    }
    fs::write(state.join("account.json"), "{ cut sho").unwrap();
    assert_eq!(kept(&state), [], "one that won't read is a count not made");
}

#[test]
fn a_count_kept_while_another_disks_is_being_kept_waits_and_loses_neither() {
    let dir = tempfile::tempdir().unwrap();
    let state = dir.path().join("state");
    fs::create_dir_all(&state).unwrap();
    let lock = fs::File::create(state.join("account.lock")).unwrap();
    rustix::fs::flock(&lock, rustix::fs::FlockOperation::LockExclusive).unwrap();
    let theirs = state.clone();
    let keeping = std::thread::spawn(move || keep(&theirs, counted(1, 10.0)));
    // Long enough for a keep that took no lock to have read the counts
    // kept, none, before the other disk's is written beneath it.
    std::thread::sleep(std::time::Duration::from_millis(100));
    let other = serde_json::to_vec(&[counted(2, 20.0)]).unwrap();
    fs::write(state.join("account.json"), other).unwrap();
    drop(lock);
    keeping.join().unwrap().unwrap();
    let disks: Vec<u64> = kept(&state).iter().map(|count| count.disk).collect();
    assert_eq!(disks, [2, 1], "the one kept meanwhile is kept still");
}

#[test]
fn a_count_thirty_days_older_than_the_one_kept_is_of_a_disk_gone_and_let_go() {
    let dir = tempfile::tempdir().unwrap();
    let day = 24.0 * 3600.0;
    keep(dir.path(), counted(1, 100.0)).unwrap();
    keep(dir.path(), counted(2, 100.0 + day)).unwrap();
    keep(dir.path(), counted(3, 100.0 + 30.0 * day)).unwrap();
    let disks: Vec<u64> = kept(dir.path()).iter().map(|count| count.disk).collect();
    assert_eq!(disks, [2, 3], "the one thirty days older is let go");
}

#[test]
fn what_a_count_says_of_the_declaration_is_said_with_the_account() {
    let dir = tempfile::tempdir().unwrap();
    let mut account = account(pool(&sysfs(dir.path())).unwrap());
    assert_eq!(account.json()["count_notes"], serde_json::json!([]));
    account.notes = vec!["/home/u/trees is reached through a link".to_owned()];
    let said = account.json();
    assert_eq!(
        said["count_notes"][0], "/home/u/trees is reached through a link",
        "{said}"
    );
}

#[test]
fn a_disk_that_isnt_btrfs_has_two_lines_and_divides_all_thats_used() {
    let account = Account {
        pool: None,
        swap: Vec::new(),
        classes: Vec::new(),
        ..account(Pool {
            devices: 0,
            data: Chunks { cut: 0, stored: 0 },
            metadata: Chunks { cut: 0, stored: 0 },
            system: Chunks { cut: 0, stored: 0 },
        })
    };
    assert_eq!(
        account.lines(),
        [
            ("used", 754_863_820_800),
            ("free for files", 268_253_802_496)
        ],
        "what's used and what's free, which sum to its size"
    );
    assert_eq!(account.uncounted(), 754_863_820_800, "nothing counted yet");
    assert!(account.json()["btrfs"].is_null(), "no chunks to say");
}

#[test]
fn the_swap_files_the_kernel_lists_are_read_and_a_partition_left_out() {
    let swaps = "Filename\t\t\t\tType\t\tSize\t\tUsed\t\tPriority\n\
                 /swap/swapfile                          file\t\t134217724\t33912232\t-1\n\
                 /dev/nvme0n1p3                          partition\t8388604\t0\t-2\n\
                 /var/a\\040swap                           file\t\t1048572\t0\t-3\n";
    let files = swap_files(swaps);
    let read: Vec<(&Path, u64, u64)> = files
        .iter()
        .map(|swap| (swap.path.as_path(), swap.bytes, swap.used))
        .collect();
    assert_eq!(
        read,
        [
            (
                Path::new("/swap/swapfile"),
                134_217_724 * 1024,
                33_912_232 * 1024
            ),
            (Path::new("/var/a swap"), 1_048_572 * 1024, 0),
        ],
        "sizes are in KiB, a space in a name is written as its octal"
    );
    assert_eq!(swap_files(""), [], "a machine with no swap lists none");
}

// The kernel writes a space, a tab, a newline and a backslash of a name
// as a backslash and three octal digits, and every other byte as it
// is: a name that is no text, read as text, came back as another name.
#[test]
fn a_name_the_kernel_wrote_is_read_back_byte_for_byte_whether_text_or_not() {
    use std::os::unix::ffi::OsStrExt;
    let read = |name: &[u8]| unescaped(name).as_bytes().to_vec();
    let rows: [(&[u8], &[u8]); 6] = [
        (b"/mnt/plain", b"/mnt/plain"),
        (b"/mnt/a\\040b\\011c\\012d\\134e", b"/mnt/a b\tc\nd\\e"),
        (b"/mnt/\xff\\040\xfe", b"/mnt/\xff \xfe"),
        (b"/mnt/a\\04", b"/mnt/a\\04"),
        (b"/mnt/a\\9zz", b"/mnt/a\\9zz"),
        (b"", b""),
    ];
    for (wrote, name) in rows {
        assert_eq!(
            read(wrote),
            name,
            "{} wasn't read back as the name it stands for",
            String::from_utf8_lossy(wrote)
        );
    }
    assert_eq!(
        unescaped("/var/a\\040swap"),
        "/var/a swap",
        "text is read as its bytes are"
    );
}

#[cfg(target_os = "linux")]
mod said {
    use crate::cli::{Machine, write_file};
    use serde_json::Value;
    use std::fs;

    /// A machine whose kernel lists a swap file on its disk, one on a
    /// path that isn't there and a partition.
    fn swapping() -> Machine {
        let machine = Machine::new();
        let swap = machine.root.join("swap/swapfile");
        write_file(&swap, "");
        let swaps = format!(
            "Filename\tType\tSize\tUsed\tPriority\n\
             {}\tfile\t2048\t1024\t-1\n\
             {}\tfile\t4096\t0\t-2\n\
             /dev/sda3\tpartition\t8192\t0\t-3\n",
            swap.display(),
            machine.root.join("gone/swapfile").display()
        );
        write_file(&machine.env.processes.join("swaps"), &swaps);
        machine
    }

    #[test]
    fn an_account_as_json_says_lines_that_sum_to_the_disk_and_its_swap_file() {
        let machine = swapping();
        let (code, out, err) = machine.run(&format!("account --json {}", machine.root.display()));
        assert_eq!((code, err.as_str()), (0, ""), "{out}");
        let said: Value = serde_json::from_str(&out).unwrap();
        assert_eq!(said["schema"], "disk-guard.account/2", "{out}");
        let whole: u64 = said["lines"]
            .as_array()
            .unwrap()
            .iter()
            .map(|line| line["bytes"].as_u64().unwrap())
            .sum();
        // On Btrfs the lines are its devices'; anywhere else, the
        // filesystem's own size.
        let size = said["btrfs"]["devices_bytes"]
            .as_u64()
            .unwrap_or_else(|| said["size_bytes"].as_u64().unwrap());
        assert_eq!(whole, size, "the lines leave none of the disk out: {out}");
        assert_eq!(said["classes"].as_array().unwrap().len(), 1, "{out}");
        assert_eq!(said["classes"][0]["name"], "swap files", "{out}");
        assert_eq!(
            said["classes"][0]["own_bytes"],
            2048 * 1024,
            "only the swap file on this disk, in bytes: {out}"
        );
        let counted = said["classes"][0]["own_bytes"].as_u64().unwrap();
        let divided = said["divided_bytes"].as_u64().unwrap();
        assert_eq!(
            said["uncounted_bytes"].as_u64().unwrap(),
            divided.saturating_sub(counted),
            "what no class counted is said, never left out: {out}"
        );
    }

    #[test]
    fn an_account_in_words_names_each_line_each_class_and_what_isnt_counted() {
        let machine = swapping();
        let (code, out, err) = machine.run(&format!("account {}", machine.root.display()));
        assert_eq!((code, err.as_str()), (0, ""), "{out}");
        let opening = format!("{} is on a ", machine.root.display());
        assert!(out.starts_with(&opening), "{out}");
        for said in [
            "used as the guard counts it (",
            "free for files",
            "THE DISK",
            "SHARE",
            "HOLDS THE DATA",
            "swap files",
            "2.0 MiB",
            "swap/swapfile",
            "not yet counted",
            "swap/swapfile holds 1.0 MiB of swapped memory now, of the 2.0 MiB it may.",
        ] {
            assert!(out.contains(said), "{said:?} isn't said: {out}");
        }
        assert!(!out.contains("gone/swapfile"), "not on this disk: {out}");
    }

    /// Keeps a count of the machine's disk as its guard would.
    fn count_kept(machine: &Machine) {
        let disk = disk_guard::pool::pool(&machine.root).unwrap();
        fs::create_dir_all(&machine.env.system_state).unwrap();
        let state = &machine.env.system_state;
        // Another disk's count, kept first, which this one's account
        // never says: taking the first kept would say it.
        super::keep(state, super::counted(disk ^ 1, 1_796_849_999.0)).unwrap();
        super::keep(state, super::counted_on(&machine.root, 1_796_850_000.0)).unwrap();
    }

    #[test]
    fn swap_files_the_count_placed_are_said_once_and_as_the_count_found_them() {
        let machine = swapping();
        fs::create_dir_all(&machine.env.system_state).unwrap();
        let mut counted = super::counted_on(&machine.root, 1_796_850_000.0);
        counted.classes.push(super::Class {
            name: disk_guard::accounting::SWAP.to_owned(),
            own: 3 * super::GIB,
            ..super::Class::default()
        });
        super::keep(&machine.env.system_state, counted).unwrap();
        let (code, out, err) = machine.run(&format!("account --json {}", machine.root.display()));
        assert_eq!((code, err.as_str()), (0, ""), "{out}");
        let said: Value = serde_json::from_str(&out).unwrap();
        let swap: Vec<&Value> = said["classes"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|class| class["name"] == "swap files")
            .collect();
        assert_eq!(swap.len(), 1, "the kernel's list adds no second: {out}");
        assert_eq!(swap[0]["own_bytes"], 3 * super::GIB, "the count's figure");
    }

    #[test]
    fn an_account_says_the_classes_the_machines_guard_counted_and_when() {
        let machine = swapping();
        count_kept(&machine);
        let (code, out, err) = machine.run(&format!("account --json {}", machine.root.display()));
        assert_eq!((code, err.as_str()), (0, ""), "{out}");
        let said: Value = serde_json::from_str(&out).unwrap();
        assert_eq!(said["counted_at"], 1_796_850_000.0, "{out}");
        let names: Vec<&str> = said["classes"]
            .as_array()
            .unwrap()
            .iter()
            .map(|class| class["name"].as_str().unwrap())
            .collect();
        assert_eq!(
            names,
            ["work trees", "swap files"],
            "a swap file the count placed in no class is still the kernel's to say: {out}"
        );
        assert_eq!(said["classes"][0]["items"].as_array().unwrap().len(), 7);
        assert_eq!(said["shared_between_classes_bytes"], 2 * super::GIB);
        assert_eq!(said["count_notes"], serde_json::json!([]), "{out}");
    }

    #[test]
    fn an_account_says_what_is_kept_and_read_by_nothing_only_where_its_count_does() {
        let machine = swapping();
        fs::create_dir_all(&machine.env.system_state).unwrap();
        let at = machine.root.display().to_string();
        let answered = |counted: super::Counted| {
            super::keep(&machine.env.system_state, counted).unwrap();
            let (code, words, err) = machine.run(&format!("account {at}"));
            assert_eq!((code, err.as_str()), (0, ""), "{words}");
            let (code, json, err) = machine.run(&format!("account --json {at}"));
            assert_eq!((code, err.as_str()), (0, ""), "{json}");
            let said: Value = serde_json::from_str(&json).unwrap();
            (words, said)
        };
        let (words, said) = answered(super::counted_on(&machine.root, 1_796_850_000.0));
        let key = "kept_unread_bytes";
        let gib = super::GIB;
        assert_eq!(said[key], 9 * gib, "of the disk: {said}");
        assert_eq!(said["classes"][0][key], 7 * gib, "of a class: {said}");
        let items = &said["classes"][0]["items"];
        assert_eq!(items[0][key], gib / 4, "and of each thing in it: {said}");
        assert_eq!(items[6][key], 7 * gib / 4, "{said}");
        let swap = &said["classes"][1];
        assert_eq!(swap["name"], "swap files", "the kernel's list: {said}");
        assert_eq!(
            swap.get(key),
            None,
            "a class no count read says nothing of it, beside one that does: {said}"
        );
        let in_words = "Of what is stored, 9.0 GiB is kept and read by nothing";
        assert!(words.contains(in_words), "{in_words:?} isn't said: {words}");
        // Writing the file anew gives nothing back while a snapshot
        // reads another part of its run, and the words say where the
        // bytes lie.
        for said in [
            "and each snapshot or copy that reads the run gone",
            "With --json each class and thing says its share as kept_unread_bytes",
        ] {
            let flat = words.replace('\n', " ");
            assert!(flat.contains(said), "{said:?} isn't said: {words}");
        }
        let untrue = "until it is written anew";
        let flat = words.replace('\n', " ");
        assert!(!flat.contains(untrue), "{untrue:?} is said: {words}");
        // As a guard from before it read them kept its count, and as a
        // count of a disk of fresh files says.
        let mut before = super::counted_on(&machine.root, 1_796_850_000.0);
        before.unread = None;
        before.classes[0].unread = None;
        for item in &mut before.classes[0].items {
            item.unread = None;
        }
        let raw = serde_json::to_string(&before).unwrap();
        assert!(!raw.contains("unread"), "kept as that guard kept it: {raw}");
        let (words, said) = answered(before);
        let named = [&said, &said["classes"][0], &said["classes"][0]["items"][0]];
        for (said, of) in named.into_iter().zip(["the disk", "a class", "a thing"]) {
            assert_eq!(
                said.get(key),
                None,
                "a count that read none says nothing of {of}, not that it keeps none: {said}"
            );
        }
        assert!(!words.contains("read by nothing"), "{words}");
        let mut fresh = super::counted_on(&machine.root, 1_796_850_000.0);
        fresh.unread = Some(0);
        let (words, said) = answered(fresh);
        assert_eq!(said[key], 0, "none kept is said as none: {said}");
        assert!(
            !words.contains("read by nothing"),
            "and in words not at all: {words}"
        );
    }

    #[test]
    fn an_account_in_words_says_what_the_count_said_of_the_declaration() {
        let machine = swapping();
        fs::create_dir_all(&machine.env.system_state).unwrap();
        let mut counted = super::counted_on(&machine.root, 1_796_850_000.0);
        counted.notes = vec!["/home/u/trees is reached through a link".to_owned()];
        super::keep(&machine.env.system_state, counted).unwrap();
        let (code, out, err) = machine.run(&format!("account {}", machine.root.display()));
        assert_eq!((code, err.as_str()), (0, ""), "{out}");
        let said = "The count says: /home/u/trees is reached through a link.";
        assert!(out.contains(said), "{said:?} isn't said: {out}");
    }

    #[test]
    fn an_account_in_words_lists_the_largest_of_each_class_and_how_many_more() {
        let machine = swapping();
        fs::create_dir_all(&machine.env.system_state).unwrap();
        // A small class kept before the large one, so the order said
        // isn't the order kept.
        let mut counted = super::counted_on(&machine.root, 1_796_850_000.0);
        let caches = super::Class {
            name: "caches".to_owned(),
            own: super::GIB,
            ..super::Class::default()
        };
        counted.classes.insert(0, caches);
        super::keep(&machine.env.system_state, counted).unwrap();
        let (code, out, err) = machine.run(&format!("account {}", machine.root.display()));
        assert_eq!((code, err.as_str()), (0, ""), "{out}");
        for said in [
            "work trees",
            "40.0 GiB",
            "/home/u/trees",
            "shared between classes",
            "counted them at 2026-12-09T21:00:00Z",
            "THE LARGEST IN EACH",
            "work trees: tree-1",
            "7.0 GiB",
            "work trees: tree-5",
            "work trees: 2 more",
        ] {
            assert!(out.contains(said), "{said:?} isn't said: {out}");
        }
        assert!(!out.contains("tree-6"), "only the largest five: {out}");
        let trees = out.find("work trees").unwrap();
        let caches = out.find("caches").unwrap();
        assert!(trees < caches, "the class holding most comes first: {out}");
    }

    #[test]
    fn a_name_that_would_drive_the_terminal_is_said_without_what_drives_it() {
        let machine = swapping();
        fs::create_dir_all(&machine.env.system_state).unwrap();
        // Any account may make a folder in a root counted each apart, and name it as it
        // likes: here to clear the screen of whoever reads the account.
        let named = "tree\u{1b}[2J\u{7}-1";
        let mut counted = super::counted_on(&machine.root, 1_796_850_000.0);
        counted.classes[0].items[0].name = named.to_owned();
        super::keep(&machine.env.system_state, counted).unwrap();
        let at = machine.root.display();
        let (code, out, err) = machine.run(&format!("account {at}"));
        assert_eq!((code, err.as_str()), (0, ""), "{out}");
        assert!(
            out.contains("work trees: tree[2J-1"),
            "the name is said: {out:?}"
        );
        let (code, json, err) = machine.run(&format!("account --json {at}"));
        assert_eq!((code, err.as_str()), (0, ""), "{json}");
        for out in [&out, &json] {
            let drives = out.chars().any(|said| said.is_control() && said != '\n');
            assert!(!drives, "a control character reached the terminal: {out:?}");
        }
        let said: Value = serde_json::from_str(&json).unwrap();
        assert_eq!(
            said["classes"][0]["items"][0]["name"], named,
            "whole as JSON: {json}"
        );
    }

    #[test]
    fn counting_is_refused_to_an_account_that_isnt_root() {
        // SAFETY: geteuid only reads the process's own credentials.
        if unsafe { libc::geteuid() } == 0 {
            // Root would count the test's own disk, which is the VM
            // test's to prove on a Btrfs one.
            return;
        }
        let machine = Machine::new();
        let (code, out, err) = machine.run(&format!("account --count {}", machine.root.display()));
        assert_eq!((code, out.as_str()), (77, ""), "{err}");
        assert!(err.contains("only root can read a disk's trees"), "{err}");
        let words = vec!["account".to_owned(), "--count".to_owned()];
        let (refused, ..) = machine.ended(words, terminal_kit::layout::Room::Unbounded);
        assert_eq!(
            refused.unwrap_err().then.as_deref(),
            Some("sudo disk-guard account --count"),
            "and says what to type"
        );
        assert!(
            !machine.env.system_state.join("account.json").exists(),
            "and nothing is kept"
        );
    }

    #[test]
    fn an_account_of_a_machine_with_no_swap_still_says_what_isnt_counted() {
        let machine = Machine::new();
        let (code, out, _) = machine.run(&format!("account {}", machine.root.display()));
        assert_eq!(code, 0, "{out}");
        assert!(!out.contains("swap files"), "{out}");
        assert!(out.contains("not yet counted"), "{out}");
    }

    #[test]
    fn an_account_of_a_path_that_isnt_there_or_of_two_is_refused() {
        let machine = Machine::new();
        let gone = machine.root.join("gone");
        let (code, out, err) = machine.run(&format!("account {}", gone.display()));
        assert_eq!((code, out.as_str()), (66, ""), "{err}");
        assert!(err.contains("isn't there"), "{err}");
        let (code, _, err) = machine.run("account / /home");
        assert_eq!(code, 64, "{err}");
        assert!(err.contains("account takes one path at most"), "{err}");
    }
}
