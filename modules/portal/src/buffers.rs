//! The cells Joel is on, as his editor's buffer list. A cell he opens
//! is a buffer from then, under the next number, and stays one until
//! `:bd` takes it off: `:ls` lists these and no other cell, `:bn` and
//! `:bp` go round them in the order of their numbers, `:b` takes one
//! by its number or its name, and Ctrl+^ goes to the one he was in
//! before. A number is given once, as his editor's are: a cell taken
//! off and opened again has a new one, so `:b 3` never comes to mean
//! another cell than it did. Looking a cell over in the list of every
//! cell (`:Explore`) makes it no buffer; opening it from there does.
//!
//! A buffer is a cell's address and what its cell last said of
//! itself while the node held it (`Was`): what it was called, its
//! quest, its session, when a window last saw it held and, where one
//! watched the node let it go, when that was; and, once it has no
//! cell, what the node says became of its session (`Became`): that
//! it ended, or that its machine isn't reached, which are not one
//! thing to him (Joel, 2026-12-10: "I don't know if it just
//! actually ended or not"). So one whose cell the
//! node doesn't hold stays listed here and says what it was, since
//! he can't be asked to remember what a bare address stood for
//! (Joel, 2026-12-10: "have no clue what the session was because
//! its title is gone"); it's passed over wherever the cells are
//! asked of, and is found again where the node holds it once more.
//! A buffer leaves the list by `:bd` alone, as one of his editor's
//! does.
//!
//! A buffer is its session's, whatever address the node holds that
//! under: a cell goes by its session's letters until its quest
//! names it, and the node then holds the one session under a new
//! address and lets the old go. So a buffer whose own address the
//! node holds no more takes the address its remembered session is
//! held under now, with its number and its place, rather than read
//! as gone beside a session that lives (Joel, 2026-12-11: "the
//! portal needs to be able to cope with name changes"). Where that
//! address is a buffer already the two are one cell, and the one
//! left behind is taken off.
//!
//! One he asks for while its cell may only be yet to come up, the
//! node silent or just back, is remembered as wanted, with the cell
//! he asked from, so the window opens it once the node holds it
//! rather than refuse him what a minute would bring (Joel,
//! 2026-12-10, after a restart: "from the portal I could not load
//! the buffers with them at all, i got an error"). One buffer is
//! wanted at a time, the last asked for, and no file keeps it: it
//! is this window's.
//!
//! A session a boot ended reads as ended until its machine's node
//! begins it again, which it does one at a time over minutes, or a
//! hand does where the node is started to begin none. The node says
//! of each whether it brings it back (`Returns`): that it waits,
//! that it was begun, that it won't be until the next boot, or that
//! it's let go, and why. So a buffer of such a session says which,
//! and is waited for as long as the node says it waits or was
//! begun, rather than read as one that ended by itself. No file
//! keeps that either: it's true of one boot.
//!
//! The list outlives the window: it's kept in a file of the realm's
//! under the state folder, written at each cell opened or taken off,
//! and the realm's next window opens with every cell it names,
//! numbered anew from one in the order kept, as his editor numbers
//! anew the buffers it kept from the last time it ran. Whether the
//! node holds each then is nothing the list is cut by: just after a
//! reboot it holds none of his, and each is found again as it's
//! started. Of two windows of one realm the one that changed its
//! list last is the one the next window reads.
//!
//! A line of the file is a buffer: its address, then what it was,
//! parted by tabs, each thing as `key=value`: `name`, `quest`,
//! `session`, `machine`, and `seen`, `gone`, `ended` and `unreached`
//! in seconds since 1970. A line
//! that is an address alone, as every line was until 10 December
//! 2026, is a buffer nothing is remembered of, and a key this
//! portal doesn't know is passed over, so a later one may keep
//! more. What a buffer was changes the list in nothing, so between
//! the list's own changes it's written only while the file still
//! holds this window's list, and the window that changed its list
//! last stays the one read.
//!
//! So does the cell before: beside the list the realm keeps the cell
//! its window shows and the one it showed before, written at each
//! cell opened, and the next window's Ctrl+^ goes back to the first
//! of the two that isn't the cell it opened on, where that is a
//! buffer still, as his editor's session keeps its alternate file.
//!
//! Long because what the file keeps of a buffer is tested here
//! beside it, a file written and read back for each test.

use std::collections::HashMap;
use std::fmt::Write as _;
use std::io::Read;
use std::path::{Path, PathBuf};

use crate::last;
use crate::wrote;

/// The most of the file that is read, in bytes: far past what the
/// cells he is on at once could fill, each with what it was.
const LONGEST: u64 = 64 * 1024;

/// The most letters kept of anything a cell says of itself, as a
/// name cut to fit a row is far under.
const WORD: usize = 160;

/// The longest an address kept may be, as the node's own are far
/// under: a line longer names no cell.
const ADDRESS: usize = 96;

/// How old what the file says of when a buffer was last seen may
/// grow, in seconds, before it's written again with nothing else
/// of it changed.
const STALE: i64 = 600;

/// How old what the node said became of the sessions may be, in
/// seconds, before it's asked again as he comes to look at them.
const LOOKED: i64 = 60;

/// What the node says became of a session it holds no cell for, and
/// since when, in seconds since 1970.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Became {
    /// It ended: the node's `state`, and when its record last
    /// changed, which says neither who ended it nor why.
    Ended(i64),
    /// Its machine isn't reached, since then: it may run on there.
    Unreached(i64),
}

/// What the node says of bringing back a session a boot ended, and
/// why, in its own words, where it gave any.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Returns {
    /// It waits to be begun again: by its node, or by a hand where
    /// its node begins none after a boot, as the why says.
    Waits(String),
    /// It was asked to be begun again and isn't here yet.
    Begun(String),
    /// It was refused, and is begun no more until its machine next
    /// boots.
    Refused(String),
    /// The node keeps it no more and begins it nowhere.
    LetGo(String),
}

impl Returns {
    /// Whether its cell may yet come up: it waits or was begun.
    pub fn coming(&self) -> bool {
        matches!(self, Self::Waits(_) | Self::Begun(_))
    }
}

/// What a buffer's cell last said of itself while the node held it,
/// and when that was: what the buffer says it was once the node
/// holds no cell for it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Was {
    /// What it was called, as the list of cells named it.
    pub name: String,
    /// The quest it worked on, by id; empty where it said none.
    pub quest: String,
    /// Its session's id, by which the node may yet be asked of its
    /// end.
    pub session: String,
    /// When a window last saw the node hold it, in seconds since
    /// 1970.
    pub seen: Option<i64>,
    /// When a window watched the node let it go; none while it is
    /// held, and none where no window was watching as it went.
    pub gone: Option<i64>,
    /// The machine its session runs on, as the node named it when
    /// asked what became of it; empty until then.
    pub machine: String,
    /// What the node last said became of its session; none while
    /// its cell is held, where the node says it lives yet, and
    /// where it was never asked.
    pub became: Option<Became>,
}

