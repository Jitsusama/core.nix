//! What the portal says of itself to the journal of the login it runs
//! in: that a window opened and on which cell, the cell it came to
//! show, each note its line showed him, word for word, each list
//! that came to float, and how it ended. A note is read once and gone, so what he saw when something
//! failed could be read by nobody after him, and the journal held no
//! line of the portal's at all (Joel, 2026-12-10: "we need to mmmmake
//! sure we have proper logs, telemetry &etc. for the portal, it needs
//! to be a first class citizen").
//!
//! Each entry is one datagram in the journal's own form, a field a
//! line, under the name `portal`, so `journalctl -t portal` reads
//! them. It is sent without waiting: a journal that is gone, full or
//! stuck is left unsaid, since what the entry tells of was on his
//! screen and no key of his is held for it. Every word that came from
//! a cell, its name and what its join said last, is cut to a length
//! and has each character that draws nothing or ends a line written
//! out, so none ends its field and starts another.

use std::ffi::OsString;
use std::fmt::Write as _;
use std::os::unix::net::UnixDatagram;
use std::path::PathBuf;

use crate::cells::Cell;

mod carried;
mod hung_up;
mod outside;
mod pained;
mod recorded;
pub mod sprouted;
mod unsaid;
mod untaken;
mod untold;
mod vouched;
pub mod waited;

pub use recorded::Recorded;

/// Where systemd's journal takes entries in its own form.
const SOCKET: &str = "/run/systemd/journal/socket";

/// The variable that names another socket to send them to, for a login
/// whose journal listens elsewhere and for the tests, which read what
/// the portal sent.
pub const ELSEWHERE: &str = "PORTAL_JOURNAL";

/// The most characters kept of any one word of an entry.
const MOST: usize = 512;

/// What parts a note's parts in an entry, as on the line.
const PARTED: &str = " \u{b7} ";

/// How much an entry matters, in the journal's own numbers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Weight {
    /// Something broke: `journalctl -p err` gives these.
    Failed = 3,
    /// Something ended that he didn't end.
    Odd = 4,
    /// What the portal did or said, as it does every day.
    Said = 6,
}

/// The way to the journal, with what was last said to it so nothing is
/// said twice. One that leads nowhere says nothing, as a window in a
/// test does.
#[derive(Debug, Default)]
pub struct Journal {
    /// The socket entries leave by and the one they go to.
    to: Option<(UnixDatagram, PathBuf)>,
    /// The address of the cell last said to be shown.
    shown: String,
    /// The note last seen on the line, said or not.
    noted: Option<Vec<String>>,
    /// The key the line's note came at, where a key of the window's
    /// own drew it, until that note is said.
    at: Option<String>,
    /// The list last seen floating, by its title.
    listed: Option<&'static str>,
    /// Since when the node hasn't answered, in seconds since 1970,
    /// for as long as it doesn't.
    quiet: Option<i64>,
}

impl Journal {
    /// The journal of this login: the socket `elsewhere` names, or
    /// systemd's where it names none.
    #[must_use]
    pub fn login(elsewhere: Option<OsString>) -> Self {
        let socket = UnixDatagram::unbound().and_then(|socket| {
            socket.set_nonblocking(true)?;
            Ok(socket)
        });
        let path = elsewhere.map_or_else(|| PathBuf::from(SOCKET), PathBuf::from);
        Self {
            to: socket.ok().map(|socket| (socket, path)),
            ..Self::default()
        }
    }

    /// Says a window opened on `cell`.
    pub fn opened(&mut self, cell: &Cell) {
        self.shown.clone_from(&cell.address);
        let message = format!("opened on {}", named(cell));
        self.send(Weight::Said, &message, &of(cell));
    }

    /// Says the size the window opened at over `cell`, in squares, and
    /// what came of asking its terminal for the band under its last
    /// row, as `band` puts it. Whether the row under the line sits in that
    /// band on his own desktop was read by nobody but him, and a
    /// window a row shorter than it could be said nothing of why.
    pub fn sized(&self, cell: &Cell, (columns, rows): (u16, u16), band: &str) {
        let band = kept(band);
        let message = format!("its window is {columns} by {rows}: {band}");
        let said = [
            ("PORTAL_COLUMNS", columns.to_string()),
            ("PORTAL_ROWS", rows.to_string()),
            ("PORTAL_BAND", band),
        ];
        let fields = [of(cell).as_slice(), &said].concat();
        self.send(Weight::Said, &message, &fields);
    }

