# The Disks VM Tests

How a machine treats its disks and memory as they fill or fail, on machines
booted in QEMU: cargo's filesystem of its own, the disk guard clearing room,
a machine with no guard counting its disks by a timer,
a panic once the disk is gone, oomd ending what filled swap, coming back
from hibernation, an account's busiest folders moved into subvolumes
of their own, and a swap file cut down or grown. Each test's opening comment says what it fills,
takes away or stands in for.

| File                                 | Holds                                                          |
| ------------------------------------ | -------------------------------------------------------------- |
| `cargo-builds.nix`, `-vm-test.py`    | cargo's own filesystem in an image on Btrfs, kept and remade   |
| `disk-account.nix`, `-vm-test.py`    | a Btrfs disk counted from its trees, by class, tree and quest  |
| `disk-count.nix`, `-vm-test.py`      | a machine with no guard counting its disks, resting for a lock |
| `disk-guard.nix`, `-vm-test.py`      | the disk guard taking idle build targets as the disk fills     |
| `disk-loss-panic.nix`, `-vm-test.py` | the kernel panicking once its disk drops off its bus           |
| `full-swap.nix`, `-vm-test.py`       | systemd-oomd ending what filled memory and swap, first         |
| `full-swap-grow.py`                  | that test's program, taking memory as a repack's grows         |
| `guarded-account.nix`               | the guards both disk guard tests run, and their account        |
| `hibernate.nix`, `-vm-test.py`       | a machine laid out as the laptops are, hibernating and back    |
| `hibernate-entry.nix`, `-vm-test.py` | an image read back through the boot entry its start came from  |
| `subvolumes.nix`, `-vm-test.py`      | an account's folders moved into subvolumes, failing open       |
| `subvolumes-ticker.sh`               | that test's writer a timer starts, as a reader's rounds are    |
| `swap-file.nix`, `-vm-test.py`       | a swap file on Btrfs cut down or grown, and swapped to after   |