/// One buffer: a cell by its address, under the number it was given.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Buffer {
    pub number: u32,
    pub address: String,
    /// What its cell last said of itself; none until a window has
    /// seen the node hold it.
    pub was: Option<Was>,
    /// Whether this window has seen the node hold it and not let it
    /// go since, which no file keeps.
    held: bool,
}

/// The buffers, in the order of their numbers.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Buffers {
    listed: Vec<Buffer>,
    /// The last number given, which none after it is given again.
    given: u32,
    /// The realm's file the list is kept in, or none where nothing
    /// names one: the list then lasts as long as the window does.
    kept: Option<PathBuf>,
    /// When what each buffer was last went to the file, or would
    /// have were the file this window's, in seconds since 1970.
    written: i64,
    /// When the node last answered again after a silence, as this
    /// window heard it; none where it has never fallen silent.
    back: Option<i64>,
    /// When the node was last asked what became of sessions, and
    /// the sessions it was asked of; none where no buffer lacked a
    /// cell when it was last weighed.
    asked: Option<(i64, Vec<String>)>,
    /// The buffer he asked for whose cell wasn't up yet, and the
    /// cell the window showed as he asked.
    wanted: Option<(String, String)>,
    /// What the node last said of bringing sessions back, by a
    /// session's id: as it stood when last asked, and in no file.
    returns: HashMap<String, Returns>,
    /// What the node last said each session is for, by its id, in
    /// the session's own words: as it stood when last asked, and in
    /// no file, since they are a stranger's and not his.
    about: HashMap<String, String>,
}

/// Something a cell says of itself as it's kept: on one line, with
/// nothing that steers a terminal or parts a line of the file, and
/// no longer than a row could say.
fn word(said: &str) -> String {
    let plain = said.chars().map(|c| if c.is_control() { ' ' } else { c });
    let kept: String = plain.take(WORD).collect();
    kept.trim().to_owned()
}

/// The buffer a line of the file names: its address, and what it
/// was where the line says anything of that. None where the line's
/// first word couldn't be an address.
fn buffer(line: &str) -> Option<(String, Option<Was>)> {
    let mut words = line.split('\t');
    let address = words.next()?.trim();
    let blank = |c: char| c.is_whitespace() || c.is_control();
    if address.is_empty() || address.len() > ADDRESS || address.contains(blank) {
        return None;
    }
    let mut was = None;
    for (key, value) in words.filter_map(|word| word.split_once('=')) {
        let was = was.get_or_insert_with(Was::default);
        match key {
            "name" => was.name = word(value),
            "quest" => was.quest = word(value),
            "session" => was.session = word(value),
            // A time that is no number is as none kept.
            "seen" => was.seen = value.trim().parse().ok(),
            "gone" => was.gone = value.trim().parse().ok(),
            "machine" => was.machine = word(value),
            "ended" => was.became = value.trim().parse().ok().map(Became::Ended),
            "unreached" => was.became = value.trim().parse().ok().map(Became::Unreached),
            _ => {}
        }
    }
    Some((address.to_owned(), was))
}

/// The buffers a file names, a line each, in its order. One that
/// can't be read names none, and a line that names no cell is
/// passed over.
fn read(file: &Path) -> Vec<(String, Option<Was>)> {
    let mut kept = String::new();
    // What can't be read, or isn't text, leaves nothing read, and a
    // link there is no file of the portal's: what it names is never
    // read, so never written back where another could read it.
    let _ = wrote::opened(file).and_then(|file| file.take(LONGEST).read_to_string(&mut kept));
    kept.lines().filter_map(buffer).collect()
}

/// The cell to go back to from `shown` as a window opens on it, by
/// what the realm's last window kept in `file`: the cell that one
/// showed, or where this is that cell, the one it showed before.
pub fn before(file: Option<&Path>, shown: &str) -> Option<String> {
    let kept = read(file?).into_iter().map(|(address, _)| address);
    kept.into_iter().find(|address| address != shown)
}

/// Keeps in `file` the cell a window shows and the one it showed
/// `before`, a line each, for the realm's next window to go back by.
pub fn shows(file: Option<&Path>, shown: &str, before: Option<&str>) {
    let Some(file) = file else { return };
    let before = before.map(|address| format!("{address}\n"));
    let lines = format!("{shown}\n{}", before.unwrap_or_default());
    last::write_whole(file, &lines);
}

impl Buffers {
    /// The buffers a window opens with: the cells the file names,
    /// numbered from one in the order kept, and kept there from now
    /// on. One the node holds no cell for is a buffer still, since a
    /// machine just started holds none of those he had open.
    pub fn kept(file: Option<PathBuf>) -> Self {
        let mut buffers = Self::default();
        let named = file.as_deref().map(read).unwrap_or_default();
        for (address, was) in named {
            let listed = buffers.listed.len();
            buffers.opened(&address);
            // An address named twice is the buffer its first line
            // says.
            if let Some(buffer) = buffers.listed.get_mut(listed) {
                buffer.was = was;
            }
        }
        buffers.kept = file;
        buffers
    }

    /// Writes the list where it's kept, a buffer on each line: its
    /// address, and after it what it was, where anything is
    /// remembered of it.
    fn keep(&self) {
        let Some(file) = &self.kept else { return };
        let mut lines = String::new();
        for buffer in &self.listed {
            lines.push_str(&buffer.address);
            if let Some(was) = &buffer.was {
                let (name, quest, session) = (&was.name, &was.quest, &was.session);
                // Writing to a string can't fail.
                let _ = write!(lines, "\tname={name}\tquest={quest}\tsession={session}");
                for (key, at) in [("seen", was.seen), ("gone", was.gone)] {
                    if let Some(at) = at {
                        let _ = write!(lines, "\t{key}={at}");
                    }
                }
                if !was.machine.is_empty() {
                    let _ = write!(lines, "\tmachine={}", was.machine);
                }
                match was.became {
                    Some(Became::Ended(at)) => _ = write!(lines, "\tended={at}"),
                    Some(Became::Unreached(at)) => _ = write!(lines, "\tunreached={at}"),
                    None => {}
                }
            }
            lines.push('\n');
        }
        last::write_whole(file, &lines);
    }

    /// Writes what each buffer was where the file still holds this
    /// window's list: what a cell says of itself changes the list
    /// in nothing, so it's never written over the list another
    /// window of the realm's changed since.
    fn keep_while_ours(&mut self, now: i64) {
        self.written = now;
        if self.ours() {
            self.keep();
        }
    }