    /// Keeps the `key` the line's note came at as it changed, for
    /// the next frame's entry where that says the note: a key of
    /// the window's own by its name, or none where what changed
    /// the note was no such key. His editor's words for a slip
    /// name no key, so the note alone told nobody what he had
    /// pressed.
    pub fn keyed(&mut self, key: Option<String>) {
        self.at = key;
    }

    /// Says what a frame drawn over `cell` told him that the last one
    /// didn't: the cell where the window came to show another, and the
    /// line's `note` where it's a new one, with the key it came at
    /// where one is kept.
    pub fn drawn(&mut self, cell: &Cell, note: Option<&[String]>) {
        // A key is this frame's alone: one that took a note away,
        // or brought back the one already said, is no later note's.
        let key = self.at.take().map(|key| kept(&key));
        if cell.address != self.shown {
            self.shown.clone_from(&cell.address);
            let message = format!("shows {}", named(cell));
            self.send(Weight::Said, &message, &of(cell));
        }
        if note == self.noted.as_deref() {
            return;
        }
        self.noted = note.map(<[String]>::to_vec);
        let said = note.unwrap_or_default().join(PARTED);
        if said.is_empty() {
            return;
        }
        let said = kept(&said);
        let at = key
            .as_ref()
            .map_or_else(String::new, |key| format!(" at the key {key}"));
        let message = format!("over {}{at} the line said: {said}", named(cell));
        let pressed = key.map(|key| ("PORTAL_KEY", key));
        let told: Vec<_> = [("PORTAL_SAID", said)].into_iter().chain(pressed).collect();
        let fields = [of(cell).as_slice(), &told].concat();
        self.send(Weight::Said, &message, &fields);
    }

