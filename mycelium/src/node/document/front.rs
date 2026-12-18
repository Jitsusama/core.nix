//! The mark by which a quest's README keeps the quest's documents
//! home, `documents: home` in its front matter: whether a README says
//! it, read as an answer reads one opened and as the share reads one
//! that would land here, and what is made of a README that can't be
//! read to the end of its front matter.
//!
//! A README that names a realm other than that of the node keeping
//! its store keeps the quest's documents home as the mark does
//! ([`names_another`]): what is of another realm is answered to
//! nobody by this one's node, whatever its mark. The realm is the
//! one the node said it keeps the store in ([`kept_in`]), so a store
//! no node of this process keeps is read by its marks alone.

use std::collections::BTreeMap;
use std::fs;
use std::io::Read as _;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use super::stood::{self, Asked};
use super::{Missing, README_READ, opened};
use crate::forage;

/// The realm of the node that keeps each store this process holds
/// ([`kept_in`]). A process runs one node to a store: a second that
/// says another realm of the same store takes the first's place.
static REALMS: Mutex<BTreeMap<PathBuf, String>> = Mutex::new(BTreeMap::new());

/// Says that the node keeping `store` is of `realm`, so every
/// reading of that store keeps home what names another
/// ([`marked_home`]): the node's own answers, and those of its links
/// and its share, which are handed the store and no realm.
pub(super) fn kept_in(store: &Path, realm: &str) {
    let mut realms = REALMS.lock().unwrap_or_else(PoisonError::into_inner);
    realms.insert(store.to_owned(), realm.to_owned());
    drop(realms);
    stood::forget(store);
}

/// The realm of the node that keeps `store`, or none where no node
/// of this process said it keeps it ([`kept_in`]).
pub(super) fn realm_of(store: &Path) -> Option<String> {
    let realms = REALMS.lock().unwrap_or_else(PoisonError::into_inner);
    realms.get(store).cloned()
}

/// Whether `readme`, as [`opened`] from `store`, keeps its quest's
/// documents home: by its mark, or by naming a realm that isn't the
/// one the node keeping `store` is of.
pub(super) fn marked_home(store: &Path, readme: &fs::File) -> Result<bool, Missing> {
    let front = beginning(readme)?;
    Ok(said_by(&front, realm_of(store).as_deref()).home)
}

/// The beginning of `readme`, as far in as its front matter is
/// looked for.
pub(super) fn beginning(readme: &fs::File) -> std::io::Result<Vec<u8>> {
    let mut front = Vec::new();
    readme.take(README_READ).read_to_end(&mut front)?;
    Ok(front)
}

/// What a quest's README says to every answer of its store, to a
/// node of one realm or of none ([`said_by`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Said {
    /// Whether it keeps its quest's documents home: by its mark, or
    /// by naming a realm that isn't the node's ([`marked_home`]).
    pub(super) home: bool,
    /// Whether it says its quest is of the node's realm: it names
    /// that realm and no other ([`realm_in`]) and surely bears no
    /// mark, as [`super::says_it_is_of`] reads one on the disk.
    pub(super) ours: bool,
}

impl Said {
    /// What a README that can't be read says: its quest's documents
    /// stay home, and it is of no realm.
    pub(super) const UNREAD: Self = Self {
        home: true,
        ours: false,
    };
}

/// What a README of which `front` is the beginning says to a node
/// of `realm`, or to one of none. One read tells both, so no
/// answer that asks both reads a README twice.
pub(super) fn said_by(front: &[u8], realm: Option<&str>) -> Said {
    let marked = keeps_home(front);
    let home = marked || realm.is_some_and(|realm| names_another(front, realm));
    let named = || realm_in(front);
    let ours = !marked && realm.is_some_and(|realm| named().as_deref() == Some(realm));
    Said { home, ours }
}

/// The realm a README of which `front` is the beginning names as
/// its quest's: what follows `realm:` on the one line of its front
/// matter that begins so, read to the letter. None where that can't
/// be told for sure: a README that isn't text, one with no front
/// matter on its first line or whose front matter doesn't close
/// within what is read, and one that says the key on no line, on
/// more than one, or with nothing after it. A word quoted or
/// followed by a note is no realm's name, so it names none a node
/// is of.
pub(super) fn realm_in(front: &[u8]) -> Option<String> {
    match realms_in(front)? {
        (said, true) => match &said[..] {
            [one] if !one.is_empty() => Some(one.clone()),
            _ => None,
        },
        (_, false) => None,
    }
}

