//! The cases that open a whole window, in files by what they hold, and
//! here what more than one of those files opens a window and reads it by.
//!
//! Long because every file of cases opens its window and reads it by
//! these, and what two of them share has one home.

use std::sync::mpsc;

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
use serde_json::{Value, json};
use test_pace::Timed;

use super::*;
use crate::cells::Standing;
use crate::crossing;
use crate::finder;
use crate::frame::Looks;
use crate::handed::{self, Closes, PART};
use crate::language;
use crate::last::State;
use crate::line::parted;
use crate::node::Node;
use crate::sprout::{Sprout, Started};

mod answers;
mod closing;
mod completing;
mod ending;
mod floated;
mod frames;
mod gone_round;
mod joining;
mod listing;
mod names;
mod naming;
mod next;
mod next_looks;
mod normal;
mod opening;
mod parts;
mod pasted;
mod pointed;
mod records;
mod rows;
mod searching;
mod selected;
mod shown;
mod sprouting;
mod terminal;

/// How long an idle host may take over a shell's first words.
const PATIENCE: Duration = Duration::from_secs(10);

/// The time a window under test reads: noon on 8 December 2026, in
/// seconds since 1970, so a wait is as long whenever the test runs.
const NOW: i64 = 1_796_731_200;

struct Opened {
    window: Window<Vec<u8>>,
    told: Receiver<Told>,
    /// What the window asks the node, which a test answers itself.
    asked: Receiver<Asked>,
    /// The cell it has the node's thread watch, or none.
    looked: Receiver<Option<Cell>>,
    /// The waits it asks the node for, answered the same way.
    read: Receiver<Asked>,
    /// Each time it asks the node for every cell's lines.
    gathered: Receiver<Asked>,
    /// Each time it asks the node how its sessions stand.
    weighed: Receiver<Asked>,
    /// The sessions whose logs it has read, each time it asks.
    recalled: Receiver<Vec<String>>,
    /// What it has the node asked of cells with no log here.
    asked_afar: Receiver<far::Ask>,
    /// The cells it has the node's thread close, each time it does.
    closed: Receiver<Vec<Cell>>,
    /// The cells it has the shell's thread bring back, likewise.
    reopened: Receiver<Vec<(Cell, Back)>>,
    /// What it has asked of new work, each thing in its turn.
    sprouted: Receiver<Sprouting>,
    /// Each page it has had opened, which a test opens none of.
    browsed: Receiver<Open>,
    /// Each read of the clipboard it has asked, likewise.
    copied: Receiver<clipboard::Ask>,
    /// Each picture it has had sent to a cell's machine, likewise.
    sent: Receiver<crossing::Ask>,
    /// Each session it has had told he saw its look, likewise.
    lowered: Receiver<Tell>,
}

fn held(standing: &str) -> Held {
    let mut held = Held::default();
    held.took(&json!({"records": [
        {"key": "cell:GATE01", "kind": "cell", "type": "session", "name": "GATE01",
            "title": "π - Gate on a Room - core.nix", "id": "s1", "standing": standing},
        {"key": "cell:MIRROR", "kind": "cell", "type": "session", "name": "MIRROR",
            "title": "π - The Mirror Builds - world", "id": "s2", "standing": "needs-you"},
    ]}));
    held
}

/// A node that is nowhere, for a window whose test asks it nothing.
fn nowhere() -> Reach {
    Reach {
        node: Node {
            socket: "/nowhere/node.sock".into(),
            realm: None,
        },
        socket: None,
    }
}

/// A cell that reads two lines and says both, so a Return typed
/// into it that shouldn't have been shows as a line too many.
const TWICE: &str =
    "echo the mirror; echo ready; read -r a; read -r b; echo got [$a][$b]; sleep 30";

/// A window whose finder chose the mirror two seconds ago by the
/// keys' clock, and that clock's now: what the node then answers is
/// long after the Return that chose.
fn chose_the_mirror_long_ago() -> (Opened, Instant) {
    let mut opened = opened_in("echo ready; sleep 30", (60, 15));
    opened.until("ready");
    opened.finds();
    opened.type_in("mirror");
    let now = Instant::now();
    let chose = now
        .checked_sub(Duration::from_secs(2))
        .expect("a clock two seconds old");
    opened.returns(chose);
    (opened, now)
}

fn opened(script: &str) -> Opened {
    opened_in(script, (60, 9))
}

fn opened_in(script: &str, size: (u16, u16)) -> Opened {
    came_in(script, size, Came::Named)
}

/// A window on the gate, which it came by as `came` says.
fn came_in(script: &str, size: (u16, u16), came: Came) -> Opened {
    window_on(opens_on(script, came), size)
}