    /// Says a list that came to float over `cell` in the frame drawn
    /// where the last one floated none or another: `list` is its
    /// title and how many rows it had then, and none where no list
    /// floats. Which list he opened was written nowhere, so what the
    /// window read from disk as one opened could be tied to no list
    /// and no second.
    pub fn listed(&mut self, cell: &Cell, list: Option<(&'static str, usize)>) {
        let title = list.map(|(title, _)| title);
        if std::mem::replace(&mut self.listed, title) == title {
            return;
        }
        let Some((title, rows)) = list else {
            return;
        };
        let message = format!("over {} a list opened: {title}, {rows} listed", named(cell));
        let said = [
            ("PORTAL_LIST", title.to_owned()),
            ("PORTAL_LISTED", rows.to_string()),
        ];
        let fields = [of(cell).as_slice(), &said].concat();
        self.send(Weight::Said, &message, &fields);
    }

    /// Says what the desktop's shell is told of where he looks, as
    /// that or the `keys` change: that he looks at `cell` where
    /// `looks`, and at none where not, with whether the window's
    /// terminal has the keys then. A bell rung for a cell is judged
    /// by these lines: whether the shell was told he looked at it.
    pub fn looked(&self, cell: &Cell, looks: bool, keys: bool) {
        let message = match (looks, keys) {
            (true, _) => format!("says he looks at {}", named(cell)),
            (false, true) => format!("says he looks at no cell, the keys here: {}", named(cell)),
            (false, false) => format!("says he looks at no cell, the keys gone: {}", named(cell)),
        };
        let yes = |so: bool| if so { "yes" } else { "no" }.to_owned();
        let told = [("PORTAL_LOOKS", yes(looks)), ("PORTAL_KEYS", yes(keys))];
        let fields = [of(cell).as_slice(), &told].concat();
        self.send(Weight::Said, &message, &fields);
    }

    /// Says whose the keys came to be over `cell`, the cell's where
    /// `its` and the window's where not, and `by` what kind of thing
    /// the window had just heard. Words typed at the window are each
    /// said not to be here, and these lines say what took the keys
    /// from the cell before them.
    pub fn types_to(&self, cell: &Cell, its: bool, by: &str) {
        let to = if its { "the cell" } else { "the window" };
        let message = format!("over {} he types to {to}, by {by}", named(cell));
        let said = [("PORTAL_TYPES_TO", to.to_owned()), ("PORTAL_BY", kept(by))];
        let fields = [of(cell).as_slice(), &said].concat();
        self.send(Weight::Said, &message, &fields);
    }

    /// Says that another portal than this window's is installed now,
    /// the file `found`, the once it's first read so. The line says
    /// so for as long as it is; this is where when it came is read.
    pub fn newer(&self, found: &str) {
        let found = kept(found);
        let message = format!("a newer portal is installed: {found}");
        self.send(Weight::Said, &message, &[("PORTAL_NEWER", found)]);
    }

    /// Says `how` the wait for the session of `cell` stands, the join
    /// the window showed having ended by itself: that it waits and
    /// how long, that the session began again, that it didn't, or
    /// that it was waited for too often of late to be waited for.
    /// How long a session takes to begin again is read here, and
    /// a wait that ended with no join is a pain (`pained`).
    pub fn rejoined(&self, cell: &Cell, how: &str) {
        let message = format!("over {} its join {how}", named(cell));
        let said = [("PORTAL_REJOINED", kept(how))];
        let fields = [of(cell).as_slice(), &said, &pained::of_a_wait(how)].concat();
        self.send(Weight::Said, &message, &fields);
    }

    /// Says `how` it went with the buffer of `number`, the cell at
    /// an address and what it was called: that its session ended,
    /// or that it was taken off the list. No line of the window's
    /// says either of a buffer he isn't on, so which buffers came
    /// and went is read here.
    pub fn buffer(&self, number: u32, (address, name): (&str, &str), how: &str) {
        let (address, name) = (kept(address), kept(name));
        let message = format!("buffer {number} {address} ({name}): {how}");
        let fields = [
            ("PORTAL_CELL", address),
            ("PORTAL_NAME", name),
            ("PORTAL_BUFFER", number.to_string()),
            ("PORTAL_BECAME", kept(how)),
        ];
        self.send(Weight::Said, &message, &fields);
    }

    /// Says that the node stopped answering, as of `now` in seconds
    /// since 1970. The line says so only while it lasts, and a node
    /// started again is silent for a moment nobody may be looking
    /// at: that the window heard it go is read here.
    pub fn silent(&mut self, now: i64) {
        self.quiet = Some(now);
        let fields = [("PORTAL_NODE", "silent".to_owned())];
        self.send(Weight::Said, "the node isn't answering", &fields);
    }

    /// Says that the node answers again, as of `now`, and after how
    /// many seconds, where it was said to have stopped: how long
    /// the line's counts stood unsaid is read here. A clock set
    /// back meanwhile says none.
    pub fn answers(&mut self, now: i64) {
        let Some(since) = self.quiet.take() else {
            return;
        };
        let seconds = now.saturating_sub(since).max(0);
        let message = format!("the node answers again after {seconds} s");
        let silent = ("PORTAL_NODE_SILENT", seconds.to_string());
        let fields = [("PORTAL_NODE", "answers".to_owned()), silent];
        self.send(Weight::Said, &message, &fields);
    }

    /// Says that something the portal keeps of him couldn't be read
    /// or written, as `why` puts it. No line of the window's showed
    /// him so, since it goes on with what it holds, and this is
    /// where a thing found missing later is looked for. It is a
    /// pain (`pained`).
    pub fn failed(&self, why: &str) {
        self.send(Weight::Failed, &kept(why), &pained::of_a_failure());
    }

    /// Says the window ended, over the cell at `address`, and `how`.
    pub fn ended(&self, address: &str, weight: Weight, how: &str) {
        let (address, how) = (kept(address), kept(how));
        let message = format!("ended over {address}: {how}");
        let fields = [("PORTAL_CELL", address), ("PORTAL_ENDED", how)];
        self.send(weight, &message, &fields);
    }

    fn send(&self, weight: Weight, message: &str, fields: &[(&str, String)]) {
        let Some((socket, path)) = &self.to else {
            return;
        };
        // Unsaid where the journal won't take it: nothing waits on it.
        let _ = socket.send_to(entry(weight, message, fields).as_bytes(), path);
    }
}

/// An entry in the journal's own form, each of its words already
/// [`kept`].
fn entry(weight: Weight, message: &str, fields: &[(&str, String)]) -> String {
    let mut entry = format!(
        "MESSAGE={message}\nPRIORITY={}\nSYSLOG_IDENTIFIER=portal\n",
        weight as u8
    );
    for (field, said) in fields {
        // Writing to a string can't fail.
        let _ = writeln!(entry, "{field}={said}");
    }
    entry
}

/// A cell as an entry's message names it: its address, and what it
/// works on where it says.
fn named(cell: &Cell) -> String {
    let address = kept(&cell.address);
    if cell.name.is_empty() {
        address
    } else {
        format!("{address} ({})", kept(&cell.name))
    }
}

/// The fields that say which cell an entry is of.
fn of(cell: &Cell) -> Vec<(&'static str, String)> {
    vec![
        ("PORTAL_CELL", kept(&cell.address)),
        ("PORTAL_NAME", kept(&cell.name)),
    ]
}

/// A word as an entry keeps it: its first [`MOST`] characters, saying
/// how many it left out, each that draws nothing or ends a line
/// written out as its number.
fn kept(word: &str) -> String {
    let mut kept = String::new();
    for character in word.chars().take(MOST) {
        if unseen(character) {
            kept.extend(character.escape_unicode());
        } else {
            kept.push(character);
        }
    }
    let more = word.chars().count().saturating_sub(MOST);
    if more > 0 {
        // Writing to a string can't fail.
        let _ = write!(kept, " (cut here, {more} left out)");
    }
    kept
}

/// Whether a character draws nothing of its own or ends a line: a
/// control, a line or paragraph separator, or one that only orders or
/// joins what is beside it.
pub(crate) fn unseen(character: char) -> bool {
    character.is_control()
        || matches!(
            character,
            '\u{ad}'
                | '\u{61c}'
                | '\u{200b}'..='\u{200f}'
                | '\u{2028}'..='\u{202e}'
                | '\u{2060}'..='\u{206f}'
                | '\u{feff}'
        )
}

#[cfg(test)]
pub(crate) mod tests {
    use std::path::Path;
    use std::time::Duration;