    /// Whether the file still holds this window's list, cell for
    /// cell; not where nothing names a file.
    fn ours(&self) -> bool {
        let theirs = self.kept.as_deref().map(read).unwrap_or_default();
        let theirs = theirs.iter().map(|(address, _)| address.as_str());
        self.kept.is_some() && theirs.eq(self.addresses())
    }

    /// Has each buffer follow its session: `under` gives the address
    /// the node holds a buffer's session under now, where it holds
    /// the buffer's own no more, and the buffer is at that address
    /// from then, under its number. Where that is a buffer already,
    /// the one left behind is taken off, the two being one cell.
    /// Says each address left and the one taken for it. One nothing
    /// is remembered of has no session to follow. The file is
    /// written where it held this window's list until now, the
    /// move being the node's and no change he made to his list.
    pub fn follows(
        &mut self,
        under: impl Fn(&str, &str) -> Option<String>,
    ) -> Vec<(String, String)> {
        let takes = |buffer: &Buffer| {
            let session = &buffer.was.as_ref()?.session;
            let now = under(&buffer.address, session).filter(|_| !session.is_empty())?;
            (now != buffer.address).then(|| (buffer.address.clone(), now))
        };
        let moved: Vec<_> = self.listed.iter().filter_map(takes).collect();
        let ours = !moved.is_empty() && self.ours();
        for (from, to) in &moved {
            if self.number(to).is_some() {
                self.listed.retain(|buffer| buffer.address != *from);
            }
            let wanted = self
                .wanted
                .iter_mut()
                .flat_map(|(wanted, asked)| [wanted, asked]);
            let left = self.listed.iter_mut().map(|buffer| &mut buffer.address);
            for address in left.chain(wanted).filter(|address| *address == from) {
                address.clone_from(to);
            }
        }
        if ours {
            self.keep();
        }
        moved
    }

    /// Lists the cell at `address` as one he opened, under the next
    /// number, and says its number; one listed already keeps its own.
    pub fn opened(&mut self, address: &str) -> u32 {
        if let Some(number) = self.number(address) {
            return number;
        }
        self.given += 1;
        self.listed.push(Buffer {
            number: self.given,
            address: address.to_owned(),
            was: None,
            held: false,
        });
        self.keep();
        self.given
    }

    /// Takes the cell at `address` off the list, and says the number
    /// it had, where it was listed.
    pub fn deleted(&mut self, address: &str) -> Option<u32> {
        let number = self.number(address)?;
        self.listed.retain(|buffer| buffer.address != address);
        // One taken off the list is wanted no more.
        self.wanted.take_if(|(wanted, _)| wanted == address);
        self.keep();
        Some(number)
    }

    /// Remembers the buffer at `address` as wanted, asked for from
    /// the cell at `from` while its own wasn't up yet, in the place
    /// of any wanted before it. One that is no buffer is not wanted.
    pub fn wants(&mut self, address: &str, from: &str) {
        if self.number(address).is_some() {
            self.wanted = Some((address.to_owned(), from.to_owned()));
        }
    }

    /// The buffer wanted, and the cell it was asked for from.
    pub fn wanted(&self) -> Option<(&str, &str)> {
        let (address, from) = self.wanted.as_ref()?;
        Some((address, from))
    }

    /// Wants no buffer, as once the one wanted is up, or won't be.
    pub fn unwants(&mut self) {
        self.wanted = None;
    }

    /// What the cell of the buffer at `address` last said of itself
    /// while the node held it; none where no window has seen it
    /// held since such things were kept.
    pub fn was(&self, address: &str) -> Option<&Was> {
        let mut listed = self.listed.iter();
        let buffer = listed.find(|buffer| buffer.address == address)?;
        buffer.was.as_ref()
    }

    /// Notes what the node says of each buffer's cell as of `now`:
    /// `says` gives what a cell is called, its quest and its session
    /// where the node holds it, and none where it doesn't. A cell
    /// held is seen now and gone no more; one this window saw held
    /// and the node holds no longer went now; one it never saw held
    /// went at no time it can say, so when it was last seen stands
    /// alone. It's kept as any of that changes, and else once what
    /// the file says of when they were seen has grown old.
    pub fn heard(&mut self, says: impl Fn(&str) -> Option<Was>, now: i64) {
        let mut moved = false;
        for buffer in &mut self.listed {
            let Some(said) = says(&buffer.address) else {
                if std::mem::take(&mut buffer.held) {
                    let was = buffer.was.get_or_insert_with(Was::default);
                    was.gone = Some(now);
                    moved = true;
                }
                continue;
            };
            // A cell held is no session to ask after: what became
            // of it is said no more, and its machine stands.
            let machine = buffer
                .was
                .as_mut()
                .map(|was| std::mem::take(&mut was.machine));
            let said = Was {
                name: word(&said.name),
                quest: word(&said.quest),
                session: word(&said.session),
                seen: Some(now),
                gone: None,
                machine: machine.unwrap_or_default(),
                became: None,
            };
            let same = buffer.was.as_ref().is_some_and(|was| {
                let stood = (&was.name, &was.quest, &was.session, was.gone);
                stood == (&said.name, &said.quest, &said.session, None) && was.became.is_none()
            });
            moved |= !same || !buffer.held;
            buffer.held = true;
            buffer.was = Some(said);
        }
        if moved || now - self.written >= STALE {
            self.keep_while_ours(now);
        }
    }

    /// Notes that the node answers again after a silence, as of
    /// `now`: for a while from then a cell it doesn't hold may only
    /// be one it has yet to hear of again.
    pub fn came_back(&mut self, now: i64) {
        self.back = Some(now);
    }

    /// When the node last answered again after a silence, as this
    /// window heard it.
    pub fn back(&self) -> Option<i64> {
        self.back
    }

    /// The sessions of the buffers this window doesn't see the node
    /// hold a cell for, where a session is remembered of them.
    fn unheld(&self) -> Vec<String> {
        let unheld = self.listed.iter().filter(|buffer| !buffer.held);
        let sessions = unheld.filter_map(|buffer| buffer.was.as_ref());
        let sessions = sessions.map(|was| was.session.clone());
        sessions.filter(|session| !session.is_empty()).collect()
    }

    /// Whether the node is to be asked now what became of the
    /// sessions of the buffers it holds no cell for, and if so,
    /// notes that it was: once as which buffers those are changes,
    /// again once that is ten minutes old, and where he has `looked`
    /// at them, once it is a minute old; so too while the node says
    /// one of them is to come, since what it says of that changes
    /// by the minute. Never where every buffer has its cell.
    pub fn asks(&mut self, now: i64, looked: bool) -> bool {
        let unheld = self.unheld();
        if unheld.is_empty() {
            self.asked = None;
            return false;
        }
        let coming = |session| self.returns.get(session).is_some_and(Returns::coming);
        let looked = looked || unheld.iter().any(coming);
        let fresh = self.asked.as_ref().is_some_and(|(at, of)| {
            let old = now - at;
            *of == unheld && old < STALE && !(looked && old >= LOOKED)
        });
        if !fresh {
            self.asked = Some((now, unheld));
        }
        !fresh
    }

