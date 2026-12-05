//! What a quest's README says of it to the index: its first heading
//! as a title, and its front matter's status, priority and parent.
//! Every word is the README's own writing, so each is bounded and
//! none shaped like a token is said.

use std::fs;
use std::io::{BufRead as _, BufReader, Read as _};
use std::os::fd::AsFd;

use rustix::fs::{Mode, OFlags};
use rustix::io::Errno;

use super::super::document;
use super::if_there;
use crate::forage;

/// The longest title said, in characters.
const LONGEST_TITLE: usize = 120;

/// How far into a README its front matter and first heading are looked
/// for, in bytes. A README lists its sessions in its front matter, which
/// came before the heading of one 78 KB long on 5 December.
pub(super) const README_READ: u64 = 1024 * 1024;

/// What a quest's README says of it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(in crate::node) struct Readme {
    /// Its first heading, on one line and cut.
    pub(super) title: Option<String>,
    /// Its status, such as `active`.
    pub(super) status: Option<String>,
    /// Its priority, such as `driving`.
    pub(super) priority: Option<String>,
    /// The quest it sits under, by id.
    pub(super) parent: Option<String>,
}

/// `said` where it is one plain word, as a status, a priority and a
/// quest's id each are; anything else says nothing.
fn word(said: Option<String>) -> Option<String> {
    said.filter(|word| forage::is_quest_id(word))
}

/// `heading` as a title: on one line, trimmed and cut to
/// [`LONGEST_TITLE`] characters, then cleaned again, so a cut leaves
/// nothing joining nothing at its end; none where nothing is left.
fn title_of(heading: &str) -> Option<String> {
    let cut: String = forage::one_line(heading)
        .trim()
        .chars()
        .take(LONGEST_TITLE)
        .collect();
    let title = forage::one_line(&cut);
    let title = forage::cut_ended(title.trim(), char::is_whitespace);
    (!title.is_empty()).then(|| title.to_owned())
}

/// The first heading among `lines`, as a title: a line opening `# `
/// after at most three spaces, outside any fenced block, since a shell
/// comment in one opens the same way and is the README's body.
fn heading(lines: impl Iterator<Item = String>) -> Option<String> {
    let mut fenced = None;
    for line in lines {
        let text = line.trim_start_matches(' ');
        if line.len() - text.len() > 3 {
            continue;
        }
        let fence = ["```", "~~~"]
            .into_iter()
            .find(|fence| text.starts_with(fence));
        match (fenced, fence) {
            (Some(open), Some(fence)) if open == fence => fenced = None,
            (None, Some(fence)) => fenced = Some(fence),
            (None, None) => {
                if let Some(title) = text.strip_prefix("# ").and_then(title_of) {
                    return Some(title);
                }
            }
            _ => {}
        }
    }
    None
}

/// What the README in `folder` says, read no further than
/// [`README_READ`]; none where it can't be opened as a regular file,
/// never through a link and without waiting on a writer.
pub(super) fn read_readme(folder: &impl AsFd) -> Result<Option<Readme>, Errno> {
    let flags = OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::CLOEXEC;
    let opened = if_there(rustix::fs::openat(
        folder,
        "README.md",
        flags,
        Mode::empty(),
    ))?;
    let Some(file) = opened.map(fs::File::from) else {
        return Ok(None);
    };
    if !file.metadata().is_ok_and(|meta| meta.file_type().is_file()) {
        return Ok(None);
    }
    let mut lines = BufReader::new(file.take(README_READ))
        .lines()
        .map_while(Result::ok)
        .peekable();
    // A mark of byte order or a blank line before the front matter
    // leaves it front matter still, none of whose lines is a heading.
    let blank = |line: &String| line.trim_matches(['\u{feff}', ' ', '\t']).is_empty();
    while lines.next_if(blank).is_some() {}
    let opens = |line: &String| line.trim_start_matches('\u{feff}').trim_end() == "---";
    // A README that opens with no front matter still has a heading,
    // which reading for front matter would take as its first line.
    let mut said = if lines.next_if(opens).is_some() {
        forage::front_matter(&mut std::iter::once("---".to_owned()).chain(&mut lines))
    } else {
        std::collections::HashMap::new()
    };
    // A README holding a token is kept when it is asked for, so what
    // is listed of it to every reader says none either.
    let quiet = |said: Option<String>| said.filter(|said| document::shape_of(said).is_none());
    Ok(Some(Readme {
        title: quiet(heading(lines)),
        status: quiet(word(said.remove("status"))),
        priority: quiet(word(said.remove("priority"))),
        parent: quiet(word(said.remove("parent"))),
    }))
}