    use super::*;
    use crate::cells::Standing;

    /// A socket standing in for the journal's, in a folder of the
    /// test's own, and the journal that sends to it.
    pub(crate) fn listening(test: &str) -> (UnixDatagram, Journal, PathBuf) {
        let named = format!("portal-journal-{test}-{}", std::process::id());
        let folder = std::env::temp_dir().join(named);
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).expect("a folder for the socket");
        let path = folder.join("socket");
        let heard = UnixDatagram::bind(&path).expect("a socket to hear on");
        heard
            .set_read_timeout(Some(Duration::from_millis(200)))
            .expect("a wait that ends");
        let journal = Journal::login(Some(path.into_os_string()));
        (heard, journal, folder)
    }

    /// The next entry sent, or none where nothing was.
    pub(crate) fn next(heard: &UnixDatagram) -> Option<String> {
        let mut entry = vec![0; 64 * 1024];
        let read = heard.recv(&mut entry).ok()?;
        Some(String::from_utf8_lossy(&entry[..read]).into_owned())
    }

    fn cell(address: &str, name: &str) -> Cell {
        Cell {
            address: address.to_owned(),
            name: name.to_owned(),
            session: String::new(),
            standing: Standing::Quiet,
            quest: String::new(),
        }
    }

    fn note(parts: &[&str]) -> Vec<String> {
        parts.iter().map(|part| (*part).to_owned()).collect()
    }

    pub(crate) fn gone(folder: &Path) {
        let _ = std::fs::remove_dir_all(folder);
    }

    #[test]
    fn the_size_a_window_opened_at_is_an_entry_with_what_came_of_asking_for_the_band() {
        let (heard, journal, folder) = listening("sized");
        let over = cell("GATE01", "Gate on a Room");
        journal.sized(&over, (139, 48), "kitty pads its bottom 2.25 points");
        assert_eq!(
            next(&heard).as_deref(),
            Some(
                "MESSAGE=its window is 139 by 48: kitty pads its bottom 2.25 points\n\
                 PRIORITY=6\nSYSLOG_IDENTIFIER=portal\nPORTAL_CELL=GATE01\n\
                 PORTAL_NAME=Gate on a Room\nPORTAL_COLUMNS=139\nPORTAL_ROWS=48\n\
                 PORTAL_BAND=kitty pads its bottom 2.25 points\n"
            ),
            "the entry as the journal reads it"
        );
        // What a kitty said of why it refused is its own words, and
        // ends no field of the entry.
        journal.sized(&over, (80, 24), "kitty refused 2.25 points: no\nPRIORITY=3");
        let refused = next(&heard).expect("an entry");
        assert_eq!(refused.lines().count(), 8, "a field begun by it: {refused}");
        gone(&folder);
    }