/// Whether a README of which `front` is the beginning says a realm
/// that is not `realm`: any line of its front matter that begins
/// `realm:` is followed by something other than `realm` to the
/// letter, a word quoted, one with a note after it and nothing at
/// all among them, whether or not the front matter closes within
/// what is read. One that says the key on no such line, and one
/// that isn't text or opens with no front matter, says none.
pub(super) fn names_another(front: &[u8], realm: &str) -> bool {
    realms_in(front).is_some_and(|(said, _)| said.iter().any(|one| one != realm))
}

/// What follows `realm:` on each line of the front matter of a
/// README of which `front` is the beginning, less the space around
/// it, and whether that front matter closes within it. None of one
/// that isn't text or has no front matter on its first line.
pub(super) fn realms_in(front: &[u8]) -> Option<(Vec<String>, bool)> {
    const KEY: &str = "realm:";
    let text = std::str::from_utf8(front).ok()?;
    let mut lines = text.split('\n');
    if text.contains('\0') || lines.next()?.trim_end() != "---" {
        return None;
    }
    let mut said = Vec::new();
    let closed = lines.any(|line| {
        let closes = line.trim_end() == "---";
        said.extend(line.strip_prefix(KEY).filter(|_| !closes));
        closes
    });
    Some((
        said.into_iter().map(|one| one.trim().to_owned()).collect(),
        closed,
    ))
}

/// Whether a README that would land on this machine's disk holding
/// `readme` says the mark that keeps its quest's documents home,
/// read as far in as [`marked_home`] reads one opened, but for what
/// can't be known: only a front matter that closes with the mark
/// inside it says it. For the share, which takes from a worker no
/// README that would leave this machine's without a mark it says
/// ([`readme_says_home`]): a worker's that holds nothing, is no text
/// or leaves its front matter open keeps none, since whoever closes
/// it may leave none.
///
/// It is read as written, and never as a person sees it ([`front`]):
/// what lands here crosses to other machines unweighed, and one on
/// another build reads a mark behind a letter that can't be seen, or
/// past a line end only some readers keep, as none. So a worker puts
/// no mark every build reads out for one this build alone reads, and
/// whatever says the mark here says it to every answer.
pub(crate) fn text_says_home(readme: &[u8]) -> bool {
    let most = usize::try_from(README_READ).unwrap_or(usize::MAX);
    let readme = &readme[..readme.len().min(most)];
    if readme.contains(&0) {
        return false;
    }
    let readme = String::from_utf8_lossy(readme);
    matches!(front(&readme, written, false).marked, Marked::Said)
}

/// What the README of a quest on this machine's disk says of the
/// mark that keeps the quest's documents home ([`readme_says_home`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum OnDisk {
    /// The mark, or a README of which it can't be known that it
    /// holds none.
    Marked,
    /// No mark: its front matter closes without one, it is text
    /// with no front matter, or no README is there.
    Unmarked,
    /// Nothing certain, and no mark read: it holds nothing, is cut
    /// short before any mark, or is no text with no whole line that
    /// says one.
    Unsure,
}

/// What the README of the quest `quest` in `store` says of the mark,
/// opened as an answer opens it ([`opened`]) and read as far in. One
/// whose front matter is left open, or that holds a byte of nothing,
/// says it where a whole line read does, as one cut short after its
/// mark: the mark is plainly on the disk. So does one that runs past
/// what is read with nothing certain in it, as a front matter longer
/// than that: what lies past can't be known to hold no mark. One
/// that holds nothing, is cut short before any mark, or is no text
/// with no whole line that says it, says nothing
/// certain, though an answer keeps its quest home: none is there to
/// take off, and what is written over it mends it. One that isn't
/// there or is a link says none.
///
/// # Errors
///
/// A store that can't be read now says neither, and is its error.
pub(crate) fn readme_says_home(store: &Path, quest: &str) -> std::io::Result<OnDisk> {
    // What is no quest's id is opened nowhere.
    if !forage::is_quest_id(quest) {
        return Ok(OnDisk::Unmarked);
    }
    let said = || -> Result<OnDisk, Missing> {
        let mut front = Vec::new();
        let readme = opened(store, quest)?.1;
        readme.take(README_READ).read_to_end(&mut front)?;
        let past = u64::try_from(front.len()).is_ok_and(|read| read >= README_READ);
        Ok(match mark_in(&front) {
            Marked::Said => OnDisk::Marked,
            Marked::Unknown { line } if line || past => OnDisk::Marked,
            Marked::Unknown { .. } => OnDisk::Unsure,
            Marked::Unsaid => OnDisk::Unmarked,
        })
    };
    match said() {
        Ok(said) => Ok(said),
        Err(Missing::Store(error)) => Err(error.into()),
        Err(_) => Ok(OnDisk::Unmarked),
    }
}

