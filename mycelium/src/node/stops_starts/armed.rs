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
//! say the person, who asks nothing a file asks. No file
//! is off. Anything else is a file not taken, and off: a word
//! half written, a line that could be no machine's name, a place
//! or an asker that could be none, a file
//! past [`ARMED_HOLDS`] or more names than [`NAMED_MOST`]. It is
//! read at each look and kept by none, so taking it away, or a
//! name out of it, ends the node's acts at the next look with no
//! restart; and so does taking away the word it looks by.
//!
//! One line of it names no machine: [`LISTS`] and a count, `lists
//! MOST`, one word of digits, [`NAMED_MOST`] at the most. It arms
//! the node to start machines for what the realm's placers' lists
//! lack ([`super::listing`]), MOST of them standing started so at
//! a time. A start costs money, so no line is no such start: the
//! node's readings then take no list ([`read_by`]) and it starts
//! as it did before any machine said one, which its log is told
//! once ([`Arming::lists`]). `lists` alone, or with a place and an
//! asker, is a machine's line as any other. A node built before
//! the line was read takes it as a machine's line that could be
//! none, and so the whole file as not taken.
//!
//! Another names no machine either: [`MARK`], a word, a count and
//! an asker, `mark WORD MOST ASKER`. It arms the node to start, at
//! need, stopped machines that bear the mark WORD by its
//! provider's word, none of which the file need name
//! ([`super::marked`]): MOST of them standing started at a time,
//! and each asked of the provider for ASKER, as a machine's line
//! says whom it was made for. WORD is what any provider's label
//! can hold, [`MARK_LONGEST`] at the most of `a` to `z`, `0` to
//! `9` and `-`. It starts and never stops: a machine that bears
//! the mark is stopped by its own line here or by its own node.
//! `mark` alone, or with a place and an asker, is a machine's
//! line, and a node from before the line takes a file holding it
//! as not taken.

use std::collections::BTreeMap;
use std::fs;
use std::io::{self, Read as _};
use std::os::unix::fs::MetadataExt as _;
use std::path::Path;

use rustix::fs::{Mode, OFlags};

use super::super::demand::names_a_machine;
use super::listed_by::{LISTED_BY_AT, Placers};

/// Where the file that arms a node lies.
pub(super) const ARMED_AT: &str = "/etc/mycelium/stops-and-starts";

/// The word its first line reads.
pub(super) const ARMED: &str = "armed";

/// The user that owns a file that is taken, and its folder: root.
pub(super) const ROOT: u32 = 0;

/// How many bytes of the file are read at most.
const ARMED_HOLDS: u64 = 1 << 16;

/// How many machines it names at most.
pub(super) const NAMED_MOST: usize = 512;

/// The word that opens the line arming starts for what the placers'
/// lists lack: `lists MOST`, how many machines may stand started so
/// at a time, [`NAMED_MOST`] at the most.
pub(super) const LISTS: &str = "lists";

/// The word that opens the line arming starts of the machines that
/// bear a mark: `mark WORD MOST ASKER`.
pub(super) const MARK: &str = "mark";

/// How many bytes a mark's word holds at most.
pub(super) const MARK_LONGEST: usize = 32;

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
}

/// The machines a node may stop, by name, each with what the file
/// says of one its book doesn't hold.
pub(super) type May = BTreeMap<String, Option<Outside>>;

/// What the file's line [`MARK`] says: which machines the node may
/// start that the file doesn't name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Mark {
    /// The word the machines bear, as their provider says it.
    pub(super) word: String,
    /// How many of them may stand started at a time.
    pub(super) most: usize,
    /// Whom the provider is told asks, of the list and of each
    /// start.
    pub(super) asker: String,
}

/// What the file lets a node start beside the machines it names.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub(super) struct Lets {
    /// How many machines may stand started for what the placers'
    /// lists lack, none where no line says.
    pub(super) lists: Option<usize>,
    /// The mark whose machines it may start, none where no line
    /// says.
    pub(super) mark: Option<Mark>,
}

