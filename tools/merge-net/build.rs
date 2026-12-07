//! Names what this merge-net is built from: each source file with the
//! name git gives its contents, written to `built-from.txt` for
//! `ready/built.rs` to hold against origin's main. A lane lands its own
//! change by what `ready` says, and on 4 December a merge-net from before
//! a rule arrived answered by the rules it was built with, so one older
//! than main's refuses to speak.
//!
//! git names the files, as it names the list of areas (`rules/heard.rs`),
//! so a build where git isn't found writes an empty file, and `ready`
//! refuses with that program rather than guess what it holds.

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// The files beside `src` the program is built from, as `ready/built.rs`
/// names them too.
const BESIDE: [&str; 6] = [
    "Cargo.lock",
    "Cargo.toml",
    "at-the-merge.txt",
    "build.rs",
    "lock-after.txt",
    "must-run.txt",
];

/// Every file under `folder`, as paths from `root`, sorted.
fn files_under(root: &Path, folder: &Path, found: &mut Vec<String>) {
    let Ok(entries) = fs::read_dir(folder) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            files_under(root, &path, found);
        } else if let Ok(inside) = path.strip_prefix(root) {
            found.push(inside.to_string_lossy().into_owned());
        }
    }
}

/// Each of `files` in `root` as `NAME PATH`, a line each, or nothing
/// where git can't name them all.
fn listing(root: &Path, files: &[String]) -> String {
    let git = Command::new("git")
        .current_dir(root)
        .args(["hash-object", "--no-filters", "--"])
        .args(files)
        .output();
    let Ok(git) = git else {
        return String::new();
    };
    let said = String::from_utf8_lossy(&git.stdout);
    if !git.status.success() || said.lines().count() != files.len() {
        return String::new();
    }
    let mut listing = String::new();
    for (name, file) in said.lines().zip(files) {
        listing.push_str(name);
        listing.push(' ');
        listing.push_str(file);
        listing.push('\n');
    }
    listing
}

fn main() {
    let root = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").expect("cargo names the crate"));
    let mut files: Vec<String> = BESIDE.iter().map(|file| (*file).to_owned()).collect();
    files_under(&root, &root.join("src"), &mut files);
    files.sort();
    let out = PathBuf::from(env::var_os("OUT_DIR").expect("cargo names where to write"));
    fs::write(out.join("built-from.txt"), listing(&root, &files))
        .expect("the listing couldn't be written");
}