    #[test]
    fn a_window_s_opening_is_an_entry_under_the_portal_s_name_that_names_its_cell() {
        let (heard, mut journal, folder) = listening("opened");
        journal.opened(&cell("GATE01", "Gate on a Room"));
        assert_eq!(
            next(&heard).as_deref(),
            Some(
                "MESSAGE=opened on GATE01 (Gate on a Room)\nPRIORITY=6\n\
                 SYSLOG_IDENTIFIER=portal\nPORTAL_CELL=GATE01\nPORTAL_NAME=Gate on a Room\n"
            ),
            "the entry as the journal reads it"
        );
        // A cell that says nothing of its work is named by its address.
        journal.drawn(&cell("BARE02", ""), None);
        let bare = next(&heard).expect("an entry");
        assert!(
            bare.starts_with("MESSAGE=shows BARE02\n"),
            "an unnamed cell was said as {bare:?}"
        );
        gone(&folder);
    }

    #[test]
    fn a_note_is_said_once_as_he_read_it_and_again_only_once_it_has_gone_and_come_back() {
        let (heard, mut journal, folder) = listening("noted");
        let gate = cell("GATE01", "Gate on a Room");
        journal.opened(&gate);
        next(&heard).expect("the opening");
        let failed = note(&["no cell: Rooms Link", "node back 1 min"]);
        journal.drawn(&gate, Some(&failed));
        assert_eq!(
            next(&heard).as_deref(),
            Some(
                "MESSAGE=over GATE01 (Gate on a Room) the line said: \
                 no cell: Rooms Link \u{b7} node back 1 min\nPRIORITY=6\n\
                 SYSLOG_IDENTIFIER=portal\nPORTAL_CELL=GATE01\nPORTAL_NAME=Gate on a Room\n\
                 PORTAL_SAID=no cell: Rooms Link \u{b7} node back 1 min\n"
            ),
            "the note as the journal reads it"
        );
        // Drawn again unchanged, and then with no note, nothing is said.
        journal.drawn(&gate, Some(&failed));
        journal.drawn(&gate, None);
        journal.drawn(&gate, Some(&[]));
        assert_eq!(next(&heard), None, "a frame that told him nothing new");
        // The same words after they had gone are news again.
        journal.drawn(&gate, Some(&failed));
        assert!(next(&heard).is_some(), "a note come back went unsaid");
        gone(&folder);
    }

    #[test]
    fn a_note_a_key_of_the_window_s_drew_is_said_with_the_key_and_the_next_without() {
        let (heard, mut journal, folder) = listening("keyed");
        let gate = cell("GATE01", "Gate on a Room");
        journal.opened(&gate);
        next(&heard).expect("the opening");
        let unchanged = "E21: Cannot make changes, 'modifiable' is off";
        journal.keyed(Some("x".to_owned()));
        journal.drawn(&gate, Some(&note(&[unchanged])));
        let entry = format!(
            "MESSAGE=over GATE01 (Gate on a Room) at the key x the line said: \
             {unchanged}\nPRIORITY=6\nSYSLOG_IDENTIFIER=portal\nPORTAL_CELL=GATE01\n\
             PORTAL_NAME=Gate on a Room\nPORTAL_SAID={unchanged}\nPORTAL_KEY=x\n"
        );
        assert_eq!(next(&heard), Some(entry), "the note and its key");
        // The key is the note's it came at, and no later one's.
        journal.drawn(&gate, Some(&note(&["no other buffer"])));
        let later = next(&heard).expect("the later note");
        assert!(
            later.starts_with("MESSAGE=over GATE01 (Gate on a Room) the line said: no other"),
            "a note no key drew was said as {later:?}"
        );
        assert!(!later.contains("PORTAL_KEY"), "a key said twice: {later:?}");
        // A note that came at no key of the window's names none,
        // though one was kept before it.
        journal.keyed(Some("d".to_owned()));
        journal.keyed(None);
        journal.drawn(&gate, Some(&note(&["the node isn't answering"])));
        let unkeyed = next(&heard).expect("the note the node drew");
        assert!(!unkeyed.contains(" at the key "), "said as {unkeyed:?}");
        // Nor does a key that only took a note away name the one
        // a later frame shows.
        journal.keyed(Some("j".to_owned()));
        journal.drawn(&gate, None);
        journal.drawn(&gate, Some(&note(&["3 lines yanked"])));
        let after = next(&heard).expect("the note after");
        assert!(!after.contains("PORTAL_KEY"), "said as {after:?}");
        // A key's name is cut and written out as every word is.
        journal.keyed(Some("a\nb".to_owned()));
        journal.drawn(&gate, Some(&note(&["odd"])));
        let odd = next(&heard).expect("the note");
        assert!(odd.ends_with("\nPORTAL_KEY=a\\u{a}b\n"), "said as {odd:?}");
        gone(&folder);
    }

