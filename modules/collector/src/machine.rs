//! A stand-in machine for the tests: the files the kernel keeps under
//! /proc and /sys, in a folder of its own, written a path at a time.

use std::fs;
use std::path::{Path, PathBuf};

/// The account's manager's cgroup, as the laptop names it.
pub const MANAGER: &str = "user.slice/user-1000.slice/user@1000.service";

pub const MIB: u64 = 1 << 20;

pub struct Machine(tempfile::TempDir);

impl Machine {
    pub fn new() -> Self {
        Machine(tempfile::tempdir().expect("a folder"))
    }

    /// The folder its /proc and /sys are under.
    pub fn root(&self) -> &Path {
        self.0.path()
    }

    pub fn says(&self, file: &str, text: &str) -> &Self {
        let path = self.root().join(file);
        fs::create_dir_all(path.parent().expect("a file in a folder")).expect("its folder");
        fs::write(path, text).expect("the file written");
        self
    }

    /// The cgroup says it holds `bytes`, with all below it.
    pub fn holds(&self, cgroup: &str, bytes: u64) -> &Self {
        self.says(
            &format!("sys/fs/cgroup/{cgroup}/memory.current"),
            &format!("{bytes}\n"),
        )
    }

    /// The folder of the apps' slice.
    pub fn apps(&self) -> PathBuf {
        self.root()
            .join("sys/fs/cgroup")
            .join(MANAGER)
            .join("app.slice")
    }
}

/// A pressure file whose `some` total is `some`.
pub fn pressure(some: u64) -> String {
    format!("some avg10=0.00 avg60=0.00 avg300=0.00 total={some}\nfull total=0\n")
}