/// Whether the quest `quest` in `store` keeps its documents home, for
/// a link answering a quest to an end it wasn't given, whose record
/// names them: asked before any node is, by the reading this node's
/// own answer takes ([`marked_home`]), so one that names another
/// realm than its node's keeps them too. What can't be read keeps
/// them: an id that is no quest's, a quest or a store that isn't
/// there, a README that is a link or won't open. A README that
/// stands as it stood when it was last read is read no more to say
/// it ([`stood::asked`]).
pub(crate) fn kept_home(store: &Path, quest: &str) -> bool {
    home_asked(store, quest).home()
}

/// As [`kept_home`], saying too whether the quest's README was read
/// for it: for a reader that counts what it reads.
pub(crate) fn home_asked(store: &Path, quest: &str) -> Asked {
    let unread = Asked::Unread(Said::UNREAD);
    if !forage::is_quest_id(quest) {
        return unread;
    }
    stood::asked(store, quest).ok().flatten().unwrap_or(unread)
}

/// Whether a quest's README, of which `readme` is the beginning, marks
/// it to keep its documents home: its front matter, found where a
/// person reading it sees one ([`front`]), blank lines before it or
/// not, says `documents: home`. The mark is looked for in each
/// line, as it is written and as it is seen, and through no reader of
/// YAML, which would pass over
/// a key it reads another way than its writer meant: a mark misspelt,
/// quoted, indented or said on the line after its key is a mark still,
/// so any word said for `documents`, in any case, keeps them
/// ([`marks`]). So does a README whose front matter doesn't close
/// within what was read, one that holds nothing, as one caught being
/// written does, and one written two bytes a letter: what each would
/// have said can't be known.
fn keeps_home(readme: &[u8]) -> bool {
    !matches!(mark_in(readme), Marked::Unsaid)
}

/// What the beginning of a README says of the mark that keeps its
/// quest's documents home ([`mark_in`]).
enum Marked {
    /// A word for `documents`, in a front matter that closes.
    Said,
    /// None: its front matter closes without one, or it has text and
    /// no front matter.
    Unsaid,
    /// Nothing certain: it holds nothing, is no text, or its front
    /// matter doesn't close within what was read.
    Unknown {
        /// Whether a whole line read after the front matter opened
        /// says a word for `documents`.
        line: bool,
    },
}

/// What a README of which `readme` is the beginning says of the mark,
/// as [`keeps_home`] reads one. Of a front matter that doesn't close
/// within what was read the last line may be cut short, and says
/// nothing. One that holds a byte of nothing is no text, so nothing
/// is certain of it, and no line of it is trusted to open or close a
/// front matter: with each such byte taken out, every whole line is
/// read for what it says, so a byte on the opening line, a line that
/// reads as closing the front matter above the mark, and a README
/// written two bytes a letter each hide no line that says the mark.
///
/// A README of text is read first with a line ended as any writer of
/// one ends it, and no further than the line that closes its front
/// matter, or than its first line that isn't blank where that opens
/// none. Where a line end only some readers keep stands in what was
/// read so, a wider one ([`ENDS`]) or a return with no line fed after
/// it, a person may see another front matter than that reading did:
/// it is read again as each other reader ends a line ([`others`]),
/// and what any reading finds stands, so the others only add. A
/// reader may keep some of the wider line ends and not others, so
/// none of the readings is sure where the front matter closes: where
/// none finds a mark, a whole line that says one says nothing
/// certain and not none.
///
/// A front matter that closes with no such line end through its
/// closing line is read by every such reader as it is here: each
/// opens it on the same line and closes it no later, so what lies
/// below it is read by none, whatever line end stands there. One
/// whose closing line is the last thing read, where the read ran to
/// its bound, closes nothing, and a first line that isn't blank and
/// is the last thing read there opens nothing certain: either may be
/// cut short ([`Front::within`]).
fn mark_in(readme: &[u8]) -> Marked {
    let text = !readme.contains(&0);
    let past = u64::try_from(readme.len()).is_ok_and(|read| read >= README_READ);
    let readme = String::from_utf8_lossy(readme);
    if !text {
        let line = whole(&readme.replace('\0', ""));
        return Marked::Unknown { line };
    }
    let first = front(&readme, written, true);
    let odd = lone_return(&readme, first.through) || readme[..first.through].contains(ENDS);
    let mut marked = first.within(past);
    if !odd || matches!(marked, Marked::Said) {
        return marked;
    }
    for ends in others(&readme) {
        marked = marked.or(front(&readme, ends, true).within(past));
    }
    match marked {
        Marked::Said => Marked::Said,
        Marked::Unknown { line } => Marked::Unknown {
            line: line || whole(&readme),
        },
        Marked::Unsaid if whole(&readme) => Marked::Unknown { line: true },
        Marked::Unsaid => Marked::Unsaid,
    }
}

