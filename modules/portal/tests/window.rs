//! The portal as Joel runs it: the command itself, on a pseudo-terminal,
//! against a node standing in and a cell that is a shell. What's read is
//! the screen a terminal would show, held as the portal holds a cell's.
//!
//! Long because every case here runs the one command on the one
//! pseudo-terminal harness, which no other test file uses: kept in
//! `support` it would be dead code to the files that share that.

mod support;

use std::cell::{Cell, RefCell};
use std::io::{Read, Write};
use std::os::unix::net::{UnixDatagram, UnixListener};
use std::process::{Command, Stdio};
use std::sync::mpsc::{self, Receiver};
use std::time::Duration;

use alacritty_terminal::event::Event as Said;
use alacritty_terminal::term::TermMode;
use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
use portal::cell::{Joined, Size};
use portal::frame::Frame;
use portal::keys;
use serde_json::json;
use support::{Folder, StandIn, cell, start};
use test_pace::Timed;

const PORTAL: &str = env!("CARGO_BIN_EXE_portal");
/// A terminal's eighty by twenty-four over the row under the line,
/// so the line is the row it was: the twenty-fourth.
const SIZE: Size = Size {
    columns: 80,
    rows: 25,
    square: (0, 0),
};
/// How long an idle host may take over any one step.
const PATIENCE: Duration = Duration::from_secs(10);
/// Longer than the half second in which a key counts as typed before
/// Joel could have read what the window had just shown.
const READ: Duration = Duration::from_millis(700);
/// The title the terminal has before the portal runs in it, set by the
/// shell the portal is run from as a person's shell sets one.
const ITS_OWN: &str = "before the portal";

/// The mode the portal's line names, in the three capitals it names
/// every mode in. The mode opens the line, on the row's first
/// square, and a square or the row's end follows it. A screen not
/// drawn yet names no mode, and nor does the line under the finder.
fn mode_named(line: &str) -> Option<&'static str> {
    let word = line.split(' ').next().unwrap_or_default();
    ["NOR", "INS", "VIS", "V-L", "CMD"]
        .into_iter()
        .find(|mode| *mode == word)
}

/// Whether the portal's line reads as Normal's: it names that mode.
fn names_normal(line: &str) -> bool {
    mode_named(line) == Some("NOR")
}

/// Whether the screen reads as Normal's, which its line alone says:
/// over a command, a search or a place typed on the row under it the
/// line names that mode in Normal's stead.
fn in_normal(rows: &[String]) -> bool {
    names_normal(&rows[23])
}

#[test]
fn normal_is_told_from_a_mode_named_and_from_what_is_typed_under_the_line() {
    let screen = |line: &str, under: &str| {
        let mut rows = vec![String::new(); 25];
        rows[23] = line.to_owned();
        rows[24] = under.to_owned();
        rows
    };
    let counted = format!("NOR{}\u{25cf} 1", " ".repeat(72));
    for (line, under) in [
        ("NOR", ""),
        ("NOR 3 lines back", "2 lines yanked"),
        (counted.as_str(), ""),
    ] {
        assert!(
            in_normal(&screen(line, under)),
            "{line:?} over {under:?} doesn't read as Normal"
        );
    }
    for (line, under) in [
        ("INS", ""),
        ("VIS", ""),
        ("V-L  2 lines", ""),
        ("CMD", ":q"),
        ("CMD", "/gate"),
        ("CMD", "in: core.nix"),
        // One that only opens as Normal's does isn't Normal's.
        ("NORTH", ""),
    ] {
        assert!(
            !in_normal(&screen(line, under)),
            "{line:?} over {under:?} reads as Normal"
        );
    }
    // No mode is named on a screen not drawn yet or under the
    // finder, whatever the line says there.
    let unnamed = format!("{}\u{25cf} 1", " ".repeat(75));
    for line in ["", "3 lines back", &unnamed] {
        assert_eq!(mode_named(line), None, "{line:?} names a mode");
    }
}

/// The portal running in a terminal of the test's own.
struct Running {
    terminal: Joined,
    said: Receiver<Said>,
    /// The title the terminal has now, as it last said.
    title: RefCell<Option<String>>,
    /// The code the portal's shell ended with, once it has.
    code: Cell<Option<i32>>,
    /// Whether that shell has ended, and whether the terminal has
    /// since said all it had to say.
    went: Cell<bool>,
    closed: Cell<bool>,
    node: StandIn,
    /// Its home, which holds no theme unless the test gave it one, so
    /// it draws by what terminals agree on.
    home: Folder,
}

/// Runs `portal gate room` against a node whose one session's cell is
/// held, and joined by a shell running `script`.
fn running(script: &str) -> Running {
    opened(
        json!({"key": "session:id-GATE01", "held": "h1", "here": true,
        "attach": ["sh", "-c", script]}),
    )
}