/// A window on what `opens` says, heard by the test alone.
fn window_on(opens: Opens, size: (u16, u16)) -> Opened {
    let (tell, told) = mpsc::channel();
    let outs = (Vec::new(), Vec::new());
    let mut window = Window::open(outs, opens, size, (0, 0), tell).expect("a shell joins");
    // The thread that asks a node ends as its window lets it go.
    let (asks, asked) = mpsc::channel();
    window.asks = asks;
    let (looks, looked) = mpsc::channel();
    window.looks = looks;
    let (reads, read) = mpsc::channel();
    window.reads = reads;
    let (gathers, gathered) = mpsc::channel();
    window.gathers = gathers;
    let (states, weighed) = mpsc::channel();
    window.states = states;
    let (recalls, recalled) = mpsc::channel();
    window.recalls = recalls;
    let (afar, asked_afar) = mpsc::channel();
    window.afar = afar;
    let (closing, closed) = mpsc::channel();
    window.closing = closing;
    let (reopening, reopened) = mpsc::channel();
    window.reopening = reopening;
    let (sprouting, sprouted) = mpsc::channel();
    window.sprouting = sprouting;
    // No test opens a page: what a window would is read here,
    // and it has no opener until a test says it runs on a desk.
    let (hands, browsed) = mpsc::channel();
    window.browses = hands;
    window.opener = None;
    // Nor does one read a clipboard: what a window would ask of
    // it is read here, once a test says it runs on a desk.
    let (reads, copied) = mpsc::channel();
    window.clipboard.asks = reads;
    window.clipboard.with = None;
    let (sends, sent) = mpsc::channel();
    window.clipboard.sends = sends;
    // Nor has its node said which machine it runs on, until a
    // test says which.
    window.clipboard.here = crossing::here::Here::default();
    let (lowers, lowered) = mpsc::channel();
    window.lowers = lowers;
    window.clock = || NOW;
    Opened {
        window,
        told,
        asked,
        looked,
        read,
        gathered,
        weighed,
        recalled,
        asked_afar,
        closed,
        reopened,
        sprouted,
        browsed,
        copied,
        sent,
        lowered,
    }
}

/// What a window on the gate opens on, joined by a shell's script.
fn opens_on(script: &str, came: Came) -> Opens {
    let held = held("moving");
    Opens {
        cell: cells::at(&held, "GATE01").expect("it's held"),
        words: ["sh".to_owned(), "-c".to_owned(), script.to_owned()].to_vec(),
        held,
        theme: Theme::of(
            &[],
            &[
                ("separator", "\u{b7}"),
                ("waitsOnJoel", "W"),
                ("cursor", ">"),
            ],
        ),
        reach: nowhere(),
        came,
        shut: Vec::new(),
        tells: true,
        // The mirror, which needs him from the start, says no time.
        waits: Some(Waits::new()),
        last: Last::default(),
        shows: Shows::default(),
        seen: Seen::default(),
        logs: None,
    }
}

/// The node's answer that a cell has nothing to join.
fn refuses(opened: &Opened, address: &str) -> Told {
    let cell = cells::at(&opened.window.held, address).expect("it's held");
    let refused = Failure::new(Exit::NotFound, format!("{address} has nothing to join"));
    Told::Reach(Answered::Words(Box::new(cell), Err(refused)))
}

/// The three capitals the line names Normal by, which open it.
const NORMAL: &str = "NOR";

/// Whether a line reads as Normal's: it opens with that mode.
/// Under the finder's list it reads so too.
fn names_normal(line: &str) -> bool {
    at_left(line).starts_with(NORMAL)
}

/// Whether the keys are the window's in Normal and its line says
/// so. The line reads the same under the finder's list, so the
/// window is asked its mode too.
fn in_normal(opened: &Opened) -> bool {
    let rows = opened.rows();
    let line = rows.len().checked_sub(2).and_then(|at| rows.get(at));
    opened.window.modes.mode == Mode::Normal && line.is_some_and(|line| names_normal(line))
}

/// What a line says at its left: a mode where it names one, and
/// how far back the cell is scrolled.
fn at_left(line: &str) -> &str {
    parted(line).0
}

/// What a line says at its right.
fn at_right(line: &str) -> &str {
    parted(line).1
}

/// What the row under the line says, the window's last: a note
/// for the moment, or what's typed there.
fn under(opened: &Opened) -> String {
    opened.rows().pop().unwrap_or_default()
}

/// Holds the line to Normal with `note` said on the row under
/// it, whole or as the first or the last of its parts.
fn said_in_normal(opened: &Opened, note: &str) {
    let rows = opened.rows();
    let (line, under) = (&rows[13], &rows[14]);
    let said = under == note
        || under.starts_with(&format!("{note} \u{b7} "))
        || under.ends_with(&format!(" \u{b7} {note}"));
    assert!(
        names_normal(line) && said,
        "{line:?} over {under:?} doesn't say {note:?} in Normal"
    );
}

/// Holds the line to Normal with `counts` last at its right and
/// no note on the row under it.
fn counts_in_normal(opened: &Opened, counts: &str) {
    let rows = opened.rows();
    let (line, under) = (&rows[13], &rows[14]);
    assert!(
        names_normal(line) && line.ends_with(counts) && under.is_empty(),
        "{line:?} over {under:?} doesn't say {counts:?} alone in Normal"
    );
}

/// Holds the window to the cell at `address`, with the keys the
/// window's and no note said over it. The line names no cell, so
/// the window is asked which it joined.
fn shows_in_normal(opened: &Opened, address: &str) {
    let line = &opened.rows()[13];
    assert!(in_normal(opened), "{line:?} doesn't name Normal");
    assert_eq!(
        opened.window.cell.address, address,
        "another cell is the one shown"
    );
    assert_eq!(
        opened.window.modes.note, None,
        "a note is said over the cell: {line:?}"
    );
}