impl Marked {
    /// What two readings of one README say between them: a mark
    /// either finds stands, and where neither finds one, what either
    /// left uncertain is uncertain, a line that says the mark under
    /// either saying it.
    fn or(self, other: Self) -> Self {
        match (self, other) {
            (Self::Said, _) | (_, Self::Said) => Self::Said,
            (Self::Unknown { line }, Self::Unknown { line: other }) => Self::Unknown {
                line: line || other,
            },
            (Self::Unknown { line }, Self::Unsaid) | (Self::Unsaid, Self::Unknown { line }) => {
                Self::Unknown { line }
            }
            (Self::Unsaid, Self::Unsaid) => Self::Unsaid,
        }
    }
}

/// Whether a whole line of `text` says a word for `documents`
/// ([`says`]), its lines ended as a writer ends them or as any other
/// reader of it does ([`others`]): the last under each may be cut
/// short, and says nothing.
fn whole(text: &str) -> bool {
    let whole = |ends: Ends| {
        let lines: Vec<&str> = text.split(ends).collect();
        says(&lines[..lines.len().saturating_sub(1)], true)
    };
    whole(written) || others(text).any(whole)
}

/// How each reader of `text` that reads it otherwise than as written
/// ends a line: at each wider line end too where it holds one
/// ([`ENDS`]); where one is fed alone, where it holds a return with
/// no line fed after it; and where it holds both, at a line fed and
/// at each wider one and at no return alone.
fn others(text: &str) -> impl Iterator<Item = Ends> {
    let (wide, lone) = (text.contains(ENDS), lone_return(text, text.len()));
    let each: [(bool, Ends); 3] = [(wide, ends), (lone, fed), (wide && lone, apart)];
    each.into_iter()
        .filter_map(|(stands, ends)| stands.then_some(ends))
}

/// Whether `text` holds, within its first `through` bytes, a return
/// with no line fed after it: a line end to a writer of one kind and
/// none to a reader of another, which draws what follows over the
/// line.
fn lone_return(text: &str, through: usize) -> bool {
    let bytes = text.as_bytes();
    bytes
        .iter()
        .take(through)
        .enumerate()
        .any(|(at, byte)| *byte == b'\r' && bytes.get(at + 1) != Some(&b'\n'))
}

/// Where a reader of text may end a line and a writer of a README
/// seldom does: a line or page fed, a file, group or record set
/// apart, a next line, and a line or paragraph set apart.
const ENDS: [char; 8] = [
    '\u{b}', '\u{c}', '\u{1c}', '\u{1d}', '\u{1e}', '\u{85}', '\u{2028}', '\u{2029}',
];

/// Whether a letter ends a line, to one reader of text.
type Ends = fn(char) -> bool;

/// Whether `letter` ends a line to any reader of text ([`ENDS`]).
fn ends(letter: char) -> bool {
    written(letter) || ENDS.contains(&letter)
}

/// Whether `letter` ends a line as a writer of a README ends one: a
/// line fed or a return.
fn written(letter: char) -> bool {
    matches!(letter, '\n' | '\r')
}