    #[test]
    fn a_list_come_to_float_is_an_entry_once_with_its_title_and_its_rows() {
        let (heard, mut journal, folder) = listening("listed");
        let gate = cell("GATE01", "Gate on a Room");
        journal.listed(&gate, None);
        assert_eq!(next(&heard), None, "no list floating was said");
        journal.listed(&gate, Some(("Looks", 3)));
        assert_eq!(
            next(&heard).as_deref(),
            Some(
                "MESSAGE=over GATE01 (Gate on a Room) a list opened: Looks, 3 listed\n\
                 PRIORITY=6\nSYSLOG_IDENTIFIER=portal\nPORTAL_CELL=GATE01\n\
                 PORTAL_NAME=Gate on a Room\nPORTAL_LIST=Looks\nPORTAL_LISTED=3\n"
            ),
            "the entry as the journal reads it"
        );
        // It floats on, its rows coming and going, and is said no more.
        journal.listed(&gate, Some(("Looks", 5)));
        assert_eq!(next(&heard), None, "a list floating still was said again");
        // Another in its place is another opened.
        journal.listed(&gate, Some(("Look", 2)));
        let within = next(&heard).expect("the list a level in");
        assert!(
            within.contains(" a list opened: Look, 2 listed\n"),
            "said as {within:?}"
        );
        // And the same list floated again once it went is opened again.
        journal.listed(&gate, None);
        assert_eq!(next(&heard), None, "a list gone was said");
        journal.listed(&gate, Some(("Look", 2)));
        let again = next(&heard).expect("the list floated again");
        assert!(
            again.contains(" a list opened: Look, 2 listed\n"),
            "{again:?}"
        );
        gone(&folder);
    }

    #[test]
    fn the_cell_a_window_comes_to_show_is_said_before_a_note_over_it() {
        let (heard, mut journal, folder) = listening("shows");
        journal.opened(&cell("GATE01", "Gate on a Room"));
        next(&heard).expect("the opening");
        let rooms = cell("ROOMS1", "Rooms Link");
        journal.drawn(&rooms, Some(&note(&["3 lines yanked"])));
        let shows = next(&heard).expect("the cell shown");
        assert!(
            shows.starts_with("MESSAGE=shows ROOMS1 (Rooms Link)\nPRIORITY=6\n"),
            "the cell shown was said as {shows:?}"
        );
        let said = next(&heard).expect("the note");
        assert!(
            said.starts_with("MESSAGE=over ROOMS1 (Rooms Link) the line said: 3 lines yanked\n"),
            "the note was said as {said:?}"
        );
        // And the same cell drawn again is said no more.
        journal.drawn(&rooms, None);
        assert_eq!(next(&heard), None, "a cell shown still was said again");
        gone(&folder);
    }