/// The node's answer that a cell is joined by a shell's script.
fn joins(opened: &Opened, address: &str, script: &str) -> Told {
    let cell = cells::at(&opened.window.held, address).expect("it's held");
    let words = ["sh", "-c", script].map(str::to_owned);
    Told::Reach(Answered::Words(Box::new(cell), Ok(words.to_vec())))
}

impl Opened {
    /// Hears what the cell says until the window reads as `wanted`
    /// on some row, or the window ends, and gives its rows.
    fn until(&mut self, wanted: &str) -> (Vec<String>, Option<Ended>) {
        let started = Timed::start();
        loop {
            // The name over a cell just shown comes down by the
            // clock, as the window's own loop wakes it to.
            self.window.named_until(Instant::now());
            let frame = self.window.frame();
            let rows: Vec<String> = (0..frame.rows).map(|row| frame.row_text(row)).collect();
            if rows.iter().any(|row| row.contains(wanted)) {
                return (rows, None);
            }
            assert!(
                started.within(PATIENCE),
                "the window never read {wanted:?}: {rows:?}: it {}",
                started.said(PATIENCE)
            );
            if let Ok(told) = self.told.recv_timeout(Duration::from_millis(100))
                && let Some(ended) = self.window.hear(told).expect("it hears")
            {
                return (rows, Some(ended));
            }
        }
    }

    /// Hears what the cell says until the window has heard it
    /// draw, which the screen can show a moment before.
    fn until_drawn(&mut self) {
        let started = Timed::start();
        while self.window.unread {
            assert!(
                started.within(PATIENCE),
                "the cell never drew anything: it {}",
                started.said(PATIENCE)
            );
            if let Ok(told) = self.told.recv_timeout(Duration::from_millis(100)) {
                self.window.hear(told).expect("it hears");
            }
        }
    }

    /// Hears what the cell says next, where it says anything
    /// within `most`.
    fn hears_for(&mut self, most: Duration) {
        if let Ok(told) = self.told.recv_timeout(most) {
            self.window.hear(told).expect("it hears");
        }
    }

    /// Tells the cell to go on, hears it until its newest reads
    /// `word`, and looks: whatever of the cell's the window has
    /// yet to hear by then, it has looked at the screen since.
    fn told_until(&mut self, word: &str) {
        self.window.joined.write(b"\n".to_vec());
        let started = Timed::start();
        let newest = |opened: &Self| opened.window.joined.lines(1);
        while !newest(self).iter().any(|line| line.trim_end() == word) {
            assert!(
                started.within(PATIENCE),
                "the cell never said {word}: it {}",
                started.said(PATIENCE)
            );
            self.hears_for(Duration::from_millis(50));
        }
        self.window
            .hear(Told::Woke(Instant::now()))
            .expect("it hears");
    }

    fn press(&mut self, code: KeyCode, modifiers: KeyModifiers) -> Option<Ended> {
        let key = Event::Key(KeyEvent::new(code, modifiers));
        let pressed = Told::Terminal(key, Instant::now());
        self.window.hear(pressed).expect("it hears")
    }

    /// Presses Return as a terminal that read it at `at` says it,
    /// so a test of a held key keeps its own clock.
    fn returns(&mut self, at: Instant) {
        self.pressed_at(KeyCode::Enter, at);
    }

    fn pressed_at(&mut self, code: KeyCode, at: Instant) {
        self.struck_at(code, KeyModifiers::NONE, at);
    }

    fn struck_at(&mut self, code: KeyCode, modifiers: KeyModifiers, at: Instant) {
        let key = Event::Key(KeyEvent::new(code, modifiers));
        let ended = self.window.hear(Told::Terminal(key, at)).expect("it hears");
        assert_eq!(ended, None, "{code:?} ended the window");
    }

    /// Hears the node answer that a cell is joined by a script.
    fn hears_joined(&mut self, address: &str, script: &str) {
        let joined = joins(self, address, script);
        self.window.hear(joined).expect("it hears");
    }

    /// Hears the node answer that a cell has nothing to join.
    fn hears_refused(&mut self, address: &str) {
        let refused = refuses(self, address);
        self.window.hear(refused).expect("it hears");
    }

    /// Gives the cell the keys as `i` does: a window opens, and
    /// shows each cell it opens, with them its own.
    fn gives(&mut self) {
        self.press(KeyCode::Char('i'), KeyModifiers::NONE);
        assert_eq!(self.window.modes.mode, Mode::Cell, "i gave no keys");
    }

    /// Takes the keys from the cell and presses the leader's verb.
    fn leads(&mut self, verb: char) {
        self.press(KeyCode::Esc, KeyModifiers::NONE);
        self.type_in(&format!(" {verb}"));
    }

    /// Types letters, each a key of its own.
    fn type_in(&mut self, letters: &str) {
        for letter in letters.chars() {
            self.press(KeyCode::Char(letter), KeyModifiers::NONE);
        }
    }

    /// The window's rows as they read now.
    fn rows(&self) -> Vec<String> {
        let frame = self.window.frame();
        (0..frame.rows).map(|row| frame.row_text(row)).collect()
    }