/// Whether `letter` is a line fed, the one line end every reader of
/// text keeps.
fn fed(letter: char) -> bool {
    letter == '\n'
}

/// Whether `letter` ends a line to a reader that ends one at each
/// wider line end ([`ENDS`]) and where one is fed, and none at a
/// return alone.
fn apart(letter: char) -> bool {
    fed(letter) || ENDS.contains(&letter)
}

/// The lines of a text, each ended where `ends` says, taken one at a
/// time so a reading stops where it has read enough.
struct Lines<'a> {
    /// What is yet to be taken, or none once the last line was.
    rest: Option<&'a str>,
    /// Whether a letter ends a line.
    ends: Ends,
}

impl Lines<'_> {
    /// How many bytes of `text`, whose lines these are, were taken.
    fn taken(&self, text: &str) -> usize {
        text.len() - self.rest.map_or(0, str::len)
    }
}

impl<'a> Iterator for Lines<'a> {
    type Item = &'a str;

    fn next(&mut self) -> Option<&'a str> {
        let rest = self.rest?;
        #[cfg(test)]
        LINES_TAKEN.with(|taken| taken.set(taken.get() + 1));
        let Some(at) = rest.find(self.ends) else {
            self.rest = None;
            return Some(rest);
        };
        let end = rest[at..].chars().next().map_or(0, char::len_utf8);
        self.rest = Some(&rest[at + end..]);
        Some(&rest[..at])
    }
}