/// What the arming file says at a look.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Armed {
    /// No file: the node acts on nothing.
    Off,
    /// A file that isn't taken, or couldn't be read at this look,
    /// and why: the node acts on nothing.
    Untaken(String),
    /// The file is taken and the one beside it that names the
    /// placers isn't, and why ([`super::listed_by`]): the node acts
    /// on nothing.
    Unlisted(String),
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
    /// What it was last told of starts for the placers' lists: how
    /// many root's file lets stand, or that it arms none; nothing
    /// until an armed look said either.
    lists: Option<String>,
    /// What it was last told of starts by a mark, as of the lists.
    mark: Option<String>,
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
            Armed::Untaken(why) => Some(Err(format!("{ARMED_AT} isn't taken: {why}"))),
            Armed::Unlisted(why) => Some(Err(format!("{LISTED_BY_AT} isn't taken: {why}"))),
            Armed::On(names) => Some(Ok(names)),
        };
        let may = now.as_ref().and_then(|now| now.as_ref().ok().cloned());
        if now == self.told {
            return (may, None);
        }
        let said = match &now {
            None => format!("acts on nothing by its looks any more: no file at {ARMED_AT} arms it"),
            Some(Err(why)) => format!("acts on nothing by its looks: the file at {why}"),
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

    /// Reads the arming file at a look and takes it, telling the
    /// node's log what differs from the look before: answering the
    /// machines the node may stop, none where it isn't armed, and
    /// what the file lets it start beside them, of which the log
    /// is told only while it is armed. With them it answers the
    /// placers root's second file names, read where this one arms
    /// the node, which acts on nothing where that one isn't taken
    /// ([`super::listed_by::read_with`]). The look's loop is a long
    /// file, so the reading and its telling are kept here, beside
    /// what they read.
    pub(super) async fn reads(&mut self) -> (Option<May>, Lets, Placers) {
        let (read, lets) = read().await;
        let (read, placers) = super::listed_by::read_with(read).await;
        let (may, said) = self.take(read);
        let lets = may.as_ref().map_or_else(Lets::default, |_| lets);
        let of_lets = may.as_ref().map(|_| self.lets(&lets));
        for said in said.into_iter().chain(of_lets.into_iter().flatten()) {
            said!("{said}");
        }
        (may, lets, placers)
    }
}

impl Arming {
    /// Takes how many machines root's file lets stand started for
    /// what the placers' lists lack at an armed look, `most`, none
    /// where no line of it says: answering what the node's log is
    /// told where that differs from the look before.
    pub(super) fn lists(&mut self, most: Option<usize>) -> Option<String> {
        let said = most.map_or_else(
            || {
                format!(
                    "starts no machine for what the placers' lists lack: the file at \
                     {ARMED_AT} has no line `{LISTS}` saying how many may stand started so"
                )
            },
            |most| {
                format!(
                    "starts machines for what the placers' lists lack: root armed it to, \
                     by the file at {ARMED_AT}, with {most} at the most standing started so"
                )
            },
        );
        if self.lists.as_ref() == Some(&said) {
            return None;
        }
        self.lists = Some(said.clone());
        Some(said)
    }

    /// Takes what root's file lets the node start beside the
    /// machines it names at an armed look, `lets`: answering what
    /// the node's log is told of the lists and of a mark, each
    /// where it differs from the look before.
    pub(super) fn lets(&mut self, lets: &Lets) -> Vec<String> {
        let of_lists = self.lists(lets.lists);
        let of_mark = self.mark(lets.mark.as_ref());
        of_lists.into_iter().chain(of_mark).collect()
    }