    /// The first of the window's rows that starts with `starts`,
    /// without the shade about it; nothing where none does.
    fn starting(&self, starts: &str) -> String {
        let rows = self.rows();
        let found = rows.iter().find(|row| row.trim().starts_with(starts));
        found.map(|row| row.trim().to_owned()).unwrap_or_default()
    }

    /// The row the caret is on, which in a finder is the row its
    /// choice rests on.
    fn rested_on(&self) -> String {
        let caret = self.window.frame().caret.expect("a caret");
        self.rows()[usize::from(caret.row)].trim().to_owned()
    }

    /// Stops the typing in a finder and closes it, as his editor
    /// closes a window.
    fn closes_the_finder(&mut self) {
        self.press(KeyCode::Esc, KeyModifiers::NONE);
        self.type_in("ZZ");
    }

    /// Stops the typing and floats the finder by the leader.
    fn finds(&mut self) {
        self.leads('f');
    }

    /// What the window has asked the node since this was last
    /// read: the cells it had watched, each as it was looked at,
    /// and then what it asked of a cell.
    fn asked(&self) -> Vec<String> {
        let looked = self.looked.try_iter().map(|looked| match looked {
            Some(cell) => format!("look {}", cell.address),
            None => "look away".to_owned(),
        });
        let asked = self.asked.try_iter().map(|asked| match asked {
            Asked::Join(cell) => format!("join {}", cell.address),
            Asked::Waits(_) => "waits".to_owned(),
            Asked::Lines => "lines".to_owned(),
            Asked::States => "states".to_owned(),
        });
        looked.chain(asked).collect()
    }

    /// The cells the window has had the node close since this was
    /// last read, by address, each time it did apart.
    fn closes(&self) -> Vec<String> {
        let named = |cells: Vec<Cell>| {
            let addresses: Vec<String> = cells.into_iter().map(|cell| cell.address).collect();
            addresses.join(" ")
        };
        self.closed.try_iter().map(named).collect()
    }

    /// What the window has had the shell reopen since this was
    /// last read, each session by its id and folder, and its
    /// fence where it ran under one, each time it did apart.
    fn reopens(&self) -> Vec<String> {
        let one = |(_, back): &(Cell, Back)| {
            let fenced = back.fence.map(|fence| format!(" under {fence}"));
            format!("{} {}{}", back.id, back.folder, fenced.unwrap_or_default())
        };
        let said = |shut: Vec<(Cell, Back)>| {
            let backs = shut.iter().map(one);
            backs.collect::<Vec<String>>().join(", ")
        };
        self.reopened.try_iter().map(said).collect()
    }

    /// The sessions whose logs the window has had read since this
    /// was last read, by id, each time it asked apart.
    fn recalls(&self) -> Vec<String> {
        let named = |mut sessions: Vec<String>| {
            sessions.sort_unstable();
            sessions.join(" ")
        };
        self.recalled.try_iter().map(named).collect()
    }

    /// What the window has had the node asked of the cells with
    /// no log here since this was last read, each ask apart.
    fn asks_afar(&self) -> Vec<far::Ask> {
        self.asked_afar.try_iter().collect()
    }

    /// How many times the window has asked the node for every
    /// cell's lines since this was last read.
    fn gathers(&self) -> usize {
        self.gathered.try_iter().count()
    }

    /// How many times the window has asked the node how its
    /// sessions stand since this was last read.
    fn states(&self) -> usize {
        self.weighed.try_iter().count()
    }

    /// The cells whose waits the window has asked the node for
    /// since this was last read, by address, each ask apart.
    fn read(&self) -> Vec<String> {
        let named = |asked| match asked {
            Asked::Waits(wants) => wants
                .iter()
                .map(|want| want.address.as_str())
                .collect::<Vec<&str>>()
                .join(" "),
            Asked::Join(_) => "a cell".to_owned(),
            Asked::Lines => "every cell's lines".to_owned(),
            Asked::States => "every session's state".to_owned(),
        };
        self.read.try_iter().map(named).collect()
    }

    /// The node's answer to the waits last asked for: since when
    /// each cell named has waited, the others saying no time.
    fn waits(&mut self, since: &[(&str, &str)]) {
        let asked = cells::wants(&self.window.held);
        let since = since
            .iter()
            .map(|(address, since)| ((*address).to_owned(), (*since).to_owned()))
            .collect();
        let answered = Answered::Waited(asked, Some(since));
        self.window.hear(Told::Reach(answered)).expect("it hears");
    }
}

/// The gate, the mirror and the rooms as the node says them, each
/// having last taken a turn at `minute`.
fn all_turned(minute: u8) -> [Value; 3] {
    [
        turned("GATE01", "Gate on a Room", "moving", minute),
        turned("MIRROR", "The Mirror Builds", "needs-you", minute),
        turned("ROOMS1", "Rooms Link to Rooms", "moving", minute),
    ]
}

/// An ask of the node as its words and then its sessions.
fn afar(ask: &far::Ask) -> String {
    let ids: Vec<&str> = ask
        .sessions
        .iter()
        .map(|sought| sought.id.as_str())
        .collect();
    format!("{}: {}", ask.words.join(" "), ids.join(" "))
}