/// What stands in for `mycelium` on the portal's path: it says the words
/// it was run with, the socket's own as whether it is the one the portal
/// was given, and stays as a join does.
const MYCELIUM: &str = "#!/bin/sh
printf '%s\\n' \"$1\" \"$3\" \"$4\" \"$5\" \"$6\"
[ \"$2\" = \"$SOCKET_GIVEN\" ] && echo the socket it was given
sleep 300
";

/// What stands in for the desktop's shell on the portal's path, as
/// `qs`: it keeps the words it was told in the home, a line each time
/// it is run, and answers that it heard, as the shell does.
const SHELL: &str = "#!/bin/sh
printf '%s\\n' \"$*\" >> \"$HOME/told\"
echo heard
";

/// Runs `portal gate room` against a node whose one session's record is
/// `session`, in a home with no theme.
fn opened(session: serde_json::Value) -> Running {
    opened_in(session, None)
}

/// Runs it in a home whose theme is `theme`, where it's given one.
fn opened_in(session: serde_json::Value, theme: Option<&serde_json::Value>) -> Running {
    let cells = json!([
        cell("GATE01", "π - Gate on a Room - core.nix", "moving"),
        cell("MIRROR", "π - The Mirror Builds - world", "quiet"),
    ]);
    asked(&["gate", "room"], cells, session, theme)
}

/// Runs `portal` with `named` for the cell it's to open, against a node
/// that holds `cells` and says `session` of each one's session, in a
/// terminal that names itself as Joel's does.
fn asked(
    named: &[&str],
    cells: serde_json::Value,
    session: serde_json::Value,
    theme: Option<&serde_json::Value>,
) -> Running {
    asked_in("xterm-kitty", named, cells, session, theme)
}

/// Runs it in a terminal that names itself `term`.
fn asked_in(
    term: &str,
    named: &[&str],
    cells: serde_json::Value,
    session: serde_json::Value,
    theme: Option<&serde_json::Value>,
) -> Running {
    let (node, home) = at_home(cells, session, theme);
    let socket = node.socket.display().to_string();
    let words = [&["--socket", &socket][..], named].concat();
    started(term, &words, node, home)
}

/// A node that holds `cells` and says `session` of each one's session,
/// and a home for the portal to run in: it holds the stand-ins for
/// `mycelium` and the desktop's shell, a theme where the test gave
/// one, and a runtime folder with the node's socket in it as the
/// harbour realm's.
fn at_home(
    cells: serde_json::Value,
    session: serde_json::Value,
    theme: Option<&serde_json::Value>,
) -> (StandIn, Folder) {
    let node = start(cells, session);
    let home = Folder::new();
    let realms = home.0.join("run/mycelium");
    std::fs::create_dir_all(&realms).expect("a folder for the realm's socket");
    std::os::unix::fs::symlink(&node.socket, realms.join("harbour.sock"))
        .expect("the realm's socket");
    if let Some(theme) = theme {
        let account = home.0.join(".config/jitsusama");
        std::fs::create_dir_all(&account).expect("a folder for the theme");
        std::fs::write(account.join("theme.json"), theme.to_string()).expect("the theme written");
    }
    let tools = home.0.join("bin");
    std::fs::create_dir(&tools).expect("a folder for the stand-in");
    for (name, script) in [("mycelium", MYCELIUM), ("qs", SHELL)] {
        stands_in(&home, name, script);
    }
    (node, home)
}

/// Puts `script` on the portal's path as `name`, in the home's own
/// folder of programs. A shell writes it, so the file is never open
/// for writing in this process, where a join another test starts
/// just then could take the open file with it and have the stand-in
/// refused as busy.
fn stands_in(home: &Folder, name: &str, script: &str) {
    let written = Command::new("sh")
        .args([
            "-c",
            "printf '%s' \"$1\" > \"$2\" && chmod 755 \"$2\"",
            "sh",
        ])
        .arg(script)
        .arg(home.0.join("bin").join(name))
        .status()
        .expect("a shell to write the stand-in");
    assert!(written.success(), "the stand-in for {name} wasn't written");
}

/// Runs `portal` with `named` in a home `at_home` made, in the harbour
/// realm, whose node it reaches by the realm where the words name no
/// socket.
/// The name of the socket, in the test's runtime folder, that stands
/// in for the journal's.
const JOURNAL: &str = "journal";

/// The name of the socket, in the test's runtime folder, that the
/// terminal standing in says its kitty listens on. Nobody listens there
/// but in the case that stands a kitty in (`kitty_in`), so no case asks
/// anything of a kitty these cases are run in.
const KITTY: &str = "kitty";

/// What a command a pi session ran carries in its environment, and
/// so these cases too where a session runs them.
const A_SESSION_S: [&str; 3] = ["PI_BASH_CALL", "SUBAGENT_SUPERVISOR", "SUBAGENT_RUN_ID"];

fn started(term: &str, named: &[&str], node: StandIn, home: Folder) -> Running {
    started_as(PORTAL, term, named, node, home)
}

/// Runs it so by the file `program`, which is the portal built here
/// or a link to it under its other name.
fn started_as(program: &str, term: &str, named: &[&str], node: StandIn, home: Folder) -> Running {
    let runtime = home.0.join("run");
    let tools = home.0.join("bin");
    let path = std::env::var("PATH").expect("a path to find a shell on");
    // The shell the portal runs under titles the terminal first. Once
    // the portal has gone, it says whether the terminal reads a line at
    // a time and echoes again, as one given back does, and ends as the
    // portal did.
    let after = format!(
        "printf '\\033]0;{ITS_OWN}\\007'; \"$@\"; code=$?; stty -a | tr ' ;' '\\n\\n' \
        | grep -x -e icanon -e echo | tr '\\n' ' '; exit $code"
    );
    let words: Vec<String> = [
        "sh",
        "-c",
        &after,
        "sh",
        "env",
        // A session that runs these cases marks all it starts, and the
        // portal opens no cell of its choosing for one: here it's run
        // as Joel runs it.
        "-u",
        A_SESSION_S[0],
        "-u",
        A_SESSION_S[1],
        "-u",
        A_SESSION_S[2],
        &format!("HOME={}", home.0.display()),
        &format!("PATH={}:{path}", tools.display()),
        &format!("SOCKET_GIVEN={}", node.socket.display()),
        "MYCELIUM_REALM=harbour",
        // The app id its window goes by, as the sessions' kitty gives
        // one it opens.
        "MYCELIUM_APP_ID=pi-session.0check",
        "XDG_CONFIG_HOME=",
        // What the portal keeps is kept under the test's own home, and
        // the realm's socket is looked for there.
        "XDG_STATE_HOME=",
        "AGENTS_RUNTIME_DIR=",
        &format!("XDG_RUNTIME_DIR={}", runtime.display()),
        // What the portal says of itself goes to a socket of the
        // test's own, never to the journal of the machine it runs on.
        &format!("PORTAL_JOURNAL={}", runtime.join(JOURNAL).display()),
        // The kitty it runs in, as kitty names its socket and the
        // window to every program in one.
        &format!("KITTY_LISTEN_ON=unix:{}", runtime.join(KITTY).display()),
        "KITTY_WINDOW_ID=7",
        &format!("TERM={term}"),
        program,
    ]
    .into_iter()
    .chain(named.iter().copied())
    .map(str::to_owned)
    .collect();
    let (tell, said) = mpsc::channel();
    let terminal = Joined::start(&words, SIZE, move |event| {
        let _ = tell.send(event);
    })
    .expect("the portal starts");
    Running {
        terminal,
        said,
        title: RefCell::new(None),
        code: Cell::new(None),
        went: Cell::new(false),
        closed: Cell::new(false),
        node,
        home,
    }
}

impl Running {
    /// Runs `portal` again with `words`, in the home and against the
    /// node of this run, which has ended.
    fn again(self, words: &[&str]) -> Self {
        started("xterm-kitty", words, self.node, self.home)
    }

    /// Takes the keys from the cell and closes the window by `:q`.
    fn closes(&self) {
        self.press(KeyCode::Esc, KeyModifiers::NONE);
        self.until("normal mode named", in_normal);
        self.type_in(":q");
        self.until("the command typed", |rows| rows[24] == ":q");
        self.press(KeyCode::Enter, KeyModifiers::NONE);
        assert_eq!(self.ended(), Some(0), "closing it isn't a failure");
    }

    /// What the shell standing in was told, a line each time, which
    /// is whole once the portal has ended.
    fn told(&self) -> String {
        std::fs::read_to_string(self.home.0.join("told")).unwrap_or_default()
    }

    /// What the terminal says next, where it says anything within a
    /// moment, with the title it's left with kept, and how the portal
    /// ended, whichever wait hears of it.
    fn hears(&self, within: Duration) -> Option<Said> {
        let said = self.said.recv_timeout(within).ok()?;
        match &said {
            Said::Title(title) => *self.title.borrow_mut() = Some(title.clone()),
            Said::ResetTitle => *self.title.borrow_mut() = None,
            Said::ChildExit(status) => {
                self.code.set(status.code());
                self.went.set(true);
            }
            Said::Exit => self.closed.set(true),
            _ => {}
        }
        Some(said)
    }

    fn rows(&self) -> Vec<String> {
        let mut frame = Frame::new(SIZE.columns, SIZE.rows);
        self.terminal.draw(&mut frame);
        (0..SIZE.rows).map(|row| frame.row_text(row)).collect()
    }

    /// Waits until the screen reads as `reads` says it should.
    fn until(&self, what: &str, reads: impl Fn(&[String]) -> bool) -> Vec<String> {
        let started = Timed::start();
        loop {
            let rows = self.rows();
            if reads(&rows) {
                return rows;
            }
            assert!(
                started.within(PATIENCE),
                "the screen never showed {what}: {rows:#?}: it {}",
                started.said(PATIENCE)
            );
            // What the portal asks of its terminal is answered, as a
            // terminal answers it.
            if let Some(Said::PtyWrite(answer)) = self.hears(Duration::from_millis(50)) {
                self.terminal.write(answer.into_bytes());
            }
        }
    }

    /// Waits until the node standing in counts `open` watches of a
    /// session, answering what the portal asks of its terminal
    /// meanwhile.
    fn watches(&self, open: usize, what: &str) {
        let started = Timed::start();
        while self.node.watches().1 != open {
            assert!(
                started.within(PATIENCE),
                "{what}: it {}",
                started.said(PATIENCE)
            );
            if let Some(Said::PtyWrite(answer)) = self.hears(Duration::from_millis(50)) {
                self.terminal.write(answer.into_bytes());
            }
        }
    }

    /// Waits until the portal asks of its terminal what `asks` knows,
    /// answering what it asks meanwhile as a terminal does.
    fn until_said(&self, what: &str, asks: impl Fn(&Said) -> bool) {
        let started = Timed::start();
        loop {
            match self.hears(Duration::from_millis(50)) {
                Some(said) if asks(&said) => return,
                Some(Said::PtyWrite(answer)) => self.terminal.write(answer.into_bytes()),
                _ => {}
            }
            assert!(
                started.within(PATIENCE),
                "the terminal was never asked for {what}: it {}",
                started.said(PATIENCE)
            );
        }
    }

    /// Lets what the window has just shown be read: waits out the time
    /// in which a key counts as typed before it could have been,
    /// answering the terminal meanwhile, and says whether the portal
    /// ended in it.
    fn read(&self) -> bool {
        let started = Timed::start();
        while started.within(READ) && !self.went.get() {
            if let Some(Said::PtyWrite(answer)) = self.hears(Duration::from_millis(50)) {
                self.terminal.write(answer.into_bytes());
            }
        }
        self.went.get()
    }

    /// Whether the terminal reads a line at a time and echoes again,
    /// as the shell the portal ran under says once the portal has gone.
    fn given_back(&self) -> bool {
        self.rows().iter().any(|row| row.ends_with("icanon echo"))
    }

    fn press(&self, code: KeyCode, modifiers: KeyModifiers) {
        let key = Event::Key(KeyEvent::new(code, modifiers));
        let bytes = keys::typed(&key, self.terminal.mode()).expect("a key the terminal sends");
        self.terminal.write(bytes);
    }

    fn type_in(&self, words: &str) {
        for letter in words.chars() {
            self.press(KeyCode::Char(letter), KeyModifiers::NONE);
        }
    }

    /// Waits for the portal to end and for everything it wrote to be
    /// on the screen, and gives the code it ended with.
    fn ended(&self) -> Option<i32> {
        let started = Timed::start();
        loop {
            if self.closed.get() {
                return self.code.get();
            }
            self.hears(Duration::from_millis(50));
            assert!(
                started.within(PATIENCE),
                "the portal never ended: {:#?}: it {}",
                self.rows(),
                started.said(PATIENCE)
            );
        }
    }

    /// What the portal took of its terminal and hasn't given back: its
    /// other screen, the keyboard's protocol, pastes and focus said
    /// apart, the cursor, and the title, read once the terminal has
    /// said all it has to say so far.
    fn kept(&self) -> Vec<&'static str> {
        while let Some(said) = self.hears(Duration::ZERO) {
            if let Said::PtyWrite(answer) = said {
                self.terminal.write(answer.into_bytes());
            }
        }
        let titled = self.title.borrow().as_deref() != Some(ITS_OWN);
        let mode = self.terminal.mode();
        [
            (mode.contains(TermMode::ALT_SCREEN), "its other screen"),
            (
                mode.contains(TermMode::DISAMBIGUATE_ESC_CODES),
                "the keyboard's protocol",
            ),
            (mode.contains(TermMode::BRACKETED_PASTE), "a paste's marks"),
            (mode.contains(TermMode::FOCUS_IN_OUT), "word of focus"),
            (!mode.contains(TermMode::LINE_WRAP), "lines unwrapped"),
            (!mode.contains(TermMode::SHOW_CURSOR), "the cursor"),
            (titled, "its title"),
        ]
        .into_iter()
        .filter_map(|(kept, what)| kept.then_some(what))
        .collect()
    }
}

#[test]
fn a_terminal_that_can_t_tell_shift_escape_is_named_the_chord_it_delivers() {
    let cells = json!([cell("GATE01", "π - Gate on a Room - core.nix", "moving")]);
    let session = json!({"key": "session:id-GATE01", "held": "h1", "here": true,
        "attach": ["sh", "-c", "echo the held cell; cat"]});
    let running = asked_in("xterm-256color", &["gate", "room"], cells, session, None);
    let rows = running.until("the cell over the line", |rows| rows[0] == "the held cell");
    assert!(in_normal(&rows), "it didn't open in Normal");
    running.press(KeyCode::Char('i'), KeyModifiers::NONE);
    running.until("the chord named once the cell has the keys", |rows| {
        rows[23] == "INS Ctrl+\\ Ctrl+N normal"
    });
    // Escape stays the cell's there, said back by it, and the keys too.
    running.press(KeyCode::Esc, KeyModifiers::NONE);
    let rows = running.until("Escape said back by the cell", |rows| rows[1] == "^[");
    assert_eq!(rows[23], "INS Ctrl+\\ Ctrl+N normal", "the keys stayed its");
    // And the chord it names is one it takes.
    running.press(KeyCode::Char('\\'), KeyModifiers::CONTROL);
    running.press(KeyCode::Char('n'), KeyModifiers::CONTROL);
    running.until("the line naming Normal", in_normal);
    running.type_in(":q");
    running.press(KeyCode::Enter, KeyModifiers::NONE);
    assert_eq!(running.ended(), Some(0));
}

