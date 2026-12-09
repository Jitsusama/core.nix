//! A disk's account: its own lines read from a made-up sysfs directory
//! holding what a real Btrfs disk said of itself on 9 December, the swap
//! files the kernel lists, and what `disk-guard account` says of any
//! disk. The lines of a mounted Btrfs disk are the VM test's to prove.

use disk_guard::accounting::{Account, Chunks, Class, Pool, SWAP, Swap, pool, swap_files};
use std::fs;
use std::path::{Path, PathBuf};

/// A Btrfs disk's sysfs directory as the kernel wrote one: 1,023 GB with
/// data kept once and metadata twice, 75 GB of it in no chunk.
fn sysfs(root: &Path) -> PathBuf {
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
fn account(pool: Pool) -> Account {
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
            name: SWAP,
            own: 137_438_949_376,
            shared: 0,
            roots: vec![PathBuf::from("/swap/swapfile")],
        }],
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
    assert_eq!(said["schema"], "disk-guard.account/1", "{said}");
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

#[cfg(target_os = "linux")]
mod said {
    use crate::cli::{Machine, write_file};
    use serde_json::Value;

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
        assert_eq!(said["schema"], "disk-guard.account/1", "{out}");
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