/// The window's rows as the float over them reads, without the
/// six squares of the cell that show at its left in a window of
/// sixty.
fn floated(opened: &Opened) -> Vec<String> {
    let within = |row: &String| {
        let within: String = row.chars().skip(6).collect();
        within.trim().to_owned()
    };
    opened.rows().iter().map(within).collect()
}

/// The float's title, with how many rows it lists, and the row
/// its choice rests on.
fn outlined(opened: &Opened) -> (String, String) {
    let rows = floated(opened);
    let caret = opened.window.frame().caret.expect("a caret");
    let titled = rows.iter().find(|row| row.starts_with("Outline  "));
    let chosen = rows[usize::from(caret.row)].clone();
    (titled.cloned().unwrap_or_default(), chosen)
}

/// Says a key to the window as its terminal's reader does, for
/// its loop to hear.
fn strikes(opened: &Opened, code: KeyCode, modifiers: KeyModifiers) {
    let key = Event::Key(KeyEvent::new(code, modifiers));
    let struck = Told::Terminal(key, Instant::now());
    opened.window.tell.send(struck).expect("the window listens");
}

/// Says to the window that its terminal took the last frame.
fn takes(opened: &Opened) {
    let took = Told::Took(Ok(()));
    opened.window.tell.send(took).expect("the window listens");
}

/// One turn of the window's loop, and how it ended there.
fn turns(frames: &mut Frames, opened: &mut Opened) -> Option<Ended> {
    let mut shown = String::new();
    frames
        .turn(&mut opened.window, &opened.told, &mut shown)
        .expect("it hears")
}

/// A window whose terminal takes each part of what it's handed
/// only when the test says so, as the slowest would.
struct Parked {
    window: Window<Handed>,
    told: Receiver<Told>,
    /// Each part the terminal was given, as it's given.
    parts: Receiver<Vec<u8>>,
    /// Says the terminal took the part it was given last.
    takes: Sender<()>,
    _asked: Receiver<Asked>,
}

impl Parked {
    /// Hears the cell until the window reads `wanted` and the
    /// cell has said nothing more for a moment.
    fn until_quiet(&mut self, wanted: &str) {
        let started = Timed::start();
        loop {
            let frame = self.window.frame();
            let reads = (0..frame.rows).any(|row| frame.row_text(row).contains(wanted));
            match self.told.recv_timeout(Duration::from_millis(100)) {
                Ok(told) => {
                    self.window.hear(told).expect("it hears");
                }
                Err(_) if reads => return,
                Err(_) => {}
            }
            assert!(
                started.within(PATIENCE),
                "the window never read {wanted:?}: it {}",
                started.said(PATIENCE)
            );
        }
    }

    fn strikes(&self, code: KeyCode, modifiers: KeyModifiers) {
        let key = Event::Key(KeyEvent::new(code, modifiers));
        let struck = Told::Terminal(key, Instant::now());
        self.window.tell.send(struck).expect("the window listens");
    }

    /// One turn of the window's loop, and how it ended there.
    fn turns(&mut self, frames: &mut Frames) -> Option<Ended> {
        let mut shown = String::new();
        frames
            .turn(&mut self.window, &self.told, &mut shown)
            .expect("it hears")
    }

    /// The next part the terminal is given.
    fn given(&self) -> Vec<u8> {
        handed::tests::given(&self.parts)
    }

    /// Says the terminal took the part it was given last.
    fn takes(&self) {
        self.takes.send(()).expect("the thread listens");
    }

    /// Takes each part the terminal is given until what it has
    /// taken ends as `ends`, and gives all of it.
    fn takes_until(&self, ends: &[u8]) -> Vec<u8> {
        let mut whole = Vec::new();
        while !whole.ends_with(ends) {
            whole.extend(self.given());
            self.takes();
        }
        whole
    }
}

/// Hears the node say cells changed, each mended into what's held.
fn node_says(opened: &mut Opened, cells: &[Value]) {
    let heard = Told::Node(Heard::Answer(json!({"changed": cells})));
    opened.window.hear(heard).expect("it hears");
}

/// Types a line on the command line and runs it, the keys the
/// window's already.
fn runs(opened: &mut Opened, line: &str) {
    opened.type_in(&format!(":{line}"));
    opened.press(KeyCode::Enter, KeyModifiers::NONE);
}

/// Hears the node join the cell a command asked for, and holds the
/// window to it with the keys still the window's.
fn asked_for_and_shown(opened: &mut Opened, address: &str) {
    assert_eq!(opened.asked(), [format!("join {address}")]);
    let script = format!("echo at {address}; sleep 30");
    opened.hears_joined(address, &script);
    opened.until(&format!("at {address}"));
    shows_in_normal(opened, address);
}

/// Makes buffers of the cells at `addresses` by opening each with
/// `:e`, in that order, after the gate the window opened on, and
/// goes back to the gate, the first buffer.
fn buffered(opened: &mut Opened, addresses: &[&str]) {
    for address in addresses {
        runs(opened, &format!("e {address}"));
        asked_for_and_shown(opened, address);
    }
    runs(opened, "b 1");
    asked_for_and_shown(opened, "GATE01");
}