#[test]
fn it_opens_a_cell_the_full_width_over_its_one_line_and_closes_by_colon_q() {
    let running = running("echo the held cell; cat");
    let rows = running.until("the cell over the line", |rows| rows[0] == "the held cell");
    // It opens with the keys the window's, as a terminal's buffer
    // opens in his editor, the line naming Normal and no cell, and
    // i gives them to the cell.
    assert_eq!(rows[23], "NOR", "the line under the cell as it opens");
    running.press(KeyCode::Char('i'), KeyModifiers::NONE);
    // At rest, with no cell needing him, the line says only the mode,
    // as his editor's names Insert: the cell's own program says which
    // it is and how it stands.
    running.until("the line in Insert", |rows| rows[23] == "INS");

    running.type_in("typed here");
    running.press(KeyCode::Enter, KeyModifiers::NONE);
    running.until("what was typed, said back by the cell", |rows| {
        rows[1] == "typed here" && rows[2] == "typed here"
    });

    running
        .node
        .say
        .send(json!({"changed": [{"key": "cell:MIRROR", "standing": "needs-you"}]}))
        .expect("the stand-in hears");
    // All of the line's right side, after the squares that part its
    // two: nothing of the cell shown is said beside it.
    running.until("a cell elsewhere needing him", |rows| {
        rows[23].ends_with("  \u{25cf} 1")
    });

    // Shift+Escape is the cell's Escape, which says it back as a
    // terminal draws it; Escape stops the typing.
    assert_eq!(
        running.kept(),
        [
            "its other screen",
            "the keyboard's protocol",
            "a paste's marks",
            "word of focus",
            "lines unwrapped",
            "its title"
        ],
        "the window didn't take its terminal whole"
    );
    running.press(KeyCode::Esc, KeyModifiers::SHIFT);
    running.until("Escape going to the cell", |rows| rows[3] == "^[");
    running.press(KeyCode::Esc, KeyModifiers::NONE);
    running.until("Normal named", |rows| names_normal(&rows[23]));
    running.type_in(":q");
    running.until("the command typed", |rows| rows[24] == ":q");
    running.press(KeyCode::Enter, KeyModifiers::NONE);
    assert_eq!(running.ended(), Some(0), "closing it isn't a failure");
    assert_eq!(
        running.kept(),
        [""; 0],
        "closing it kept some of the terminal"
    );
    assert!(
        running.rows().iter().any(|row| row == "icanon echo"),
        "the terminal was left raw: {:#?}",
        running.rows()
    );
}

#[test]
fn alt_n_as_a_terminal_sends_it_opens_the_next_cell_that_needs_him_and_types_into_none() {
    let cells = json!([
        cell("GATE01", "π - Gate on a Room - core.nix", "moving"),
        cell("MIRROR", "π - The Mirror Builds - world", "needs-you"),
    ]);
    let sessions = json!([
        {"key": "session:id-GATE01", "held": "h1", "here": true,
            "attach": ["sh", "-c", "echo the gate; cat"]},
        {"key": "session:id-MIRROR", "held": "h2", "here": true,
            "attach": ["sh", "-c", "echo the mirror; cat"]},
    ]);
    let running = asked(&["gate", "room"], cells, sessions, None);
    running.until("the gate", |rows| rows[0] == "the gate");
    running.press(KeyCode::Char('i'), KeyModifiers::NONE);
    running.until("the gate at rest, and the mirror counted", |rows| {
        rows[0] == "the gate" && rows[23].ends_with("  \u{25cf} 1")
    });
    // The chord as the terminal sends it in the modes the portal
    // asked for, read back by the portal's own reader of its keys.
    running.press(KeyCode::Char('n'), KeyModifiers::ALT);
    let rows = running.until("the mirror, the keys the window's", |rows| {
        rows[0] == "the mirror" && names_normal(&rows[23])
    });
    assert_eq!(rows[1], "", "the chord was typed into the cell it opened");
    // Given the keys, the mirror hears what's typed and nothing from
    // before: its terminal says each line back, and so does `cat`.
    running.press(KeyCode::Char('i'), KeyModifiers::NONE);
    running.type_in("read");
    running.press(KeyCode::Enter, KeyModifiers::NONE);
    running.until("what was typed once it had the keys, and no more", |rows| {
        rows[1] == "read" && rows[2] == "read"
    });
}

/// Whether what the terminal said is that it was titled so.
fn titled(wanted: &'static str) -> impl Fn(&Said) -> bool {
    move |said| matches!(said, Said::Title(title) if title == wanted)
}

#[test]
fn its_terminal_is_titled_by_the_theme_s_mark_and_the_cell_and_gets_its_own_title_back() {
    // A mark of the test's own, the house, so none is spelt here that
    // the theme might change.
    let theme = json!({"marks": {"portal": {"glyph": "\u{2302}", "console": "H"}}});
    let session = json!({"key": "session:id-GATE01", "held": "h1", "here": true,
        "attach": ["sh", "-c", "read -r go; printf '\\033]0;its own\\007'; cat"]});
    let running = opened_in(session, Some(&theme));
    // As it opens, before the cell's program has named anything: the
    // title the node holds for the cell, pi's letter kept.
    let held = titled("\u{2302} π - Gate on a Room - core.nix");
    running.until_said("the title the node holds", held);
    running.press(KeyCode::Char('i'), KeyModifiers::NONE);
    running.press(KeyCode::Enter, KeyModifiers::NONE);
    running.until_said("the cell's own title", titled("\u{2302} its own"));
    running.press(KeyCode::Esc, KeyModifiers::NONE);
    running.type_in(":q");
    running.press(KeyCode::Enter, KeyModifiers::NONE);
    // The title the terminal had before is the one it's given back.
    running.until_said("its title back", titled(ITS_OWN));
    assert_eq!(running.ended(), Some(0), "closing it isn't a failure");
}

/// The kitty the portal runs in, standing in at the socket `started`
/// names in `home`, its files there saying the padding that leaves a
/// window a row more: it gives each thing it is asked, whole, and
/// answers as kitty does each that wants an answer.
fn kitty_in(home: &Folder) -> Receiver<String> {
    let files = home.0.join(".config/kitty");
    std::fs::create_dir_all(&files).expect("a folder for kitty's files");
    std::fs::write(files.join("portal-band"), "2.25").expect("the padding, written");
    let listener = UnixListener::bind(home.0.join("run").join(KITTY)).expect("kitty's socket");
    let (tell, told) = mpsc::channel();
    std::thread::spawn(move || {
        for asking in listener.incoming() {
            let mut asking = asking.expect("kitty's socket takes who asks");
            let mut sent = Vec::new();
            let mut part = [0; 256];
            while !sent.ends_with(b"\x1b\\") {
                match asking.read(&mut part) {
                    Ok(read) if read > 0 => sent.extend_from_slice(&part[..read]),
                    _ => break,
                }
            }
            let sent = String::from_utf8_lossy(&sent).into_owned();
            let answers = sent.contains("\"no_response\":false");
            if tell.send(sent).is_err() {
                return;
            }
            if answers {
                let _ = asking.write_all(b"\x1bP@kitty-cmd{\"ok\":true}\x1b\\");
            }
        }
    });
    told
}