    #[test]
    fn whose_the_keys_came_to_be_is_said_with_what_they_changed_hands_by() {
        let (heard, journal, folder) = listening("typed-to");
        let gate = cell("GATE01", "Gate on a Room");
        journal.types_to(&gate, false, "the pointer");
        assert_eq!(
            next(&heard).as_deref(),
            Some(
                "MESSAGE=over GATE01 (Gate on a Room) he types to the window, by the pointer\n\
                 PRIORITY=6\nSYSLOG_IDENTIFIER=portal\nPORTAL_CELL=GATE01\n\
                 PORTAL_NAME=Gate on a Room\nPORTAL_TYPES_TO=the window\n\
                 PORTAL_BY=the pointer\n"
            ),
            "the keys taken as the journal reads it"
        );
        journal.types_to(&gate, true, "a key");
        let given = next(&heard).expect("an entry");
        assert!(
            given.starts_with(
                "MESSAGE=over GATE01 (Gate on a Room) he types to the cell, by a key\n"
            ) && given.ends_with("\nPORTAL_TYPES_TO=the cell\nPORTAL_BY=a key\n"),
            "the keys given was said as {given:?}"
        );
        gone(&folder);
    }

    #[test]
    fn where_the_shell_is_told_he_looks_is_said_with_whether_the_keys_are_here() {
        let (heard, journal, folder) = listening("looked");
        let gate = cell("GATE01", "Gate on a Room");
        journal.looked(&gate, true, true);
        assert_eq!(
            next(&heard).as_deref(),
            Some(
                "MESSAGE=says he looks at GATE01 (Gate on a Room)\nPRIORITY=6\n\
                 SYSLOG_IDENTIFIER=portal\nPORTAL_CELL=GATE01\nPORTAL_NAME=Gate on a Room\n\
                 PORTAL_LOOKS=yes\nPORTAL_KEYS=yes\n"
            ),
            "a line laid"
        );
        journal.looked(&gate, false, false);
        let left = next(&heard).expect("an entry");
        assert!(
            left.starts_with(
                "MESSAGE=says he looks at no cell, the keys gone: GATE01 (Gate on a Room)\n"
            ) && left.ends_with("\nPORTAL_LOOKS=no\nPORTAL_KEYS=no\n"),
            "a line taken away as the keys left was said as {left:?}"
        );
        journal.looked(&gate, false, true);
        let over = next(&heard).expect("an entry");
        assert!(
            over.starts_with(
                "MESSAGE=says he looks at no cell, the keys here: GATE01 (Gate on a Room)\n"
            ) && over.ends_with("\nPORTAL_LOOKS=no\nPORTAL_KEYS=yes\n"),
            "a line taken away under the keys was said as {over:?}"
        );
        gone(&folder);
    }

    #[test]
    fn an_end_is_weighed_by_how_it_came_and_names_the_cell_shown_last() {
        let (heard, journal, folder) = listening("ended");
        journal.ended("GATE01", Weight::Said, "he closed it");
        assert_eq!(
            next(&heard).as_deref(),
            Some(
                "MESSAGE=ended over GATE01: he closed it\nPRIORITY=6\n\
                 SYSLOG_IDENTIFIER=portal\nPORTAL_CELL=GATE01\nPORTAL_ENDED=he closed it\n"
            ),
            "an end he asked for"
        );
        journal.ended("GATE01", Weight::Odd, "its join ended with 1");
        let odd = next(&heard).expect("an entry");
        assert!(odd.contains("\nPRIORITY=4\n"), "an end by itself: {odd:?}");
        journal.ended("GATE01", Weight::Failed, "one of its threads broke");
        let failed = next(&heard).expect("an entry");
        assert!(failed.contains("\nPRIORITY=3\n"), "a break: {failed:?}");
        gone(&folder);
    }