/// A window on the gate with the keys its own, the node holding
/// four cells: the mirror, which needs him, and three that have
/// taken turns, the lanes last, the rooms before them and the gate
/// before those, which isn't how their names would place them.
fn among_turns() -> Opened {
    let mut opened = opened_in("echo ready; sleep 30", (60, 15));
    opened.until("ready");
    let turns = [
        turned("GATE01", "Gate on a Room", "moving", 10),
        turned("ROOMS1", "Rooms Link to Rooms", "moving", 20),
        turned("NEARBY", "lanes Are Woven", "quiet", 30),
    ];
    node_says(&mut opened, &turns);
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    opened
}

/// A start on this machine, present as `address` where the node
/// said so.
fn started(address: Option<&str>) -> Started {
    Started {
        machine: "kestrel".to_owned(),
        held: "fc4a5671".to_owned(),
        address: address.map(str::to_owned),
    }
}

/// Hears what became of work he said to start from the gate.
fn hears_sprouted(opened: &mut Opened, started: Result<Started, Vec<String>>) {
    let gate = cells::at(&opened.window.held, "GATE01").expect("it's held");
    let asked = Sprout {
        words: "mend it".to_owned(),
        place: None,
    };
    let heard = Told::Reach(Answered::Sprouted(Box::new(gate), asked, None, started));
    opened.window.hear(heard).expect("it hears");
}

/// A window with the keys its own, the node holding three cells
/// more than the gate and the mirror: two whose names begin alike,
/// and one whose name begins with a word the gate's ends with.
fn among_lanes() -> Opened {
    let mut opened = opened_in("echo ready; sleep 30", (60, 15));
    opened.until("ready");
    let more = [
        says("NEARBY", "lanes Are Woven", "quiet"),
        says("LANES2", "Lanes", "quiet"),
        says("ROOM07", "Room 7 Holds", "quiet"),
    ];
    node_says(&mut opened, &more);
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    opened
}

/// A window on the rooms, the second of its two buffers, whose
/// join ends with `code` once it's told to go on.
fn on_rooms_that_end_with(code: u8) -> Opened {
    let mut opened = among_turns();
    buffered(&mut opened, &["ROOMS1"]);
    runs(&mut opened, "b 2");
    assert_eq!(opened.asked(), ["join ROOMS1"]);
    let script = format!("echo rooms again; read -r go; exit {code}");
    opened.hears_joined("ROOMS1", &script);
    opened.until("rooms again");
    opened
}

/// Holds the window to the cell at `address`, whatever is said
/// over it.
fn shows_the_cell(opened: &Opened, address: &str) {
    assert_eq!(
        opened.window.cell.address, address,
        "another cell is the one shown"
    );
}

/// Hears the node join the cell a key over a list asked for, and
/// holds the window to it with the keys the window's. A list
/// left tells the node too that no row of it is looked at.
fn left_the_list_for(opened: &mut Opened, address: &str) {
    let asked = opened.asked();
    assert!(asked.contains(&format!("join {address}")), "{asked:?}");
    let script = format!("echo at {address}; sleep 30");
    opened.hears_joined(address, &script);
    opened.until(&format!("at {address}"));
    shows_in_normal(opened, address);
}

/// Holds the command line to what's written on it with no menu
/// over it. A note made as a command is typed is said nowhere:
/// the row under the line is what's typed, and the line's right
/// is what it is in Normal.
fn written_alone(opened: &Opened, written: &str) {
    let rows = opened.rows();
    let (line, under) = (&rows[13], &rows[14]);
    let menu = opened.window.modes.suggested();
    assert_eq!(*under, format!(":{written}"), "what's written");
    assert!(menu.is_none(), "{line:?} lies under {menu:?}");
}

/// Holds the command line to what's written on it and the menu
/// over it to the row chosen of those offered, which `said`
/// names with its place among them, as `Lanes · 1 of 2`.
fn written_and_said(opened: &Opened, written: &str, said: &str) {
    let under = under(opened);
    assert_eq!(under, format!(":{written}"), "what's written");
    let (name, place) = said.rsplit_once(" \u{b7} ").unwrap_or(("", said));
    let counted = place
        .split_once(" of ")
        .and_then(|(nth, many)| Some((nth.parse::<usize>().ok()?, many.parse::<usize>().ok()?)));
    let menu = opened.window.modes.suggested();
    let (nth, many) = counted.expect("a place among those offered");
    let menu = menu.expect("a menu over the line");
    let chosen = menu.chosen.map(|at| (at + 1, menu.rows[at].about.as_str()));
    assert_eq!(
        (chosen, menu.rows.len()),
        (Some((nth, name)), many),
        "the row chosen over :{written}"
    );
}

fn lists(opened: &Opened, title: &str, count: &str) -> bool {
    opened.rows().iter().any(|row| {
        let row = row.trim();
        row.starts_with(&format!("{title} ")) && row.ends_with(count)
    })
}

/// The row over the window's line that holds `name`, or nothing.
fn row_of(opened: &Opened, name: &str) -> String {
    let rows = opened.rows();
    let over = &rows[..rows.len().saturating_sub(2)];
    let found = over.iter().find(|row| row.contains(name));
    found.cloned().unwrap_or_default()
}