#[test]
fn it_takes_the_band_under_its_window_from_its_kitty_and_gives_it_back_as_it_closes() {
    let cells = json!([cell("GATE01", "π - Gate on a Room - core.nix", "moving")]);
    let session = json!({"key": "session:id-GATE01", "held": "h1", "here": true,
        "attach": ["sh", "-c", "echo the cell; cat"]});
    let (node, home) = at_home(cells, session, None);
    let told = kitty_in(&home);
    let heard = UnixDatagram::bind(home.0.join("run").join(JOURNAL)).expect("a socket to hear on");
    heard
        .set_read_timeout(Some(Duration::from_secs(2)))
        .expect("a wait that ends");
    let socket = node.socket.display().to_string();
    let words = ["--socket", &socket, "gate", "room"];
    let running = started("xterm-kitty", &words, node, home);
    running.until("the cell shown", |rows| rows[0] == "the cell");
    let asked = told
        .recv_timeout(PATIENCE)
        .expect("its kitty was asked as the window opened");
    assert!(
        asked.contains(r#""settings":{"padding-bottom":2.25}"#),
        "a row less of padding under it: {asked:?}"
    );
    assert!(
        asked.contains(r#""match_window":"id:7""#),
        "of its own window alone: {asked:?}"
    );
    assert!(
        told.try_recv().is_err(),
        "nothing more was asked while the window stood"
    );
    running.closes();
    let back = told
        .recv_timeout(PATIENCE)
        .expect("its kitty was asked again as the window closed");
    assert!(
        back.contains(r#""settings":{"padding-bottom":null}"#),
        "kitty's own padding back: {back:?}"
    );
    assert!(
        back.contains(r#""match_window":"id:7""#),
        "of the same window: {back:?}"
    );
    // The journal is told the size it opened at and that its kitty
    // did as asked, which nothing else says where nobody sees it.
    let entries = journalled(&heard);
    let sized = entries
        .iter()
        .find(|entry| entry.starts_with("MESSAGE=its window is "));
    assert_eq!(
        sized.map(String::as_str),
        Some(
            "MESSAGE=its window is 80 by 25: kitty pads its bottom 2.25 points\nPRIORITY=6\n\
             SYSLOG_IDENTIFIER=portal\nPORTAL_CELL=GATE01\nPORTAL_NAME=Gate on a Room\n\
             PORTAL_COLUMNS=80\nPORTAL_ROWS=25\nPORTAL_BAND=kitty pads its bottom 2.25 points\n"
        ),
        "what the journal was told of its window: {entries:?}"
    );
}

#[test]
fn it_ends_when_the_join_does_and_says_a_join_that_failed() {
    let running = running("echo no session answers; exit 7");
    assert_eq!(running.ended(), Some(1), "a join that failed ended it well");
    assert_eq!(
        running.kept(),
        [""; 0],
        "a join's end kept some of the terminal"
    );
    let said = running.rows().join("\n");
    for part in [
        "ended with 7",
        "it last said: no session answers",
        "mycelium cells GATE01",
    ] {
        assert!(said.contains(part), "{part:?} wasn't said: {said}");
    }
}

/// Every entry the portal has sent to the socket that stands in for
/// the journal's, none waited for longer than it takes to arrive.
fn journalled(heard: &UnixDatagram) -> Vec<String> {
    let mut entries = Vec::new();
    let mut entry = vec![0; 64 * 1024];
    while let Ok(read) = heard.recv(&mut entry) {
        entries.push(String::from_utf8_lossy(&entry[..read]).into_owned());
    }
    entries
}

#[test]
fn it_tells_the_journal_that_it_opened_what_its_line_said_and_how_it_ended() {
    let cells = json!([cell(
        "GATE01",
        "\u{3c0} - Gate on a Room - core.nix",
        "moving"
    )]);
    let session = json!({"key": "session:id-GATE01", "held": "h1", "here": true,
        "attach": ["sh", "-c", "echo the held cell; cat"]});
    let (node, home) = at_home(cells, session, None);
    let heard = UnixDatagram::bind(home.0.join("run").join(JOURNAL)).expect("a socket to hear on");
    heard
        .set_read_timeout(Some(Duration::from_secs(2)))
        .expect("a wait that ends");
    let socket = node.socket.display().to_string();
    let running = started("xterm-kitty", &["--socket", &socket, "gate"], node, home);
    running.until("the cell over the line", |rows| rows[0] == "the held cell");
    running.press(KeyCode::Esc, KeyModifiers::NONE);
    running.type_in(":nonesuch");
    running.press(KeyCode::Enter, KeyModifiers::NONE);
    running.until("the line refusing it", |rows| {
        rows[24] == "E492: Not an editor command: nonesuch"
    });
    running.type_in(":q");
    running.press(KeyCode::Enter, KeyModifiers::NONE);
    assert_eq!(running.ended(), Some(0), "closing it ended it badly");
    let entries = journalled(&heard);
    let said = |starts: &str| entries.iter().find(|entry| entry.starts_with(starts));
    let unknown = "E492: Not an editor command: nonesuch";
    let opened = said("MESSAGE=opened on GATE01 (").expect("its opening");
    assert!(
        opened.contains("\nPRIORITY=6\nSYSLOG_IDENTIFIER=portal\nPORTAL_CELL=GATE01\n"),
        "its opening was said as {opened:?}"
    );
    // A terminal whose files say no padding is asked for no band,
    // and the journal says that of the window's bottom.
    let unasked =
        "\nPORTAL_BAND=kitty was asked nothing: its files say no padding that leaves a row\n";
    let sized = said("MESSAGE=its window is 80 by 25: ").expect("its size");
    assert!(sized.ends_with(unasked), "its size was said as {sized:?}");
    let noted = entries
        .iter()
        .find(|entry| entry.contains(&format!("\nPORTAL_SAID={unknown}\n")));
    assert!(
        noted.is_some(),
        "the line's refusal wasn't said: {entries:?}"
    );
    let ended = entries.last().expect("its end");
    assert_eq!(
        ended,
        "MESSAGE=ended over GATE01: he closed it\nPRIORITY=6\nSYSLOG_IDENTIFIER=portal\n\
         PORTAL_CELL=GATE01\nPORTAL_ENDED=he closed it\n",
        "its end, said last"
    );
}

#[test]
fn colon_restart_starts_the_portal_installed_in_its_place_on_the_cell_it_showed() {
    let cells = json!([cell(
        "GATE01",
        "\u{3c0} - Gate on a Room - core.nix",
        "moving"
    )]);
    // Each join is slow over a hang-up, and says its shell and if the one before lingers.
    let session = json!({"key": "session:id-GATE01", "held": "h1", "here": true,
        "attach": ["sh", "-c", "trap 'sleep 0.05; exit' HUP; w=$(cat ~/w 2>&-); echo $$ >~/w; \
            kill -0 $w 2>&- && w=lingers; echo joined as $$ $w; while sleep 0.02; do :; done"]});
    let (node, home) = at_home(cells, session, None);
    // What his login finds as `portal`: it keeps the words it was
    // run with and runs the one built here in its own place.
    let installed =
        format!("#!/bin/sh\nprintf '%s\\n' \"$*\" >> \"$HOME/again\"\nexec {PORTAL} \"$@\"\n");
    stands_in(&home, "portal", &installed);
    let heard = UnixDatagram::bind(home.0.join("run").join(JOURNAL)).expect("a socket to hear on");
    heard
        .set_read_timeout(Some(Duration::from_secs(2)))
        .expect("a wait that ends");
    let socket = node.socket.display().to_string();
    let line = ["--wait", "--socket", &socket, "gate01"];
    let running = started("xterm-kitty", &line, node, home);
    let joined = |rows: &[String]| rows[0].starts_with("joined as ");
    let first = running.until("the cell over the line", joined)[0].clone();
    running.type_in(":restart");
    running.until("the command typed", |rows| rows[24] == ":restart");
    running.press(KeyCode::Enter, KeyModifiers::NONE);
    let anew = running.until("the cell joined anew", |rows| {
        joined(rows) && rows[0] != first
    });
    // The keys are the window's, as any window opens, over its cell.
    assert_eq!(anew[23], "NOR", "the line under the cell");
    assert!(!anew[0].ends_with("lingers"), "the join let go lingers");
    running.type_in(":q");
    running.until("the command typed", |rows| rows[24] == ":q");
    running.press(KeyCode::Enter, KeyModifiers::NONE);
    assert_eq!(running.ended(), Some(0), "closing the one started again");
    // The one installed was run once, with the line's own options
    // and the cell by its address.
    let again = std::fs::read_to_string(running.home.0.join("again")).unwrap_or_default();
    let typed = format!("--wait --realm harbour --socket {socket} -- GATE01\n");
    assert_eq!(again, typed, "what the one installed was run with");
    let entries = journalled(&heard);
    let said: Vec<&str> = (entries.iter())
        .filter_map(|entry| entry.lines().next())
        .filter(|said| said.contains(" over GATE01") || said.contains("opened on "))
        .map(|said| said.split_once(" (").map_or(said, |(before, _)| before))
        .collect();
    assert_eq!(
        said,
        [
            "MESSAGE=opened on GATE01",
            "MESSAGE=ended over GATE01: he started it again",
            "MESSAGE=opened on GATE01",
            "MESSAGE=ended over GATE01: he closed it",
        ],
        "what the journal was told"
    );
}

#[test]
fn a_portal_told_it_began_away_says_so_and_one_he_starts_again_is_told_nothing() {
    let cells = json!([cell(
        "GATE01",
        "\u{3c0} - Gate on a Room - core.nix",
        "moving"
    )]);
    // A cell that asks where the focus is: what each window tells
    // it is said back on the row under its first, as typed.
    let session = json!({"key": "session:id-GATE01", "held": "h1", "here": true,
        "attach": ["sh", "-c", "printf '\\033[?1004h'; echo joined as $$; cat"]});
    let (node, home) = at_home(cells, session, None);
    // What his login finds as `portal`: it keeps whether it was told
    // that the one before began again away from him, and runs the
    // one built here told how that one was left, as a window that
    // began again of itself has the next told: whose the keys were
    // and, in a second word, whether it was left in front.
    let installed = format!(
        "#!/bin/sh\nprintf '%s %s\\n' \"${{PORTAL_BEGAN_AWAY-untold}}\" \
        \"${{PORTAL_BEGAN_IN_FRONT-untold}}\" >> \"$HOME/again\"\n\
        read -r left front < \"$HOME/left\"\n\
        test -z \"$front\" || export PORTAL_BEGAN_IN_FRONT=\"$front\"\n\
        PORTAL_BEGAN_AWAY=$left exec {PORTAL} \"$@\"\n"
    );
    stands_in(&home, "portal", &installed);
    let socket = node.socket.display().to_string();
    let running = started("xterm-kitty", &["--socket", &socket, "gate"], node, home);
    let joined = |rows: &[String]| rows[0].starts_with("joined as ");
    let began = "the ostiole began again on a newer build";
    let first = running.until("the cell over the line", joined);
    assert!(
        !first[24].contains(began),
        "said by one he opened: {first:?}"
    );
    let restarts = |from: &str, left: &str, mode: &str, focus: &str| {
        std::fs::write(running.home.0.join("left"), format!("{left}\n")).expect("how it was left");
        running.type_in(":restart");
        running.until("the command typed", |rows| rows[24] == ":restart");
        running.press(KeyCode::Enter, KeyModifiers::NONE);
        let anew = running.until("the one that began away", |rows| {
            let told = rows[1].starts_with("^[[");
            joined(rows) && rows[0] != from && rows[24].starts_with(began) && told
        });
        assert_eq!(mode_named(&anew[23]), Some(mode), "left {left}: {anew:?}");
        assert_eq!(anew[1], focus, "left {left}: what its cell was told");
        anew[0].clone()
    };
    // The one that says it began away is itself told so, and the
    // one it starts at his word is told nothing by it. It is
    // without the focus, as the one before it was.
    let (lost, gained) = ("^[[O", "^[[I");
    let second = restarts(&first[0], "window", "NOR", lost);
    // One told that one was left in front has the focus as it had.
    let third = restarts(&second, "window 1", "NOR", gained);
    // One told the keys were the cell's has them the cell's: what
    // he types next is the cell's, as it would have been.
    restarts(&third, "cell", "INS", lost);
    running.type_in(":restart");
    running.until("what he typed, said back by the cell", |rows| {
        rows[1] == "^[[O:restart" && mode_named(&rows[23]) == Some("INS")
    });
    running.press(KeyCode::Char('\\'), KeyModifiers::CONTROL);
    running.press(KeyCode::Char('n'), KeyModifiers::CONTROL);
    running.until("the line naming Normal", in_normal);
    running.type_in(":q");
    running.until("the command typed", |rows| rows[24] == ":q");
    running.press(KeyCode::Enter, KeyModifiers::NONE);
    assert_eq!(running.ended(), Some(0), "closing the one started again");
    let again = std::fs::read_to_string(running.home.0.join("again")).unwrap_or_default();
    assert_eq!(
        again,
        "untold untold\n".repeat(3),
        "what each one installed was told"
    );
}

#[test]
fn a_join_s_own_ends_are_each_the_command_s_as_the_help_says() {
    // A released conversation ends its join with 3, which is no failure;
    // a machine that stopped answering ends it with 69, and is said.
    let released = running("exit 3");
    assert_eq!(released.ended(), Some(0), "a release ended it as a failure");
    let said = released.rows().join("\n");
    assert!(
        said.contains("GATE01's join ended with 3"),
        "a window that went by itself went without a word: {said}"
    );
    // A session that ends ends its join with 0, and is said too.
    let over = running("exit 0");
    assert_eq!(over.ended(), Some(0), "a session's end ended it badly");
    let said = over.rows().join("\n");
    assert!(
        said.contains("GATE01's join ended, as a session that ended ends one"),
        "a window whose session ended went without a word: {said}"
    );
    let gone = running("exit 69");
    assert_eq!(gone.ended(), Some(69));
    let said = gone.rows().join("\n");
    assert!(said.contains("stopped answering"), "it said: {said}");
    let killed = running("kill -KILL $$");
    assert_eq!(
        killed.ended(),
        Some(1),
        "a join a signal killed ended it well"
    );
    let said = killed.rows().join("\n");
    assert!(said.contains("killed by a signal"), "it said: {said}");
}

/// Runs `portal gate room` on a cell whose session the node says runs
/// `here` or on another machine, joined by a shell running `script`,
/// and gives what the shell standing in was told once it ended.
fn told_of_a_join(here: bool, script: &str) -> String {
    let running = opened(
        json!({"key": "session:id-GATE01", "held": "h1", "here": here,
        "attach": ["sh", "-c", script]}),
    );
    running.ended();
    running.told()
}

// Joel, 9 December 2026: the windows he had on two rooms' sessions
// shut under them and nothing said which they were. The shell offers
// such a session again once it is told its join was cut, and of a
// portal's window only the portal knows which cell that was.
#[test]
fn a_join_that_ends_badly_under_a_cell_another_machine_runs_is_told_to_the_shell() {
    // Killed, it is said as every shell says a signal's end: by 128
    // and the signal, with the app id its window was given.
    assert_eq!(
        told_of_a_join(false, "kill -TERM $$"),
        "ipc call sessions joinEnded GATE01 143 pi-session.0check\n"
    );
    // A way lost ends a join with ssh's own code.
    assert_eq!(
        told_of_a_join(false, "exit 255"),
        "ipc call sessions joinEnded GATE01 255 pi-session.0check\n"
    );
    // A session that ended is no join cut, and the shell offers no
    // join of a cell this machine runs.
    assert_eq!(told_of_a_join(false, "exit 0"), "", "a good end was told");
    assert_eq!(
        told_of_a_join(true, "kill -TERM $$"),
        "",
        "the end of a join to one of this machine's cells was told"
    );
}

#[test]
fn a_session_held_here_with_no_words_is_joined_through_the_node_it_was_read_from() {
    let running = opened(json!({"key": "session:id-GATE01", "held": "h1", "here": true}));
    let joined = [
        "--socket",
        "--realm",
        "harbour",
        "attach",
        "h1",
        "the socket it was given",
    ];
    running.until("the words the portal built, run", |rows| {
        rows.iter()
            .map(String::as_str)
            .take(joined.len())
            .eq(joined)
    });
}

#[test]
fn the_finder_opens_another_cell_in_the_window_and_its_end_is_said_of_that_cell() {
    let running = opened(json!([
        {"key": "session:id-GATE01", "held": "h1", "here": true,
            "attach": ["sh", "-c", "echo ready; sleep 300"]},
        {"key": "session:id-MIRROR", "held": "h2", "here": false,
            "attach": ["sh", "-c", "echo the mirror; read -r word; echo no $word answers; exit 7"],
            "presence": {"strip": {"now": {"text": "Polishing the glass"}}}},
    ]));
    running.until("the cell", |rows| rows[0] == "ready");
    running.press(KeyCode::Esc, KeyModifiers::NONE);
    running.until("normal mode named", in_normal);
    running.type_in(" f");
    running.until("the finder over the cell", |rows| {
        rows.iter()
            .any(|row| row.trim_start().starts_with("Cells "))
    });
    running.type_in("mirror");
    // The node is asked to watch the session of the cell the choice
    // rests on, and what it says is shown under the list.
    let rows = running.until("the chosen cell's own line", |rows| {
        rows.iter()
            .any(|row| row.trim() == "now       Polishing the glass")
    });
    assert_eq!(rows[0], "ready", "the cell doesn't show over the float");
    // One session is watched, whatever cells the choice rested on as
    // he typed. It moves on under the finder, and the preview with
    // it, no key pressed.
    running.watches(1, "the cells typed past are watched still");
    let strip = json!({"strip": {"now": {"text": "The glass is clear"}}});
    let change = json!({"changed": [{"key": "session:id-MIRROR", "presence": strip}]});
    running
        .node
        .say
        .send(json!({ "tells": change }))
        .expect("the stand-in hears");
    let rows = running.until("the line the session says now", |rows| {
        rows.iter()
            .any(|row| row.trim() == "now       The glass is clear")
    });
    assert!(
        mode_named(&rows[23]).is_none() && !rows[23].contains("Esc "),
        "the line names a mode under the finder, or a chord that is the finder's: {:?}",
        rows[23]
    );
    running.press(KeyCode::Enter, KeyModifiers::NONE);
    running.until(
        "the cell chosen, in the window, the keys the window's",
        |rows| rows[0] == "the mirror" && names_normal(&rows[23]),
    );
    // With the finder gone the node is left no session to watch.
    running.watches(0, "a session is watched with no finder");
    // Given the keys, the new cell hears him, and its join's end is
    // the window's, said of the cell it was showing and not the one
    // it was run on.
    running.press(KeyCode::Char('i'), KeyModifiers::NONE);
    running.until("the keys the new cell's", |rows| !names_normal(&rows[23]));
    running.type_in("glass");
    running.press(KeyCode::Enter, KeyModifiers::NONE);
    assert_eq!(running.ended(), Some(1), "a join that failed ended it well");
    assert_eq!(
        running.kept(),
        [""; 0],
        "the end of a cell the finder opened kept some of the terminal"
    );
    let said = running.rows().join("\n");
    for part in [
        "the join to MIRROR ended with 7",
        "it last said: the mirror; glass; no glass answers",
        "mycelium cells MIRROR",
    ] {
        assert!(said.contains(part), "{part:?} wasn't said: {said}");
    }
    assert!(!said.contains("GATE01"), "the cell left was named: {said}");
    // The shell is told of that cell too, which another machine runs.
    assert_eq!(
        running.told(),
        "ipc call sessions joinEnded MIRROR 7 pi-session.0check\n",
        "the shell wasn't told which cell's join ended"
    );
}

#[test]
fn minus_and_return_go_out_and_in_through_what_the_finder_lists_to_a_cell_that_needs_him() {
    let mut mirror = cell("MIRROR", "π - The Mirror Builds - world", "needs-you");
    mirror["asks"] = json!("Merge it?");
    mirror["quest"] = json!("QEST-MIRROR");
    let mut gate = cell("GATE01", "π - Gate on a Room - core.nix", "moving");
    gate["quest"] = json!("QEST-GATE");
    let running = asked(
        &["gate", "room"],
        json!([gate, mirror]),
        two_sessions_and_one_gone(),
        None,
    );
    running.until("the cell", |rows| rows[0] == "the gate");
    running.press(KeyCode::Esc, KeyModifiers::NONE);
    running.until("normal mode named", in_normal);
    running.type_in(" f");
    let lists = |title: &'static str| {
        move |rows: &[String]| rows.iter().any(|row| row.trim_start().starts_with(title))
    };
    running.until("the finder over the cell", lists("Cells  "));
    // From its list - goes out a level, to the list that names each
    // thing the finder lists, and Return goes in to the one chosen.
    running.press(KeyCode::Esc, KeyModifiers::NONE);
    running.type_in("-");
    let rows = running.until("the list a level out", lists("Ostiole  "));
    assert!(
        lists("Needs you  ")(&rows) && lists("Cells  ")(&rows),
        "a list the finder holds isn't named: {rows:#?}"
    );
    running.type_in("j");
    running.press(KeyCode::Enter, KeyModifiers::NONE);
    let rows = running.until("what the mirror asks", |rows| {
        rows.iter()
            .any(|row| row.contains("The Mirror Builds  Merge it?"))
    });
    let gate = rows[..23].iter().any(|row| row.contains("Gate on a Room"));
    assert!(
        lists("Needs you  ")(&rows) && !gate,
        "the list of what needs him holds a cell that doesn't: {rows:#?}"
    );
    // Out again and two rows down are the quests the cells work on, and
    // Return on the one typed for goes in to that quest's cells alone.
    let titled = |title: &'static str, count: &'static str| {
        move |rows: &[String]| {
            let mut rows = rows.iter().map(|row| row.trim());
            rows.any(|row| row.starts_with(title) && row.ends_with(count))
        }
    };
    running.type_in("-jj");
    running.press(KeyCode::Enter, KeyModifiers::NONE);
    running.until("a row for each quest", titled("Quests  ", "  2 of 2"));
    running.type_in("/gat");
    running.press(KeyCode::Enter, KeyModifiers::NONE);
    let rows = running.until("the quest's cell", titled("Gate on a Room  ", "  1 of 1"));
    let other = rows[..23]
        .iter()
        .any(|row| row.contains("The Mirror Builds"));
    assert!(!other, "a quest's list holds another's cell: {rows:#?}");
    // - comes out a level at a time, to the quests as he narrowed
    // them and then to the list that names them.
    running.press(KeyCode::Esc, KeyModifiers::NONE);
    running.type_in("-");
    running.until("the quests he narrowed", titled("Quests  ", "  1 of 2"));
    running.type_in("-");
    running.until("the list a level out again", lists("Ostiole  "));
    running.type_in("kk");
    running.press(KeyCode::Enter, KeyModifiers::NONE);
    running.until("what needs him again", titled("Needs you  ", "  1 of 1"));
    // Typed into, it narrows as the list of every cell does, and
    // Return opens the cell chosen in the window.
    running.type_in("/mir");
    running.press(KeyCode::Enter, KeyModifiers::NONE);
    running.until("the cell chosen, in the window", |rows| {
        rows[0] == "the mirror"
    });
}

#[test]
fn the_finder_lists_a_cell_he_was_in_that_took_a_turn_since_until_a_window_shows_it_again() {
    let turned = |address: &str, title: &str| {
        let mut said = cell(address, title, "quiet");
        said["usage"] = json!({ "last_turn": "2026-12-08T10:00:00Z" });
        said
    };
    let cells = json!([
        turned("GATE01", "π - Gate on a Room - core.nix"),
        turned("MIRROR", "π - The Mirror Builds - world"),
    ]);
    let (node, home) = at_home(cells, two_sessions_and_one_gone(), None);
    // A window of the realm's showed the mirror an hour before the
    // turn it has taken since, and none has shown the gate.
    let seen = home.0.join(".local/state/portal/seen");
    std::fs::create_dir_all(&seen).expect("a folder for what he saw");
    std::fs::write(seen.join("harbour"), "MIRROR 2026-12-08T09:00:00\n").expect("what he saw");
    let row = |rows: &[String], starts: &str| -> String {
        let found = rows.iter().find(|row| row.trim_start().starts_with(starts));
        found.map(|row| row.trim().to_owned()).unwrap_or_default()
    };
    let out_a_level = |running: &Running| {
        running.until("the gate he named", |rows| rows[0] == "the gate");
        running.press(KeyCode::Esc, KeyModifiers::NONE);
        running.until("normal mode named", in_normal);
        running.type_in(" f");
        running.until("the finder over the cell", |rows| {
            !row(rows, "Cells  ").is_empty()
        });
        running.press(KeyCode::Esc, KeyModifiers::NONE);
        running.type_in("-");
    };
    let running = started("xterm-kitty", &["gate"], node, home);
    out_a_level(&running);
    running.until("one cell he was in changed", |rows| {
        row(rows, "Changed  ").ends_with("  1")
    });
    running.type_in("jj");
    running.press(KeyCode::Enter, KeyModifiers::NONE);
    let rows = running.until("the cells that changed", |rows| {
        row(rows, "Changed  ").ends_with("  1 of 1")
    });
    let listed = |name: &str| rows[..23].iter().any(|row| row.contains(name));
    assert!(
        listed("The Mirror Builds") && !listed("Gate on a Room"),
        "the mirror he left isn't listed, or the gate before him is: {rows:#?}"
    );
    // Opened from its row the mirror is before him, which the realm's
    // next window reads: it lists no cell as changed.
    running.type_in("/mir");
    running.press(KeyCode::Enter, KeyModifiers::NONE);
    running.until("the mirror, in the window", |rows| rows[0] == "the mirror");
    running.closes();
    // The window wrote what it showed: the gate it opened on and the
    // mirror it went to, each at the turn the node says of it.
    let kept = std::fs::read_to_string(seen.join("harbour")).expect("what he saw, kept");
    for shown in ["GATE01 2026-12-08T10:00:00", "MIRROR 2026-12-08T10:00:00"] {
        let wrote = kept.lines().any(|line| line.starts_with(shown));
        assert!(wrote, "the window didn't keep {shown:?}: {kept:?}");
    }
    let next = running.again(&["gate"]);
    out_a_level(&next);
    next.until("no cell he was in changed", |rows| {
        row(rows, "Changed  ").ends_with("  0")
    });
}

/// The sessions a node says of its cells: two joined by a shell that
/// says which it is, and a third with nothing to join, whose cell is
/// named to be listed before either.
fn two_sessions_and_one_gone() -> serde_json::Value {
    json!([
        {"key": "session:id-GATE01", "held": "h1", "here": true,
            "attach": ["sh", "-c", "echo the gate; sleep 300"]},
        {"key": "session:id-MIRROR", "held": "h2", "here": true,
            "attach": ["sh", "-c", "echo the mirror; read -r said; echo heard $said; sleep 300"],
            "presence": {"strip": {"now": {"text": "Polishing the glass"}}}},
        {"key": "session:id-GONE01", "here": true},
    ])
}

#[test]
fn with_no_cell_named_it_opens_the_first_that_needs_him_and_joins_with_the_keys_the_window_s() {
    let cells = json!([
        cell("GATE01", "π - Gate on a Room - core.nix", "moving"),
        cell("MIRROR", "π - The Mirror Builds - world", "needs-you"),
        cell("GONE01", "π - A Room Long Gone - world", "needs-you"),
    ]);
    let running = asked(&[], cells, two_sessions_and_one_gone(), None);
    // Typed as the window starts, with no cell yet there to read: an
    // i among it, which would give the cell the keys and the rest.
    running.type_in("ino");
    running.press(KeyCode::Enter, KeyModifiers::NONE);
    // The room long gone needs him too and is listed first, but has
    // nothing to join, so the window opens on the next that does,
    // the keys the window's.
    let rows = running.until("the cell that needs him", |rows| {
        rows[0] == "the mirror" && names_normal(&rows[23])
    });
    assert!(
        !rows
            .iter()
            .any(|row| row.trim_start().starts_with("Cells ")),
        "a finder floats over the cell that needs him: {rows:?}"
    );
    assert!(!running.read(), "the portal ended");
    // Given the keys, the line counts the one other that needs him,
    // the room long gone, and names no key to the next: that other
    // is the one that couldn't be joined.
    running.press(KeyCode::Char('i'), KeyModifiers::NONE);
    running.until("the two that need him, this one among them", |rows| {
        !names_normal(&rows[23]) && rows[23].ends_with("  \u{25cf} 2")
    });
    running.type_in("yes");
    running.press(KeyCode::Enter, KeyModifiers::NONE);
    let rows = running.until("what the cell heard", |rows| {
        rows.iter().any(|row| row.starts_with("heard "))
    });
    // The cell's terminal echoes what it's sent, and under that the
    // cell says the line it read.
    assert_eq!(
        rows[1..3],
        ["yes", "heard yes"],
        "what was typed before he could read the cell reached it, or what was typed after didn't"
    );
}

#[test]
fn with_no_cell_named_and_none_that_needs_him_the_finder_floats_over_the_first_joined() {
    let cells = json!([
        took_a_turn(cell("GATE01", "π - Gate on a Room - core.nix", "quiet"), 9),
        took_a_turn(
            cell("MIRROR", "π - The Mirror Builds - world", "moving"),
            10
        ),
        took_a_turn(cell("GONE01", "π - A Room Long Gone - world", "stuck"), 11),
    ]);
    let running = asked(&[], cells, two_sessions_and_one_gone(), None);
    // Only the turn each took last puts the mirror before the gate, and
    // the room long gone before both, which has nothing to join: the mirror is
    // the cell under the finder, and the one the finder's choice rests
    // on, whose own line is shown under the list.
    running.until("the finder over the first cell that joins", |rows| {
        rows[0] == "the mirror"
            && rows
                .iter()
                .any(|row| row.trim_start().starts_with("Cells "))
            && rows
                .iter()
                .any(|row| row.trim() == "now       Polishing the glass")
    });
    // The finder's keys are live once he could have read it: what's
    // typed narrows the list to the other, which Enter opens.
    assert!(!running.read(), "the portal ended");
    running.type_in("gate");
    running.press(KeyCode::Enter, KeyModifiers::NONE);
    running.until("the cell chosen, in the window", |rows| {
        rows[0] == "the gate"
    });
}

#[test]
fn with_no_cell_named_and_none_that_needs_him_it_opens_the_cell_he_was_in_last() {
    let (node, home) = at_home(
        a_quiet_gate_and_a_moving_mirror(),
        a_gate_that_hears(),
        None,
    );
    // He names the gate, which the list has after the mirror, in the
    // realm's own node as the launcher's row reaches it, is given its
    // keys and closes the window.
    let named = started("xterm-kitty", &["gate"], node, home);
    named.until("the gate he named", |rows| rows[0] == "the gate");
    named.closes();
    // The next window, with no cell named, is on the gate again and
    // not on the first listed: no finder over it, and the keys his
    // once he could have read it, not as the window starts.
    let bare = named.again(&[]);
    bare.type_in("ino");
    bare.press(KeyCode::Enter, KeyModifiers::NONE);
    let rows = bare.until("the cell he was in last", |rows| {
        rows[0] == "the gate" && rows[23] == "NOR"
    });
    assert!(
        !rows
            .iter()
            .any(|row| row.trim_start().starts_with("Cells ")),
        "a finder floats over the cell he left from: {rows:?}"
    );
    assert!(!bare.read(), "the portal ended");
    bare.press(KeyCode::Char('i'), KeyModifiers::NONE);
    bare.until("the gate given the keys", |rows| rows[23] == "INS");
    bare.type_in("yes");
    bare.press(KeyCode::Enter, KeyModifiers::NONE);
    let rows = bare.until("what the cell heard", |rows| {
        rows.iter().any(|row| row.starts_with("heard "))
    });
    assert_eq!(
        rows[1..3],
        ["yes", "heard yes"],
        "what was typed before he could read the cell reached it, or what was typed after didn't"
    );
}

/// A cell as it is once it took a turn at an hour of 8 December 2026.
fn took_a_turn(mut said: serde_json::Value, hour: u8) -> serde_json::Value {
    said["usage"] = json!({ "last_turn": format!("2026-12-08T{hour:02}:00:00Z") });
    said
}

/// Two cells, neither needing him, the mirror listed before the gate
/// by the turn each took last, which their names would turn round.
fn a_quiet_gate_and_a_moving_mirror() -> serde_json::Value {
    json!([
        took_a_turn(cell("GATE01", "π - Gate on a Room - core.nix", "quiet"), 9),
        took_a_turn(
            cell("MIRROR", "π - The Mirror Builds - world", "moving"),
            10
        ),
    ])
}

/// Their sessions, the gate's saying back the first line it's sent.
fn a_gate_that_hears() -> serde_json::Value {
    json!([
        {"key": "session:id-GATE01", "held": "h1", "here": true,
            "attach": ["sh", "-c", "echo the gate; read -r said; echo heard $said; sleep 300"]},
        {"key": "session:id-MIRROR", "held": "h2", "here": true,
            "attach": ["sh", "-c", "echo the mirror; sleep 300"]},
    ])
}

#[test]
fn a_cell_opened_through_a_socket_named_outright_is_where_he_was_in_no_realm() {
    // The same node, named by its socket: nothing says it's the
    // realm's, so the gate he opens there is kept for no realm.
    let cells = a_quiet_gate_and_a_moving_mirror();
    let named = asked(&["gate"], cells, a_gate_that_hears(), None);
    named.until("the gate he named", |rows| rows[0] == "the gate");
    named.closes();
    // So the realm's next window guesses, the finder over its guess.
    let bare = named.again(&[]);
    bare.until("the finder over the first cell listed", |rows| {
        rows[0] == "the mirror"
            && rows
                .iter()
                .any(|row| row.trim_start().starts_with("Cells "))
    });
}

#[test]
fn with_no_cell_named_it_opens_on_the_cell_that_has_waited_on_him_longest() {
    let turned = |address: &str, title: &str, at: &str| {
        let mut said = cell(address, title, "needs-you");
        said["usage"] = json!({ "last_turn": at });
        said
    };
    // By name the gate would be first, and by the turn each took last
    // too; the mirror has waited on him the longer.
    let mut cells = json!([
        turned(
            "GATE01",
            "π - Gate on a Room - core.nix",
            "2026-12-08T11:00:00Z"
        ),
        turned(
            "MIRROR",
            "π - The Mirror Builds - world",
            "2026-12-08T10:00:00Z"
        ),
    ]);
    let mut sessions = two_sessions_and_one_gone();
    sessions[0]["wants"] = json!({"kind": "question", "since": "2026-12-08T09:30:00Z"});
    sessions[1]["wants"] = json!({"kind": "question", "since": "2026-12-08T09:29:59.900Z"});
    cells[1]["asks"] = json!("Hold the mirror up?");
    let running = asked(&[], cells, sessions, None);
    // What it asks is under the line once it shows, with the key
    // that types to it, so he needn't look up its screen for it,
    // and the line counts the two that need him all the while.
    let counted = "  \u{25cf} 2";
    running.until("the mirror and what it asks", |rows| {
        rows[0] == "the mirror"
            && names_normal(&rows[23])
            && rows[23].ends_with(counted)
            && rows[24] == "Hold the mirror up? \u{b7} i types to the cell"
    });
    assert!(!running.read(), "the portal ended");
    running.press(KeyCode::Char('i'), KeyModifiers::NONE);
    running.until("the cell that has waited longest", |rows| {
        rows[0] == "the mirror" && rows[23].ends_with(counted) && rows[24].is_empty()
    });
}

#[test]
fn with_no_cell_named_it_opens_on_the_one_whose_turn_was_last_of_those_that_stand_alike() {
    let turned = |address: &str, title: &str, at: &str| {
        let mut said = cell(address, title, "moving");
        said["usage"] = json!({ "last_turn": at });
        said
    };
    // By name the gate would be first, and by the letters of what each
    // said too, a whole second sorting after its parts; the mirror's
    // turn was the later.
    let cells = json!([
        turned(
            "GATE01",
            "π - Gate on a Room - core.nix",
            "2026-12-07T04:10:00Z"
        ),
        turned(
            "MIRROR",
            "π - The Mirror Builds - world",
            "2026-12-07T04:10:00.500Z"
        ),
    ]);
    let running = asked(&[], cells, two_sessions_and_one_gone(), None);
    running.until("the finder over the cell whose turn was last", |rows| {
        rows[0] == "the mirror"
            && rows
                .iter()
                .any(|row| row.trim_start().starts_with("Cells "))
    });
}

/// Runs `portal --hold gate room`, as the launcher's row runs it but
/// with the cell named, the cell joined by a shell running `script`.
fn held(script: &str) -> Running {
    let cells = json!([cell("GATE01", "π - Gate on a Room - core.nix", "moving")]);
    let session = json!({"key": "session:id-GATE01", "held": "h1", "here": true,
        "attach": ["sh", "-c", script]});
    asked(&["--hold", "gate", "room"], cells, session, None)
}

/// Waits for an end said with how to close the window.
fn held_on(running: &Running, said: &str) {
    running.until("its end, and how to close the window", |rows| {
        let all = rows.join("\n");
        all.contains(said) && all.contains("Return closes this window.")
    });
}

/// Waits for an end said with how to close the window, sees that the
/// window stays, and closes it with Return.
fn held_until_return(running: &Running, said: &str) -> Option<i32> {
    held_on(running, said);
    assert!(!running.read(), "a window asked to hold its end went");
    assert!(!running.given_back(), "the portal went, its window held");
    // Return closes it once it is read half a second after anything
    // else typed, which a busy host can keep the first from being, so
    // it is pressed again, with as long between. Three is all a slow
    // start explains: a hold that loses keys must not pass by the
    // one in many it happens to hear. After the third the portal has
    // as long to go as any step has: a loaded host is slow to end
    // it, and no slower to hear the key.
    for _ in 0..3 {
        running.press(KeyCode::Enter, KeyModifiers::NONE);
        if running.read() {
            break;
        }
    }
    let code = running.ended();
    assert!(
        running.given_back(),
        "a held end left the terminal raw: {:#?}",
        running.rows()
    );
    code
}

#[test]
fn asked_to_hold_a_failure_before_any_window_stays_on_the_screen_until_return() {
    let running = asked(&["--hold"], json!([]), json!([]), None);
    let code = held_until_return(&running, "the node holds no cell to open");
    assert_eq!(code, Some(66), "a held failure ended otherwise");
}

/// The cell each portal running under the test's home says it is on,
/// the last word of its line under the runtime folder.
fn runs_on(running: &Running) -> Vec<String> {
    let said = std::fs::read_dir(running.home.0.join("run/portal/open"));
    let lines = said.into_iter().flatten().filter_map(Result::ok);
    lines
        .filter_map(|file| std::fs::read_to_string(file.path()).ok())
        .filter_map(|line| {
            line.strip_suffix('\n')?
                .rsplit(' ')
                .next()
                .map(str::to_owned)
        })
        .collect()
}

#[test]
fn asked_to_wait_it_says_what_on_and_opens_once_the_node_holds_a_cell() {
    // The node answers and holds no cell, as one just started after a
    // boot does until it has begun a session again.
    let session = json!({"key": "session:id-GATE01", "held": "h1", "here": true,
        "attach": ["sh", "-c", "echo the gate; sleep 30"]});
    let running = asked(&["--wait"], json!([]), session, None);
    running.until("what it waits on", |rows| {
        let waits = "no session is here yet: waiting for one";
        rows.iter().any(|row| row.contains(waits))
    });
    assert!(!running.read(), "a portal asked to wait ended");
    // It says it runs while it waits, on no cell yet, and then on the
    // one it opened.
    assert_eq!(runs_on(&running), ["-"], "a portal that waits runs");
    let gate = cell("GATE01", "π - Gate on a Room - core.nix", "needs-you");
    let came = json!({"changed": [gate]});
    running.node.say.send(came).expect("the node says a cell");
    running.until("the cell the node came to hold", |rows| {
        rows[0] == "the gate"
    });
    assert_eq!(runs_on(&running), ["GATE01"], "the cell it opened on");
}

#[test]
fn asked_to_hold_a_join_s_own_end_stays_on_the_screen_until_return() {
    // The window's own reader of the terminal is still there, and the
    // Return is heard all the same.
    let failed = held("echo no session answers; exit 7");
    let code = held_until_return(&failed, "it last said: no session answers");
    assert_eq!(code, Some(1), "a held failure ended otherwise");
    assert_eq!(
        failed.kept(),
        [""; 0],
        "a held end kept some of the terminal"
    );
    let released = held("exit 3");
    let code = held_until_return(&released, "GATE01's join ended with 3");
    assert_eq!(code, Some(0), "a release held ended as a failure");
    // A session that ended is the end the row meets most, and without
    // a word held its window would only vanish.
    let over = held("exit 0");
    let code = held_until_return(&over, "GATE01's join ended, as a session");
    assert_eq!(code, Some(0), "a session's end held ended as a failure");
}

#[test]
fn asked_to_hold_a_signal_s_end_goes_at_once() {
    // Whoever sent the signal asked the portal to go, and isn't there
    // to press Return. The join's parent is the portal, so the cell
    // here is what sends it.
    let running = held("echo ready; read -r go; kill -TERM $PPID; sleep 300");
    running.until("the window open on the cell", |rows| rows[0] == "ready");
    running.press(KeyCode::Char('i'), KeyModifiers::NONE);
    running.press(KeyCode::Enter, KeyModifiers::NONE);
    assert_eq!(running.ended(), Some(130));
    let said = running.rows().join("\n");
    assert!(
        !said.contains("Return closes"),
        "a window a signal stopped asked for Return: {said}"
    );
    assert!(
        running.given_back(),
        "a signal's end left the terminal raw: {said}"
    );
}

/// The portal run against a node's socket, found by the words it was
/// run with, since its terminal's own child is the shell it runs under.
#[cfg(target_os = "linux")]
fn portal_of(running: &Running) -> String {
    let socket = running.node.socket.display().to_string();
    let started = Timed::start();
    loop {
        let found = std::fs::read_dir("/proc")
            .expect("the processes listed")
            .filter_map(Result::ok)
            .find_map(|process| {
                let pid = process.file_name().into_string().ok()?;
                let line = std::fs::read(process.path().join("cmdline")).ok()?;
                let mut words = line.split(|byte| *byte == 0);
                let runs = words.next() == Some(PORTAL.as_bytes());
                (runs && words.any(|word| word == socket.as_bytes())).then_some(pid)
            });
        if let Some(pid) = found {
            return pid;
        }
        assert!(
            started.within(PATIENCE),
            "no portal runs against {socket}: it {}",
            started.said(PATIENCE)
        );
    }
}

#[cfg(target_os = "linux")]
#[test]
fn a_signal_sent_while_an_end_is_held_lets_go_with_the_terminal_given_back() {
    // No window ever ran, so nothing but the hold itself is there to
    // hear the signal, and the terminal is raw while it waits.
    let running = asked(&["--hold"], json!([]), json!([]), None);
    held_on(&running, "the node holds no cell to open");
    let signalled = Command::new("kill")
        .args(["-TERM", &portal_of(&running)])
        .status()
        .expect("a signal sent");
    assert!(signalled.success(), "the portal couldn't be signalled");
    assert_eq!(
        running.ended(),
        Some(66),
        "a signal sent to a held end ended it otherwise than as it had"
    );
    assert!(
        running.given_back(),
        "a signal sent to a held end left the terminal raw: {:#?}",
        running.rows()
    );
}

#[test]
fn asked_to_hold_a_window_he_closed_goes_at_once() {
    let running = held("echo ready; sleep 300");
    running.until("the cell", |rows| rows[0] == "ready");
    running.press(KeyCode::Esc, KeyModifiers::NONE);
    running.until("normal mode named", in_normal);
    running.type_in(":q");
    running.press(KeyCode::Enter, KeyModifiers::NONE);
    assert_eq!(running.ended(), Some(0));
    let said = running.rows().join("\n");
    assert!(
        !said.contains("Return closes"),
        "a window he closed asked for Return: {said}"
    );
}

#[test]
fn with_no_cell_named_a_node_that_holds_none_is_said_as_nothing_found() {
    let running = asked(&[], json!([]), json!([]), None);
    assert_eq!(running.ended(), Some(66), "no cell to open ended otherwise");
    let said = running.rows().join("\n");
    for part in ["the node holds no cell to open", "mycelium cells"] {
        assert!(said.contains(part), "{part:?} wasn't said: {said}");
    }
}

#[test]
fn a_signal_ends_it_as_interrupted_with_the_terminal_given_back() {
    // The join's parent is the portal, so the cell here is what sends
    // the portal the signal.
    let running = running("echo ready; read -r go; kill -TERM $PPID; sleep 300");
    running.until("the window open on the cell", |rows| rows[0] == "ready");
    running.press(KeyCode::Char('i'), KeyModifiers::NONE);
    running.press(KeyCode::Enter, KeyModifiers::NONE);
    assert_eq!(running.ended(), Some(130));
    assert_eq!(
        running.kept(),
        [""; 0],
        "a signal's end kept some of the terminal"
    );
    assert!(
        running
            .rows()
            .iter()
            .any(|row| row.ends_with("icanon echo")),
        "a signal's end left the terminal raw: {:#?}",
        running.rows()
    );
}

#[test]
fn closing_it_doesn_t_wait_on_a_join_that_ignores_the_hang_up() {
    let running = running("trap '' HUP; echo deaf; sleep 300");
    running.until("the cell", |rows| rows[0] == "deaf");
    running.press(KeyCode::Esc, KeyModifiers::NONE);
    running.until("normal mode named", in_normal);
    running.type_in(":q");
    running.press(KeyCode::Enter, KeyModifiers::NONE);
    assert_eq!(running.ended(), Some(0));
}

#[test]
fn the_leader_s_verbs_float_once_it_has_waited_and_one_of_them_closes_the_window() {
    let running = running("echo ready; sleep 300");
    running.until("the cell", |rows| rows[0] == "ready");
    running.press(KeyCode::Esc, KeyModifiers::NONE);
    running.until("normal mode named", in_normal);
    running.type_in(" ");
    // No key follows the leader, so only the window waking itself
    // draws them.
    running.until("the leader's verbs named", |rows| {
        rows.iter()
            .any(|row| row.trim() == "w  close    leaves the cell running")
    });
    running.type_in("w");
    assert_eq!(running.ended(), Some(0));
}

/// The portal built here under its other name: a link to it in a
/// folder of `home` that no path names, by its whole path.
fn ostiole(home: &Folder) -> String {
    let named = home.0.join("named");
    std::fs::create_dir(&named).expect("a folder for the link");
    let link = named.join("ostiole");
    std::os::unix::fs::symlink(PORTAL, &link).expect("a link to the portal");
    link.display().to_string()
}

#[test]
fn started_as_ostiole_its_help_and_each_refusal_before_a_window_say_ostiole() {
    let home = Folder::new();
    let ostiole = ostiole(&home);
    let typed = |words: &[&str], set: Option<(&str, &str)>| {
        let mut run = Command::new(&ostiole);
        run.args(words).env("NO_COLOR", "1").stdin(Stdio::null());
        for carried in A_SESSION_S {
            run.env_remove(carried);
        }
        let ran = run.envs(set).output().expect("the portal runs");
        let said = [ran.stdout, ran.stderr].concat();
        String::from_utf8_lossy(&said).into_owned()
    };
    for (words, set, says) in [
        (&["--help"][..], None, "ostiole U30BT9"),
        (&["--help"][..], None, "ostiole gate keys"),
        // The codes it ends with are said only as the table is.
        (&["--help", "--json"][..], None, "ostiole itself broke"),
        (&[][..], None, "ostiole draws on a terminal"),
        (
            &["--sideways", "gate"][..],
            None,
            "ostiole takes no --sideways",
        ),
        // A number below nothing is no option to the kit, which leaves
        // it to the line's own reading: that refuses it by name too.
        (&["-5"][..], None, "ostiole takes no -5"),
        (&["gate", "--realm"][..], None, "ostiole --help"),
        (
            &[][..],
            Some((A_SESSION_S[0], "1")),
            "ostiole chooses no cell",
        ),
    ] {
        let said = typed(words, set);
        assert!(said.contains(says), "{words:?} said: {said}");
        // He never reads a name he didn't type.
        assert!(!said.contains("portal"), "{words:?} said: {said}");
    }
}

#[test]
fn started_as_ostiole_it_starts_ostiole_again_and_a_window_s_end_says_ostiole() {
    let cells = json!([cell(
        "GATE01",
        "\u{3c0} - Gate on a Room - core.nix",
        "moving"
    )]);
    // The join's parent is the portal, so the cell here is what
    // sends it the signal, once it has read a line.
    let script = "echo joined as $$; read -r go; kill -TERM $PPID; sleep 300";
    let session = json!({"key": "session:id-GATE01", "held": "h1", "here": true,
        "attach": ["sh", "-c", script]});
    let (node, home) = at_home(cells, session, None);
    let ostiole = ostiole(&home);
    // What his login finds by each name: each keeps that it was
    // run, and the one found as `ostiole` runs the link again.
    let found =
        |name: &str| format!("#!/bin/sh\necho {name} >> \"$HOME/again\"\nexec {ostiole} \"$@\"\n");
    for name in ["portal", "ostiole"] {
        stands_in(&home, name, &found(name));
    }
    let socket = node.socket.display().to_string();
    let line = ["--socket", &socket, "gate"];
    let running = started_as(&ostiole, "xterm-kitty", &line, node, home);
    let joined = |rows: &[String]| rows[0].starts_with("joined as ");
    let first = running.until("the cell over the line", joined);
    running.type_in(":restart");
    running.until("the command typed", |rows| rows[24] == ":restart");
    running.press(KeyCode::Enter, KeyModifiers::NONE);
    running.until("the one started in its place", |rows| {
        joined(rows) && rows[0] != first[0]
    });
    let again = std::fs::read_to_string(running.home.0.join("again")).unwrap_or_default();
    assert_eq!(again, "ostiole\n", "the name it was found again by");
    // An end that names a line to type names it as he typed it.
    running.press(KeyCode::Char('i'), KeyModifiers::NONE);
    running.press(KeyCode::Enter, KeyModifiers::NONE);
    assert_eq!(running.ended(), Some(130), "a signal's end");
    let said = running.rows().join("\n");
    assert!(said.contains("ostiole GATE01"), "its end said: {said}");
    assert!(!said.contains("portal GATE01"), "its end said: {said}");
}

/// Runs the portal with no terminal, and gives its code and what it said.
fn typed_blind(words: &[&str]) -> (Option<i32>, String) {
    typed_blind_by(words, None)
}

/// Runs the portal with no terminal as a command of a pi session's
/// does, one of its names set to a value, or with none as Joel does.
fn typed_blind_by(words: &[&str], set: Option<(&str, &str)>) -> (Option<i32>, String) {
    let mut portal = Command::new(PORTAL);
    portal.args(words).env("NO_COLOR", "1").stdin(Stdio::null());
    for carried in A_SESSION_S {
        portal.env_remove(carried);
    }
    let ran = portal.envs(set).output().expect("the portal runs");
    (
        ran.status.code(),
        String::from_utf8_lossy(&ran.stderr).into_owned(),
    )
}

#[test]
fn it_refuses_a_line_it_can_t_open_a_window_for() {
    for (words, why) in [
        (&[][..], "draws on a terminal"),
        // Asked to hold with no terminal, it's refused as the bare
        // line is, and ends, where a wait for Return would never end.
        (&["--hold"][..], "draws on a terminal"),
        (&["--sideways", "gate"][..], "--sideways"),
        (&["gate", "--realm"][..], "--realm takes a value"),
        (
            &["--socket", "/nowhere.sock", "gate"][..],
            "draws on a terminal",
        ),
    ] {
        let (code, said) = typed_blind(words);
        assert_eq!(code, Some(64), "{words:?} ended otherwise: {said}");
        assert!(said.contains(why), "{words:?} said: {said}");
        // It ends before anything is held, wherever this runs: the
        // words of a hold reach no line that isn't a terminal.
        assert!(
            !said.contains("Return closes"),
            "{words:?} held its end with no terminal: {said}"
        );
    }
}

#[test]
fn it_chooses_no_cell_for_a_command_a_pi_session_ran() {
    for mark in A_SESSION_S {
        // The launcher's own line, run by a session's command.
        let (code, said) = typed_blind_by(&["--hold", "--wait"], Some((mark, "1")));
        assert_eq!(code, Some(64), "{mark} ended otherwise: {said}");
        assert!(
            said.contains("names no cell") && said.contains(mark),
            "{mark} said: {said}"
        );
        assert!(!said.contains("Return closes"), "{mark} held it: {said}");
        // A cell named is past that, at what it's refused for next.
        let (_, said) = typed_blind_by(&["gate"], Some((mark, "1")));
        assert!(said.contains("draws on a terminal"), "{mark} said: {said}");
        // A name set to nothing is one not set.
        let (_, said) = typed_blind_by(&[], Some((mark, "")));
        assert!(said.contains("draws on a terminal"), "{mark} said: {said}");
    }
}
