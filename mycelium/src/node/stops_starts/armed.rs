//! The file that arms a node: which machines it may stop by its
//! look, laid by root where no session of the node's own user can
//! write, and read whole at each look.
//!
//! The word that has a node look lies in its state folder, which a
//! session of its own user can write, so that word acts on nothing
//! ([`super::word`]). What arms a node lies at [`ARMED_AT`]: a plain
//! file root owns that nobody else may write, with one name alone,
//! in a folder held to the same, each opened past no link. Root is
//! the one account no session runs as, so a session can take the
//! file away where it owns the folder's way, which is off, and
//! can't lay one that is taken.
//!
//! It reads [`ARMED`] on its first line and then a machine's name a
//! line, the machines the node may stop: no name is no machine, so
//! a file that says the word alone arms a node on nothing. A name
//! alone is a machine the node's own book of makes holds. A name, a
//! place and an asker, `MACHINE PLACE ASKER` with one blank between,
//! is one the book doesn't hold, as a machine made beside the node
//! and reached by a line of its ways: the line says what a line of
//! the book would, the place its provider knows it by and whom it
//! was made for, whom the provider is told ([`Outside`]). It may not
//! say the person, who asks nothing a file asks. Such a line may
//! say a fourth word, `MACHINE PLACE ASKER MAKER`: the machine
//! whose node made it, where that is another than this node, which
//! the machine's own record must name too before the node acts on
//! it. No file
//! is off. Anything else is a file not taken, and off: a word
//! half written, a line that could be no machine's name, a place,
//! an asker or a maker that could be none, a file
//! past [`ARMED_HOLDS`] or more names than [`NAMED_MOST`]. It is
//! read at each look and kept by none, so taking it away, or a
//! name out of it, ends the node's acts at the next look with no
//! restart; and so does taking away the word it looks by.

use std::collections::BTreeMap;
use std::fs;
use std::io::{self, Read as _};
use std::os::unix::fs::MetadataExt as _;
use std::path::Path;

use rustix::fs::{Mode, OFlags};

use super::super::demand::names_a_machine;

/// Where the file that arms a node lies.
pub(super) const ARMED_AT: &str = "/etc/mycelium/stops-and-starts";

/// The word its first line reads.
pub(super) const ARMED: &str = "armed";

/// The user that owns a file that is taken, and its folder: root.
pub(super) const ROOT: u32 = 0;

/// How many bytes of the file are read at most.
const ARMED_HOLDS: u64 = 1 << 16;

/// How many machines it names at most.
const NAMED_MOST: usize = 512;

/// How many machines a line of the log names at most; the rest are
/// counted.
const SAID_MOST: usize = 8;

/// How many bytes a place holds at most.
const PLACE_LONGEST: usize = 200;

/// How many bytes an asker holds at most.
const ASKER_LONGEST: usize = 32;

/// What the file says of a machine the node's book of makes doesn't
/// hold, in a book line's place.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Outside {
    /// Where it is, in its provider's own words.
    pub(super) place: String,
    /// Whom it was made for, as its provider knows them, whom the
    /// provider is told asks.
    pub(super) asker: String,
    /// The machine whose node made it, which its own record must
    /// name too; none where this node did.
    pub(super) maker: Option<String>,
}

/// The machines a node may stop, by name, each with what the file
/// says of one its book doesn't hold.
pub(super) type May = BTreeMap<String, Option<Outside>>;

/// What the arming file says at a look.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Armed {
    /// No file: the node acts on nothing.
    Off,
    /// A file that isn't taken, or couldn't be read at this look,
    /// and why: the node acts on nothing.
    Untaken(String),
    /// The machines the node may stop, none where it names none.
    On(May),
}

/// What a node's log was last told of its arming, so it is told
/// once as that changes and not at each look.
#[derive(Debug, Default)]
pub(super) struct Arming {
    /// What it was told: the names it may stop, or why it may stop
    /// none; nothing while no file was there and nothing was said.
    told: Option<Result<May, String>>,
}

impl Outside {
    /// The machine whose node made the one this is said of, as the
    /// machine's own record must name it: the line's fourth word,
    /// and `here`, this node's own machine, where it says none.
    pub(super) fn made_by<'a>(&'a self, here: &'a str) -> &'a str {
        self.maker.as_deref().unwrap_or(here)
    }