    /// Takes the mark root's file arms starts by at an armed look,
    /// `mark`, none where no line of it says: answering what the
    /// node's log is told where that differs from the look before.
    pub(super) fn mark(&mut self, mark: Option<&Mark>) -> Option<String> {
        let said = mark.map_or_else(
            || {
                format!(
                    "starts no machine by a mark: the file at {ARMED_AT} has no line \
                     `{MARK}` saying which mark, how many may stand started by it and for whom"
                )
            },
            |Mark { word, most, asker }| {
                format!(
                    "starts stopped machines that bear the mark {word}: root armed it to, \
                     by the file at {ARMED_AT}, with {most} at the most standing started \
                     so, each asked of its provider for {asker}"
                )
            },
        );
        if self.mark.as_ref() == Some(&said) {
            return None;
        }
        self.mark = Some(said.clone());
        Some(said)
    }
}

/// What the file at [`ARMED_AT`] says at a look, taken only as
/// root's: the machines the node may stop, and what it lets the
/// node start beside them.
async fn read() -> (Armed, Lets) {
    let read = tokio::task::spawn_blocking(|| said_as(Path::new(ARMED_AT), ROOT));
    let unread = |error: tokio::task::JoinError| {
        let why = Armed::Untaken(error.to_string());
        (why, Lets::default())
    };
    read.await.unwrap_or_else(unread)
}

/// What the file at `file` says, taken only where the user `owner`
/// owns it and its folder, root but for a test, which can lay
/// nothing as root: the machines the node may stop, and what it
/// lets the node start beside them, nothing where no line of it
/// says or it isn't taken.
pub(super) fn said_as(file: &Path, owner: u32) -> (Armed, Lets) {
    let said = match text_of(file, owner) {
        Ok(None) => return (Armed::Off, Lets::default()),
        Ok(Some(text)) => named(&text),
        Err(why) => Err(why),
    };
    match said {
        Ok((names, lets)) => (Armed::On(names), lets),
        Err(why) => (Armed::Untaken(why), Lets::default()),
    }
}

/// What the file at `file` says of machines and of the lists, as
/// the cases ask it.
#[cfg(test)]
pub(super) fn taken_as(file: &Path, owner: u32) -> (Armed, Option<usize>) {
    let (armed, lets) = said_as(file, owner);
    (armed, lets.lists)
}

/// `machines` as the readings of a node take them that root's file
/// lets start `lists` machines for the placers' lists: where it
/// lets none, no line of it saying, each without the list it says
/// ([`crate::facts::RunsListed`]), so no reading asks at once for
/// what a list lacks and the node starts as it did before any
/// machine said one. What a look passes is read before this, and
/// keeps each machine a list names whatever the file says.
pub(super) fn read_by(
    mut machines: Vec<crate::facts::Machine>,
    lists: Option<usize>,
) -> Vec<crate::facts::Machine> {
    if lists.is_none() {
        for one in &mut machines {
            one.runs_listed = None;
        }
    }
    machines
}

/// What the file at `file` says of machines, taken only as root's,
/// as the cases ask it.
#[cfg(test)]
pub(super) fn armed(file: &Path) -> Armed {
    armed_as(file, ROOT)
}