#[cfg(test)]
thread_local! {
    /// How many lines the readings on this thread took from a text,
    /// for a test of how far in a README is read.
    static LINES_TAKEN: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// How many lines the readings on this thread have taken, and none
/// from here on, for a test that counts them.
#[cfg(test)]
pub(super) fn lines_taken() -> usize {
    LINES_TAKEN.with(std::cell::Cell::take)
}

/// Whether `letter` is one a person reading can't see: a control
/// other than a tab, what draws as nothing ([`forage::unseen`]), a
/// mark of which way the text runs ([`forage::turns_direction`]), or
/// a braille cell with no dot raised, which draws as a space.
fn hidden(letter: char) -> bool {
    (letter.is_control() && letter != '\t')
        || forage::unseen(letter)
        || forage::turns_direction(letter)
        || letter == forage::BRAILLE_BLANK
}

/// What `text`, a README's, says of the mark ([`mark_in`]), its
/// lines ended where `ends` says and taken no further than the one
/// that closes its front matter ([`Lines`]): its front matter opens
/// at the first line that isn't blank where that line is `---`. Read
/// as `seen`, each is read with what a person can't see
/// taken off it ([`hidden`]) and a line of any spaces is blank, so a
/// front matter a person sees is one read here: a letter of no width
/// above or on its opening hides it from no answer, and a mark laid
/// in it after is a mark, its key read so too ([`says`]). Read as
/// written, only a mark of byte order is taken off, as every build
/// reads one ([`text_says_home`]). The line that closes it is read
/// as written either way, so none closes it that didn't.
fn front(text: &str, ends: Ends, seen: bool) -> Front {
    let mut lines = Lines {
        rest: Some(text),
        ends,
    };
    let blank = |line: &str| {
        if seen {
            line.chars()
                .all(|letter| hidden(letter) || letter.is_whitespace())
        } else {
            line.trim_matches(['\u{feff}', ' ', '\t']).is_empty()
        }
    };
    let opens = |line: &str| {
        if !seen {
            return line.trim_start_matches('\u{feff}').trim_end() == "---";
        }
        let shown: String = line.chars().filter(|letter| !hidden(*letter)).collect();
        shown.trim_end() == "---"
    };
    let Some(first) = lines.by_ref().find(|line| !blank(line)) else {
        let marked = Marked::Unknown { line: false };
        return Front::open(marked, text);
    };
    if !opens(first) {
        return Front {
            marked: Marked::Unsaid,
            through: lines.taken(text),
            cut: lines.rest.is_none(),
        };
    }
    let mut inside = Vec::new();
    let closed = lines.by_ref().any(|line| {
        let closes = line.trim_end() == "---";
        if !closes {
            inside.push(line);
        }
        closes
    });
    if !closed {
        // The last line read may be cut short.
        inside.pop();
        let line = says(&inside, seen);
        return Front::open(Marked::Unknown { line }, text);
    }
    let marked = if says(&inside, seen) {
        Marked::Said
    } else {
        Marked::Unsaid
    };
    Front {
        marked,
        through: lines.taken(text),
        cut: lines.rest.is_none(),
    }
}

/// What one reading of a README found ([`front`]).
struct Front {
    /// What it says of the mark.
    marked: Marked,
    /// How many bytes of the README it read to say so: through the
    /// line that closes the front matter, through the first line
    /// that isn't blank where that opens none, or all of it.
    through: usize,
    /// Whether the last line it read, the one that closed a front
    /// matter or the first that isn't blank and opened none, was the
    /// last of the text, with no line end after it.
    cut: bool,
}

impl Front {
    /// What a reading of all of `text` found that closed no front
    /// matter.
    fn open(marked: Marked, text: &str) -> Self {
        Self {
            marked,
            through: text.len(),
            cut: false,
        }
    }

    /// What it says of the mark where the README was read as far as
    /// is read, or `past` that: a line that closed its front matter
    /// as the last thing read may be cut short there and close
    /// nothing, and one that opened none so may be the beginning of
    /// one that does, so a reading that ended on such a line with no
    /// mark says nothing certain and not none.
    fn within(self, past: bool) -> Marked {
        match self.marked {
            Marked::Unsaid if self.cut && past => Marked::Unknown { line: false },
            marked => marked,
        }
    }
}

/// Whether a line of `lines` says a word for `documents` ([`marks`]),
/// as written or, read as `seen`, with what a person can't see taken
/// off each ([`hidden`]): a key a person reads is a key, whatever
/// letter of no width is laid in it. The lines are walked once from
/// the last, each with the next that isn't blank, so a README of
/// blank lines costs no more than its length.
fn says(lines: &[&str], seen: bool) -> bool {
    let walk = |lines: &[&str]| {
        let (mut said, mut after) = (false, None);
        for line in lines.iter().rev() {
            said = said || marks(line, after);
            if !line.trim().is_empty() {
                after = Some(*line);
            }
        }
        said
    };
    if walk(lines) {
        return true;
    }
    let unseen = |letter: char| hidden(letter) || matches!(letter, '\u{2028}' | '\u{2029}');
    if !seen || !lines.iter().any(|line| line.contains(unseen)) {
        return false;
    }
    let shown =
        |line: &&str| -> String { line.chars().filter(|letter| !unseen(*letter)).collect() };
    let shown: Vec<String> = lines.iter().map(shown).collect();
    walk(&shown.iter().map(String::as_str).collect::<Vec<_>>())
}

/// Whether `line` of a front matter says a word for `documents`, the
/// line `after` it being the next that isn't blank: the key, in any
/// case, quoted or not, wherever on the line it stands, then a `:` and
/// any word but YAML's null; or no word there and `after` set in from
/// it or opening a list, where the word is said below its key. A line
/// costs no more than its length however often it holds the key: one
/// that begins no word is passed over unread, and the word after one
/// is read once, as far as what ends it.
fn marks(line: &str, after: Option<&str>) -> bool {
    const KEY: &str = "documents";
    let lower = line.to_ascii_lowercase();
    let quotes = ['"', '\''];
    lower.match_indices(KEY).any(|(at, _)| {
        let begins = lower[..at]
            .chars()
            .next_back()
            .is_none_or(|before| !before.is_alphanumeric() && before != '_' && before != '-');
        if !begins {
            return false;
        }
        let rest = lower[at + KEY.len()..].trim_start_matches(quotes);
        let Some(said) = rest.trim_start_matches([' ', '\t']).strip_prefix(':') else {
            return false;
        };
        // A `#` after a blank begins a note, and a `,` the next key of
        // front matter written on one line.
        let ends = said.char_indices().find(|(at, ends)| {
            *ends == ',' || (matches!(*ends, ' ' | '\t') && said[*at + 1..].starts_with('#'))
        });
        let said = ends.map_or(said, |(at, _)| &said[..at]);
        let said = said.trim_end_matches(|c: char| c.is_whitespace() || c == '}' || c == ']');
        let said = said.trim_matches(|c: char| c.is_whitespace() || quotes.contains(&c));
        let nothing = said.is_empty() || said == "null" || said == "~";
        let below = after.is_some_and(|after| after.starts_with([' ', '\t', '-']));
        !nothing || below
    })
}