    /// What the machine's record doesn't say, as a refusal ends on
    /// it where that record names another maker: that this node
    /// made it, or that the maker the line names did.
    pub(super) fn unsaid(&self) -> String {
        self.maker.as_ref().map_or_else(
            || "this node made it".to_owned(),
            |maker| {
                format!(
                    "it was made by {maker}, the maker the file that arms the node names for it"
                )
            },
        )
    }
}

impl Arming {
    /// Takes what the arming file says at a look, answering the
    /// machines the node may stop, none where it isn't armed, and
    /// what its log is told where that differs from the look
    /// before: that root armed it and for which machines, that the
    /// file isn't taken and why, or that no file arms it any more.
    pub(super) fn take(&mut self, read: Armed) -> (Option<May>, Option<String>) {
        let now = match read {
            Armed::Off => None,
            Armed::Untaken(why) => Some(Err(why)),
            Armed::On(names) => Some(Ok(names)),
        };
        let may = now.as_ref().and_then(|now| now.as_ref().ok().cloned());
        if now == self.told {
            return (may, None);
        }
        let said = match &now {
            None => format!("acts on nothing by its looks any more: no file at {ARMED_AT} arms it"),
            Some(Err(why)) => {
                format!("acts on nothing by its looks: the file at {ARMED_AT} isn't taken: {why}")
            }
            Some(Ok(names)) => {
                let more = names.len().saturating_sub(SAID_MOST);
                let mut listed: Vec<String> = names.keys().take(SAID_MOST).cloned().collect();
                if more > 0 {
                    listed.push(format!("{more} more"));
                }
                let listed = if listed.is_empty() {
                    "none".to_owned()
                } else {
                    listed.join(", ")
                };
                format!(
                    "acts by its looks: root armed it, by the file at {ARMED_AT}, to stop \
                     these machines where its look says to and nothing is there: {listed}"
                )
            }
        };
        self.told = now;
        (may, Some(said))
    }
}

/// What the file at `file` says, taken only as root's.
pub(super) fn armed(file: &Path) -> Armed {
    armed_as(file, ROOT)
}

/// What the file at `file` says, taken only where the user `owner`
/// owns it and its folder: root, but for a test, which can lay
/// nothing as root.
pub(super) fn armed_as(file: &Path, owner: u32) -> Armed {
    match text_of(file, owner) {
        Ok(None) => Armed::Off,
        Ok(Some(text)) => named(&text).map_or_else(Armed::Untaken, Armed::On),
        Err(why) => Armed::Untaken(why),
    }
}

/// The text of `file` where `owner` owns it and its folder and no
/// other may write either, none where there is no file: the folder
/// opened as a folder and the file opened within it, each past no
/// link and each judged as it was opened, so neither can be put in
/// the other's place between the judging and the read.
pub(super) fn text_of(file: &Path, owner: u32) -> Result<Option<String>, String> {
    let (Some(folder), Some(name)) = (file.parent(), file.file_name()) else {
        return Err("it names no file in a folder".to_owned());
    };
    let said = |error: rustix::io::Errno| match error {
        rustix::io::Errno::LOOP | rustix::io::Errno::NOTDIR => {
            "a link, or what is no folder, stands where it or its folder goes".to_owned()
        }
        error => io::Error::from(error).to_string(),
    };
    let past_no_link = OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::CLOEXEC;
    let within = match rustix::fs::open(folder, past_no_link | OFlags::DIRECTORY, Mode::empty()) {
        Ok(within) => within,
        Err(rustix::io::Errno::NOENT) => return Ok(None),
        Err(error) => return Err(said(error)),
    };
    let held = rustix::fs::fstat(&within).map_err(said)?;
    if held.st_uid != owner {
        return Err("another user than root owns its folder".to_owned());
    }
    if held.st_mode & 0o022 != 0 {
        return Err("its group or anyone may write its folder".to_owned());
    }
    let flags = past_no_link | OFlags::NONBLOCK | OFlags::NOCTTY;
    let opened = match rustix::fs::openat(&within, name, flags, Mode::empty()) {
        Ok(opened) => fs::File::from(opened),
        Err(rustix::io::Errno::NOENT) => return Ok(None),
        Err(error) => return Err(said(error)),
    };
    let about = opened.metadata().map_err(|error| error.to_string())?;
    if !about.is_file() {
        return Err("it isn't a plain file".to_owned());
    }
    if about.uid() != owner {
        return Err("another user than root owns it".to_owned());
    }
    if about.mode() & 0o022 != 0 {
        return Err("its group or anyone may write it".to_owned());
    }
    if about.nlink() != 1 {
        return Err("it has another name beside this one".to_owned());
    }
    let mut text = Vec::new();
    (opened.take(ARMED_HOLDS.saturating_add(1)))
        .read_to_end(&mut text)
        .map_err(|error| error.to_string())?;
    if text.len() as u64 > ARMED_HOLDS {
        return Err(format!("it holds more than {ARMED_HOLDS} bytes"));
    }
    String::from_utf8(text)
        .map(Some)
        .map_err(|error| error.to_string())
}

