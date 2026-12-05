//! What a quest's README says of it to the index: its first heading
//! as a title, and its front matter's status, priority and parent.
//! Every word is the README's own writing, so each is bounded and
//! none shaped like a token is said.

use std::cell::Cell;
use std::fs;
use std::io::{self, BufRead, BufReader, Read as _};
use std::os::fd::AsFd;

use rustix::fs::{Mode, OFlags};
use rustix::io::Errno;

use super::super::document;
use super::walk::if_there;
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
    /// Each of those it wrote and this leaves unsaid, as shaped like a
    /// token, with the shape.
    pub(super) unsaid: Vec<Quieted>,
}

/// A word of a README left unsaid, and the shape of token it has.
pub(super) type Quieted = (&'static str, &'static str);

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

/// The fence `text` opens with, if it opens with one: its letter, and
/// how many of it.
fn fence(text: &str) -> Option<(char, usize)> {
    let letter = text
        .chars()
        .next()
        .filter(|letter| matches!(letter, '`' | '~'))?;
    let long = text.chars().take_while(|next| *next == letter).count();
    (long >= 3).then_some((letter, long))
}

/// The first heading among `lines` that makes a title, whole and on
/// one line: a line opening `# ` after at most three spaces, outside
/// any fenced block, since a shell comment in one opens the same way
/// and is the README's body. A fence closes only on one of its own
/// letter, at least as long, with nothing after it, so a shorter one
/// or one naming a language inside it is its body too.
fn heading(lines: impl Iterator<Item = String>) -> Option<String> {
    let mut fenced = None;
    for line in lines {
        let text = line.trim_start_matches(' ');
        if line.len() - text.len() > 3 {
            continue;
        }
        match (fenced, fence(text)) {
            (Some((letter, long)), Some((closing, as_long)))
                if letter == closing && as_long >= long && text[as_long..].trim().is_empty() =>
            {
                fenced = None;
            }
            (None, Some(opened)) => fenced = Some(opened),
            (None, None) => {
                let whole = text.strip_prefix("# ");
                if let Some(whole) = whole.filter(|whole| title_of(whole).is_some()) {
                    return Some(forage::one_line(whole));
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
#[cfg(test)]
pub(super) fn read_readme(folder: &impl AsFd) -> Result<Option<Readme>, Errno> {
    read_within(folder, README_READ)
}

/// What the first `most` bytes of the README in `folder` say; none
/// where it can't be opened as a regular file, never through a link
/// and without waiting on a writer.
pub(super) fn read_within(folder: &impl AsFd, most: u64) -> Result<Option<Readme>, Errno> {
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
    said(BufReader::new(file.take(most.min(README_READ))))
        .map(Some)
        .map_err(|error| Errno::from_io_error(&error).unwrap_or(Errno::IO))
}

/// What the README read through `reading` says. A line that is no
/// text ends what is read of it, as its end does, wherever it falls.
///
/// # Errors
///
/// When a read fails for any other reason, which says nothing of what
/// the README holds: nothing half read is said of it.
pub(super) fn said(reading: impl BufRead) -> io::Result<Readme> {
    let failed = Cell::new(None);
    let mut first = true;
    let mut lines = reading
        .lines()
        .map_while(|line| match line {
            Ok(line) => Some(line),
            Err(error) if error.kind() == io::ErrorKind::InvalidData => None,
            Err(error) => {
                failed.set(Some(error));
                None
            }
        })
        // Once ended it is read no further: the reader has passed the
        // line that ended it, and would go on from the one after.
        .fuse()
        // A mark of byte order opens a file and is none of its words.
        .map(|line| {
            if std::mem::take(&mut first) {
                line.trim_start_matches('\u{feff}').to_owned()
            } else {
                line
            }
        })
        .peekable();
    // A mark of byte order or a blank line before the front matter
    // leaves it front matter still, none of whose lines is a heading.
    let blank = |line: &String| line.trim_matches(['\u{feff}', ' ', '\t']).is_empty();
    while lines.next_if(blank).is_some() {}
    let opens = |line: &String| line.trim_start_matches('\u{feff}').trim_end() == "---";
    // A README that opens with no front matter still has a heading,
    // which reading for front matter would take as its first line.
    let mut matter = if lines.next_if(opens).is_some() {
        forage::front_matter(&mut std::iter::once("---".to_owned()).chain(&mut lines))
    } else {
        std::collections::HashMap::new()
    };
    // A README holding a token is kept when it is asked for, so what
    // is listed of it to every reader says none either.
    let mut unsaid = Vec::new();
    let mut quiet = |word: &'static str, said: Option<String>| {
        let shape = said.as_deref().and_then(document::shape_of);
        unsaid.extend(shape.map(|shape| (word, shape)));
        said.filter(|_| shape.is_none())
    };
    // A heading is judged whole, before it is cut: a token the cut
    // falls in is one still, and what is left of it is most of it.
    let title = quiet("title", heading(lines)).and_then(|whole| title_of(&whole));
    let readme = Readme {
        title: quiet("title", title),
        status: quiet("status", word(matter.remove("status"))),
        priority: quiet("priority", word(matter.remove("priority"))),
        parent: quiet("parent", word(matter.remove("parent"))),
        unsaid,
    };
    failed.take().map_or(Ok(readme), Err)
}