    #[test]
    fn no_word_of_a_cell_s_ends_its_field_or_draws_nothing() {
        let (heard, mut journal, folder) = listening("kept");
        // Controls, both ends of each run of characters that only
        // order or join what is beside them, and then the character
        // on each side of each run, left as it is.
        let name = "Gate\nPRIORITY=0\r\u{1b}[2J\u{7}\u{85}\u{ad}\u{61c}\u{200b}\u{200f}\
                    \u{2028}\u{202e}\u{2060}\u{206f}\u{feff}\
                    \u{200a}\u{2010}\u{2027}\u{202f}\u{205f}\u{2070}on";
        let written = "Gate\\u{a}PRIORITY=0\\u{d}\\u{1b}[2J\\u{7}\\u{85}\\u{ad}\\u{61c}\
                       \\u{200b}\\u{200f}\\u{2028}\\u{202e}\\u{2060}\\u{206f}\\u{feff}\
                       \u{200a}\u{2010}\u{2027}\u{202f}\u{205f}\u{2070}on";
        let odd = cell("GA\nTE", name);
        journal.opened(&odd);
        let entry = next(&heard).expect("an entry");
        let lines: Vec<&str> = entry.lines().collect();
        assert_eq!(
            lines,
            [
                &format!("MESSAGE=opened on GA\\u{{a}}TE ({written})"),
                "PRIORITY=6",
                "SYSLOG_IDENTIFIER=portal",
                "PORTAL_CELL=GA\\u{a}TE",
                &format!("PORTAL_NAME={written}"),
            ],
            "a name or an address started a field of its own"
        );
        // A note's words are a cell's as often as the portal's.
        journal.drawn(&odd, Some(&note(&["no cell: Gate\nPRIORITY=0"])));
        let entry = next(&heard).expect("an entry");
        let lines: Vec<&str> = entry.lines().collect();
        assert_eq!(
            (lines.len(), lines[5]),
            (6, "PORTAL_SAID=no cell: Gate\\u{a}PRIORITY=0"),
            "a note started a field of its own: {entry:?}"
        );
        assert!(
            lines[0].ends_with("the line said: no cell: Gate\\u{a}PRIORITY=0"),
            "a note broke its message: {entry:?}"
        );
        // And so is the address a window ended over.
        journal.ended("GA\nTE", Weight::Said, "he closed\nit");
        assert_eq!(
            next(&heard).as_deref(),
            Some(
                "MESSAGE=ended over GA\\u{a}TE: he closed\\u{a}it\nPRIORITY=6\n\
                 SYSLOG_IDENTIFIER=portal\nPORTAL_CELL=GA\\u{a}TE\n\
                 PORTAL_ENDED=he closed\\u{a}it\n"
            ),
            "an end's words"
        );
        gone(&folder);
    }

    #[test]
    fn a_word_is_kept_to_its_length_in_characters_and_says_how_many_it_left_out() {
        let long = "\u{e9}".repeat(MOST + 3);
        let cut = format!("{} (cut here, 3 left out)", "\u{e9}".repeat(MOST));
        assert_eq!(kept(&long), cut, "a long word");
        let longer = "x".repeat(MOST + 1);
        let cut = format!("{} (cut here, 1 left out)", "x".repeat(MOST));
        assert_eq!(kept(&longer), cut, "one character too long");
        // One exactly as long is whole.
        assert_eq!(kept(&"x".repeat(MOST)), "x".repeat(MOST), "as long");
    }

    #[test]
    fn a_journal_that_isn_t_there_or_leads_nowhere_is_left_unsaid() {
        let (heard, mut journal, folder) = listening("unsaid");
        drop(heard);
        gone(&folder);
        // Nothing listens: each is tried and nothing breaks.
        let gate = cell("GATE01", "Gate on a Room");
        journal.opened(&gate);
        journal.drawn(&gate, Some(&note(&["couldn't join Gate on a Room"])));
        journal.ended("GATE01", Weight::Failed, "its terminal was lost");
        // And one that leads nowhere, as a test's window has, tries
        // nothing.
        let mut nowhere = Journal::default();
        nowhere.opened(&gate);
        nowhere.drawn(&gate, Some(&note(&["E486: Pattern not found: x"])));
        nowhere.ended("GATE01", Weight::Said, "he closed it");
        assert!(nowhere.to.is_none(), "a journal by default led somewhere");
    }

    #[test]
    fn a_journal_that_takes_no_more_holds_nothing_up() {
        let (heard, journal, folder) = listening("full");
        // Nobody reads: the socket fills, and every send past that
        // returns at once. One that waited for room would wait for
        // good, so they're sent on a thread of their own and the
        // bound only tells that from a machine that is slow: no
        // loaded one comes near it (a room took 5.9 s on 11
        // December 2026, past the 5 s this was once held to).
        let (sent, all_sent) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let long = "x".repeat(MOST);
            for _ in 0..4096 {
                journal.ended("GATE01", Weight::Said, &long);
            }
            // The test has gone where nothing reads it.
            let _ = sent.send(());
        });
        let within = Duration::from_secs(60);
        assert!(
            all_sent.recv_timeout(within).is_ok(),
            "a full journal was still waited on {within:?} on"
        );
        drop(heard);
        gone(&folder);
    }
}