/// What the window hears as the opener handed the page at
/// `target` ends: how it `went`, how the copier of its whole file
/// ended where that is why, and why no copy was made where the
/// words its look carried opened in a copy's place.
fn page_ended(
    target: &str,
    went: Result<(), String>,
    code: Option<i32>,
    uncopied: Option<&str>,
) -> Told {
    let (target, uncopied) = (target.to_owned(), uncopied.map(str::to_owned));
    Told::Opened(Pointed::Page(opener::Opened {
        target,
        went,
        code,
        uncopied,
    }))
}

/// Holds the line to a note of these parts.
fn notes(opened: &Opened, parts: &[&str]) {
    let note = opened.window.modes.note.as_deref().unwrap_or_default();
    assert_eq!(note, parts, "the line says something else");
}

/// A cell as the node says one that needs him or doesn't.
fn says(address: &str, name: &str, standing: &str) -> Value {
    json!({"key": format!("cell:{address}"), "kind": "cell", "type": "session",
        "name": address, "title": format!("\u{3c0} - {name} - world"), "id": address,
        "standing": standing})
}

/// A cell as the node says one that last took a turn at a minute
/// of the fourth hour of a day.
fn turned(address: &str, name: &str, standing: &str, minute: u8) -> Value {
    let mut said = says(address, name, standing);
    said["usage"] = json!({"last_turn": format!("2026-12-07T04:{minute:02}:00.000Z")});
    said
}

/// A cell that says the one line it read.
const ONCE: &str = "echo ready; read -r a; echo got [$a]; sleep 30";

/// Types `words` and Return as a terminal that read them at `at`.
fn typed_at(opened: &mut Opened, words: &str, at: Instant) {
    for letter in words.chars() {
        opened.pressed_at(KeyCode::Char(letter), at);
    }
    opened.returns(at);
}

/// What a window on the gate opens on that keeps where he was
/// under a state folder of the test's own, and that folder.
fn keeping(test: &str, script: &str, came: Came) -> (Opens, State) {
    let state = State::of(&format!("window-{test}"));
    let opens = Opens {
        last: state.last("home"),
        ..opens_on(script, came)
    };
    (opens, state)
}

/// The cell the realm's next bare portal would read as where he
/// was.
fn kept_under(state: &State) -> Option<String> {
    state.last("home").read()
}

/// What a window on the gate opens on that says the cell it shows
/// under a runtime folder of the test's own, in a terminal of
/// process 4242, and that folder.
fn showing(test: &str, script: &str, came: Came) -> (Opens, State) {
    let state = State::of(&format!("window-{test}"));
    let folder = state.0.to_str().expect("a folder named in letters");
    let shows = Shows::of(|name| match name {
        "XDG_RUNTIME_DIR" => Some(folder),
        "KITTY_PID" => Some("4242"),
        _ => None,
    });
    let opens = Opens {
        shows,
        ..opens_on(script, came)
    };
    (opens, state)
}

/// The cell the file `name` says a portal shows, or none where
/// there's no such file.
fn shown_under(state: &State, name: &str) -> Option<String> {
    let said = std::fs::read_to_string(state.0.join("portal/shows").join(name)).ok()?;
    let (cell, pid) = said.trim_end().split_once(' ').expect("two words");
    assert_eq!(pid, std::process::id().to_string(), "the portal's own");
    Some(cell.to_owned())
}

/// An instant of the day the window under test reads the time on,
/// as the waits keep one.
fn since(time: &str) -> String {
    format!("2026-12-08T{time}.000000000")
}

/// The page the looks of `looks_at_the_plan` point at.
const PLAN: &str = "https://tern.example/plan";

/// What the node says its sessions point him at: each by its
/// key, a look at the plan that offers the choices beside it.
fn looks_at_the_plan(said: &[(&str, &Value)]) -> Told {
    let wants = |choices: &Value| {
        let look = json!({"title": "A look", "target": PLAN});
        json!({"kind": "look", "since": "2026-12-08T11:00:00Z",
            "ask": {"look": look, "choices": choices, "raised": 2}})
    };
    let session = |(key, choices): &(&str, &Value)| json!({"key": key, "wants": wants(choices)});
    Told::Reach(Answered::Lines(Some(said.iter().map(session).collect())))
}

/// The address of the cell whose session a look's answer tells.
fn to(tell: Tell) -> String {
    tell.answer.address
}

impl Opened {
    /// Hears what the cell says until the window has written
    /// `wanted` to its terminal, and gives everything written.
    fn until_written(&mut self, wanted: &str) -> String {
        let started = Timed::start();
        loop {
            let window = &self.window;
            let written = [&window.out[..], &window.aside[..]].concat();
            let written = String::from_utf8_lossy(&written).into_owned();
            if written.contains(wanted) {
                return written;
            }
            assert!(
                started.within(PATIENCE),
                "{wanted:?} never reached the terminal: {written:?}: it {}",
                started.said(PATIENCE)
            );
            if let Ok(told) = self.told.recv_timeout(Duration::from_millis(100)) {
                self.window.hear(told).expect("it hears");
            }
        }
    }
}