/// What the file at `file` says of machines, taken only where the
/// user `owner` owns it and its folder, as the cases ask it.
#[cfg(test)]
pub(super) fn armed_as(file: &Path, owner: u32) -> Armed {
    taken_as(file, owner).0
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
pub(super) fn a_place(place: &str) -> bool {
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
/// between.
fn outside(said: &str) -> Result<Outside, String> {
    let Some((place, asker)) = said.split_once(' ') else {
        return Err("a line of it names a place and not whom it was made for".to_owned());
    };
    if !a_place(place) {
        return Err("a line of it names a place that could be none".to_owned());
    }
    if !an_asker(asker) {
        return Err("a line of it names an asker that could be none".to_owned());
    }
    Ok(Outside {
        place: place.to_owned(),
        asker: asker.to_owned(),
    })
}

/// How many machines a line whose first word is [`LISTS`] lets
/// stand started for the placers' lists, `said` being its words
/// after that one: none where they aren't one word of digits, and
/// the line is then a machine's as any other.
fn lists_most(said: &str) -> Option<Result<usize, String>> {
    if said.is_empty() || !said.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    let most = said.parse::<usize>().ok();
    Some(most.filter(|most| *most <= NAMED_MOST).ok_or_else(|| {
        format!("its line `{LISTS}` lets more than {NAMED_MOST} machines stand started")
    }))
}

/// What a line whose first word is [`MARK`] says of a mark, `said`
/// being its words after that one: none where they aren't three
/// words with one blank between, and the line is then a machine's
/// as any other. The three are the mark's word, [`MARK_LONGEST`]
/// at the most of `a` to `z`, `0` to `9` and `-`; how many machines
/// may stand started by it, [`NAMED_MOST`] at the most; and whom
/// the provider is told asks, as a machine's line says an asker.
fn mark_said(said: &str) -> Option<Result<Mark, String>> {
    let mut words = said.split(' ');
    let (word, most, asker) = (words.next()?, words.next()?, words.next()?);
    if words.next().is_some() {
        return None;
    }
    let borne =
        |letter: u8| letter.is_ascii_lowercase() || letter.is_ascii_digit() || letter == b'-';
    let read = || {
        if word.is_empty() || word.len() > MARK_LONGEST || !word.bytes().all(borne) {
            return Err(format!(
                "its line `{MARK}` names a mark that could be none: {MARK_LONGEST} at \
                 the most of a to z, 0 to 9 and -"
            ));
        }
        let digits = !most.is_empty() && most.bytes().all(|byte| byte.is_ascii_digit());
        let most = most.parse::<usize>().ok().filter(|_| digits);
        let Some(most) = most.filter(|most| *most <= NAMED_MOST) else {
            return Err(format!(
                "its line `{MARK}` names a count that could be none: digits, {NAMED_MOST} at \
                 the most"
            ));
        };
        if !an_asker(asker) {
            return Err(format!(
                "its line `{MARK}` names an asker that could be none"
            ));
        }
        Ok(Mark {
            word: word.to_owned(),
            most,
            asker: asker.to_owned(),
        })
    };
    Some(read())
}

/// The machines `text` names and what it lets the node start
/// beside them, or why it isn't taken: [`ARMED`] on
/// its first line, then a line a machine, the last line ended or
/// not: a name that could be a machine's, alone or with a place
/// and an asker after it ([`outside`]). A machine named twice is
/// taken as its last line says. A line [`LISTS`] and one word of
/// digits after it names no machine ([`lists_most`]), nor does a
/// line [`MARK`] and three words after it ([`mark_said`]), and the
/// last such line of each is the one taken.
fn named(text: &str) -> Result<(May, Lets), String> {
    let mut lines = text.strip_suffix('\n').unwrap_or(text).split('\n');
    if lines.next() != Some(ARMED) {
        return Err(format!("its first line reads another word than {ARMED}"));
    }
    let (mut names, mut lets) = (May::new(), Lets::default());
    for line in lines {
        let (name, said) = match line.split_once(' ') {
            Some((name, said)) => (name, Some(said)),
            None => (line, None),
        };
        let most = said.filter(|_| name == LISTS).and_then(lists_most);
        if let Some(most) = most {
            lets.lists = Some(most?);
            continue;
        }
        let mark = said.filter(|_| name == MARK).and_then(mark_said);
        if let Some(mark) = mark {
            lets.mark = Some(mark?);
            continue;
        }
        if !names_a_machine(name) {
            return Err("a line of it could be no machine's name".to_owned());
        }
        names.insert(name.to_owned(), said.map(outside).transpose()?);
        if names.len() > NAMED_MOST {
            return Err(format!("it names more than {NAMED_MOST} machines"));
        }
    }
    Ok((names, lets))
}