    /// Notes what the node says became of the session of each
    /// buffer it holds no cell for, as of `now`: `states` gives, by
    /// a session's id, what became of it and the machine it runs
    /// on, where the node lists it, and none where it doesn't. A
    /// session the node says lives yet is said nothing of. One it
    /// lists no more leaves what it last said: an end is for good,
    /// and a node just started lists little. It's kept as any of
    /// that changes.
    pub fn told(&mut self, states: impl Fn(&str) -> Option<(Option<Became>, String)>, now: i64) {
        let mut moved = false;
        let unheld = self.listed.iter_mut().filter(|buffer| !buffer.held);
        for was in unheld.filter_map(|buffer| buffer.was.as_mut()) {
            let Some((became, machine)) = states(&was.session) else {
                continue;
            };
            let machine = word(&machine);
            if was.became != became || (!machine.is_empty() && was.machine != machine) {
                was.became = became;
                if !machine.is_empty() {
                    was.machine = machine;
                }
                moved = true;
            }
        }
        if moved {
            self.keep_while_ours(now);
        }
    }

    /// Takes what the node says now of bringing sessions back, by a
    /// session's id, in the place of what it last said: one it says
    /// nothing of now is brought back no more, as far as it knows.
    pub fn returning(&mut self, said: HashMap<String, Returns>) {
        self.returns = said;
    }

    /// What the node last said of bringing back the session of the
    /// buffer at `address`; none where it said nothing of it.
    pub fn returns(&self, address: &str) -> Option<&Returns> {
        self.returns.get(&self.was(address)?.session)
    }

    /// Takes what the node says now each session is for, by a
    /// session's id, in the place of what it last said.
    pub fn working(&mut self, said: HashMap<String, String>) {
        self.about = said;
    }

    /// What the node last said the session of the buffer at
    /// `address` is for; none where it said nothing of it.
    pub fn worked_on(&self, address: &str) -> Option<&str> {
        let said = self.about.get(&self.was(address)?.session)?;
        Some(said.as_str())
    }

    /// The number the cell at `address` is listed under.
    pub fn number(&self, address: &str) -> Option<u32> {
        let listed = self.listed.iter();
        let mut numbered = listed.filter(|buffer| buffer.address == address);
        numbered.next().map(|buffer| buffer.number)
    }

    /// The address of the cell listed under `number`.
    pub fn numbered(&self, number: u32) -> Option<&str> {
        let mut listed = self.listed.iter();
        let buffer = listed.find(|buffer| buffer.number == number)?;
        Some(&buffer.address)
    }

    /// Each buffer's address, in the order of their numbers.
    pub fn addresses(&self) -> impl DoubleEndedIterator<Item = &str> {
        self.listed.iter().map(|buffer| buffer.address.as_str())
    }

    /// The buffers gone to from the cell at `shown` by `:bn`, or by
    /// `:bp` where `back`, the nearest first and round either end, the
    /// one shown left out. From a cell that is no buffer, on is the
    /// first of them and back the last.
    pub fn round(&self, shown: &str, back: bool) -> Vec<&str> {
        let many = self.listed.len();
        let at = self
            .listed
            .iter()
            .position(|buffer| buffer.address == shown);
        (1..=many)
            .map(|step| match (at, back) {
                (Some(at), false) => (at + step) % many,
                (Some(at), true) => (at + many - step) % many,
                (None, false) => step - 1,
                (None, true) => many - step,
            })
            .map(|nth| self.listed[nth].address.as_str())
            .filter(|address| *address != shown)
            .collect()
    }

    /// The buffers gone to from the cell at `shown` by a count before
    /// `:bn` or `:bp`: the one that many on first, then those past
    /// it, round either end as his editor counts them, the one shown
    /// a place of the round where it is a buffer. None where that
    /// many come round to the one shown, which stays.
    pub fn stepped(&self, shown: &str, back: bool, times: u32) -> Option<Vec<&str>> {
        let mut round = self.round(shown, back);
        let places = round.len() + usize::from(self.number(shown).is_some());
        let on = usize::try_from(times.max(1) - 1).unwrap_or(usize::MAX) % places.max(1);
        if on < round.len() {
            round.rotate_left(on);
            return Some(round);
        }
        round.is_empty().then_some(round)
    }