/// Whether `place` could be a provider's word for where a machine
/// is, given its program as one word after `stop`: letters, digits
/// and `.`, `_`, `:`, `/`, `@`, `-`, opening with none of the last,
/// which a program reads as a flag, and [`PLACE_LONGEST`] bytes at
/// the most.
fn a_place(place: &str) -> bool {
    let plain = |letter: char| letter.is_ascii_alphanumeric() || "._:/@-".contains(letter);
    !place.is_empty()
        && place.len() <= PLACE_LONGEST
        && !place.starts_with('-')
        && place.chars().all(plain)
}

/// Whether `asker` could be whom a machine was made for: a
/// session's address, letters and digits, [`ASKER_LONGEST`] at the
/// most, and never the person's word or the word for nobody known
/// in any case, which no file may say for them.
fn an_asker(asker: &str) -> bool {
    let reserved = [crate::made::PERSON, crate::made::UNKNOWN];
    !asker.is_empty()
        && asker.len() <= ASKER_LONGEST
        && asker.chars().all(|letter| letter.is_ascii_alphanumeric())
        && !reserved.iter().any(|word| asker.eq_ignore_ascii_case(word))
}

/// What `said`, a line's words after its machine's name, says of a
/// machine outside the book: a place and an asker, one blank
/// between, and after one blank more the machine whose node made
/// it, where the line says one.
fn outside(said: &str) -> Result<Outside, String> {
    let mut words = said.splitn(3, ' ');
    let (Some(place), Some(asker)) = (words.next(), words.next()) else {
        return Err("a line of it names a place and not whom it was made for".to_owned());
    };
    let maker = words.next();
    if !a_place(place) {
        return Err("a line of it names a place that could be none".to_owned());
    }
    if !an_asker(asker) {
        return Err("a line of it names an asker that could be none".to_owned());
    }
    if !maker.is_none_or(names_a_machine) {
        return Err("a line of it names a maker that could be none".to_owned());
    }
    Ok(Outside {
        place: place.to_owned(),
        asker: asker.to_owned(),
        maker: maker.map(str::to_owned),
    })
}

/// The machines `text` names, or why it isn't taken: [`ARMED`] on
/// its first line, then a line a machine, the last line ended or
/// not: a name that could be a machine's, alone or with a place
/// and an asker after it, and its maker where it says one
/// ([`outside`]). A machine named twice is
/// taken as its last line says.
fn named(text: &str) -> Result<May, String> {
    let mut lines = text.strip_suffix('\n').unwrap_or(text).split('\n');
    if lines.next() != Some(ARMED) {
        return Err(format!("its first line reads another word than {ARMED}"));
    }
    let mut names = May::new();
    for line in lines {
        let (name, said) = match line.split_once(' ') {
            Some((name, said)) => (name, Some(said)),
            None => (line, None),
        };
        if !names_a_machine(name) {
            return Err("a line of it could be no machine's name".to_owned());
        }
        names.insert(name.to_owned(), said.map(outside).transpose()?);
        if names.len() > NAMED_MOST {
            return Err(format!("it names more than {NAMED_MOST} machines"));
        }
    }
    Ok(names)
}
