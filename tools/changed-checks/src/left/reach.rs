//! Whether what a change moves outside the crate's folder reaches a
//! check left to the writers' gate.
//!
//! A change that moved a path under mycelium/ and any path outside it
//! had each listed check built, whatever the other path was: a page, a
//! script of another folder, a list of merge-net's. No listed check
//! reads those, so its derivation moved for the crate's lines alone,
//! which the gate's run speaks for (`left.rs`). Of the last 400 merges
//! on main on 18 December 2026, 114 moved the crate and 13 of those a
//! path outside it too, and by a record kept that day none of the 13
//! moved a path the listed checks' evaluation read.
//!
//! What a check's derivation is made of is what its evaluation read,
//! which a keep records of each check traced alone (`alone.rs`). So a
//! path outside the folder keeps a listed check built here only where
//! that record says it reaches the check, as it says of any check
//! whether a change reaches it: a file its evaluation read or looked
//! for, a folder it listed that gained or lost an entry, an input of
//! the lock's it read.
//!
//! The record is the nearest recorded head's of main, the base or one
//! it came after, and what is judged is everything that moved from
//! that head to the tree, main's own moves among it. A file main
//! moved since the record that says how the crate is built, or one
//! outside the folder that reaches the check, keeps it built here
//! too, since either can have the check read, at the base, what it
//! didn't read at the head. With no record, or one that holds nothing
//! of the check, nothing can be said of the path, and the check is
//! built.
//!
//! What this gives up: a file of the crate's that is no manifest,
//! lock, build script, toolchain file, cargo configuration or Nix
//! file, moved since the record, by which the evaluation came to read
//! a path outside the folder that the same change moves. Nothing in
//! the tree reads so today.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use super::{JUDGED, builds};
use crate::alone;
use crate::gathered::list::Listed;
use crate::reads::touched;
use crate::reads::{Reads, Touched};

/// What is said where no record stands to judge by.
const UNRECORDED: &str = "no record of what each check read stands at the base or at a head \
                          of main shortly before it, to judge what the change moves outside \
                          mycelium/ by";

/// What moved from a recorded head to the tree that the gate's run
/// doesn't speak for, and what each check read at that head.
#[derive(Debug, Default)]
pub struct Judged {
    /// The head, by its first twelve characters.
    pub head: String,
    /// What each check read alone there.
    pub each: BTreeMap<String, Reads>,
    /// Each file moved since that lies outside the crate's folder or
    /// says how the crate is built, and how.
    pub moved: Vec<(String, Touched)>,
    /// The root's list of folders, where its lines are all that moved
    /// of its file.
    pub listed: Listed,
}

/// What a change moves outside the crate's folder, judged by the
/// record of the head of main nearest its base, asked of git and the
/// record once and only where a listed check moved with such a path.
pub struct Outside<'a> {
    root: &'a str,
    system: &'a str,
    to: Option<&'a str>,
    head: Option<&'a str>,
    judged: OnceLock<Result<Judged, String>>,
}

impl<'a> Outside<'a> {
    /// Of the change to the tree at `root`, which is `to` where it is
    /// a commit, in a run of `system`'s checks, judged from `head`,
    /// the recorded head nearest the base, where there is one.
    pub fn of(root: &'a str, system: &'a str, to: Option<&'a str>, head: Option<&'a str>) -> Self {
        Self {
            root,
            system,
            to,
            head,
            judged: OnceLock::new(),
        }
    }

    /// One that has judged already, as `judged` gives, and asks
    /// nothing.
    #[cfg(test)]
    pub fn judged(judged: Result<Judged, String>) -> Outside<'static> {
        Outside {
            root: "/none",
            system: "none",
            to: None,
            head: None,
            judged: OnceLock::from(judged),
        }
    }

    /// What moved since the recorded head, and what each check read
    /// there, or why that can't be said.
    fn judge(&self) -> &Result<Judged, String> {
        self.judged.get_or_init(|| {
            let head = self.head.ok_or_else(|| UNRECORDED.to_owned())?;
            let short = head.get(..12).unwrap_or(head).to_owned();
            let each = alone::read_at(self.root, head, self.system).ok_or_else(|| {
                format!("the record of what each check read at {short} doesn't read")
            })?;
            let moved = touched::touched_since(self.root, head, self.to).ok_or_else(|| {
                format!(
                    "git couldn't say what moved since {short}, where the nearest record of \
                     what each check read stands"
                )
            })?;
            let listed = Listed::of(self.root, head, self.to, &moved);
            let moved = moved
                .into_iter()
                .filter(|(file, _)| !file.starts_with(JUDGED) || builds(file))
                .collect();
            Ok(Judged {
                head: short,
                each,
                moved,
                listed,
            })
        })
    }

    /// The head the change was judged from, where it was judged.
    pub fn head(&self) -> Option<&str> {
        let judged = self.judged.get()?.as_ref().ok()?;
        Some(&judged.head)
    }

    /// Why `name`, a check the writers' gate's list names, is built
    /// here though the gate speaks for the crate's lines of a change
    /// that moves `own`: nothing where the change moves no path
    /// outside the crate's folder, which asks nothing, or none that
    /// reaches what the check read.
    pub fn keeps(&self, name: &str, own: &[String]) -> Option<String> {
        if own.iter().all(|file| file.starts_with(JUDGED)) {
            return None;
        }
        let judged = match self.judge() {
            Ok(judged) => judged,
            Err(why) => return Some(why.clone()),
        };
        let head = &judged.head;
        let Some(reads) = judged.each.get(name) else {
            return Some(format!(
                "the record at {head} holds nothing of what {name} read, to judge what the \
                 change moves outside mycelium/ by"
            ));
        };
        // Git is asked of the head by its whole name, where it has one.
        let from = self.head.unwrap_or(head);
        let came_or_went = |folder: &str| touched::came_or_went(self.root, from, self.to, folder);
        let (file, how) = judged.moved.iter().find(|(file, how)| {
            file.starts_with(JUDGED) || judged.listed.reaches(reads, (file, *how), &came_or_went)
        })?;
        let input = *how == Touched::Input;
        let what = if input {
            format!("the input {file} of the lock's")
        } else {
            file.clone()
        };
        let lock = input && own.iter().any(|one| one == touched::LOCK);
        Some(if lock || own.contains(file) {
            format!("the change moves {what}, which {name} read at {head}")
        } else {
            format!(
                "main moved {what} since {head}, where the nearest record of what {name} \
                 read stands"
            )
        })
    }
}

#[cfg(test)]
mod tests;