    /// What `:ls` says before a buffer's name, as his editor does: its
    /// number, then `%a` on the one the window shows, `#` on the one
    /// shown before it, and `h` on each that isn't shown, a cell that
    /// runs on out of sight being a buffer hidden and still loaded.
    /// One that isn't `loaded`, its cell held by no node, has neither
    /// mark, as a buffer his editor lists and hasn't read in.
    pub fn says(&self, address: &str, shown: (&str, Option<&str>), loaded: bool) -> Option<String> {
        let number = self.number(address)?;
        let (shown, before) = shown;
        let marks = if address == shown {
            "%a"
        } else if !loaded {
            "  "
        } else if Some(address) == before {
            "#h"
        } else {
            " h"
        };
        Some(format!("{number} {marks}"))
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;
    use crate::last::{Last, State};

    #[test]
    fn the_buffers_are_kept_in_the_realm_s_file_for_its_next_window_to_open_with() {
        let state = State::of("buffers-kept");
        let file = |realm: &str| state.last(realm).beside("buffers");
        let mut buffers = Buffers::kept(file("home"));
        assert_eq!(buffers.addresses().count(), 0, "nothing was kept yet");
        for address in ["GATE01", "MIRROR", "ROOMS1"] {
            buffers.opened(address);
        }
        // Taken off and opened again, the gate is the last of them.
        buffers.deleted("GATE01");
        assert_eq!(buffers.opened("GATE01"), 4, "a number given again");
        // The next window's are every one kept, whatever the node
        // holds of them, in the order kept and numbered from one.
        let next = Buffers::kept(file("home"));
        let listed: Vec<&str> = next.addresses().collect();
        assert_eq!(listed, ["MIRROR", "ROOMS1", "GATE01"], "as it was kept");
        assert_eq!(next.number("MIRROR"), Some(1), "numbered from one");
        assert_eq!(next.number("GATE01"), Some(3), "in the order kept");
        let other = Buffers::kept(file("work"));
        assert_eq!(other.addresses().count(), 0, "another realm's buffers");
        let left: Vec<_> = fs::read_dir(state.0.join("portal/buffers"))
            .expect("the folder kept in")
            .map(|entry| entry.expect("an entry").file_name())
            .collect();
        assert_eq!(left, ["home"], "nothing written beside the file is left");
    }

    #[test]
    fn a_file_of_buffers_names_a_cell_by_each_line_that_could_be_an_address_and_no_other() {
        let state = State::of("buffers-odd");
        let file = state.last("home").beside("buffers").expect("a file");
        fs::create_dir_all(file.parent().expect("its folder")).expect("it's made");
        let long = "X".repeat(ADDRESS + 1);
        let lines = format!("\n  GATE01  \nno address\n{long}\nMIRROR\nGATE01\nbell\u{7}\n");
        fs::write(&file, lines).expect("it's written");
        let buffers = Buffers::kept(Some(file.clone()));
        let listed: Vec<&str> = buffers.addresses().collect();
        assert_eq!(listed, ["GATE01", "MIRROR"], "each address once");
        // A link where the file goes is not read through: a file of
        // his that holds bare words names no buffers.
        let his = state.0.join("his-own");
        fs::rename(&file, &his).expect("the file, as one of his");
        std::os::unix::fs::symlink(&his, &file).expect("a link");
        let through = Buffers::kept(Some(file.clone()));
        assert_eq!(through.addresses().count(), 0, "a link was read through");
        fs::remove_file(&file).expect("the link");
        // No more is read than the cells he is on could fill.
        let many = usize::try_from(LONGEST).expect("it fits") / 8;
        // Each line is seven figures and its end.
        let lines = (0..many + 9).map(|nth| format!("{}\n", 1_000_000 + nth));
        let lines: String = lines.collect();
        fs::write(&file, lines).expect("it's written");
        let buffers = Buffers::kept(Some(file));
        assert_eq!(buffers.addresses().count(), many, "read to its end");
    }

    #[test]
    fn buffers_with_no_file_named_are_kept_nowhere_and_open_with_none() {
        let state = State::of("buffers-unnamed");
        let unnamed = Last::of(None, Some("home")).beside("buffers");
        assert_eq!(unnamed, None, "a file is named with no state folder");
        let mut buffers = Buffers::kept(unnamed);
        buffers.opened("GATE01");
        buffers.deleted("GATE01");
        assert!(!state.0.exists(), "something was written");
        // A folder where the realm's file would be is read as no
        // buffers, and can't be written over.
        let file = state.last("home").beside("buffers").expect("a file");
        fs::create_dir_all(file.join("held")).expect("a folder in its place");
        let mut buffers = Buffers::kept(Some(file.clone()));
        assert_eq!(buffers.addresses().count(), 0, "a folder read");
        assert_eq!(buffers.opened("GATE01"), 1, "it is a buffer all the same");
        assert!(file.is_dir(), "the folder was written over");
    }

    #[test]
    fn the_cell_before_is_kept_for_the_realm_s_next_window_to_go_back_to() {
        let state = State::of("buffers-before");
        let file = state.last("home").beside("alternate");
        let file = file.as_deref();
        assert_eq!(before(file, "GATE01"), None, "nothing was kept yet");
        shows(file, "GATE01", None);
        assert_eq!(before(file, "GATE01"), None, "the cell shown alone");
        let mirror = Some("MIRROR".to_owned());
        let gate = Some("GATE01".to_owned());
        // A window on another cell goes back to the one last shown.
        assert_eq!(before(file, "MIRROR"), gate, "the one last shown");
        shows(file, "MIRROR", Some("GATE01"));
        assert_eq!(before(file, "ROOMS1"), mirror, "the one last shown");
        // One on the cell last shown, to the one before that.
        assert_eq!(before(file, "MIRROR"), gate, "the one before it");
        shows(file, "MIRROR", Some("MIRROR"));
        assert_eq!(before(file, "MIRROR"), None, "the cell shown is its own");
        // Nothing is kept, or read, where no file is named.
        shows(None, "ROOMS1", Some("GATE01"));
        assert_eq!(before(None, "ROOMS1"), None, "read from no file");
        assert_eq!(before(file, "ROOMS1"), mirror, "written to another");
        let other = state.last("work").beside("alternate");
        assert_eq!(before(other.as_deref(), "ROOMS1"), None, "another realm's");
    }

    /// What a cell says of itself while the node holds it.
    fn says(name: &str, quest: &str, session: &str) -> Was {
        Was {
            name: name.to_owned(),
            quest: quest.to_owned(),
            session: session.to_owned(),
            ..Was::default()
        }
    }

    #[test]
    fn a_buffer_keeps_what_its_cell_was_for_the_realm_s_next_window_to_say_of_it() {
        let state = State::of("buffers-was");
        let file = || state.last("home").beside("buffers");
        let kept = file().expect("a file");
        let read = || fs::read_to_string(&kept).unwrap_or_default();
        let mut buffers = Buffers::kept(file());
        buffers.opened("GATE01");
        buffers.opened("MIRROR");
        assert_eq!(buffers.was("GATE01"), None, "nothing is said of it yet");
        // The node holds both: what each says of itself is kept.
        let gate = says("Gate on a Room", "QEST-GATE", "s1");
        let mirror = says("The Mirror\tBuilds\n", "", "s2");
        let both = |address: &str| match address {
            "GATE01" => Some(gate.clone()),
            _ => Some(mirror.clone()),
        };
        buffers.heard(both, 1_000);
        let was = buffers.was("GATE01").expect("what the gate was");
        assert_eq!(was.name, "Gate on a Room", "what it was called");
        assert_eq!((was.seen, was.gone), (Some(1_000), None), "it is held");
        assert_eq!(
            read(),
            "GATE01\tname=Gate on a Room\tquest=QEST-GATE\tsession=s1\tseen=1000\n\
             MIRROR\tname=The Mirror Builds\tquest=\tsession=s2\tseen=1000\n",
            "a line a buffer, its address first and what it was after"
        );
        // The node lets the gate go while the window watches: when
        // is kept, and what it was called stands.
        let mirror_alone = |address: &str| (address == "MIRROR").then(|| mirror.clone());
        buffers.heard(mirror_alone, 1_090);
        let next = Buffers::kept(file());
        let was = next.was("GATE01").expect("what the gate was");
        assert_eq!(was.name, "Gate on a Room", "its name outlives its cell");
        assert_eq!(was.quest, "QEST-GATE", "and its quest");
        assert_eq!(was.session, "s1", "and its session");
        assert_eq!(
            (was.seen, was.gone),
            (Some(1_000), Some(1_090)),
            "when it went"
        );
        // One a window finds not held, having watched nothing, went
        // at no time it can say: when it was last seen stands alone.
        let mut next = next;
        next.heard(|_| None, 5_000);
        let was = next.was("MIRROR").expect("what the mirror was");
        assert_eq!(
            (was.seen, was.gone),
            (Some(1_090), None),
            "nothing was watched"
        );
        // Held again, it is gone no more, under the name it has now.
        let renamed = says("Gate on Two Rooms", "QEST-GATE", "s1");
        next.heard(
            |address| (address == "GATE01").then(|| renamed.clone()),
            6_000,
        );
        let was = next.was("GATE01").expect("what the gate is");
        assert_eq!(was.name, "Gate on Two Rooms", "as it is called now");
        assert_eq!((was.seen, was.gone), (Some(6_000), None), "held again");
        assert!(
            read().starts_with("GATE01\tname=Gate on Two Rooms\t"),
            "kept"
        );
    }

    #[test]
    fn a_file_of_addresses_alone_still_reads_and_a_word_not_known_is_passed_over() {
        let state = State::of("buffers-old");
        let file = state.last("home").beside("buffers").expect("a file");
        fs::create_dir_all(file.parent().expect("its folder")).expect("it's made");
        // As every line was until what a buffer was came to be kept.
        fs::write(&file, "GATE01\nMIRROR\n").expect("it's written");
        let buffers = Buffers::kept(Some(file.clone()));
        let listed: Vec<&str> = buffers.addresses().collect();
        assert_eq!(listed, ["GATE01", "MIRROR"], "each a buffer still");
        assert_eq!(buffers.was("GATE01"), None, "with nothing remembered");
        // A word a later portal keeps is passed over, one with no
        // key too, and a time that is none is as none kept.
        let lines = "GATE01\tname=Gate on a Room\thow=closed\tloose\tseen=soon\tgone=7\n";
        fs::write(&file, lines).expect("it's written");
        let buffers = Buffers::kept(Some(file));
        let was = buffers.was("GATE01").expect("what the gate was");
        assert_eq!(was.name, "Gate on a Room", "the words known are read");
        assert_eq!((was.seen, was.gone), (None, Some(7)), "each time by itself");
    }

    #[test]
    fn what_a_buffer_was_is_kept_only_while_the_file_holds_this_window_s_own_list() {
        let state = State::of("buffers-two");
        let file = || state.last("home").beside("buffers");
        let kept = file().expect("a file");
        let read = || fs::read_to_string(&kept).unwrap_or_default();
        let mut first = Buffers::kept(file());
        first.opened("GATE01");
        // Another window of the realm changes its list last: the
        // file is its list from then.
        let mut second = Buffers::kept(file());
        second.opened("MIRROR");
        let theirs = read();
        assert_eq!(theirs, "GATE01\nMIRROR\n", "the second window's list");
        // What the first window's buffer says of itself is no change
        // to its list, so the second's list stands for the next.
        let gate = says("Gate on a Room", "", "s1");
        first.heard(|_| Some(gate.clone()), 1_000);
        assert_eq!(read(), theirs, "the list last changed was written over");
        assert_eq!(
            first.was("GATE01").map(|was| was.name.as_str()),
            Some("Gate on a Room")
        );
        // Its own next change writes its list, and what each was.
        first.opened("ROOMS1");
        assert_eq!(
            read(),
            "GATE01\tname=Gate on a Room\tquest=\tsession=s1\tseen=1000\nROOMS1\n"
        );
        // A cell that says the same again is written again only once
        // what's kept of when it was seen is ten minutes old.
        first.heard(
            |address| (address == "GATE01").then(|| gate.clone()),
            1_000 + STALE - 1,
        );
        assert!(
            read().contains("seen=1000\n"),
            "written at each thing heard"
        );
        first.heard(
            |address| (address == "GATE01").then(|| gate.clone()),
            1_000 + STALE,
        );
        assert!(
            read().contains(&format!("seen={}\n", 1_000 + STALE)),
            "never written"
        );
    }

    #[test]
    fn what_the_node_says_became_of_a_session_is_kept_until_its_cell_is_held_again() {
        let state = State::of("buffers-became");
        let file = || state.last("home").beside("buffers");
        let kept = file().expect("a file");
        let read = || fs::read_to_string(&kept).unwrap_or_default();
        let mut buffers = Buffers::kept(file());
        for address in ["GATE01", "MIRROR", "ROOMS1"] {
            buffers.opened(address);
        }
        let cell = |address: &str| match address {
            "GATE01" => Some(says("Gate on a Room", "", "s1")),
            "MIRROR" => Some(says("The Mirror Builds", "", "s2")),
            _ => Some(says("Rooms Are Shared", "", "s3")),
        };
        buffers.heard(cell, 1_000);
        assert!(!buffers.asks(1_000, true), "every buffer has its cell");
        // The node lets all three go: it's asked what became of
        // them once, and again only as that grows old.
        buffers.heard(|_| None, 1_090);
        assert!(buffers.asks(1_090, false), "asked as the cells go");
        assert!(!buffers.asks(1_091, false), "asked twice of the same");
        assert!(
            !buffers.asks(1_090 + LOOKED - 1, true),
            "asked at each look"
        );
        assert!(buffers.asks(1_090 + LOOKED, true), "a look asks nothing");
        let asked = 1_090 + LOOKED;
        assert!(!buffers.asks(asked + STALE - 1, false), "asked too soon");
        assert!(buffers.asks(asked + STALE, false), "never asked again");
        // One ended, one's machine isn't reached, one lives yet.
        let states = |session: &str| match session {
            "s1" => Some((Some(Became::Ended(900)), "kestrel".to_owned())),
            "s2" => Some((Some(Became::Unreached(1_050)), "room\t7".to_owned())),
            "s3" => Some((None, "kestrel".to_owned())),
            _ => None,
        };
        buffers.told(states, 1_095);
        let became = |buffers: &Buffers, address: &str| {
            let was = buffers.was(address).expect("what it was");
            (was.became, was.machine.clone())
        };
        let ended = (Some(Became::Ended(900)), "kestrel".to_owned());
        let unreached = (Some(Became::Unreached(1_050)), "room 7".to_owned());
        assert_eq!(became(&buffers, "GATE01"), ended, "it ended");
        assert_eq!(became(&buffers, "MIRROR"), unreached, "not reached");
        assert_eq!(became(&buffers, "ROOMS1").0, None, "it lives yet");
        assert_eq!(
            read(),
            "GATE01\tname=Gate on a Room\tquest=\tsession=s1\tseen=1000\tgone=1090\
             \tmachine=kestrel\tended=900\n\
             MIRROR\tname=The Mirror Builds\tquest=\tsession=s2\tseen=1000\tgone=1090\
             \tmachine=room 7\tunreached=1050\n\
             ROOMS1\tname=Rooms Are Shared\tquest=\tsession=s3\tseen=1000\tgone=1090\
             \tmachine=kestrel\n",
            "kept with what each was"
        );
        // The realm's next window says the same before it asks, and
        // a node that lists a session no more unsays nothing.
        let mut next = Buffers::kept(file());
        assert_eq!(became(&next, "GATE01"), ended, "read back");
        assert_eq!(became(&next, "MIRROR"), unreached, "read back");
        next.heard(|_| None, 2_000);
        next.told(|_| None, 2_000);
        assert_eq!(became(&next, "GATE01"), ended, "an end is for good");
        // A machine reached again whose session lives is said
        // nothing of, and a cell held again has become nothing.
        let lives = |session: &str| (session == "s2").then(|| (None, String::new()));
        next.told(lives, 2_010);
        assert_eq!(became(&next, "MIRROR"), (None, "room 7".to_owned()));
        next.heard(
            |address| cell(address).filter(|_| address == "GATE01"),
            2_020,
        );
        assert_eq!(became(&next, "GATE01"), (None, "kestrel".to_owned()));
        assert!(!read().contains("ended="), "an end is kept of a cell held");
    }

    #[test]
    fn what_the_node_says_of_a_return_is_asked_by_the_minute_while_one_is_to_come() {
        let mut buffers = of(&["GATE01", "MIRROR"]);
        let cell = |address: &str| match address {
            "GATE01" => Some(says("Gate on a Room", "", "s1")),
            _ => Some(says("The Mirror Builds", "", "s2")),
        };
        buffers.heard(cell, 1_000);
        buffers.heard(|_| None, 1_090);
        assert!(buffers.asks(1_090, false), "asked as the cells go");
        assert_eq!(buffers.returns("GATE01"), None, "nothing said yet");
        // The node says one is to come: that is its session's, and
        // is asked again each minute with no look of his.
        let coming = Returns::Waits("it waits".to_owned());
        let said = |returns: &Returns| HashMap::from([("s1".to_owned(), returns.clone())]);
        buffers.returning(said(&coming));
        assert_eq!(buffers.returns("GATE01"), Some(&coming));
        assert_eq!(buffers.returns("MIRROR"), None, "another's session");
        assert_eq!(buffers.returns("NEARBY"), None, "no buffer");
        assert!(!buffers.asks(1_090 + LOOKED - 1, false), "asked too soon");
        assert!(buffers.asks(1_090 + LOOKED, false), "not by the minute");
        // One that won't come is asked of as any is, and what the
        // node says nothing of now it brings back no more.
        let asked = 1_090 + LOOKED;
        buffers.returning(said(&Returns::Refused(String::new())));
        assert!(!buffers.asks(asked + LOOKED, false), "by the minute");
        buffers.returning(HashMap::new());
        assert_eq!(buffers.returns("GATE01"), None, "said still");
        // One that waits and one begun may yet come up; no other.
        let why = String::new;
        assert!(Returns::Waits(why()).coming(), "one that waits");
        assert!(Returns::Begun(why()).coming(), "one begun");
        assert!(!Returns::Refused(why()).coming(), "one refused");
        assert!(!Returns::LetGo(why()).coming(), "one let go");
    }

    #[test]
    fn a_buffer_is_wanted_one_at_a_time_and_no_more_once_off_the_list() {
        let mut buffers = of(&["GATE01", "MIRROR", "ROOMS1"]);
        assert_eq!(buffers.wanted(), None, "none was asked for");
        buffers.wants("MIRROR", "GATE01");
        assert_eq!(buffers.wanted(), Some(("MIRROR", "GATE01")));
        buffers.wants("ROOMS1", "GATE01");
        assert_eq!(buffers.wanted(), Some(("ROOMS1", "GATE01")), "the last");
        buffers.wants("DRAWER", "GATE01");
        assert_eq!(buffers.wanted(), Some(("ROOMS1", "GATE01")), "no buffer");
        buffers.deleted("MIRROR");
        assert_eq!(buffers.wanted(), Some(("ROOMS1", "GATE01")), "another's");
        buffers.deleted("ROOMS1");
        assert_eq!(buffers.wanted(), None, "off the list");
        buffers.wants("GATE01", "GATE01");
        buffers.unwants();
        assert_eq!(buffers.wanted(), None, "called off");
    }

    #[test]
    fn a_buffer_follows_its_session_to_another_address_under_its_own_number() {
        let state = State::of("buffers-follows");
        let file = || state.last("home").beside("buffers");
        let kept = file().expect("a file");
        let read = || fs::read_to_string(&kept).unwrap_or_default();
        let mut buffers = Buffers::kept(file());
        for address in ["GATE01", "MIRROR", "ROOMS1", "DRAWER"] {
            buffers.opened(address);
        }
        let each = |address: &str| {
            let session = format!("s-{address}");
            (address != "DRAWER").then(|| says(address, "", &session))
        };
        buffers.heard(each, 1_000);
        buffers.wants("MIRROR", "GATE01");
        // The address the node holds a session under, where it is
        // another than the buffer's own.
        let moved = |from: &'static str, to: &'static str| {
            move |address: &str, session: &str| {
                let it = address == from && session == format!("s-{from}");
                it.then(|| to.to_owned())
            }
        };
        let pair = |from: &str, to: &str| (from.to_owned(), to.to_owned());
        assert_eq!(buffers.follows(|_, _| None), [], "each is where it was");
        // The node holds the mirror's session under another address:
        // the buffer is there from now, under its number, and so is
        // the want of it, here and in the realm's next window.
        let glass = buffers.follows(moved("MIRROR", "GLASS2"));
        assert_eq!(glass, [pair("MIRROR", "GLASS2")]);
        assert_eq!(buffers.number("GLASS2"), Some(2), "its own number");
        assert_eq!(buffers.number("MIRROR"), None, "the old names none");
        assert_eq!(buffers.wanted(), Some(("GLASS2", "GATE01")));
        assert!(read().contains("\nGLASS2\tname=MIRROR\t"), "{:?}", read());
        assert_eq!(Buffers::kept(file()).number("GLASS2"), Some(2));
        // One nothing is remembered of has no session to follow.
        let any = |_: &str, _: &str| Some("OTHER1".to_owned());
        let mut bare = of(&["DRAWER"]);
        assert_eq!(bare.follows(any), [], "it follows nothing");
        // Where the new address is a buffer already, the two are one
        // cell: the one left behind is taken off.
        buffers.opened("ROOMS2");
        let rooms = buffers.follows(moved("ROOMS1", "ROOMS2"));
        assert_eq!(rooms, [pair("ROOMS1", "ROOMS2")]);
        assert_eq!(buffers.number("ROOMS1"), None, "taken off");
        assert_eq!(buffers.number("ROOMS2"), Some(5), "the one he opened");
        // A list another window of the realm's changed since is not
        // written over for a move he didn't make.
        let theirs = "GATE01\n";
        fs::write(&kept, theirs).expect("it's written");
        let gate = buffers.follows(moved("GATE01", "GATE02"));
        assert_eq!(gate, [pair("GATE01", "GATE02")]);
        assert_eq!(buffers.number("GATE02"), Some(1), "followed here");
        assert_eq!(read(), theirs, "their list was written over");
    }

    #[test]
    fn a_node_just_back_from_silence_is_told_from_one_that_never_left() {
        let mut buffers = of(&["GATE01"]);
        assert_eq!(buffers.back(), None, "it never left");
        buffers.came_back(2_000);
        assert_eq!(buffers.back(), Some(2_000), "when it came back");
    }

    fn of(addresses: &[&str]) -> Buffers {
        let mut buffers = Buffers::default();
        for address in addresses {
            buffers.opened(address);
        }
        buffers
    }

    #[test]
    fn a_cell_opened_is_a_buffer_under_a_number_no_other_is_given_after() {
        let mut buffers = of(&["GATE01", "MIRROR"]);
        assert_eq!(buffers.opened("ROOMS1"), 3, "the next number");
        assert_eq!(buffers.opened("GATE01"), 1, "one listed keeps its own");
        assert_eq!(buffers.number("MIRROR"), Some(2), "by address");
        assert_eq!(buffers.numbered(2), Some("MIRROR"), "by number");
        assert_eq!(buffers.numbered(4), None, "a number not given");
        assert_eq!(buffers.deleted("MIRROR"), Some(2), "taken off");
        assert_eq!(buffers.deleted("MIRROR"), None, "one not listed");
        assert_eq!(buffers.numbered(2), None, "its number names none");
        let listed: Vec<&str> = buffers.addresses().collect();
        assert_eq!(listed, ["GATE01", "ROOMS1"], "the rest as they were");
        // Opened again it's a new buffer: 2 is never another cell's,
        // nor its own again.
        assert_eq!(buffers.opened("MIRROR"), 4, "a number is given once");
        let listed: Vec<&str> = buffers.addresses().collect();
        assert_eq!(listed, ["GATE01", "ROOMS1", "MIRROR"], "by number");
    }

    #[test]
    fn the_buffers_are_gone_round_by_number_from_the_one_shown() {
        let buffers = of(&["GATE01", "MIRROR", "ROOMS1", "NEARBY"]);
        assert_eq!(
            buffers.round("MIRROR", false),
            ["ROOMS1", "NEARBY", "GATE01"],
            "on, round the last to the first"
        );
        assert_eq!(
            buffers.round("MIRROR", true),
            ["GATE01", "NEARBY", "ROOMS1"],
            "back, round the first to the last"
        );
        // From a cell that is no buffer, on is the first and back
        // the last, and every buffer is gone to.
        assert_eq!(
            buffers.round("DRAWER", false),
            ["GATE01", "MIRROR", "ROOMS1", "NEARBY"],
            "on from no buffer"
        );
        assert_eq!(
            buffers.round("DRAWER", true),
            ["NEARBY", "ROOMS1", "MIRROR", "GATE01"],
            "back from no buffer"
        );
        assert_eq!(of(&["GATE01"]).round("GATE01", false), [""; 0], "alone");
        assert_eq!(Buffers::default().round("GATE01", true), [""; 0], "none");
    }

    #[test]
    fn a_count_of_steps_goes_that_many_buffers_round_and_may_come_back_to_the_one_shown() {
        let buffers = of(&["GATE01", "MIRROR", "ROOMS1", "NEARBY"]);
        let first = |back, times| {
            let stepped = buffers.stepped("MIRROR", back, times);
            stepped.map(|round| round.first().copied())
        };
        // From the second of four, as Neovim 0.12.6 went from the
        // second of five: one and none are one step, the round's own
        // count comes back to the one shown, and more goes on round.
        let on = [
            (0, Some(Some("ROOMS1"))),
            (1, Some(Some("ROOMS1"))),
            (2, Some(Some("NEARBY"))),
            (3, Some(Some("GATE01"))),
            (4, None),
            (5, Some(Some("ROOMS1"))),
            (9, Some(Some("ROOMS1"))),
        ];
        for (times, goes) in on {
            assert_eq!(first(false, times), goes, "{times} on");
        }
        let back = [
            (1, Some(Some("GATE01"))),
            (2, Some(Some("NEARBY"))),
            (4, None),
            (7, Some(Some("ROOMS1"))),
        ];
        for (times, goes) in back {
            assert_eq!(first(true, times), goes, "{times} back");
        }
        // Those past the one gone to follow it, for where it can't
        // be opened.
        assert_eq!(
            buffers.stepped("MIRROR", false, 2),
            Some(vec!["NEARBY", "GATE01", "ROOMS1"]),
            "two on, and what follows"
        );
        // From a cell that is no buffer every step lands on one.
        let stepped = buffers.stepped("DRAWER", false, 5);
        let lands = stepped.map(|round| round.first().copied());
        assert_eq!(lands, Some(Some("GATE01")), "five on from no buffer");
        // Alone, or with none, there is nowhere to go and it says so.
        let alone = of(&["GATE01"]);
        assert_eq!(alone.stepped("GATE01", false, 1), Some(vec![]), "alone");
        assert_eq!(alone.stepped("GATE01", false, 3), Some(vec![]), "alone, 3");
        let none = Buffers::default();
        assert_eq!(none.stepped("GATE01", true, 2), Some(vec![]), "none");
    }

    #[test]
    fn a_buffer_is_said_by_its_number_and_how_it_stands_to_the_window() {
        let mut buffers = of(&["GATE01", "MIRROR", "ROOMS1"]);
        let shown = ("MIRROR", Some("GATE01"));
        let says = |buffers: &Buffers, address: &str| {
            let said = buffers.says(address, shown, true);
            said.unwrap_or_default()
        };
        assert_eq!(says(&buffers, "MIRROR"), "2 %a", "the one shown");
        assert_eq!(says(&buffers, "GATE01"), "1 #h", "the one before it");
        assert_eq!(says(&buffers, "ROOMS1"), "3  h", "any other");
        assert_eq!(says(&buffers, "DRAWER"), "", "no buffer says nothing");
        // One whose cell no node holds has no mark of a buffer
        // loaded, the one before it or not; the one shown is shown.
        let unloaded = |address: &str| buffers.says(address, shown, false);
        assert_eq!(unloaded("ROOMS1").as_deref(), Some("3   "), "not loaded");
        assert_eq!(unloaded("GATE01").as_deref(), Some("1   "), "nor before");
        assert_eq!(unloaded("MIRROR").as_deref(), Some("2 %a"), "the one shown");
        // The one shown is said so though it was shown before too.
        let shown = buffers.says("MIRROR", ("MIRROR", Some("MIRROR")), true);
        assert_eq!(shown.as_deref(), Some("2 %a"), "shown before all");
        for _ in 0..97 {
            buffers.deleted("ROOMS1");
            buffers.opened("ROOMS1");
        }
        assert_eq!(says(&buffers, "ROOMS1"), "100  h", "three figures");
    }
}