impl Opened {
    /// Has the mouse do `kind` at the fifth column of a row, as the
    /// window's terminal says it.
    fn points(&mut self, kind: MouseEventKind, row: u16) {
        let mouse = MouseEvent {
            kind,
            column: 4,
            row,
            modifiers: KeyModifiers::NONE,
        };
        let pointed = Told::Terminal(Event::Mouse(mouse), Instant::now());
        let ended = self.window.hear(pointed).expect("it hears");
        assert_eq!(ended, None, "{kind:?} ended the window");
    }
}

/// The squares of the cell a search has lit, each by its column
/// and row. The window here has no theme to light them from, so
/// each is drawn with its own colours swapped.
fn lit(opened: &Opened) -> Vec<(u16, u16)> {
    let frame = opened.window.frame();
    let squares = (0..7).flat_map(|row| (0..frame.columns).map(move |column| (column, row)));
    squares
        .filter(|(column, row)| frame.get(*column, *row).style.looks.has(Looks::INVERSE))
        .collect()
}

/// The line's left, where a mode is named, and what's first at its right, before
/// the counts: how much is selected or which match the cursor is on,
/// where his editor's line says them.
fn sides(line: &str) -> (&str, &str) {
    let right = at_right(line);
    let first = right.split_once("  ").map_or(right, |(first, _)| first);
    (at_left(line), first)
}

/// The same in a window `columns` wide, whose line has the room
/// to say a note whole.
fn over_three_cells_in(columns: u16) -> (Opened, u16) {
    let mut opened = opened_in("echo ready; sleep 30", (columns, 25));
    opened.until("ready");
    node_says(&mut opened, &all_turned(10));
    opened.finds();
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    let first = opened.rested_on();
    assert!(
        first.contains("The Mirror Builds"),
        "not the mirror: {first}"
    );
    let top = opened.window.frame().caret.expect("a caret").row;
    (opened, top)
}

/// The rows of the finder's list drawn with a look, counted down
/// from `top`, the row its first is on.
fn rows_looking(opened: &Opened, top: u16, look: Looks) -> Vec<u16> {
    let frame = opened.window.frame();
    let has =
        |row: u16| (0..frame.columns).any(|column| frame.get(column, row).style.looks.has(look));
    (top..frame.rows - 1)
        .filter(|row| has(*row))
        .map(|row| row - top)
        .collect()
}

/// A session here that works in a worktree named for `address`,
/// under no fence.
fn works_here(address: &str) -> Value {
    let folder = format!("/home/kestrel/work/trees/{}", address.to_lowercase());
    json!({"here": true, "presence": {"cwd": folder, "fence": "none"}})
}

/// That session as its record says it ran under `fence`.
fn fenced(address: &str, fence: &Value) -> Value {
    let mut session = works_here(address);
    session["presence"]["fence"] = fence.clone();
    session
}

/// Hears the terminal lose the focus at `at`.
fn left_at(opened: &mut Opened, at: Instant) {
    let left = Told::Terminal(Event::FocusLost, at);
    let ended = opened.window.hear(left).expect("it hears");
    assert_eq!(ended, None, "losing the focus ended the window");
}

/// Wakes the window at `at`, and gives how that ended it.
fn woken_at(opened: &mut Opened, at: Instant) -> Option<Ended> {
    opened.window.hear(Told::Woke(at)).expect("it hears")
}

/// Holds the window to staying a minute after `at`, away since
/// `lost`, and moves `at` there.
fn stays(opened: &mut Opened, lost: Instant, at: &mut Instant, by: &str) {
    left_at(opened, lost);
    *at += Duration::from_secs(60);
    assert_eq!(woken_at(opened, *at), None, "it began again {by}");
}

/// A window on the gate, the keys its own, whose records are
/// written by a shell's script in the place of the program that
/// reads a log: the session's id is the script's first word.
fn recorded_by(cell: &str, record: &str) -> Opened {
    let mut opened = opened_in(cell, (60, 15));
    opened.until("the gate");
    opened.window.recorded.program = ["sh", "-c", record, "sh"].map(str::to_owned).to_vec();
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    opened
}

/// Runs `:Record` and hears the record until it's shown.
fn records(opened: &mut Opened) {
    runs(opened, "Record");
    let (rows, ended) = opened.until("all said in s1");
    assert_eq!(ended, None, "the record ended the window");
    let gate = rows.iter().any(|row| row.contains("the gate"));
    assert!(!gate, "the cell is shown with its record: {rows:?}");
}

/// Holds the window to the gate's own screen with no record over
/// it, as it's heard next.
fn back_at_the_gate(opened: &mut Opened, by: &str) {
    let (rows, ended) = opened.until("the gate");
    assert_eq!(ended, None, "{by} ended the window");
    let record = rows.iter().any(|row| row.contains("all said in"));
    assert!(!record, "{by} left the record shown: {rows:?}");
    assert_eq!(opened.window.record_says(), None, "{by} kept a record");
}

/// How often each read asked of the clipboard since the last
/// look wants its words, each asked for the gate by the desk's
/// reader.
fn put(opened: &Opened) -> Vec<u32> {
    let asked = opened.copied.try_iter();
    let times = asked.map(|ask| {
        assert_eq!((ask.with, &*ask.address), ("reads-it", "GATE01"), "asked");
        ask.times
    });
    times.collect()
}
