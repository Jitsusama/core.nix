//! A session on another machine joined from a terminal here, and joined
//! again each time the way there drops: `mycelium attach --on MACHINE`,
//! the words a node serves for a session elsewhere, reached over SSH or
//! by a provider's program. One dropped link closed 17 windows on
//! 2026-11-16, each on a session still running on the other machine.
//!
//! Long because its tests, over half of it, each walk a window through
//! its tries, what the node said of its session and the keys pressed.
//!
//! A join that ends otherwise ends its window with the code it ended
//! with, but for one that failed, with somebody at it, whose session
//! the node still lists running: that window stays, says which session
//! it was and how its join ended, joins again at Return and closes at
//! Ctrl+C or Ctrl+D, with the code Ctrl+C ends anything with, or by
//! itself once the node says the session ended, with the code its
//! join ended with. Two
//! windows on sessions in rooms closed themselves on 2026-12-09, the
//! sessions still running, and nothing was left to say which they had
//! been. A join that ended with 3, as one does whose pi host let the
//! conversation go back to plain pi ([`hold::holder::RELEASED`]), is
//! no such failure: its window closes at once with that code, a line
//! said first where somebody is at it, so what runs in the window
//! next reads that code.
//!
//! A join by the id of a hold its session stands in no more, as a
//! window keeps one from before that machine booted, is led on by
//! this machine's node ([`Joining::led`]): where one row alone
//! there says the session stood in that hold, the window says so
//! and joins the hold the row says it stands in now. The join on
//! the other machine runs as the account its way reaches, which
//! that machine's node may lead nowhere (seen on a room, 11
//! December 2026).
//!
//! A join that is its hold's own program, as the one a session carried
//! to another machine leaves running in its hold here, joins only
//! while a terminal is joined to that hold ([`Windows`]). The holder
//! there counts each join as a terminal, so a join with nobody at it
//! had a session no terminal ever joined read as joined, and as a
//! window lost once its hold here ended (9 December 2026).
//!
//! While a link is down the join keeps one line of it ([`Lost`]), on
//! two short rows so neither wraps: when the link was lost, and the
//! tries since, which count. Where a terminal shows it, what the window
//! showed is moved up whole and the line is kept alone at the window's
//! top, all beneath it cleared as each try begins, so what a try says,
//! SSH or a program that makes its connection, shows through the wait
//! after it and is gone at the next. With the network down some three
//! minutes, each try of each window had added a line of SSH's and a
//! line of the join's beneath the last, none saying when the link went
//! (Joel's home, 9 December 2026).
//!
//! Each try after a drop runs the words the node says join the session
//! now ([`reached_now`]): a window served its words once dialled by a
//! provider its node had left for as long as it stood (the same day).

use std::io;
use std::os::unix::process::ExitStatusExt;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use notify::Watcher as _;
use serde_json::Value;
use tokio::io::{AsyncBufReadExt as _, AsyncWriteExt as _};
use tokio::sync::{mpsc, oneshot};

use crate::client::Client;
use crate::hold;
use crate::link::dial::{KEPT_ALIVE, named};
use crate::record::{Session, State, Window};
use crate::wire::{Event, Reply, Request, Response};

/// The code SSH ends with when it couldn't connect or its connection
/// dropped, rather than one the command there ended with.
pub const DROPPED: i32 = 255;

/// The code a join ends with when the person stops it with Ctrl+C while
/// it waits to join again: 128 and SIGINT's number, as a shell says it.
pub const INTERRUPTED: u8 = 130;

/// What puts a terminal back from the modes a program there set, which
/// SSH leaves set when its way drops, though it puts back the terminal's
/// own settings: the kitty keyboard flags popped first, so Ctrl+C is ^C
/// again, then the alternate screen left, the cursor shown, the wrap at
/// the last column turned on, colour and style put back and the plain
/// character set named the first and shifted in, and mouse and focus
/// reports and bracketed paste turned off. With wrap left off, as a
/// program that draws the whole screen leaves it, each character of a
/// line past the last column is written over that column, so a line
/// wider than the window loses its end unseen; and what is said after
/// a program that drew in colour or in the line-drawing set, cut off,
/// is said in them. None of these moves the cursor.
pub const RESET: &str = "\x1b[<u\x1b[?1049l\x1b[?25h\x1b[?7h\x1b[m\x1b(B\x0f\
                         \x1b[?1000l\x1b[?1002l\x1b[?1003l\x1b[?1006l\x1b[?1004l\x1b[?2004l";

/// How long this machine's node has to say whether a session still runs.
const ASKED_WITHIN: Duration = Duration::from_secs(5);

/// How many times running a join is led on ([`Joining::led`]) with
/// no try between that held. A row says the hold its session stands
/// in now, so one lead reaches it, and two more allow for a session
/// begun again between the node's answer and the try. Past them the
/// window ends as where no row leads: a node whose rows lead round
/// and round has a join ask no more of the other machine.
const LED_MOST: usize = 3;

/// The most bytes a join keeps beside its hold of the session it saw
/// there: as many as are read of it ([`hold::read_small`]).
const KEPT_MOST: usize = 256;

/// The words that join, from a terminal here, the session that `joins`
/// joins on the machine `on`, given `there`, the words that run `joins`
/// there: a `mycelium attach --on` here, in the realm and naming the
/// session as `joins` does, carrying `there` whole after `--`, so it
/// joins again with no link of the node's, as the link may be what
/// dropped. Words that join nothing are `there` as they are.
#[must_use]
pub fn served(on: &str, joins: &[String], there: Vec<String>) -> Vec<String> {
    let Some(at) = joins.iter().position(|word| word == "attach") else {
        return there;
    };
    let (before, after) = joins.split_at(at + 1);
    before
        .iter()
        .cloned()
        .chain(["--on".to_owned(), on.to_owned()])
        .chain(after.iter().cloned())
        .chain(["--".to_owned()])
        .chain(there)
        .collect()
}

/// What bounds how long SSH has to reach a machine and open its
/// session with it, where the words that join give no bound of their
/// own, three times the bound a node's own asks over SSH carry, which
/// open no window. A try begun while
/// the way is down then ends as a dropped way does within seconds,
/// and the next follows it, where it waited as long as the system
/// lets a connection wait, minutes after the way was back (Joel's
/// home, 9 December 2026). A machine slower than this to answer is
/// tried again too, where it was waited for: so the bound is some ten
/// times what the slowest of twenty connects from that home took to
/// the end of SSH's key exchange through a tunnel's own program
/// (1.45 seconds), since many windows that lose one link start as
/// many tunnels at once, and a try cut short after the far SSH let
/// it in counts there against every later one from the same
/// address.
const CONNECTS_WITHIN: &str = "ConnectTimeout=15";

/// `words` that join over SSH, with [`KEPT_ALIVE`]'s options and
/// [`CONNECTS_WITHIN`] given after `ssh` where the words give none of
/// that name, so a way that dies unsaid ends within seconds and is
/// joined again, and a try into a way that is down ends too, even by
/// words a node served before it gave them itself. Words that run
/// anything but `ssh` are as they are.
#[must_use]
pub fn kept_alive(words: Vec<String>) -> Vec<String> {
    let [interval, count] = KEPT_ALIVE;
    over_ssh_with(words, &[interval, count, CONNECTS_WITHIN])
}

/// `words` that run `ssh`, with each of `options` they give none of
/// that name given after `ssh`, ahead of all they say. Words that run
/// anything but `ssh` are as they are.
fn over_ssh_with(mut words: Vec<String>, options: &[&str]) -> Vec<String> {
    let ssh = words.first().is_some_and(|program| {
        Path::new(program)
            .file_name()
            .is_some_and(|name| name == "ssh")
    });
    if !ssh {
        return words;
    }
    // SSH reads options up to its destination; `--` before it ends them.
    let ends = words
        .iter()
        .skip(1)
        .position(|word| word == "--")
        .map_or(words.len(), |at| at + 1);
    let given: Vec<String> = words[1..ends]
        .iter()
        .map(|word| named(word.strip_prefix("-o").unwrap_or(word)))
        .collect();
    let adding: Vec<String> = options
        .iter()
        .filter(|option| !given.contains(&named(option)))
        .flat_map(|option| ["-o".to_owned(), (*option).to_owned()])
        .collect();
    words.splice(1..1, adding);
    words
}

/// What gives a terminal its whole height back before a line is kept
/// at its top ([`Lost`]): origin mode turned off, so a row is counted
/// from the terminal's first; the left and right margins turned off
/// and the scroll margins put back to its first and last rows, so a
/// new line at the last moves all it shows up; and colour and style
/// put back, so what is cleared is cleared plain. A program that set
/// them and whose link dropped leaves them set, and [`RESET`] puts no
/// margin back: margins put back send the cursor to the first row,
/// where a line said in place must not go.
const WHOLE: &str = "\x1b[?6l\x1b[?69l\x1b[r\x1b[m";

/// A link to a machine lost and tried for again, as the one line a
/// join keeps of it says, on two rows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Lost {
    /// The machine the link went to.
    pub on: String,
    /// The time of day the link was lost, by this machine's clock.
    pub at: String,
    /// How many tries have followed, the one about to be made among
    /// them.
    pub tries: u32,
    /// How many rows high the terminal was at the try before, 0
    /// before any and where it said no height.
    was: u16,
}

impl Lost {
    /// The line's two rows: when the link was lost, then which try
    /// this is and what closes the window. As one row they are 84
    /// columns with a machine's name of five letters and wrapped in
    /// most windows, and a room's name is 34: two rows on purpose
    /// read whole where a wrap breaks a word wherever the window
    /// ends.
    #[must_use]
    pub fn rows(&self) -> [String; 2] {
        let Self { on, at, tries, .. } = self;
        [
            format!("Lost the link to {on} at {at}."),
            format!("Trying again (try {tries}). Ctrl+C closes this window."),
        ]
    }

    /// What keeps the line alone at the top of a terminal `rows` high,
    /// or none where the terminal says no height. The terminal is
    /// given its whole height back first ([`WHOLE`]). Then, where it
    /// is taller than it was at the try before, as it is at the first
    /// try, what it shows is moved up whole, by as many new lines from
    /// its last row as it has rows, so its scrollback keeps what an
    /// erase would lose: a terminal made taller, after it was made
    /// shorter too, may have filled its new rows from its scrollback,
    /// and one that said no height at the try before had its line
    /// said beneath what it showed. The last row is reached by
    /// a row number past any terminal's, which each takes as its last,
    /// so a height read too low still starts from the bottom. Then, at
    /// every try, the terminal is cleared from its first row down and
    /// the line said there, ended: what the try before said beneath
    /// it is gone, and what this one says follows it.
    ///
    /// A line kept in place on a row of its own could not be. A
    /// program that makes SSH's connection says what it will each time
    /// it starts, at no level of SSH's, and SSH's own word of a
    /// connection closed is of the level that ends a link for good;
    /// and a row that scrolled is not where it was.
    fn kept(&mut self, rows: u16) -> Option<String> {
        let was = std::mem::replace(&mut self.was, rows);
        if rows == 0 {
            return None;
        }
        let up = if rows > was {
            format!("\x1b[9999;1H{}", "\n".repeat(usize::from(rows)))
        } else {
            String::new()
        };
        let [lost, trying] = self
            .rows()
            .map(|row| crate::declared::controls_escaped(&row));
        Some(format!("{WHOLE}{up}\x1b[H\x1b[J{lost}\r\n{trying}\r\n"))
    }
}

/// How long a join waits before each try again.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Waits {
    /// The first wait, and the wait again after a try that held.
    pub first: Duration,
    /// The longest, however many tries in a row dropped.
    pub most: Duration,
    /// How long a try must have run to count as joined, so the drop that
    /// ends it waits only `first` again: longer than a try that died
    /// connecting at each of two addresses, [`CONNECTS_WITHIN`] at
    /// each, which joined nothing. And how long a node must keep a
    /// join's word of its window for it to be told again after
    /// `first` ([`tells`]).
    pub held: Duration,
    /// How long the node has to say a session ended whose join ended
    /// otherwise than as a dropped way does, before its window stays: a
    /// session's end reaches the node here after its join has ended.
    /// And how long a window that stays waits before each time it asks
    /// the node again, since a home node holds a room's word of an end
    /// for longer than this before carrying it out.
    pub settles: Duration,
}

impl Default for Waits {
    fn default() -> Self {
        Self {
            first: Duration::from_secs(1),
            most: Duration::from_secs(30),
            held: Duration::from_secs(45),
            settles: Duration::from_secs(2),
        }
    }
}

/// Whether a session joined still runs, as this machine's node knows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Still {
    /// It runs, or its machine is out of reach, so it may; said by its
    /// title or else its id.
    Runs(String),
    /// It has ended, said by its title or else its id.
    Ended(String),
    /// The node doesn't say: it lists no such session, or didn't answer.
    Unknown,
}

/// Which session a join joins, as the node lists it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Target {
    /// One a holder keeps, by its held id.
    Held(String),
    /// A conversation within a pi host, by the host's key and the
    /// conversation's id.
    Hosted {
        /// The host's key.
        host: String,
        /// The conversation's id.
        conversation: String,
    },
}

impl Target {
    fn is(&self, session: &Session) -> bool {
        match self {
            Self::Held(id) => session.held.as_deref() == Some(id),
            Self::Hosted { host, conversation } => {
                session.host.as_deref() == Some(host)
                    && session.conversation.as_deref() == Some(conversation)
            }
        }
    }

    fn id(&self) -> &str {
        match self {
            Self::Held(id) => id,
            Self::Hosted { conversation, .. } => conversation,
        }
    }
}

/// Whether the session `target` names on `on` still runs, as `sessions`,
/// the node's, say: ended only when they list it ended and not parked for
/// its holder to start again as it is joined. One they don't list is
/// unknown, since a link may not have carried it yet, and joining one
/// gone indeed fails there with a code of its own, ending the join.
#[must_use]
pub fn still(sessions: &[Session], on: &str, target: &Target) -> Still {
    let Some(session) = sessions
        .iter()
        .find(|session| session.machine == on && target.is(session))
    else {
        return Still::Unknown;
    };
    let title = session
        .title
        .as_deref()
        .map(str::trim)
        .filter(|title| !title.is_empty());
    let name = title.unwrap_or(target.id()).to_owned();
    let parked = session.presence.get("state").and_then(Value::as_str) == Some("parked");
    if session.state != State::Ended || parked {
        return Still::Runs(name);
    }
    Still::Ended(name)
}

/// Where a join of a hold that holds its session no more is led on:
/// the hold this machine's node says the session stands in now.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Led {
    /// The hold the join named, which its session stood in before.
    pub was: String,
    /// The hold the node says it stands in now, joined in its place.
    pub now: String,
    /// The session, by its title or else the id of that hold.
    pub name: String,
}

/// What hears the keys of a window that stays ([`Joining::hears`]).
pub struct Hearing {
    /// The person's next key that says anything, once it is typed.
    pub key: oneshot::Receiver<Key>,
    /// What, let go, has the terminal read for that key no more;
    /// none where nothing reads one.
    pub leaves: Option<std::os::unix::net::UnixStream>,
}

impl Hearing {
    /// Has the terminal read for a key no more, and answers the key
    /// heard before that, where one was. Once it answers, nothing of
    /// this reads the terminal: what is typed from then is the next
    /// join's, whole.
    pub async fn left(mut self) -> Option<Key> {
        let Some(leaves) = self.leaves.take() else {
            return self.key.try_recv().ok();
        };
        drop(leaves);
        self.key.await.ok()
    }
}

/// A session joined over a way that drops.
pub trait Joining {
    /// Runs the words that join it once, answering the code they ended
    /// with.
    fn join(&mut self) -> impl Future<Output = io::Result<i32>>;

    /// Whether it still runs there, as this machine's node knows it.
    fn still(&mut self) -> impl Future<Output = Still>;

    /// Where this machine's node leads the join on from the hold it
    /// names, which no session it lists stands in: the hold of the
    /// one session it says stood in that hold before, which the next
    /// try joins in its place. None where it leads nowhere.
    fn led(&mut self) -> impl Future<Output = Option<Led>>;

    /// Puts the person's terminal back as it was before the join there
    /// set its modes, which a dropped way leaves set.
    fn reset(&mut self);

    /// Says `line` to the person.
    fn say(&mut self, line: &str);

    /// The time of day, by this machine's clock, as [`Lost`] says it.
    fn now(&self) -> String;

    /// Says the line of `lost` to the person as a try for the link
    /// again begins: where a terminal shows it, alone at the top of
    /// the window, all the try before it said cleared from beneath it,
    /// so one line stays and counts; and elsewhere as a line of its
    /// own.
    fn counts(&mut self, lost: &mut Lost);

    /// Whether somebody is there to ask what to do once a try has
    /// ended with `code`, which no dropped way ends with.
    fn stays(&self, code: i32) -> bool;

    /// Drops what was typed at the try that ended, which was meant for
    /// the program joined, and answers what hears the person's next
    /// key that says anything ([`Key`]): Ctrl+C or Ctrl+D where the
    /// terminal hands it over as a key, the end of what is typed, that the
    /// terminal has gone, as an answer that never comes is read too,
    /// or Return, which joins again, but only once `returns` says
    /// the person was asked: a Return typed before answers nothing.
    /// A terminal the try left read by the character is left
    /// answering each key as it comes, whatever least count it had.
    /// It borrows nothing, so the node is asked on while it waits,
    /// and the terminal is read for that key until what this
    /// answers is let go ([`Hearing`]).
    fn hears(&mut self, returns: Arc<AtomicBool>) -> Hearing;

    /// Says `line` to the person, dropping first what was typed and
    /// not yet heard, which answers nothing asked since.
    fn asks(&mut self, line: &str);
}

/// What the person's next key that says anything was, at a window
/// that stays.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    /// Return, which joins again.
    Return,
    /// Ctrl+C, handed over as a key rather than as a signal.
    CtrlC,
    /// Ctrl+D, which ends what is typed at a terminal read by the
    /// line and is handed over as a key at one read by the
    /// character: the person's own close, as Ctrl+C is.
    Ended,
    /// None: the terminal has gone.
    Gone,
}

/// Ctrl+C as a terminal hands it over where a join left it passing
/// keys on as they are typed, rather than as a signal.
const CTRL_C: u8 = 3;

/// Ctrl+D as such a terminal hands it over: read by the line, a
/// terminal ends what is typed at it and hands no byte over.
const CTRL_D: u8 = 4;

/// The byte that opens a key spelt out as a control sequence.
const ESCAPE: u8 = 0x1b;

/// The most bytes of a key spelt out that are kept: a longer one
/// spells no key this window knows.
const SPELT_WITHIN: usize = 24;

/// What `byte` says, read as it is: Return, Ctrl+C or Ctrl+D handed
/// over as a key, or nothing.
fn plain(byte: u8) -> Option<Key> {
    match byte {
        b'\r' | b'\n' => Some(Key::Return),
        CTRL_C => Some(Key::CtrlC),
        CTRL_D => Some(Key::Ended),
        _ => None,
    }
}

/// The key that `spelling`, what a terminal sent after an escape and
/// a bracket up to the byte that ends it, says was pressed, where it
/// is Ctrl+C or Ctrl+D, each the person's own close: a program
/// joined may leave the terminal spelling each key out, by either of
/// two protocols, and what puts the terminal back takes back only
/// the first, and only once the window stays. One gives the key's
/// code, then its modifiers and, after a colon, whether it was
/// pressed or let go, and ends with `u`; the other gives 27, the
/// modifiers and then the code, and ends with `~`. The modifiers are
/// one more than the keys held, Control being 4, and count Caps Lock
/// and Num Lock from 64 up, which are no key held, above the six
/// that are. A key let go, and either with another key held, close
/// nothing.
fn spelt(spelling: &[u8]) -> Option<Key> {
    let (last, fields) = spelling.split_last()?;
    let fields = std::str::from_utf8(fields).ok()?;
    // The first two numbers of each field.
    let mut fields = fields.split(';').map(|field| {
        let mut numbers = field.split(':').map(|number| number.parse::<u32>().ok());
        (numbers.next().flatten(), numbers.next().flatten())
    });
    let first = fields.next().and_then(|(number, _)| number);
    let (modifiers, event) = fields.next().unwrap_or((None, None));
    let code = match last {
        b'u' => first,
        b'~' if first == Some(27) => fields.next().and_then(|(number, _)| number),
        _ => None,
    };
    let held = modifiers.unwrap_or(1).saturating_sub(1) & 0b11_1111;
    if held != 4 || event == Some(3) {
        return None;
    }
    match u8::try_from(code?).ok()? {
        b'c' => Some(Key::CtrlC),
        b'd' => Some(Key::Ended),
        _ => None,
    }
}

/// What `byte`, the next read at a terminal, says with what came
/// before it of a key spelt out, kept in `spelling`. A control byte,
/// or anything but a bracket after the escape, ends a spelling
/// unfinished and is read for itself.
fn heard(spelling: &mut Option<Vec<u8>>, byte: u8) -> Option<Key> {
    let Some(mut so_far) = spelling.take() else {
        if byte == ESCAPE {
            *spelling = Some(Vec::new());
            return None;
        }
        return plain(byte);
    };
    if byte < b' ' || (so_far.is_empty() && byte != b'[') {
        return heard(spelling, byte);
    }
    so_far.push(byte);
    if so_far.len() > 1 && (b'@'..=b'~').contains(&byte) {
        return spelt(&so_far[1..]);
    }
    if so_far.len() < SPELT_WITHIN {
        *spelling = Some(so_far);
    }
    None
}

/// What a terminal waited on says of itself where it has gone.
fn gone() -> rustix::event::PollFlags {
    use rustix::event::PollFlags;
    PollFlags::HUP | PollFlags::ERR | PollFlags::NVAL
}

/// Whether a read of `terminal` that came back empty is the end of
/// what is typed there: it answers for its modes, is read by the
/// line, and says no hang-up asked again at once. An ask a signal
/// cut short says nothing either way and is asked again, as where
/// a terminal is waited on.
fn ended(terminal: &impl std::os::fd::AsFd) -> bool {
    use rustix::event::{PollFd, PollFlags, Timespec, poll};
    use rustix::termios::{LocalModes, tcgetattr};
    let by_line =
        tcgetattr(terminal).is_ok_and(|modes| modes.local_modes.contains(LocalModes::ICANON));
    let mut asked = [PollFd::new(terminal, PollFlags::IN)];
    let at_once = Timespec {
        tv_sec: 0,
        tv_nsec: 0,
    };
    let went = loop {
        match poll(&mut asked, Some(&at_once)) {
            Ok(_) => break asked[0].revents().intersects(gone()),
            Err(rustix::io::Errno::INTR) => {}
            Err(_) => break true,
        }
    };
    by_line && !went
}

/// The next key typed at this terminal that says anything, each other
/// passed over: Return once `returns` says the person was asked,
/// Ctrl+C or Ctrl+D handed over as a key, as one byte or spelt out
/// ([`spelt`]), the end of what is typed, or none where
/// the terminal has gone. The
/// terminal is waited on until it says it has something to read, and
/// only then read: a join's program shares it, and may leave it
/// answering a read at once though nothing is typed, by its flags.
/// One that has gone says so as it is waited on, by its hang-up. A
/// read that comes back empty once the terminal said it had
/// something is the end of what is typed where the terminal is read
/// by the line, as Ctrl+D is there, unless the terminal went between
/// the two, which it says when asked again or by answering for no
/// modes: read again, either would answer the same without end. One
/// read by the character answers with nothing only where it is left
/// no least count, which [`Joining::hears`] gives it, so an empty
/// read there is the terminal gone. None once the other end of
/// `left` is let go ([`Hearing`]), which it is asked each time before
/// the terminal is read: a key that came with that word is left
/// unread for the join that follows, which a reader still at the
/// terminal would take keys from.
fn typed(returns: &AtomicBool, left: &std::os::unix::net::UnixStream) -> Option<Key> {
    use rustix::event::{PollFd, PollFlags, poll};
    use rustix::io::Errno;
    let terminal = rustix::stdio::stdin();
    let mut key = [0_u8; 1];
    let mut spelling = None;
    loop {
        let mut typed = [
            PollFd::new(&terminal, PollFlags::IN),
            PollFd::new(left, PollFlags::IN),
        ];
        match poll(&mut typed, None) {
            Ok(_) if !typed[1].revents().is_empty() => return None,
            Ok(_) if typed[0].revents().intersects(gone()) => return Some(Key::Gone),
            Ok(_) => {}
            Err(Errno::INTR) => continue,
            Err(_) => return Some(Key::Gone),
        }
        // Read before the key is: a Return typed before the person
        // was asked is then never taken for one typed after.
        let asked = returns.load(Ordering::Acquire);
        match rustix::io::read(terminal, &mut key[..]) {
            Ok(1) => match heard(&mut spelling, key[0]) {
                Some(Key::Return) if !asked => {}
                Some(key) => return Some(key),
                None => {}
            },
            // A signal came, or another reader took the key from a
            // terminal that answers at once by its flags: it is
            // waited on again.
            Err(Errno::INTR | Errno::AGAIN) => {}
            Ok(_) if ended(&terminal) => return Some(Key::Ended),
            Ok(_) | Err(_) => return Some(Key::Gone),
        }
    }
}

/// What `key`, heard at a window that stays on a join that ended
/// with `ended`, ends the command with: none at Return, which joins
/// again; 130 at Ctrl+C and at Ctrl+D, each the
/// person's own close and no failure of the join; and the join's
/// own code where the terminal has gone.
fn closes(key: Key, ended: u8) -> Option<u8> {
    match key {
        Key::Return => None,
        Key::CtrlC | Key::Ended => Some(INTERRUPTED),
        Key::Gone => Some(ended),
    }
}

/// `title` between quotes, each quote and backslash of its own behind
/// a backslash: it is the session's own word, so none of it may read
/// as this window's.
fn quoted(title: &str) -> String {
    let mut quoted = String::from('"');
    for letter in title.chars() {
        if matches!(letter, '"' | '\\') {
            quoted.push('\\');
        }
        quoted.push(letter);
    }
    quoted.push('"');
    quoted
}

/// What a window says as it stays on the session `title` on `on`
/// whose join ended with `code`, before it says what the person may
/// do ([`ACTS`]). It says listed and not running: a session whose
/// machine is out of reach, or parked for its holder to start again,
/// is listed too.
fn staying(title: &str, on: &str, code: i32) -> String {
    format!(
        "{} is still listed on {on}, and its join ended with {code}.",
        quoted(title)
    )
}

/// What a window says as it closes on a join on `on` that ended as
/// one does whose pi host let the conversation go back to plain pi
/// ([`hold::holder::RELEASED`]). What happened is said first, for
/// the person who reads it, and the code last: nothing but the code
/// says the host did, so the line says whose word it is (the lead's
/// word of 11 December 2026).
fn released(on: &str) -> String {
    format!(
        "The pi host on {on} let the conversation go back to plain pi, so this window isn't \
         kept to join it again: its join ended with {}, which is how the host says so.",
        hold::holder::RELEASED
    )
}

/// What a window says as it is led on, on `on`, from the hold it
/// named to the hold its session stands in now ([`Joining::led`]):
/// both ids, so its person knows which hold the window is on from
/// then, and whose word it is. The session's name is its own word,
/// said between quotes ([`quoted`]).
fn led_on_line(on: &str, led: &Led) -> String {
    let Led { was, now, name } = led;
    format!(
        "Joining {now} on {on} in place of {was}: {} stood in {was} before, and this machine's \
         node says it is held as {now} now.",
        quoted(name)
    )
}

/// What a person may do at a window that stays, said a line each
/// after the line that names its session and none wider than 40
/// columns: a title and a machine's name run as long as they like,
/// and what the keys do must read whole in a window however narrow.
const ACTS: [&str; 2] = [
    "Return joins it again.",
    "Ctrl+C or Ctrl+D closes this window.",
];

/// Says to the person at `joining` what they may do there.
fn acts(joining: &mut impl Joining) {
    for act in ACTS {
        joining.say(act);
    }
}

/// The terminals joined to the hold a join is the program of, as that
/// hold's record counts them, heard of as the record changes: the
/// hold's folder is watched, and nothing is read on a clock.
pub struct Windows {
    /// The folder the hold's record lies in.
    dir: PathBuf,
    /// The hold's id.
    id: String,
    /// This process's parent, which the record names as the hold's
    /// holder where this is the hold's own program.
    parent: u32,
    /// Whether it is yet judged that the hold is this process's own
    /// ([`Self::counts`]).
    judged: bool,
    /// The session this join last saw listed in the hold it joins,
    /// kept across the watches it makes of the node.
    seat: Option<Seat>,
    /// The node's being watched for a session listed in the hold,
    /// or a session's being written again, where either is or was
    /// ([`Self::learns`]).
    learning: Option<Learning>,
    /// Where the node listed that session instead at the last ask
    /// made after a try dropped, if it did ([`Self::notes`]).
    elsewhere: Option<Elsewhere>,
    /// How many such asks in a row the node answered with no session
    /// running in the hold joined.
    gone: u32,
    /// The move this join last said it does not follow, said once.
    refused: Option<Moved>,
    /// Whether the try that ended last dropped, until the ask made
    /// after it is noted.
    dropped: bool,
    /// Told each time anything of the hold's own changes in `dir`.
    changed: mpsc::UnboundedReceiver<()>,
    /// The watch, which lasts as long as this is kept.
    _watching: notify::RecommendedWatcher,
}

/// Where this machine's node listed the session a join's try
/// dropped from, at the ask made after the drop.
struct Elsewhere {
    /// The session's id, which its carries are asked for by.
    id: String,
    /// Where it is listed.
    moved: Moved,
    /// The account the system says what answered runs as.
    by: Option<u32>,
}

/// How many asks in a row, each after a try that dropped, the node
/// answers with no session running in the hold joined before a
/// session it lists on another machine with no carry on record is
/// followed there: two, so one listing read between a session's
/// going and its coming back moves no window.
const GONE_AT: u32 = 2;

/// How long a join waits for the record of the hold it is named to
/// be written: a holder writes it once its first program has
/// started, so a join that is that program may read before it is
/// there, as one a holder starts again never does.
const RECORDED_WITHIN: Duration = Duration::from_secs(2);

/// How long a session this machine's node lists no more has to be
/// listed again before a join that waits for a window takes it to
/// have ended, where no carry is said to take it elsewhere: ten
/// minutes. A node lists a session no more once it has ended, while
/// its machine's node is replaced under it, and while a carry takes
/// it to another machine, whose node lists it only once its trees
/// have arrived and it has been taken up there, minutes on. An idle
/// join kept ten minutes after a session truly ended costs nothing
/// its person feels; a hold ended under a session that still runs is
/// the one way left to it gone, which they do.
pub const LEFT_AFTER: Duration = Duration::from_secs(600);

/// The part of that wait a session must stand listed on another
/// machine, and none in its hold, before a join that waits follows
/// it there: a three-hundredth, two seconds of the ten minutes. A
/// node says each session's change by itself, so one that lists a
/// session elsewhere may come a moment before one that lists it in
/// its hold again, as where a carry started its arrival and failed
/// after; whatever is said inside that time is read first. It runs
/// from when the session was first listed so: a later change of it
/// there that leaves its title and the words that join it as they
/// were begins nothing again.
const FOLLOWED_AFTER_PART: u32 = 300;

/// How long what a join started has to end, once hung up, before the
/// process it started is killed.
const HUNG_UP_WITHIN: Duration = Duration::from_secs(2);

/// What a join ends with once its own terminal has hung up, while
/// it waits for a window, while the words it ran run, or before it
/// tries again: as a shell says of a process a hang-up ended.
const HUNG_UP: i32 = 129;

impl Windows {
    /// Those of the hold this process was named: the one its holder
    /// named it ([`hold::HELD_SAID`]), in the folder of the mark it
    /// named ([`hold::PARKED_SAID`]), its folder watched from here
    /// on. None for a process named no hold, or where that folder
    /// can't be watched: it joins as it did before. Whether the hold
    /// is this process's own is judged as it first waits
    /// ([`Self::counts`]).
    #[must_use]
    pub fn of_own_hold() -> Option<Self> {
        let said = |name: &str| std::env::var_os(name).filter(|said| !said.is_empty());
        let id = said(hold::HELD_SAID)?.into_string().ok()?;
        let dir = PathBuf::from(said(hold::PARKED_SAID)?).parent()?.to_owned();
        let parent = rustix::process::getppid()?.as_raw_nonzero().get();
        let (tell, changed) = mpsc::unbounded_channel();
        let own = format!("{id}.");
        let mut watching = crate::watching::watcher(move |event: notify::Result<notify::Event>| {
            // What can't be read as an event may be one of its own.
            let its = event.map_or(true, |event| {
                event.need_rescan() || event.paths.iter().any(|path| named_as(path, &own))
            });
            if its {
                let _ = tell.send(());
            }
        })
        .ok()?;
        watching
            .watch(&dir, notify::RecursiveMode::NonRecursive)
            .ok()?;
        Some(Self {
            dir,
            id,
            parent: u32::try_from(parent).ok()?,
            judged: false,
            seat: None,
            learning: None,
            elsewhere: None,
            gone: 0,
            refused: None,
            dropped: false,
            changed,
            _watching: watching,
        })
    }

    /// Notes what the node answered, as `by`, an ask of its
    /// sessions: `sessions`, all it lists, the hold joined being
    /// `target` on `on`. Where one runs in that hold nothing is
    /// kept, whatever the ask came after. Otherwise only the ask
    /// made after a try dropped counts, and the others, made while a
    /// window stays after its words ended otherwise, say nothing of
    /// a way gone: it is counted, and where the session last seen
    /// there is listed on another machine, that is kept for the try
    /// that follows ([`Over::follows_from_a_drop`]).
    fn notes(&mut self, sessions: &[Session], on: &str, target: &Target, by: Option<u32>) {
        let dropped = std::mem::take(&mut self.dropped);
        if matches!(still(sessions, on, target), Still::Runs(_)) {
            (self.gone, self.elsewhere, self.refused) = (0, None, None);
            return;
        }
        if !dropped {
            return;
        }
        self.gone = self.gone.saturating_add(1);
        let seat = self.seat.clone().or_else(|| self.kept(on, target));
        self.elsewhere = seat.and_then(|seat| {
            let moved = seat.moved(sessions, on)?;
            let id = seat.id;
            Some(Elsewhere { id, moved, by })
        });
    }

    /// The session kept beside this hold as the one last seen in the
    /// hold `target` names on `on` ([`hold::named::seat`]), going by
    /// that hold's id until the node lists it with a title. None
    /// where none is kept; where what is kept is not three words and
    /// a new line; or where it was seen on another machine or in
    /// another hold, as one kept before this hold was pointed where
    /// it joins now, which says nothing of the hold joined since.
    fn kept(&self, on: &str, target: &Target) -> Option<Seat> {
        let said = hold::read_small(&hold::named::seat(&self.dir, &self.id))?;
        let mut words = said.strip_suffix('\n')?.split(' ');
        let (id, machine, held) = (words.next()?, words.next()?, words.next()?);
        let whole = words.next().is_none() && one_word(id);
        let here = machine == on && held == target.id();
        (whole && here).then(|| Seat::of(id, target.id().to_owned()))
    }

    /// Has the session of the hold `target` on `on` kept beside
    /// this hold, by a task nothing waits for, where none is kept,
    /// or another than the one known here, and no such task still
    /// stands for it. Where none is known and none kept, the node at
    /// `node` is watched until it lists one there: a join
    /// that starts with a terminal already joined never waited, so
    /// it watched nothing and saw no session there. The session the
    /// node comes to list is kept beside this hold ([`keeps`]) and
    /// the watch let go ([`listed_in`]): one not listed yet as the
    /// try begins is so learnt as it is, on no clock and by no
    /// second ask. A watch that ended with none listed, the node or
    /// the watch gone, as at each time the node is replaced, is made
    /// again after `again` and a part of it more that this process's
    /// number sets ([`spread`]), so the joins a node's going ends the
    /// watches of come back over that long and not at once, each no
    /// oftener than once in `again` while the node stays away. A node
    /// that serves no watch is asked no more before the join's next
    /// try. A session whose seat can't be written, one so listed,
    /// one this join saw as it waited for a window or one the watch
    /// of its try before heard ([`Over::runs_watched`]), is written
    /// again after the same wait, and so on until it is kept or the task
    /// is let go, of the id in hand: the node, which answered
    /// already, is asked nothing for it. A task still to write
    /// another session than the one known here is let go first,
    /// and one made for the one known: left standing it wrote its
    /// older session once the seat could be written, and nothing
    /// wrote the newer before a try after that (our council
    /// 000153). Nothing is said of any of it: a join's only voice
    /// is its person's window. What the node never says takes
    /// nothing away that is kept.
    fn learns(&mut self, node: &Path, on: &str, target: &Target, again: Duration) {
        // One known here with none kept, or another than is kept,
        // was seen as its seat could not be written, or is of words
        // that are never kept.
        let known = self.seat.as_ref().map(|seat| seat.id.clone());
        let kept = self.kept(on, target).map(|seat| seat.id);
        if kept.is_some() && (known.is_none() || known == kept) {
            return;
        }
        let stands = |learning: &Learning| {
            let (of, known) = (learning.of.as_ref(), known.as_ref());
            let other = of.zip(known).is_some_and(|(of, known)| of != known);
            !other && !learning.task.is_finished()
        };
        if self.learning.as_ref().is_some_and(stands) {
            return;
        }
        self.learns_no_more();
        let (node, on, target) = (node.to_owned(), on.to_owned(), target.clone());
        let (dir, id) = (self.dir.clone(), self.id.clone());
        let of = known.clone();
        let task = tokio::spawn(async move {
            let wait = again + spread(again);
            let session = if let Some(session) = known {
                tokio::time::sleep(wait).await;
                session
            } else {
                loop {
                    match listed_in(&node, &on, &target).await {
                        Learnt::Session(session) => break session,
                        Learnt::Unserved => return,
                        Learnt::Went => tokio::time::sleep(wait).await,
                    }
                }
            };
            while keeps(&dir, &id, &session, &on, target.id()).is_err() {
                tokio::time::sleep(wait).await;
            }
        });
        self.learning = Some(Learning { of, task });
    }

    /// Lets go the watch [`Self::learns`] made, or what it made to
    /// write a seat again, where it still stands or is to be made
    /// again: a join that waits for a window watches the node
    /// itself, and keeps what it sees, and a try that begins
    /// knowing another session than the one a task is to write has
    /// one made for that ([`Self::learns`]). The task is
    /// ended where it next waits, and what it keeps it keeps without
    /// waiting, so on the one thread a join runs on it writes
    /// nothing once this has answered.
    fn learns_no_more(&mut self) {
        if let Some(learning) = self.learning.take() {
            learning.task.abort();
        }
    }

    /// What is told each session that a watch of this hold's
    /// join comes to see in the hold `target` names on `on`, a
    /// window on the hold ([`watched`]): it lets go the task
    /// [`Self::learns`] left standing as this is made, where one
    /// is, then hands the one seen to [`keeps`] to write beside
    /// the hold, once, whatever comes of it. It borrows nothing
    /// of these windows.
    fn keeps_seen(&self, on: &str, target: &Target) -> impl FnMut(&Seat) + use<> {
        let (dir, id) = (self.dir.clone(), self.id.clone());
        let (on, held) = (on.to_owned(), target.id().to_owned());
        let older = self.learning.as_ref();
        let older = older.map(|learning| learning.task.abort_handle());
        move |seen: &Seat| {
            if let Some(older) = &older {
                older.abort();
            }
            let _ = keeps(&dir, &id, &seen.id, &on, &held);
        }
    }

    /// Whether the hold is this process's own and counts the
    /// terminals joined to it: its record says this process's parent
    /// is its holder and says a count of its own. Not so of a join a
    /// held program started, which inherits that program's names but
    /// is no child of its holder; of a hold whose holder is from
    /// before the count, whatever marks its joins left beside the
    /// record; or of a record not there within [`RECORDED_WITHIN`],
    /// waited for by the watch set before it was first read, or one
    /// that can't be read: each joins as it did before.
    async fn counts(&mut self) -> bool {
        let read = async {
            loop {
                if let Some(held) = recorded(&self.dir, &self.id) {
                    return held;
                }
                if self.changed.recv().await.is_none() {
                    std::future::pending::<()>().await;
                }
            }
        };
        let held = tokio::time::timeout(RECORDED_WITHIN, read).await;
        held.is_ok_and(|held| held.holder == self.parent && held.joined.is_some())
    }

    /// Whether a terminal is joined to the hold. A record that can't
    /// be read says one is, so a join is never held back by what the
    /// record doesn't say.
    fn open(&self) -> bool {
        recorded(&self.dir, &self.id).is_none_or(|held| held.joined != Some(0))
    }

    /// Waits until [`Self::open`] answers `open`, reading the record
    /// again at each change of it, and for good once the watch ends.
    async fn turns(&mut self, open: bool) {
        while self.open() != open {
            if self.changed.recv().await.is_none() {
                std::future::pending::<()>().await;
            }
        }
    }
}

/// A task [`Windows::learns`] made, which nothing waits for.
struct Learning {
    /// The session whose seat it is to write again, none where it
    /// watches the node for one.
    of: Option<String>,
    /// The task itself.
    task: tokio::task::JoinHandle<()>,
}

/// What a watch made to learn a hold's session came to.
enum Learnt {
    /// The id of a session the node lists in the hold.
    Session(String),
    /// The node, or the watch, went with none listed there.
    Went,
    /// The node answered the ask otherwise than by watching.
    Unserved,
}

/// The part of `again` more that this process waits before it
/// watches a node again that went: as many thirtieths of it as are
/// left of this process's number, mixed, divided by thirty, so none
/// to twenty-nine seconds of a thirty-second wait. The number is
/// mixed first, each bit of it stirred into the rest: joins opened
/// in one go have numbers a like stride apart, and a stride that
/// shares a factor with thirty put the plain remainders on a few
/// of the thirty instants, the same ones each time (our council
/// 000124). Mixed, they fall as chance would have them, whatever
/// the stride: some still share an instant, as any drawn do.
fn spread(again: Duration) -> Duration {
    // The last step of MurmurHash3, for 32 bits.
    let mut mixed = std::process::id();
    mixed ^= mixed >> 16;
    mixed = mixed.wrapping_mul(0x85eb_ca6b);
    mixed ^= mixed >> 13;
    mixed = mixed.wrapping_mul(0xc2b2_ae35);
    mixed ^= mixed >> 16;
    again * (mixed % 30) / 30
}

/// The session the node at `node` lists in the hold `target` on
/// `on`, once it lists one there that hasn't ended: the last of
/// those it lists as the watch begins, as a watch keeps the last, or
/// else the first it says after. The node says each change as it
/// comes, so this costs it no ask while it waits, and the watch is
/// let go as this answers. Or how the watch ended with none listed.
async fn listed_in(node: &Path, on: &str, target: &Target) -> Learnt {
    // The half written to is kept: letting it go would end the watch.
    // Which account its far end runs as is not judged here: what is
    // learnt names a session beside this hold and runs nothing, and a
    // move of it is followed only by its own account's word
    // ([`Over::follows`]).
    let (mut lines, _asks, _by) = match watch_of(node).await {
        Ok(watch) => watch,
        Err(Watched::Unserved) => return Learnt::Unserved,
        Err(Watched::Went | Watched::Left(_) | Watched::Moved(..)) => return Learnt::Went,
    };
    let runs = |session: &Session| {
        let one = std::slice::from_ref(session);
        matches!(still(one, on, target), Still::Runs(_))
    };
    while let Ok(Some(line)) = lines.next_line().await {
        // An event this build can't read is of nothing it waits for.
        let Ok(event) = serde_json::from_str::<Event>(&line) else {
            continue;
        };
        let seen = match event {
            Event::SessionsChanged { sessions } => sessions
                .iter()
                .rev()
                .find(|session| runs(session))
                .map(|session| session.id.clone()),
            Event::SessionChanged { session } => runs(&session).then(|| session.id.clone()),
            Event::SessionForgotten { .. }
            | Event::MessagesChanged { .. }
            | Event::Message { .. } => None,
        };
        if let Some(session) = seen {
            return Learnt::Session(session);
        }
    }
    Learnt::Went
}

impl Drop for Windows {
    /// A watch made to learn the hold's session ends with these.
    fn drop(&mut self) {
        self.learns_no_more();
    }
}

/// Whether `word` is one word: something, with no space in it.
fn one_word(word: &str) -> bool {
    !word.is_empty() && !word.contains(|part: char| part.is_whitespace())
}

/// Keeps `seat`, a session's id, beside the hold `id` in `dir` as the
/// session last seen in the hold `held` on `on`, which its program
/// joins ([`hold::named::seat`]): three words and a new line, written
/// whole under another name first, so a join never reads half of
/// it. Where one of them is no one word, or where they are more
/// than is read of the file, nothing is kept and nothing is there
/// to keep; where it can't be written, nothing is kept and the
/// fault is answered. The join started next then knows no session
/// until it sees one.
fn keeps(dir: &Path, id: &str, seat: &str, on: &str, held: &str) -> io::Result<()> {
    let said = format!("{seat} {on} {held}\n");
    if ![seat, on, held].into_iter().all(one_word) || said.len() > KEPT_MOST {
        return Ok(());
    }
    let writing = dir.join(format!(".{id}.seat"));
    let written = std::fs::write(&writing, said)
        .and_then(|()| std::fs::rename(&writing, hold::named::seat(dir, id)));
    if written.is_err() {
        let _ = std::fs::remove_file(&writing);
    }
    written
}

/// Whether the file at `path` is named as one of the hold whose files
/// all open with `own`, its id and a dot.
fn named_as(path: &Path, own: &str) -> bool {
    path.file_name()
        .and_then(|name| name.to_str())
        .is_some_and(|name| name.starts_with(own))
}

/// What the record of the hold `id` in `dir` itself says, none where
/// it isn't there or can't be read. Its own words and no more: what
/// lists the holds fills a count the record doesn't say from the
/// marks its joins left, which is no word of its holder's.
fn recorded(dir: &Path, id: &str) -> Option<hold::Held> {
    hold::recorded(&dir.join(format!("{id}.json")))
}

/// What a join waiting for a window says as it starts to wait. No
/// window is there to read it, so it is for whoever reads what the
/// hold showed.
fn waits_line(on: &str) -> String {
    format!("No window is open here, so this isn't joined on {on} until one is.")
}

/// What a join that waited says to the window that opened, which
/// shows nothing else until the join on the other machine draws.
fn joins_line(on: &str) -> String {
    format!("Joining it on {on}.")
}

/// The session a join that waits last saw listed in the hold it
/// joins: what it follows, should this machine's node come to list
/// that id on another machine.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Seat {
    /// Its id, which a carry keeps.
    id: String,
    /// Its title, or else the id of the hold it was seen in.
    name: String,
    /// The machine it moved to that the node gave no words to join it
    /// on, once that is said, so it is said once.
    unreached: Option<String>,
}

/// A session this machine's node lists on another machine than the
/// one its join joins it on.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Moved {
    /// Its title there, or else what it went by before.
    name: String,
    /// The machine it is listed on.
    to: String,
    /// The node's own words that join it there from a terminal here;
    /// none where the node says none that do.
    words: Option<Vec<String>>,
}

/// What became of the session a join waits to join.
enum Leaves {
    /// It left: what to say of it.
    Left(String),
    /// The node lists it on another machine: where, and the account
    /// the system says what said so runs as, none where it says none.
    Moved(Moved, Option<u32>),
}

/// What became of the session `target` on `on`, once this machine's
/// node, watched at `node`, says it has left or lists it on another
/// machine: its `seat` is kept as it is seen, for the watches after
/// this one, and `sees` is told each session seen there that is
/// another than the one in hand ([`watched`]). It has left once it
/// is listed as ended, or listed and
/// then no more for `returns` with no carry said to take it from
/// `on` ([`carried`]). A node says a session of another machine no
/// more once it has ended, while it runs on where that machine's
/// node was replaced and the session has not yet said its presence
/// to the new one, and while a carry takes it elsewhere: one listed
/// again within `returns` has not left. It costs no ask while it
/// waits: the node says each change as it comes, to each join that
/// waits, of every session it lists. A node that went, or that let
/// the watch fall behind, is watched again after `again`, as one
/// that may know nothing of the session: started again, it lists no
/// session of another machine until its link carries it, so a
/// session that ended while no watch stood is never said to have
/// left. One that serves no watch here is asked no more, and nothing
/// is learnt.
async fn leaves(
    node: &Path,
    on: &str,
    target: &Target,
    seat: &mut Option<Seat>,
    (again, returns): (Duration, Duration),
    mut sees: impl FnMut(&Seat),
) -> Leaves {
    loop {
        match watched(node, on, target, seat, returns, &mut sees).await {
            Watched::Left(said) => return Leaves::Left(said),
            Watched::Moved(moved, by) => return Leaves::Moved(moved, by),
            Watched::Unserved => return std::future::pending().await,
            Watched::Went => tokio::time::sleep(again).await,
        }
    }
}

/// What `watching`, a watch of the node that has not ended, comes
/// to by what its node has said already, none where that ends
/// nothing: the watch is read once more, after the runtime has
/// looked at what came. The runtime a join runs on, of one thread,
/// marks a socket as holding something between a task's turns and
/// never within one, and a socket not so marked is not read, while
/// a hold's record is read as it stands: a join held up inside one
/// turn, its node answering and its window opening meanwhile,
/// found the window open with the listing unread in the socket,
/// and went on knowing no session (2 of 1800 runs of the window
/// cases, 10 December 2026). Yielding ends the turn
/// ([`tokio::task::yield_now`]), and that runtime, as built here,
/// looks at its sockets before this task has another: it promises
/// no such thing, so a case holds it to it
/// (`a_window_found_open_finds_the_session_its_node_listed_already`).
/// It waits on nothing: what lies in the socket by then is read,
/// and a node that has not said its listing yet, having said
/// nothing or its answer alone, is not waited for.
async fn said_already<T>(watching: std::pin::Pin<&mut impl Future<Output = T>>) -> Option<T> {
    tokio::task::yield_now().await;
    tokio::select! {
        biased;
        ended = watching => Some(ended),
        () = std::future::ready(()) => None,
    }
}

/// How a watch of the node ended.
enum Watched {
    /// The session left: what to say of it, by its title or else its
    /// id.
    Left(String),
    /// The node lists the session on another machine: where, and
    /// the account the system says the watch's far end runs as.
    Moved(Moved, Option<u32>),
    /// The node, or the watch, went.
    Went,
    /// The node answered the ask otherwise than by watching.
    Unserved,
}

/// What a node's watch says, line by line.
type Says = tokio::io::Lines<tokio::io::BufReader<tokio::net::unix::OwnedReadHalf>>;

/// A watch that began ([`watch_of`]): what it says, the half its ask
/// was written to, and the account its far end runs as.
type Watching = (Says, tokio::net::unix::OwnedWriteHalf, Option<u32>);

/// Asks the node at `node` for a watch of its sessions: what it says
/// from then on, with the half the ask was written to and the
/// account the system says the far end of that connection runs as
/// (none where it says none), or else how the watch ended before it
/// began. The account is read of the connection and not of a path,
/// which can name another socket by the time it is connected to.
async fn watch_of(node: &Path) -> Result<Watching, Watched> {
    let Ok(stream) = tokio::net::UnixStream::connect(node).await else {
        return Err(Watched::Went);
    };
    let by = stream.peer_cred().ok().map(|far| far.uid());
    let (reading, mut writing) = stream.into_split();
    let watch = Request::Watch {
        groups: None,
        recent: 0,
    };
    let Ok(mut ask) = serde_json::to_vec(&watch) else {
        return Err(Watched::Unserved);
    };
    ask.push(b'\n');
    if writing.write_all(&ask).await.is_err() {
        return Err(Watched::Went);
    }
    let mut lines = tokio::io::BufReader::new(reading).lines();
    let Ok(Some(first)) = lines.next_line().await else {
        return Err(Watched::Went);
    };
    if !matches!(
        serde_json::from_str::<Reply>(&first),
        Ok(Ok(Response::Watching))
    ) {
        return Err(Watched::Unserved);
    }
    Ok((lines, writing, by))
}

/// Watches the node at `node` until it says the session `target` on
/// `on` has left, listed as ended or listed no more for `returns`
/// with no carry taking it, or lists the session last seen there,
/// `seat`, on another machine; or until the watch ends. A node keeps
/// one record of a session's id, so one it lists elsewhere it lists
/// on `on` no more. Every session listed in the hold is kept, since
/// a hold may come to run another: the hold is left only once none
/// is listed there. Each time what the node says leaves `seat` a
/// session of another id than it was, `sees` is told that session:
/// the one a join goes by from then on.
async fn watched(
    node: &Path,
    on: &str,
    target: &Target,
    seat: &mut Option<Seat>,
    returns: Duration,
    sees: &mut impl FnMut(&Seat),
) -> Watched {
    // The half written to is kept: letting it go would end the watch.
    let (mut lines, _asks, by) = match watch_of(node).await {
        Ok(watch) => watch,
        Err(ended) => return ended,
    };
    let mut listed = Listed {
        by,
        ..Listed::default()
    };
    loop {
        let line = match listed.due() {
            None => Some(lines.next_line().await),
            Some(at) => tokio::select! {
                // What the node said first is read first.
                biased;
                line = lines.next_line() => Some(line),
                () = tokio::time::sleep_until(at) => None,
            },
        };
        let Some(line) = line else {
            match listed.comes_due(node, on, seat, returns).await {
                Some(ended) => return ended,
                None => continue,
            }
        };
        let Ok(Some(line)) = line else {
            return Watched::Went;
        };
        // An event this build can't read is of nothing it waits for.
        let Ok(event) = serde_json::from_str::<Event>(&line) else {
            continue;
        };
        let was = seat.as_ref().map(|seat| seat.id.clone());
        let ended = listed.hears(event, on, target, seat, returns);
        if let Some(seen) = seat.as_ref().filter(|seen| was.as_ref() != Some(&seen.id)) {
            sees(seen);
        }
        if let Some(ended) = ended {
            return ended;
        }
    }
}

/// Told a session a watch came to see, by a join that waits for a
/// window: it keeps nothing as it is heard ([`watched`]), and
/// what it saw as a window opens.
fn keeps_none_yet(_: &Seat) {}

/// What one watch keeps of the hold it watches.
#[derive(Default)]
struct Listed {
    /// The ids of the sessions the node lists in the hold now.
    here: Vec<String>,
    /// Once it lists none there, when the last is taken to have left.
    leaves_at: Option<tokio::time::Instant>,
    /// Where the seat is listed instead, and when it has stood so
    /// long enough to be followed there ([`FOLLOWED_AFTER_PART`]).
    moves: Option<(Moved, tokio::time::Instant)>,
    /// The account the system says what it watches runs as, none
    /// where it says none: said with a move, for the join to judge.
    by: Option<u32>,
}

impl Listed {
    /// When this watch next acts with nothing said, if it does.
    fn due(&self) -> Option<tokio::time::Instant> {
        let moves = self.moves.as_ref().map(|(_, at)| *at);
        [self.leaves_at, moves].into_iter().flatten().min()
    }

    /// Keeps where the seat is listed instead, to be followed there
    /// at `follows_at` unless it stood listed so already, when it is
    /// followed when it was to be.
    fn stands(&mut self, moved: Option<Moved>, follows_at: tokio::time::Instant) {
        let stood = self.moves.take();
        self.moves = moved.map(|moved| {
            let since = stood.filter(|(was, _)| *was == moved);
            let at = since.map_or(follows_at, |(_, at)| at);
            (moved, at)
        });
    }

    /// Takes what the node said of the sessions it lists, the hold
    /// being `target` on `on` and `seat` the session last seen there:
    /// how the watch ends by it, where it does.
    fn hears(
        &mut self,
        event: Event,
        on: &str,
        target: &Target,
        seat: &mut Option<Seat>,
        returns: Duration,
    ) -> Option<Watched> {
        let now = tokio::time::Instant::now();
        let follows_at = now + returns / FOLLOWED_AFTER_PART;
        // Whether the hold was left by what was said, and the name of
        // a session listed there as ended.
        let (emptied, mut ended) = (!self.here.is_empty(), None);
        match event {
            Event::SessionsChanged { sessions } => {
                self.here.clear();
                for session in &sessions {
                    match still(std::slice::from_ref(session), on, target) {
                        Still::Runs(name) => {
                            self.here.push(session.id.clone());
                            *seat = Some(Seat::of(&session.id, name));
                        }
                        Still::Ended(name) => ended = Some(name),
                        Still::Unknown => {}
                    }
                }
                let moved = seat.as_ref().and_then(|seat| seat.moved(&sessions, on));
                self.stands(moved, follows_at);
            }
            Event::SessionChanged { session } => {
                match still(std::slice::from_ref(&session), on, target) {
                    Still::Runs(name) => {
                        self.here.retain(|id| *id != session.id);
                        self.here.push(session.id.clone());
                        *seat = Some(Seat::of(&session.id, name));
                    }
                    Still::Ended(name) => {
                        self.here.retain(|id| *id != session.id);
                        ended = Some(name);
                    }
                    Still::Unknown if session.machine != on => {
                        self.here.retain(|id| *id != session.id);
                        if let Some(seat) = seat.as_ref().filter(|seat| seat.id == session.id) {
                            let moved = seat.moved(std::slice::from_ref(&*session), on);
                            self.stands(moved, follows_at);
                        }
                    }
                    // Said on its own machine in another hold or in
                    // none: passed over, as one session's change of
                    // that kind always was.
                    Still::Unknown => {}
                }
            }
            Event::SessionForgotten { id } => {
                self.here.retain(|its| *its != id);
                if seat.as_ref().is_some_and(|seat| seat.id == id) {
                    self.moves = None;
                }
            }
            Event::MessagesChanged { .. } | Event::Message { .. } => return None,
        }
        if !self.here.is_empty() {
            // Listed in its hold, a session has neither left nor moved.
            (self.leaves_at, self.moves) = (None, None);
        } else if let Some(name) = ended {
            return Some(Watched::Left(format!("{name} has ended.")));
        } else if emptied {
            // Only a hold the node listed a session in is left so: a
            // watch that begins with none there has seen none leave.
            self.leaves_at.get_or_insert(now + returns);
        }
        None
    }

    /// What a wait that ran out makes of the watch: the seat is
    /// followed where it stood listed on another machine long enough;
    /// and a hold left for `returns` has its session taken to have
    /// ended, unless a carry takes it from `on` or the node at `node`
    /// didn't say, when it is waited for as long again. None where the
    /// watch goes on.
    async fn comes_due(
        &mut self,
        node: &Path,
        on: &str,
        seat: &mut Option<Seat>,
        returns: Duration,
    ) -> Option<Watched> {
        let now = tokio::time::Instant::now();
        if let Some((moved, _)) = self.moves.take_if(|(_, at)| *at <= now) {
            if let (None, Some(seat)) = (&moved.words, seat.as_mut()) {
                seat.unreached = Some(moved.to.clone());
            }
            return Some(Watched::Moved(moved, self.by));
        }
        if self.leaves_at.is_none_or(|at| at > now) {
            return None;
        }
        let Some(left) = seat.as_ref() else {
            self.leaves_at = None;
            return None;
        };
        match carried(node, &left.id, on, None).await {
            Carried::Nowhere => Some(Watched::Left(listed_no_more(&left.name, on))),
            Carried::Taken { .. } | Carried::Unheard => {
                self.leaves_at = Some(tokio::time::Instant::now() + returns);
                None
            }
        }
    }
}

impl Seat {
    /// The session `id`, going by `name`.
    fn of(id: &str, name: String) -> Self {
        Self {
            id: id.to_owned(),
            name,
            unreached: None,
        }
    }

    /// Where `sessions` list this session, by its id, on another
    /// machine than `on` and not as ended: the machine and the node's
    /// words that join it there, where they are a join of the hold it
    /// is listed in on that machine ([`joins_on`]). None where it is
    /// not listed so, and where no such words are said of a machine
    /// that was already said to have none, so each is said once.
    fn moved(&self, sessions: &[Session], on: &str) -> Option<Moved> {
        let there = sessions
            .iter()
            .find(|session| session.id == self.id && session.machine != on)?;
        let parked = there.presence.get("state").and_then(Value::as_str) == Some("parked");
        if there.state == State::Ended && !parked {
            return None;
        }
        let joins = |words: &Vec<String>| {
            let held = there.held.as_deref();
            held.is_some_and(|held| joins_on(words, &there.machine, held))
        };
        let words = there.attach.clone().filter(joins);
        if words.is_none() && self.unreached.as_deref() == Some(&there.machine) {
            return None;
        }
        let title = there.title.as_deref().map(str::trim);
        let name = title.filter(|title| !title.is_empty());
        Some(Moved {
            name: name.unwrap_or(&self.name).to_owned(),
            to: there.machine.clone(),
            words,
        })
    }
}

/// Whether `words` are a join, from a terminal here, of the session
/// held as `held` on the machine `on`, as a node serves one
/// ([`served`]): what follows their first `attach` is `--on`, that
/// machine and that hold, with words after a `--`, which the join
/// runs here to reach it. This holds their shape alone. What keeps
/// another's text from a hold is that a node builds the words itself
/// for every session it lists in a hold, one in a pi host that a
/// holder joins among them: it says a session's own text, which may
/// spell anything at all, only of one in a pi host on its own
/// machine that it lists in no hold, so words are taken only of a
/// listing that says a hold ([`Seat::moved`]). The words after the
/// `--` are then the node's own, by which it reaches that machine.
/// The program the words name first is not taken: a hold that
/// follows goes on running its own ([`Over::follows`]).
fn joins_on(words: &[String], on: &str, held: &str) -> bool {
    reaching(words, on, held).is_some()
}

/// The words after the `--` of `words`, which a join runs here to
/// reach the machine `on`, where `words` are a join of the session
/// held as `held` there ([`joins_on`]); none where they are not.
fn reaching<'words>(words: &'words [String], on: &str, held: &str) -> Option<&'words [String]> {
    let joins = words.iter().position(|word| word == "attach")?;
    let after = words.get(joins + 1..)?;
    let named = matches!(
        after,
        [flag, machine, its, ..] if flag == "--on" && machine == on && its == held
    );
    let ends = after.iter().position(|word| word == "--")?;
    let reaching = after.get(ends + 1..)?;
    (named && !reaching.is_empty()).then_some(reaching)
}

/// The words `sessions`, the node's, say reach the session `target`
/// names on `on` from a terminal here now, kept alive and bound in
/// connecting as a join's own are ([`kept_alive`]): what follows the
/// `--` of the join the node serves for it. They are the node's own
/// answer at its own socket, built by the way it reaches that
/// machine as it answers, so a node started again with another
/// provider says that one's. None where the node lists no such
/// session; where it says no words for it, as while no link of its
/// own reaches the machine; where the words are no join of that
/// hold on that machine ([`reaching`]), which leaves out all a
/// session could spell itself; and for a session joined by its host
/// and conversation, which keeps the words it was given, as a join
/// through a room does ([`Takes`]).
fn reached_now(sessions: &[Session], on: &str, target: &Target) -> Option<Vec<String>> {
    let Target::Held(held) = target else {
        return None;
    };
    let session = sessions
        .iter()
        .find(|session| session.machine == on && target.is(session))?;
    let reaching = reaching(session.attach.as_deref()?, on, held)?;
    Some(kept_alive(reaching.to_vec()))
}

/// Where `sessions`, the node's, lead a join of `target` on `on`
/// whose hold they list no session in: the one session they list on
/// `on` as having stood in that hold before
/// ([`Session::held_before`]), by the hold it stands in now and the
/// words that reach it there, kept alive as a join's own are
/// ([`reached_now`]). None for a join by host and conversation;
/// where a session listed on `on` stands in the hold named,
/// whatever they say of its running; where no session there says
/// the hold or more than one does, since a hold held one session
/// and two that say it leave nothing to choose by; where the one
/// that does stands in no hold, or in one whose id no holder could
/// have ([`hold::is_an_id`]); and where they say no words for it,
/// or words that are no join of that hold on that machine
/// ([`reaching`]), which leaves out all a session could spell
/// itself.
fn led_on(sessions: &[Session], on: &str, target: &Target) -> Option<(Led, Vec<String>)> {
    let Target::Held(was) = target else {
        return None;
    };
    let there = || sessions.iter().filter(|session| session.machine == on);
    if there().any(|session| target.is(session)) {
        return None;
    }
    let mut stood = there().filter(|session| session.held_before.contains(was));
    let (session, None) = (stood.next()?, stood.next()) else {
        return None;
    };
    let now = session.held.as_deref().filter(|now| hold::is_an_id(now))?;
    let reaching = reaching(session.attach.as_deref()?, on, now)?;
    let title = session.title.as_deref().map(str::trim);
    let led = Led {
        was: was.clone(),
        now: now.to_owned(),
        name: title
            .filter(|title| !title.is_empty())
            .unwrap_or(now)
            .to_owned(),
    };
    Some((led, kept_alive(reaching.to_vec())))
}

/// What a join says as a try begins that runs other words than the
/// last did, this machine's node having said them since.
const BY_THE_NODES_WORDS: &str = "Joining by the node's words of now.";

/// What a join says where the node's words of now name `program`,
/// which can't be started here for `error`.
fn unstarted_line(program: &str, error: &io::Error) -> String {
    format!("{program} can't be started here ({error}), so this join runs the words it ran last.")
}

/// What this machine's node says of a carry of one session away
/// from one machine.
enum Carried {
    /// One takes it: the newest of the session's stands ordered,
    /// carrying or arrived, and is to another machine than the one
    /// asked of.
    Taken {
        /// Where the carries lead the session from the machine
        /// asked of, read beside the machine the node lists it on
        /// where one was given ([`led_from`]), none where they lead
        /// it nowhere from there.
        to: Option<String>,
        /// The account the system says what answered runs as, none
        /// where it says none.
        by: Option<u32>,
    },
    /// None does: there is none, or the newest failed, was refused,
    /// stands stuck or is to the machine asked of, as one that
    /// brought the session back is.
    Nowhere,
    /// The node didn't say: it answered nothing within
    /// [`ASKED_WITHIN`], or no records.
    Unheard,
}

impl Carried {
    /// Whether what answered, as `account`, says a carry takes the
    /// session and the carries lead it to the machine `to`. A window
    /// is moved at once only on this. That a carry takes the session
    /// says nothing of where the node lists it: the newest of the id
    /// from any machine was read, so a seat elsewhere that said the
    /// id and ordered a carry of its own made both the listing and
    /// the record (HBZALA's row of 10 December 2026). And what another
    /// account than the join's own says of the carries is no word of
    /// its node, as with the watch (our council 000136).
    fn leads_to(&self, to: &str, account: u32) -> bool {
        matches!(self, Self::Taken { to: Some(led), by }
            if led == to && *by == Some(account))
    }
}

/// Whether a carry takes the session `id` away from the machine
/// `on`, as the node at `node` says of the carries it keeps and
/// those other machines' nodes told it of (the `carry` records of
/// its daemon interface), by the newest of that session from any
/// machine ([`taken_away`]), with where they lead it from `on`,
/// read beside `listed`, the machine the node lists the session
/// on, where the asker has one ([`led_from`]), and the account the
/// system says what answered runs as. A node that answers the ask with records, none
/// of them such a carry, has said there is none. One that can't be asked, answers
/// with no records, as one that refuses the ask does, or answers
/// nothing within [`ASKED_WITHIN`] has said nothing: a node that
/// fails at that one ask must not end a hold under a session a carry
/// is taking, and where the node is gone its watch ends too.
async fn carried(node: &Path, id: &str, on: &str, listed: Option<&str>) -> Carried {
    const ASKS: &[u8] = b"{\"id\":0,\"ask\":\"hello\"}\n\
                          {\"id\":1,\"ask\":\"list\",\"kind\":\"carry\"}\n";
    let asked = async {
        let stream = tokio::net::UnixStream::connect(node).await.ok()?;
        let by = stream.peer_cred().ok().map(|far| far.uid());
        let (reading, mut writing) = stream.into_split();
        writing.write_all(ASKS).await.ok()?;
        let mut lines = tokio::io::BufReader::new(reading).lines();
        while let Ok(Some(line)) = lines.next_line().await {
            let Ok(answer) = serde_json::from_str::<Value>(&line) else {
                continue;
            };
            if answer.get("id").and_then(Value::as_u64) == Some(1) {
                let records = answer.get("records").and_then(Value::as_array);
                return records.map(|records| (records.clone(), by));
            }
        }
        None
    };
    let Ok(Some((carries, by))) = tokio::time::timeout(ASKED_WITHIN, asked).await else {
        return Carried::Unheard;
    };
    if taken_away(&carries, id, on) {
        let to = led_from(&carries, id, on, listed).map(str::to_owned);
        Carried::Taken { to, by }
    } else {
        Carried::Nowhere
    }
}

/// When `carry` says it was ordered, read as a time: none where it
/// says none, or none that reads as a time, which counts as older
/// than any time. A node stamps to the part of a second it reads,
/// and read as letters two stamps in one second fall in no order
/// of time: «09:00:00.5Z» before «09:00:00Z» (KP0L6A and our
/// councils 000140 and 000142 of 10 December 2026).
fn ordered_at(carry: &Value) -> Option<jiff::Timestamp> {
    let at = carry.get("at").and_then(Value::as_str)?;
    at.parse().ok()
}

/// Where `carries` lead the session `id` from `on`, and none where
/// they lead it nowhere from there. They are read by what each
/// says it is from and to and by when it was ordered, never by how
/// the node says each stands: a node judges that from where it
/// sees the id run as it is asked, the very listing a window would
/// follow, so a carry's standing vouches for nothing the listing
/// doesn't say itself, and the first carry of a session carried on
/// never reads arrived (our council 000138 of 10 December 2026).
/// The newest of the session's from `on` begins them. Of the later
/// ones from where the last led, the oldest that itself led on
/// takes the session on: one that is to `on`, or that a later
/// carry is from where it is to. Where none of them led on, the
/// one that is to `listed`, the machine the node lists the
/// session on, does: of two ordered from one machine the session
/// went by one, and the other reads to a node that sees the
/// session elsewhere as carrying, never as failed or unused, so
/// the newest of them led a window two machines behind away from
/// where its session was listed (our council 000144). Where none
/// is to `listed`, or none was given, the newest does: the one
/// ordered again after a step that failed is the one that took
/// the session (our council 000139). And so again, and they lead
/// to where the last of those is to, nowhere where that is `on`
/// again. So a carry ordered later from another machine than `on`
/// that a later carry shows the session went on or back from, as
/// by a seat left there that says its id, is passed over unless
/// the carries lead the session back there before it (our council
/// 000140). The last machine the carries say it left for another
/// than `on` is not so held: with no later carry from where it
/// went, one ordered later from that machine leads where it is to
/// `listed`, so a seat left on it that orders a carry of the id
/// and is listed at that carry's end is followed, and one that
/// orders it back to `on` leads nowhere (our council 000142).
/// A carry back to `on` whose step failed reads as one that took
/// the session back, as it did to the walk before this one: they
/// lead nowhere though one ordered again after it took the
/// session on (our council 000143).
/// A carry between other machines that those don't lead to
/// counts for nothing, as one a seat elsewhere ordered of an id
/// it said. One the session refused moved it nowhere, which its
/// refusal says whatever the node sees: it is left out. A later
/// one that says no machine it is from or to is passed over, and
/// where the one that begins them says none it is to they lead
/// nowhere. When each was ordered is read as a time
/// ([`ordered_at`]).
fn led_from<'carries>(
    carries: &'carries [Value],
    id: &str,
    on: &str,
    listed: Option<&str>,
) -> Option<&'carries str> {
    fn said<'carry>(carry: &'carry Value, field: &str) -> Option<&'carry str> {
        carry.get(field).and_then(Value::as_str)
    }
    let mut of_it: Vec<&Value> = carries
        .iter()
        .filter(|carry| said(carry, "session") == Some(id))
        .filter(|carry| said(carry, "state") != Some("refused"))
        .collect();
    of_it.sort_by_key(|carry| ordered_at(carry));
    let first = of_it
        .iter()
        .rposition(|carry| said(carry, "from") == Some(on))?;
    let mut led = said(of_it.get(first).copied()?, "to")?;
    let legs: Vec<(&str, &str)> = of_it
        .iter()
        .copied()
        .skip(first + 1)
        .filter_map(|carry| Some((said(carry, "from")?, said(carry, "to")?)))
        .collect();
    let mut later = legs.as_slice();
    while led != on {
        let led_on = |(at, to): &(usize, &str)| {
            *to == on || later.iter().skip(at + 1).any(|(from, _)| from == to)
        };
        let from_there: Vec<(usize, &str)> = later
            .iter()
            .enumerate()
            .filter(|(_, (from, _))| *from == led)
            .map(|(at, (_, to))| (at, *to))
            .collect();
        let next = from_there
            .iter()
            .find(|leg| led_on(leg))
            .or_else(|| from_there.iter().rfind(|(_, to)| Some(*to) == listed));
        let Some(&(at, to)) = next.or(from_there.last()) else {
            break;
        };
        led = to;
        later = later.split_at(at + 1).1;
    }
    (led != on).then_some(led)
}

/// Whether the newest of `carries` of the session `id`, by when
/// each was ordered ([`ordered_at`]), takes it away from `on`: it
/// stands ordered,
/// carrying or arrived and is to another machine. The newest decides
/// whichever machine it is from. One that is to `on`, as the carry
/// that brought the session back is, says none takes it away,
/// whatever an older one from `on` says: read by that machine's
/// alone, a session carried away and back read as taken for good
/// (our council 000130 of 10 December 2026). And one from another
/// machine to a third, as of a session carried on from where it
/// went, takes it away still: read as no carry, it ended the hold
/// of a window that waited for the session (our council 000131).
fn taken_away(carries: &[Value], id: &str, on: &str) -> bool {
    fn said<'a>(carry: &'a Value, field: &str) -> Option<&'a str> {
        carry.get(field).and_then(Value::as_str)
    }
    let newest = carries
        .iter()
        .filter(|carry| said(carry, "session") == Some(id))
        .max_by_key(|carry| ordered_at(carry));
    newest.is_some_and(|carry| {
        let stands = matches!(
            said(carry, "state"),
            Some("ordered" | "carrying" | "arrived")
        );
        stands && said(carry, "to").is_some_and(|to| to != on)
    })
}

/// What a join whose words ended says of the session `name`, which
/// a carry takes from `on`, while it waits for where it went.
fn carried_line(name: &str, on: &str) -> String {
    format!(
        "{name} is being carried from {on}. This window follows it once this machine's \
         node lists it."
    )
}

/// What a window that waited on a carry of the session `name` from
/// `on` says once this machine's node says none takes it any more.
fn carried_no_more(name: &str, on: &str) -> String {
    format!("No carry takes {name} from {on} any more, so this window waits for it no more.")
}

/// What a window that waited on a carry of the session `name` says
/// once it has waited as long as it does and the node lists the
/// session nowhere yet, the carry still said to take it.
fn listed_nowhere(name: &str) -> String {
    format!(
        "{name} is still listed nowhere. This window still follows it once this machine's \
         node lists it."
    )
}

/// How a wait at a window that waits on a carry ended.
enum Wait<T> {
    /// The terminal this process reads hung up.
    HungUp,
    /// A key was heard.
    Pressed(Key),
    /// The last window on the hold went.
    Closed,
    /// What was waited for came.
    Came(T),
}

/// Waits for `what` at the hold `windows` are on, until a key is
/// `pressed`, the last window goes or this process's terminal hangs
/// up, each read before `what` where they come together: what the
/// person chose is not lost to what the node says.
async fn heard_or<T>(
    pressed: &mut oneshot::Receiver<Key>,
    windows: &mut Windows,
    what: impl Future<Output = T>,
) -> Wait<T> {
    tokio::select! {
        biased;
        () = terminal_hung_up() => Wait::HungUp,
        key = pressed => Wait::Pressed(key.unwrap_or(Key::Gone)),
        () = windows.turns(false) => Wait::Closed,
        came = what => Wait::Came(came),
    }
}

/// What `waited` came to; or what the command ends with where a
/// key ([`closed_at`]) or a hang-up ([`HUNG_UP`]) ended a wait at a
/// window whose join's words ended with `code`, none where the
/// last window's going did.
fn came<T>(waited: Wait<T>, code: i32) -> Result<T, Option<i32>> {
    match waited {
        Wait::Came(came) => Ok(came),
        Wait::HungUp => Err(Some(HUNG_UP)),
        Wait::Pressed(key) => Err(Some(closed_at(key, code))),
        Wait::Closed => Err(None),
    }
}

/// The modes the terminal this process reads had as the command
/// began ([`rejoin`]), kept for as long as it runs: what the
/// terminal is set from to hand each key over as typed
/// ([`keys_come_as_typed`]) and what it is put back to
/// ([`terminal_put_back`]). They were once read as keys were first
/// heard after each put-back: after an SSH that died putting
/// nothing back, as one that is killed does, they were that SSH's
/// own, and those were kept and faithfully put back (our council
/// 000135 of 10 December 2026). None where what is read is no
/// terminal.
static AS_BEGUN: std::sync::Mutex<Option<rustix::termios::Termios>> = std::sync::Mutex::new(None);

/// Whether the terminal this process reads was set to hand each
/// key over as typed and is yet to be put back.
static AS_TYPED: AtomicBool = AtomicBool::new(false);

/// Keeps the modes the terminal this process reads has now as those
/// it had as the command began; none where what is read is no
/// terminal.
fn terminal_kept() {
    let found = rustix::termios::tcgetattr(rustix::stdio::stdin()).ok();
    if let Ok(mut begun) = AS_BEGUN.lock() {
        *begun = found;
    }
}

/// Puts the terminal this process reads back as it was as the
/// command began. Where the join set it to hand each key over as
/// typed since it was last put back, what was typed and not read
/// is dropped. Left so, the SSH
/// run next started on a terminal that takes no key for a signal's:
/// a Ctrl+C typed between its tries was kept and handed to it, and
/// so reached the far session, and the far terminal began with the
/// same modes, an SSH handing on those it finds (our council 000132
/// of 10 December 2026). It is put back as each try begins and as
/// the command ends ([`rejoin`]), by whichever end it comes to
/// itself: a holder starts a program that quit unasked again on the
/// same terminal, in a process that kept nothing to put back (our
/// council 000133). A join that is killed puts nothing back, and on
/// Linux its holder sets the terminal's modes before each start. What
/// was typed is dropped as the modes are set, in the one act, so no
/// key typed between the two is kept. That act can wait and be cut
/// short: the terminal counts as put back only once it answered
/// that it was, so one it refused as a try begins is put back
/// again as the next begins or as the command ends (our council
/// 000135). One it refused as the command ends is made no more,
/// the process ending there (our council 000145).
///
/// Where the join set nothing, the terminal is put back all the
/// same wherever it reads other than it did as the command began,
/// and nothing typed is dropped then. Until 10 December 2026
/// nothing was done there: a program that ends having put nothing
/// back, as an SSH that is killed does, left the try after it,
/// after a drop or at Return, to begin on a terminal that read no
/// line and echoed no key, which the SSH run then handed on to the
/// far session, and a join at its person's own terminal left it
/// so as the command ended (our council 000145). One that reads
/// as it did then is not set again, and none is set by a join
/// that may not set it unasked ([`sets_unasked`]). Between the
/// tries it stays as that program left it.
fn terminal_put_back() {
    use rustix::termios::{OptionalActions, tcgetattr, tcsetattr};
    let Some(was) = AS_BEGUN.lock().ok().and_then(|begun| begun.clone()) else {
        return;
    };
    let terminal = rustix::stdio::stdin();
    let how = if AS_TYPED.load(Ordering::SeqCst) {
        OptionalActions::Flush
    } else if sets_unasked(terminal) && tcgetattr(terminal).is_ok_and(|now| !reads_as(&now, &was)) {
        OptionalActions::Now
    } else {
        return;
    };
    if tcsetattr(terminal, how, &was).is_ok() {
        AS_TYPED.store(false, Ordering::SeqCst);
    }
}

/// Whether this process may set `terminal`, which it reads, where
/// nothing it did asks for it: its group is the one in that
/// terminal's foreground, or the terminal is not the one that
/// controls it, as a hold's is not. A group in the background of
/// its person's terminal is stopped for setting it, so a join
/// started there that set nothing before stopped as it ended,
/// where it had ended (our council 000148 of 10 December 2026).
fn sets_unasked(terminal: std::os::fd::BorrowedFd<'_>) -> bool {
    rustix::termios::tcgetpgrp(terminal).map_or(true, |group| group == rustix::process::getpgrp())
}

/// Whether a terminal whose modes are `now` reads as one whose are
/// `was`, by all that modes say of themselves, which is the one
/// whole reading of them their type gives.
fn reads_as(now: &rustix::termios::Termios, was: &rustix::termios::Termios) -> bool {
    format!("{now:?}") == format!("{was:?}")
}

/// Has the terminal this process reads hand each key over as it is
/// typed, echoing none and taking none for a signal's. A hold's own
/// program is sent no signal by its terminal, and an SSH that ended
/// has put that terminal back reading by the line and taking Ctrl+C
/// as its signal's key: typed at a window that said Ctrl+C closes
/// it, it reached nothing (our council 000131 of 10 December 2026).
/// It is set from the modes it had as the command began, whatever
/// the SSH that ended left, and is put back to those before
/// anything else reads it ([`terminal_put_back`]). Nothing is done
/// where what was read then was no terminal.
fn keys_come_as_typed() {
    use rustix::termios::{LocalModes, OptionalActions, SpecialCodeIndex, tcsetattr};
    let terminal = rustix::stdio::stdin();
    let Some(mut modes) = AS_BEGUN.lock().ok().and_then(|begun| begun.clone()) else {
        return;
    };
    // Said before the set: one the terminal took in part is put
    // back all the same.
    AS_TYPED.store(true, Ordering::SeqCst);
    modes
        .local_modes
        .remove(LocalModes::ICANON | LocalModes::ISIG | LocalModes::ECHO);
    modes.special_codes[SpecialCodeIndex::VMIN] = 1;
    modes.special_codes[SpecialCodeIndex::VTIME] = 0;
    let _ = tcsetattr(terminal, OptionalActions::Now, &modes);
}

/// What a key heard at a window that waits on a carry, its join's
/// words ended with `code`, ends the command with: 130 at Ctrl+C and
/// at Ctrl+D, each the person's own close; [`HUNG_UP`] where the
/// terminal has gone; and `code` at any other.
fn closed_at(key: Key, code: i32) -> i32 {
    match key {
        Key::CtrlC | Key::Ended => i32::from(INTERRUPTED),
        Key::Gone => HUNG_UP,
        Key::Return => code,
    }
}

/// What a join that waits says of the session `name`, which the node
/// has listed on `on` no more for as long as it is given to return.
fn listed_no_more(name: &str, on: &str) -> String {
    format!("{name} is listed on {on} no more, so it is taken to have ended.")
}

/// Ends what `joined`, a process this one started, and all it started
/// in this process's own group: the group is hung up, as a terminal
/// that goes hangs up those reading it, and `joined` is waited for no
/// longer than [`HUNG_UP_WITHIN`] before it is killed as it is let
/// go. A holder's program leads a group of its own and no terminal
/// ([`hold::holder`]), so its exit alone would signal nobody, and
/// killing the one process would leave what that started, as a
/// provider's program's own SSH, joined and reading the terminal the
/// next join reads. Only what left the group, or a session of its
/// own, is not reached. Where this process leads no group, or can't
/// hear the signal itself, `joined` alone is killed.
async fn hung_up(joined: &mut tokio::process::Child) {
    use tokio::signal::unix::{SignalKind, signal};
    let leads = rustix::process::getpgrp() == rustix::process::getpid();
    // Heard here from now on, so it ends what this started and not
    // this, which is still to exit as a parked program does.
    if leads && signal(SignalKind::hangup()).is_ok() {
        let _ = rustix::process::kill_current_process_group(rustix::process::Signal::HUP);
        let _ = tokio::time::timeout(HUNG_UP_WITHIN, joined.wait()).await;
    }
}

/// How far a join takes the words that what answers at its node's
/// socket says reach its session from here. Either way it takes them
/// only of a connection whose far end the system says runs as the
/// join's own account ([`Over::account`]): what a folder's path
/// says of a socket says nothing of what is connected to there, and
/// another account could else name a program run as this one
/// (our council 000103 of 9 December 2026).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Takes {
    /// At each try, from the first that follows words other than
    /// those it ran last, and where its session moved to another
    /// machine.
    AtEachTry,
    /// Only where its session moved to another machine. Every try
    /// at the machine it joins runs the words it was given, as a
    /// join through a room does: the way to the room may stand where
    /// no link of the node's own reaches the session's machine, and
    /// the node says no words once that link goes, so a way swapped
    /// for them would leave the window on words that reach nothing.
    WhereItMoved,
}

/// This machine's node told, by a join here, which window it is in,
/// for as long as this is kept: let go, the word goes with it.
pub struct Told(
    /// What tells the node, ended as this is let go.
    tokio::task::JoinHandle<()>,
    /// The node told, the machine joined, the window and the waits
    /// between tellings: what the node is told of another session
    /// by ([`Told::of`]).
    (PathBuf, String, Window, Waits),
);

impl Drop for Told {
    fn drop(&mut self) {
        self.0.abort();
    }
}

impl Told {
    /// This word let go, and the node told that the same window
    /// joins `target` on the same machine, as [`tells`] tells it: a
    /// join led on is in the window it was in ([`Joining::led`]).
    fn of(self, target: &Target) -> Self {
        let (node, on, window, waits) = self.1.clone();
        drop(self);
        tells(node, &on, target, window, waits)
    }
}

/// Tells the node at `node` that a join of `target` on `on` runs in
/// `window`, on a connection kept open for as long as the [`Told`]
/// answered is kept, as the node keeps the word only while that
/// connection stands. A node that goes is told again once it is
/// back, after a wait of `waits.first` doubling to `waits.most`, and
/// a part of a second more that this process's number sets, so the
/// joins of a node started again don't all ask it at once. The wait
/// begins again at `waits.first` only after a word the node kept for
/// `waits.held`: one it let go sooner waits on doubling, so a node
/// that takes each word and drops it is not asked every second by
/// every join on its machine. A node
/// that refuses the word, or is too old to know it, is told nothing
/// more. It runs on the runtime this is called within.
#[must_use]
pub fn tells(node: PathBuf, on: &str, target: &Target, window: Window, waits: Waits) -> Told {
    let (held, host, conversation) = match target.clone() {
        Target::Held(id) => (Some(id), None, None),
        Target::Hosted { host, conversation } => (None, Some(host), Some(conversation)),
    };
    let again = (node.clone(), on.to_owned(), window.clone(), waits);
    let ask = Request::Joined {
        on: on.to_owned(),
        held,
        host,
        conversation,
        window,
    };
    let apart = Duration::from_millis(u64::from(std::process::id() % 1000));
    let telling = tokio::spawn(async move {
        let mut wait = waits.first;
        loop {
            match told_to(&node, &ask).await {
                Heard::Kept(lines, _asked) => {
                    let kept = tokio::time::Instant::now();
                    // The node says nothing more; its going ends this.
                    // Read as bytes, so no line it says is held whole.
                    let mut says = lines.into_inner();
                    let _ = tokio::io::copy(&mut says, &mut tokio::io::sink()).await;
                    if kept.elapsed() >= waits.held {
                        wait = waits.first;
                    }
                }
                Heard::Refused => return,
                Heard::Unreached => {}
            }
            tokio::time::sleep(wait + apart).await;
            wait = (wait * 2).min(waits.most);
        }
    });
    Told(telling, again)
}

/// How a node took a join's word of its window.
enum Heard {
    /// It keeps it while the connection stands: what it says from
    /// then, which is nothing, and the half the word was written to,
    /// which held keeps the connection open.
    Kept(Says, tokio::net::unix::OwnedWriteHalf),
    /// It refused it, or answered otherwise.
    Refused,
    /// It couldn't be reached.
    Unreached,
}

/// What the node at `node` makes of `ask`.
async fn told_to(node: &Path, ask: &Request) -> Heard {
    let Ok(stream) = tokio::net::UnixStream::connect(node).await else {
        return Heard::Unreached;
    };
    let (reading, mut writing) = stream.into_split();
    let Ok(mut line) = serde_json::to_vec(ask) else {
        return Heard::Refused;
    };
    line.push(b'\n');
    if writing.write_all(&line).await.is_err() {
        return Heard::Unreached;
    }
    let mut lines = tokio::io::BufReader::new(reading).lines();
    let Ok(Some(first)) = lines.next_line().await else {
        return Heard::Unreached;
    };
    match serde_json::from_str::<Reply>(&first) {
        Ok(Ok(Response::Joined)) => Heard::Kept(lines, writing),
        _ => Heard::Refused,
    }
}

/// A join run from this terminal by `words`, asking the node at `node`
/// whether the session `target` still runs on `on`.
pub struct Over {
    /// The words that join it, as SSH to its machine.
    pub words: Vec<String>,
    /// This machine's node's socket.
    pub node: PathBuf,
    /// The machine it runs on.
    pub on: String,
    /// Which session it is.
    pub target: Target,
    /// The codes a try ends with that close the window whatever the
    /// node says of the session, as one that says it was asked wrongly:
    /// asked again, it would end the same.
    pub closes: Vec<i32>,
    /// The terminals joined to the hold this join is the program of,
    /// which it joins only while there is one; none for a join that
    /// is no hold's program, which joins whoever is at it or not.
    pub windows: Option<Windows>,
    /// How long after this machine's node went it is watched again,
    /// by a join that waits for a window; and, with a part of it
    /// more, by one that has a window and knows no session yet
    /// ([`Windows::learns`]).
    pub watches_again: Duration,
    /// How long a session the node lists no more has to be listed
    /// again before a join that waits for a window takes it to have
    /// left.
    pub returns_within: Duration,
    /// The words this machine's node last said reach the session
    /// from here ([`reached_now`]), heard as the join asked whether
    /// it still runs and taken by the try that follows; none until
    /// it says some, and none once they are taken.
    pub reached: Option<Vec<String>>,
    /// How far it takes the words said at `node`, where it would
    /// else run the words it was given at every try.
    pub takes: Takes,
    /// This machine's node told which window here the join is in, for
    /// as long as it stands ([`tells`]); none where its terminal says
    /// no window, as a hold's program's never does.
    pub told: Option<Told>,
    /// The words taken of the node last that started no program
    /// here, as where they name one this terminal can't find: they
    /// are taken no more while the node says the same, the words
    /// run before them standing.
    pub unstarted: Option<Vec<String>>,
    /// The account this join runs as. What answers at `node` is taken
    /// at its word, for the words that join the session from here,
    /// only where the system says the far end of the connection it
    /// answered on runs as this account; judged at each taking, of
    /// the connection the words came by. Whether the session still
    /// runs is read of any account's, as ever.
    pub account: u32,
}

/// What a join given no words fails with.
fn no_words() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, "no words to join it by")
}

/// Ends `joined`, the terminal this process reads having hung up,
/// with all it started in this process's group where this process
/// leads one ([`hung_up`]), and answers what the join ends with
/// then.
async fn hangs_up(joined: &mut tokio::process::Child) -> i32 {
    hung_up(joined).await;
    HUNG_UP
}

/// The program `words` name, started with the rest of them as a
/// join's own: Ctrl+C drops a join midway, and what it started goes
/// with it, so none is left behind.
fn started(words: &[String]) -> io::Result<tokio::process::Child> {
    let (program, arguments) = words.split_first().ok_or_else(no_words)?;
    tokio::process::Command::new(program)
        .args(arguments)
        .kill_on_drop(true)
        .spawn()
}

/// What is told, once and for good, as the terminal this process
/// reads hangs up: waited for once in this process on a thread
/// nothing waits for, on no clock, and nothing is read from it, as
/// what a person types there is the next join's. Never told where
/// what this process reads is no terminal, or one whose hang-up
/// can't be waited for, as none can be off Linux
/// ([`terminal_hangs_up`]).
fn hang_up_told() -> &'static tokio::sync::watch::Receiver<bool> {
    static TOLD: std::sync::OnceLock<tokio::sync::watch::Receiver<bool>> =
        std::sync::OnceLock::new();
    TOLD.get_or_init(|| {
        let (tell, told) = tokio::sync::watch::channel(false);
        // Where it can't be waited for, or the machine gives no
        // thread to wait on, what tells is let go, and nothing is
        // ever told.
        let _ = std::thread::Builder::new().spawn(move || {
            if terminal_hangs_up() {
                let _ = tell.send(true);
            }
        });
        told
    })
}

/// Ends once the terminal this process reads has hung up, as a
/// hold's has once its holder is gone. A holder's program leads a
/// session of its own and no terminal ([`hold::holder`]), so a holder
/// killed outright hangs nobody up, and a join reads nothing that
/// would tell it. One that waited for a window stood for ever, one
/// for each holder killed while its window was closed (Z3U3FS's
/// finding of 10 December 2026, by WT3NC4's count); one whose
/// window was open stood with the SSH it had started, which ends
/// for no terminal's hang-up, and the far seat stayed joined (the
/// measure of 10 December 2026). Never ends where the hang-up is
/// never told ([`hang_up_told`]).
async fn terminal_hung_up() {
    let mut told = hang_up_told().clone();
    if told.wait_for(|hung_up| *hung_up).await.is_err() {
        std::future::pending::<()>().await;
    }
}

/// Whether the terminal this process reads is known to have hung
/// up, as [`terminal_hung_up`] waits for: false until it is told.
fn terminal_has_hung_up() -> bool {
    *hang_up_told().borrow()
}

/// How a join's wait for the words it ran ended.
enum Stopped {
    /// They ended, so.
    Ended(std::process::ExitStatus),
    /// The last window joined to the hold closed.
    Closed,
    /// The terminal this process reads hung up.
    HungUp,
    /// The node listed the session on another machine and the hold
    /// was named the words that join it there, the words ended.
    Followed,
}

/// Waits, for as long as it takes, until the terminal this process
/// reads has hung up: asked for nothing that can be read or written
/// there, so only its hang-up, or a fault of it, ends the wait.
/// False at once where what this process reads is no device, as a
/// pipe whose writer has gone would read as hung up, and where the
/// wait ends otherwise than by a hang-up. False at once off Linux
/// too: a Mac's `poll` answers a hang-up only where reading is
/// asked for, which each key typed answers as well (CGFUHT's read
/// of 10 December 2026), so a join there waits as it did before
/// until it is told another way.
fn terminal_hangs_up() -> bool {
    use rustix::event::{PollFd, PollFlags, poll};
    if !cfg!(target_os = "linux") {
        return false;
    }
    let input = io::stdin();
    let device = rustix::fs::fstat(&input)
        .is_ok_and(|is| rustix::fs::FileType::from_raw_mode(is.st_mode).is_char_device());
    if !device {
        return false;
    }
    loop {
        let mut asked = [PollFd::new(&input, PollFlags::empty())];
        match poll(&mut asked, None) {
            Ok(_) => {
                let [answered] = &asked;
                return answered.revents().contains(PollFlags::HUP);
            }
            Err(rustix::io::Errno::INTR) => {}
            Err(_) => return false,
        }
    }
}

/// How a join's wait for a window ended.
enum Waited {
    /// A terminal joined its hold.
    Opened,
    /// The node said what became of its session.
    Left(Leaves),
    /// Its own terminal hung up.
    HungUp,
}

impl Over {
    /// Waits, where this join is its hold's program and no terminal
    /// is joined to that hold, until one is, saying so before and
    /// after; or until this machine's node says the session has left,
    /// answering the code the join then ends with: a join that isn't
    /// there hears of no end from the session's machine. Or until its
    /// own terminal has hung up ([`terminal_hung_up`]), which ends it
    /// with [`HUNG_UP`] and nothing said, nobody being there to read.
    async fn waits_for_a_window(&mut self) -> Option<i32> {
        let mut windows = self.windows.take()?;
        if !std::mem::replace(&mut windows.judged, true) && !windows.counts().await {
            // Let go for good: this join is no counted hold's own.
            return None;
        }
        let ended = if windows.open() {
            None
        } else {
            let on = self.on.clone();
            windows.learns_no_more();
            self.reset();
            self.say(&waits_line(&on));
            // The join this one was started in place of may have seen
            // it: one a carry took while a terminal was joined is
            // followed by the id that join kept.
            let kept = windows.kept(&on, &self.target);
            let before = kept.as_ref().map(|seat| seat.id.clone());
            let mut seat = windows.seat.take().or(kept);
            // Whether the node is still watched: no longer once this
            // hold couldn't be pointed where its session went.
            let mut watches = true;
            let ended = loop {
                let waited = {
                    let waits = (self.watches_again, self.returns_within);
                    let leaving = async {
                        if watches {
                            let unkept = keeps_none_yet;
                            leaves(&self.node, &on, &self.target, &mut seat, waits, unkept).await
                        } else {
                            std::future::pending().await
                        }
                    };
                    tokio::pin!(leaving);
                    tokio::select! {
                        // What the node has already said is read
                        // before a window is looked for, and once
                        // more as one is found open, the runtime
                        // having looked at what came since
                        // ([`said_already`]): a window that opens
                        // once the node's listing has come finds
                        // its session seen. One that opens before
                        // it finds a join that knows none, which
                        // the try that follows watches for
                        // ([`Windows::learns`]) or, going by one
                        // kept before, hears of by its own watch
                        // and keeps then ([`Self::runs_watched`]).
                        biased;
                        left = &mut leaving => Waited::Left(left),
                        () = windows.turns(true) => match said_already(leaving).await {
                            Some(left) => Waited::Left(left),
                            None => Waited::Opened,
                        },
                        () = terminal_hung_up() => Waited::HungUp,
                    }
                };
                match waited {
                    Waited::Opened => {
                        self.say(&joins_line(&on));
                        break None;
                    }
                    Waited::HungUp => break Some(HUNG_UP),
                    Waited::Left(Leaves::Left(said)) => {
                        self.say(&said);
                        break Some(0);
                    }
                    Waited::Left(Leaves::Moved(moved, by)) => {
                        if self.follows(&moved, by) {
                            break Some(hold::holder::PARKED);
                        }
                        watches = moved.words.is_none();
                    }
                }
            };
            // Kept for the join started once the window that opened
            // has gone; a hold that ends here keeps nothing.
            let seen = seat.as_ref().map(|seat| &seat.id);
            if let Some(seen) =
                seen.filter(|seen| ended.is_none() && before.as_ref() != Some(*seen))
            {
                // One that can't be written is written again
                // after the join's wait, by the task the try that
                // follows begins ([`Windows::learns`]).
                let _ = keeps(&windows.dir, &windows.id, seen, &on, self.target.id());
            }
            windows.seat = seat;
            ended
        };
        self.windows = Some(windows);
        ended
    }

    /// Whether this join, waiting in its hold, is handed back to its
    /// holder to be started as the join of its session where it
    /// `moved`, saying so: the node's own words that join it there,
    /// their first replaced by the program this join runs as, named
    /// as what the hold starts next, at once, so the hold's record
    /// says them from then on and every start after is of them
    /// ([`hold::name_own`]). The hold's program so stays the one it
    /// already runs, whatever the words name first, and a build the
    /// node took since is no other program to a hold that waits;
    /// what that program runs to reach the machine are the words
    /// after the `--`. False where the node says no such
    /// words, which is said once for each machine it moves to, the
    /// node watched on for them; where the hold can't be named
    /// them, which is said, the join then waiting for a window as it
    /// was; and where the move was said `by` another account than
    /// this join's, or by one the system says no account of, which
    /// is said the same.
    fn follows(&mut self, moved: &Moved, by: Option<u32>) -> bool {
        let Some(words) = self.may_follow(moved, by) else {
            return false;
        };
        self.say(&format!("{} moved to {}.", moved.name, moved.to));
        self.points(moved, &words)
    }

    /// The words that join the session where it `moved`, where this
    /// join may follow it there, and none where it may not, saying
    /// why: the node says no such words, or the move was said `by`
    /// another account than this join's or by one the system says
    /// no account of ([`Self::follows`]).
    fn may_follow(&mut self, moved: &Moved, by: Option<u32>) -> Option<Vec<String>> {
        let Moved { name, to, words } = moved;
        if by != Some(self.account) {
            let whose = by.map_or_else(
                || "the system says no account of".to_owned(),
                |by| format!("runs as account {by} and not this one's ({})", self.account),
            );
            self.say(&format!(
                "{name} is said to have moved to {to} by what {whose}, so this hold still \
                 joins {}.",
                self.on
            ));
            return None;
        }
        if words.is_none() {
            self.say(&format!(
                "{name} moved to {to}, and this machine's node says no words that join it \
                 there from here."
            ));
        }
        words.clone()
    }

    /// Whether this join's hold is named `words`, their first
    /// replaced by the program this join runs as, as what it starts
    /// next, at once, so that this join ending as a parked program
    /// does starts them in its place ([`Self::follows`]). False
    /// where it can't be, which is said, the session having `moved`
    /// where they join it.
    fn points(&mut self, moved: &Moved, words: &[String]) -> bool {
        let to = &moved.to;
        let own = std::env::args_os().next();
        let own = own.and_then(|program| program.into_string().ok());
        let named = own
            .ok_or_else(|| io::Error::other("this join can't read the program it runs as"))
            .and_then(|own| {
                let rest = words.iter().skip(1).cloned();
                let words: Vec<String> = std::iter::once(own).chain(rest).collect();
                hold::name_own(&words, true)
            })
            .and_then(|named| {
                if named {
                    Ok(())
                } else {
                    Err(io::Error::other("no hold named this join where to say it"))
                }
            });
        match named {
            Ok(()) => {
                // Whatever the node says of the session, this join is done.
                self.closes.push(hold::holder::PARKED);
                true
            }
            Err(error) => {
                self.say(&format!(
                    "This hold couldn't be pointed at {to}, so it still joins {}: {error}.",
                    self.on
                ));
                false
            }
        }
    }

    /// Waits for the words `joined` runs to end, a window on this
    /// hold: until they end, the last window on the hold goes, or
    /// this join's terminal hangs up, as it did before, and now
    /// until this machine's node lists the session on another
    /// machine too. It watches the node meanwhile as a join that
    /// waits for a window does ([`leaves`]), which costs no ask
    /// while nothing changes. Where the session is listed
    /// elsewhere it asks the node's carries, and only where one
    /// takes the session away ([`carried`]), the node said so as
    /// this join's account and gave words that join it there, it
    /// names the hold those words, ends the words it ran
    /// ([`hung_up`]), puts the terminal back and says where the
    /// session went, so its holder starts those words in this
    /// join's place with the window still open. A listing alone
    /// moves no window whose words run: a session's id is its own
    /// presence's word, so a seat on any linked machine that said
    /// the id of a quiet session had that session's live window
    /// hung up and started on the seat's own hold (HBZALA's row of
    /// 10 December 2026). A move not followed is said nothing of,
    /// the words that run owning the terminal, and the node is
    /// watched again after the join's wait, then after twice as
    /// long each time up to as long as a session is given to
    /// return: a carry recorded later is followed then, and so is a
    /// session the node said had left that it lists elsewhere after
    /// (our council 000130). A hold that can't be named the words
    /// says so and is watched no more, its words running on.
    /// A session this watch comes to see in the hold that is
    /// another than the one in hand is kept beside the hold as it
    /// is heard ([`keeps`]): a node answers a watch and then lists
    /// its sessions, so a window can open between the two on a
    /// join that knows none and goes by an older one kept there,
    /// and the seat named that older one for as long as the window
    /// stayed, to whatever join was started in this one's place
    /// (KP0L6A's row of 10 December 2026). One that can't be
    /// written then is written by the try that follows, after its
    /// wait ([`Windows::learns`]). A task still to write the
    /// session this try began with is let go as another is heard,
    /// before that one is written and whether or not the write
    /// lands: it slept on, and woke to write its older session
    /// over the one just kept (our council 000153). So where the
    /// write of the one heard fails, it is written again in this
    /// try only once the join has gone by another and what the
    /// node says leaves it going by that one again: a session is
    /// written each time what the node says leaves the join going
    /// by another than it did ([`watched`],
    /// [`Windows::keeps_seen`]).
    /// Where the join knows no session and none is kept, the watch
    /// that learns one stands already ([`Windows::learns`]), and
    /// this one begins once that has kept what it listed and ended,
    /// so no join keeps two at once; it begins not at all where
    /// that one kept nothing, as of a node that serves no watch.
    /// What the node says of a session that left ends nothing
    /// here: the words end by it themselves. A watch that ended is
    /// made again after the join's wait and a part of it more that
    /// this process's number sets ([`spread`]), so the windows one
    /// node's going ends the watches of come back over that long.
    async fn runs_watched(
        &mut self,
        joined: &mut tokio::process::Child,
        windows: &mut Windows,
    ) -> io::Result<Stopped> {
        let (node, on, target) = (self.node.clone(), self.on.clone(), self.target.clone());
        let again = self.watches_again + spread(self.watches_again);
        let waits = (again, self.returns_within);
        let kept = windows.kept(&on, &target);
        let mut seat = windows.seat.take().or(kept);
        let mut learning = if seat.is_none() {
            windows.learning.take()
        } else {
            None
        };
        // Made once that task is taken, so it lets go none this
        // try waits on, only one left standing beside a session
        // in hand.
        let mut keeps_seen = windows.keeps_seen(&on, &target);
        // When the node is watched next: not while the session is
        // still learnt, nor once the hold couldn't be pointed.
        let mut watches_at = learning.is_none().then(tokio::time::Instant::now);
        // How long it is left unwatched after a watch that ended
        // in nothing followed.
        let mut pause = again;
        let stopped = loop {
            let left = {
                let leaving = async {
                    match watches_at {
                        Some(at) => {
                            tokio::time::sleep_until(at).await;
                            leaves(&node, &on, &target, &mut seat, waits, &mut keeps_seen).await
                        }
                        None => std::future::pending().await,
                    }
                };
                let learnt = async {
                    match learning.as_mut() {
                        // However it ended, it watches no more.
                        Some(learning) => {
                            let _ = (&mut learning.task).await;
                        }
                        None => std::future::pending().await,
                    }
                };
                tokio::select! {
                    // An end is read before a move said with it.
                    biased;
                    ended = joined.wait() => break ended.map(Stopped::Ended),
                    () = windows.turns(false) => break Ok(Stopped::Closed),
                    () = terminal_hung_up() => break Ok(Stopped::HungUp),
                    () = learnt => None,
                    left = leaving => Some(left),
                }
            };
            let Some(left) = left else {
                learning = None;
                seat = windows.kept(&on, &target);
                watches_at = seat.is_some().then(tokio::time::Instant::now);
                continue;
            };
            watches_at = Some(tokio::time::Instant::now() + pause);
            pause = (pause * 2).min(self.returns_within.max(again));
            let Leaves::Moved(moved, by) = left else {
                continue;
            };
            let Some(id) = seat.as_ref().map(|seat| seat.id.clone()) else {
                continue;
            };
            let takes = tokio::select! {
                biased;
                ended = joined.wait() => break ended.map(Stopped::Ended),
                () = windows.turns(false) => break Ok(Stopped::Closed),
                () = terminal_hung_up() => break Ok(Stopped::HungUp),
                takes = carried(&node, &id, &on, Some(&moved.to)) => takes,
            };
            let words = moved.words.as_ref().filter(|_| by == Some(self.account));
            let (true, Some(words)) = (takes.leads_to(&moved.to, self.account), words) else {
                continue;
            };
            if self.points(&moved, words) {
                hung_up(joined).await;
                self.reset();
                self.say(&format!("{} moved to {}.", moved.name, moved.to));
                break Ok(Stopped::Followed);
            }
            watches_at = None;
        };
        windows.seat = seat;
        if learning.is_some() {
            windows.learning = learning;
        }
        stopped
    }

    /// What a try that ended with `code`, no dropped way's and no
    /// Ctrl+C's, ends with where this join is its hold's own: `code`,
    /// unless this machine's node says a carry takes the session the
    /// join saw from the machine it joins ([`carried`]), asked once.
    /// The far program of a session a carry takes may end before
    /// the node lists it where it went, and a hold that ended then
    /// closed its window on a session that ran on. Where one does,
    /// the join waits for it, its window open ([`Self::awaits_a_carry`]).
    async fn outwaits_a_carry(&mut self, code: i32) -> i32 {
        let Some(mut windows) = self.windows.take() else {
            return code;
        };
        let (node, on) = (self.node.clone(), self.on.clone());
        let kept = windows.kept(&on, &self.target);
        let mut seat = windows.seat.take().or(kept);
        let mut taken = None;
        if let Some(saw) = &seat
            && matches!(
                carried(&node, &saw.id, &on, None).await,
                Carried::Taken { .. }
            )
        {
            taken = Some(saw.clone());
        }
        let ended = match taken {
            Some(saw) => {
                self.awaits_a_carry(&mut windows, &mut seat, &saw, code)
                    .await
            }
            None => code,
        };
        windows.seat = seat;
        self.windows = Some(windows);
        ended
    }

    /// Waits, a window on this hold whose words ended with `code`,
    /// for the session it `saw`, which a carry takes, to be listed
    /// where it went, and answers what the join ends with. It says
    /// so ([`carried_line`]) and which keys close the window, hears
    /// them from before it says so, and watches the node as a join
    /// that waits for a window does: once the session is listed on
    /// another machine it follows it there ([`Self::follows`]),
    /// ending as a parked program does, and a session the node says
    /// ended ends it with `code`. Ctrl+C and Ctrl+D end it with
    /// [`INTERRUPTED`]: a holder's program is sent no signal by its
    /// terminal, so the keys are read ([`Joining::hears`]), the
    /// terminal handing each over as it is typed
    /// ([`keys_come_as_typed`]). The last window going hands the
    /// join back to its holder, where it waits and watches as it
    /// would have; its own terminal's hang-up ends it with
    /// [`HUNG_UP`]. Each is heard while the node is asked, too.
    /// A session its watch comes to see in the hold that is
    /// another than the one in hand is written beside the hold as
    /// it is heard, as a try's watch writes one
    /// ([`Windows::keeps_seen`]), and what was still to write an
    /// older one is let go first, as there. The join ends with
    /// this wait, so no try of it follows to write one that could
    /// not be written. Before, this wait kept none, and a session so
    /// heard was known to the join started next only once its own
    /// node listed it (KP0L6A's row of 10 December 2026).
    ///
    /// The wait has an end. The node's carries are asked again
    /// after the join's wait and its spread, then after twice as
    /// long each time up to as long as a session is given to return,
    /// and last when the wait has stood twice that long and the
    /// spread more, so the windows one node's carries emptied
    /// together ask it last over that long. Once the node says no
    /// carry takes the session, as of one that failed or came back,
    /// the window says so ([`carried_no_more`]); once the wait has
    /// stood that long and none is said to have stopped taking it,
    /// it says the session is listed nowhere ([`listed_nowhere`]);
    /// and where the session moved and can't be followed, why was
    /// said. It then says the keys again and stays until one closes
    /// it, or its last window or its terminal goes, so what it said
    /// can be read: a window that closed itself left nothing to say
    /// which session it had been (Joel, 9 December 2026). One that
    /// said the session is listed nowhere watches the node on as it
    /// stays, at no ask's cost, and follows the session whenever it
    /// is listed: a carry may land later than the wait stood. A
    /// window that so waited is not kept to be joined again by
    /// Return, whatever `code` is.
    async fn awaits_a_carry(
        &mut self,
        windows: &mut Windows,
        seat: &mut Option<Seat>,
        saw: &Seat,
        code: i32,
    ) -> i32 {
        let (node, on, target) = (self.node.clone(), self.on.clone(), self.target.clone());
        // Heard from before anything is said, so a key typed at
        // what is said is never among what is put aside first. The
        // terminal is set here: `hears` sets it only where this
        // join has its windows, and they are lent to this wait.
        keys_come_as_typed();
        let mut pressed = self.hears(Arc::new(AtomicBool::new(false)));
        self.reset();
        self.say(&carried_line(&saw.name, &on));
        self.say(ACTS[1]);
        self.closes.push(code);
        let mut keeps_seen = windows.keeps_seen(&on, &target);
        let again = self.watches_again + spread(self.watches_again);
        let waits = (again, self.returns_within);
        let began = tokio::time::Instant::now();
        let gives_up = began + self.returns_within * 2 + spread(self.watches_again);
        let mut wait = again;
        let mut asks_at = (began + wait).min(gives_up);
        // What is said as the wait ends, and whether the node is
        // watched on after it.
        let (over, mut watches) = loop {
            let left = async {
                tokio::select! {
                    biased;
                    left = leaves(&node, &on, &target, seat, waits, &mut keeps_seen) => Some(left),
                    () = tokio::time::sleep_until(asks_at) => None,
                }
            };
            let left = match came(heard_or(&mut pressed.key, windows, left).await, code) {
                Ok(left) => left,
                Err(ended) => return self.handed_back_or(ended, code),
            };
            match left {
                Some(Leaves::Left(said)) => {
                    self.say(&said);
                    return code;
                }
                Some(Leaves::Moved(moved, by)) => {
                    if self.follows(&moved, by) {
                        return hold::holder::PARKED;
                    }
                    if moved.words.is_some() {
                        // Why it is not followed was said.
                        break (None, false);
                    }
                }
                None => {
                    let now = tokio::time::Instant::now();
                    let asked = carried(&node, &saw.id, &on, None);
                    let asked = heard_or(&mut pressed.key, windows, asked).await;
                    let takes = match came(asked, code) {
                        Ok(takes) => takes,
                        Err(ended) => return self.handed_back_or(ended, code),
                    };
                    if matches!(takes, Carried::Nowhere) {
                        break (Some(carried_no_more(&saw.name, &on)), false);
                    }
                    if now >= gives_up {
                        break (Some(listed_nowhere(&saw.name)), true);
                    }
                    wait = (wait * 2).min(self.returns_within);
                    asks_at = (now + wait).min(gives_up);
                }
            }
        };
        if let Some(over) = over {
            self.say(&over);
        }
        self.say(ACTS[1]);
        loop {
            let left = async {
                if watches {
                    leaves(&node, &on, &target, seat, waits, &mut keeps_seen).await
                } else {
                    std::future::pending().await
                }
            };
            let left = match came(heard_or(&mut pressed.key, windows, left).await, code) {
                Ok(left) => left,
                Err(ended) => return ended.unwrap_or(code),
            };
            match left {
                Leaves::Left(said) => {
                    self.say(&said);
                    return code;
                }
                Leaves::Moved(moved, by) => {
                    if self.follows(&moved, by) {
                        return hold::holder::PARKED;
                    }
                    // Why it is not followed was said where it was.
                    watches = moved.words.is_none();
                }
            }
        }
    }

    /// Follows the session, a window on this hold, to where this
    /// machine's node listed it at the ask made after the try
    /// before dropped ([`Windows::notes`]), answering what the join
    /// ends with where it does: as a parked program does, its
    /// holder starting the words that join the session there in
    /// this join's place ([`Self::follows`]). A machine turned down
    /// once its sessions were carried off drops every try at once,
    /// and the watch a try keeps stands only while its words run,
    /// so a window on such a machine tried it for good and never
    /// went where its session had (our council 000130 of 10
    /// December 2026; Joel, 9 December 2026: "as long as we move
    /// sessions before turning down cloud machines it shouldn't
    /// matter"). It follows at once where the node's carries,
    /// asked once a try, say one takes the session away and lead it
    /// to where it is listed ([`Carried::leads_to`]). The ask and
    /// what follows it come after this process's part of a join's
    /// first wait as it is unless a test gives one, a second
    /// ([`spread`]), so the windows of one machine turned
    /// down, whose tries dropped in one instant, ask and dial across
    /// a second and not in step (KP0L6A, 10 December 2026: a handful
    /// of one person's windows, who sits through the wait).
    /// With none on record it follows only once [`GONE_AT`] such
    /// asks in a row found no session running in the hold joined:
    /// a carry's record may be gone, or the node started again
    /// since, but one listing read amiss moves no window. A move
    /// that may not be followed is said why once ([`Self::may_follow`])
    /// and tried for no more until the node lists another.
    async fn follows_from_a_drop(&mut self) -> Option<i32> {
        let windows = self.windows.as_mut()?;
        let Elsewhere { id, moved, by } = windows.elsewhere.take()?;
        if windows.refused.as_ref() == Some(&moved) {
            return None;
        }
        let gone = windows.gone;
        tokio::time::sleep(spread(Waits::default().first)).await;
        let recorded = carried(&self.node, &id, &self.on, Some(&moved.to))
            .await
            .leads_to(&moved.to, self.account);
        if !recorded && gone < GONE_AT {
            return None;
        }
        if self.follows(&moved, by) {
            return Some(hold::holder::PARKED);
        }
        if let Some(windows) = self.windows.as_mut() {
            windows.refused = Some(moved);
        }
        None
    }

    /// What a wait at a window that still waits on a carry, its
    /// join's words ended with `code`, ends the command with, the
    /// wait `ended` so ([`came`]): where the last window went the
    /// join is handed back to its holder ([`Self::hands_back`]),
    /// ending as a parked program does, or ends with `code` where
    /// it can't be.
    fn handed_back_or(&mut self, ended: Option<i32>, code: i32) -> i32 {
        match ended {
            Some(ended) => ended,
            None if self.hands_back() => hold::holder::PARKED,
            None => code,
        }
    }

    /// Whether this join, its last window gone, is handed back to its
    /// holder to be started again: its wake written, so that exiting
    /// as a parked program does starts its command again at once
    /// ([`hold::WAKE_SAID`]). Before it exits so it ends the words it
    /// ran and what they started ([`hung_up`]). Started again, it
    /// waits for a window. False where no wake is named or it can't
    /// be written: the join then stays, as it did before.
    fn hands_back(&mut self) -> bool {
        let wake = std::env::var_os(hold::WAKE_SAID).filter(|wake| !wake.is_empty());
        let written = wake.is_some_and(|wake| std::fs::write(wake, b"{}\n").is_ok());
        if written {
            // Whatever the node says of the session, this window is gone.
            self.closes.push(hold::holder::PARKED);
        }
        written
    }
}

impl Joining for Over {
    async fn join(&mut self) -> io::Result<i32> {
        // A window served its words once ran those at every drop, and
        // so dialled by a provider its node had long left (Joel's
        // home, 9 December 2026). The node's words of now are run
        // where it said any since the last try, and said once as
        // they change; the words it has stand where it said none,
        // and where it says again words that started nothing here.
        let before = match self.reached.take() {
            Some(reached) if reached != self.words && self.unstarted.as_ref() != Some(&reached) => {
                self.say(BY_THE_NODES_WORDS);
                Some(std::mem::replace(&mut self.words, reached))
            }
            _ => None,
        };
        if self.words.is_empty() {
            return Err(no_words());
        }
        // A window that stayed had its keys handed over as typed,
        // and a program that was killed put nothing back: whatever
        // this try comes to, it begins on the terminal as it was
        // as the command began.
        terminal_put_back();
        if let Some(ended) = self.waits_for_a_window().await {
            return Ok(ended);
        }
        // Once the hang-up is told no words are run: nobody reads
        // the terminal, and an SSH started there stands as long as
        // the far machine lets it. A try that waited for no window
        // first asks before any hang-up can be told, and is ended
        // by the wait below.
        if terminal_has_hung_up() {
            return Ok(HUNG_UP);
        }
        if let Some(ended) = self.follows_from_a_drop().await {
            return Ok(ended);
        }
        if let Some(windows) = self.windows.as_mut() {
            windows.learns(&self.node, &self.on, &self.target, self.watches_again);
        }
        // Words taken of the node at this try that start nothing
        // here, as a program this terminal can't find, ended the
        // window where the words before them had run: those stand,
        // which is said, and the node's are taken again only once
        // it says others (our council 000102 of 9 December 2026).
        let mut joined = match (started(&self.words), before) {
            (Err(error), Some(before)) => {
                let named = self.words.first().cloned().unwrap_or_default();
                self.say(&unstarted_line(&named, &error));
                self.unstarted = Some(std::mem::replace(&mut self.words, before));
                started(&self.words)?
            }
            (joined, _) => joined?,
        };
        let stopped = match self.windows.take() {
            None => tokio::select! {
                ended = joined.wait() => Stopped::Ended(ended?),
                () = terminal_hung_up() => Stopped::HungUp,
            },
            Some(mut windows) => {
                let stopped = self.runs_watched(&mut joined, &mut windows).await;
                self.windows = Some(windows);
                stopped?
            }
        };
        let ended = match stopped {
            Stopped::Ended(ended) => ended,
            Stopped::Closed if self.hands_back() => {
                hung_up(&mut joined).await;
                return Ok(hold::holder::PARKED);
            }
            Stopped::Closed => tokio::select! {
                ended = joined.wait() => ended?,
                () = terminal_hung_up() => return Ok(hangs_up(&mut joined).await),
            },
            // An SSH ends for no terminal's hang-up, so what was
            // started is ended here: it would stand with the far
            // seat joined for as long as the far machine let it.
            Stopped::HungUp => return Ok(hangs_up(&mut joined).await),
            Stopped::Followed => return Ok(hold::holder::PARKED),
        };
        // A signal that ended it is said as a shell says one.
        let code = ended
            .code()
            .or_else(|| ended.signal().map(|signal| 128 + signal))
            .unwrap_or(1);
        if code == DROPPED
            && let Some(windows) = self.windows.as_mut()
        {
            windows.dropped = true;
        }
        if code == DROPPED || code == i32::from(INTERRUPTED) {
            return Ok(code);
        }
        Ok(self.outwaits_a_carry(code).await)
    }

    async fn still(&mut self) -> Still {
        let Some((sessions, by)) = listed_by(self.node.clone()).await else {
            return Still::Unknown;
        };
        if self.takes == Takes::AtEachTry
            && by == Some(self.account)
            && let Some(reached) = reached_now(&sessions, &self.on, &self.target)
        {
            self.reached = Some(reached);
        }
        if let Some(windows) = self.windows.as_mut() {
            windows.notes(&sessions, &self.on, &self.target, by);
        }
        still(&sessions, &self.on, &self.target)
    }

    async fn led(&mut self) -> Option<Led> {
        // A hold's own program joins for whoever joins that hold,
        // and follows its session by its own watch; and a join that
        // keeps the words it was given takes none of the node's:
        // neither is led.
        if self.windows.is_some() || self.takes != Takes::AtEachTry {
            return None;
        }
        let (sessions, by) = listed_by(self.node.clone()).await?;
        // A lead is words run here, so it is taken as the words of
        // a try are: only of what the system says runs as this
        // account.
        if by != Some(self.account) {
            return None;
        }
        let (led, words) = led_on(&sessions, &self.on, &self.target)?;
        self.target = Target::Held(led.now.clone());
        // Taken by the try that follows as the node's words of now
        // are: said, and the words run last standing where these
        // start nothing here.
        self.reached = Some(words);
        self.told = self.told.take().map(|told| told.of(&self.target));
        Some(led)
    }

    fn reset(&mut self) {
        crate::lines::to_terminal(RESET);
    }

    fn say(&mut self, line: &str) {
        // A join that was killed leaves the terminal as it set it, where
        // a new line goes down and not back: each line starts at the
        // left edge all the same, on a row cleared of what the join
        // left there, which would else read as this window's.
        crate::lines::to_terminal("\r\x1b[K");
        // A terminal or pipe nobody reads any more has nothing to tell, and
        // the join still ends with its own code rather than a panic.
        said!("{line}");
    }

    fn now(&self) -> String {
        jiff::Zoned::now().strftime("%H:%M:%S").to_string()
    }

    fn counts(&mut self, lost: &mut Lost) {
        match lost.kept(crate::lines::terminal_rows()) {
            Some(kept) => crate::lines::to_terminal(&kept),
            // Nothing is kept in place where no terminal reads it, or
            // one that says no height, which can't be told how far to
            // move up what it shows: its two rows said anew each try.
            None => lost.rows().iter().for_each(|row| self.say(row)),
        }
    }

    fn stays(&self, code: i32) -> bool {
        use std::io::IsTerminal as _;
        !self.closes.contains(&code)
            && io::stdin().is_terminal()
            && crate::lines::read_at_a_terminal()
    }

    fn hears(&mut self, returns: Arc<AtomicBool>) -> Hearing {
        // What was typed at a join that has ended was meant for the
        // program joined: a Ctrl+C among it closes no window.
        let terminal = rustix::stdio::stdin();
        // A hold's own program is sent no signal by its terminal,
        // so Ctrl+C is heard there only as a key.
        if self.windows.is_some() {
            keys_come_as_typed();
        }
        let _ = rustix::termios::tcflush(terminal, rustix::termios::QueueSelector::IFlush);
        // A join may leave a terminal read by the character
        // answering only once several keys are typed, or with
        // nothing where another reader took the key: it is left
        // answering each key as it comes.
        if let Ok(mut modes) = rustix::termios::tcgetattr(terminal)
            && !(modes.local_modes).contains(rustix::termios::LocalModes::ICANON)
        {
            modes.special_codes[rustix::termios::SpecialCodeIndex::VMIN] = 1;
            modes.special_codes[rustix::termios::SpecialCodeIndex::VTIME] = 0;
            let _ =
                rustix::termios::tcsetattr(terminal, rustix::termios::OptionalActions::Now, &modes);
        }
        let (answer, answered) = oneshot::channel();
        // What tells the reader to leave the terminal: where none
        // can be made nothing reads it, and the answer that never
        // comes is read as a terminal gone.
        let Ok((leaves, left)) = std::os::unix::net::UnixStream::pair() else {
            return Hearing {
                key: answered,
                leaves: None,
            };
        };
        // Read on a thread of its own that nothing waits for, so Ctrl+C
        // or the session's end closes the window while it still reads.
        std::thread::spawn(move || {
            if let Some(key) = typed(&returns, &left) {
                let _ = answer.send(key);
            }
        });
        Hearing {
            key: answered,
            leaves: Some(leaves),
        }
    }

    fn asks(&mut self, line: &str) {
        // What was typed before the line is said answers nothing it
        // asks. What is heard before is passed over as it is read;
        // what still waits to be read is dropped here, but by no
        // join behind its person's terminal, which that terminal
        // stops for the drop: a line said as a join ends asks for
        // no key, and such a join was stopped where it had ended,
        // its line unsaid (our council 000016 of 11 December 2026).
        let terminal = rustix::stdio::stdin();
        if sets_unasked(terminal) {
            let _ = rustix::termios::tcflush(terminal, rustix::termios::QueueSelector::IFlush);
        }
        self.say(line);
    }
}

/// The sessions the node at `node` lists, and the account the system
/// says the far end of the connection it answered on runs as, read
/// of that connection before anything is asked on it; none where it
/// doesn't answer them within [`ASKED_WITHIN`]. It is asked on a
/// thread of its own that nothing waits for: one the runtime ran
/// would be waited out as the command ends, so a node that takes an
/// ask and answers nothing would hold a window its person had
/// closed.
async fn listed_by(node: PathBuf) -> Option<(Vec<Session>, Option<u32>)> {
    let (answer, answered) = oneshot::channel();
    std::thread::spawn(move || {
        let asked = Client::connect_within(&node, ASKED_WITHIN).and_then(|mut client| {
            let by = client.answered_by().ok();
            client.ask(&Request::Sessions).map(|answer| (answer, by))
        });
        let _ = answer.send(asked);
    });
    match answered.await {
        Ok(Ok((Ok(Response::Sessions(sessions)), by))) => Some((sessions, by)),
        _ => None,
    }
}

/// The name of the session `joining` joins, where the node still lists
/// it running once `settles` has passed, asked five times over that
/// long; none as soon as the node says it ended or doesn't say.
async fn outlives(joining: &mut impl Joining, settles: Duration) -> Option<String> {
    let asked = tokio::time::Instant::now();
    loop {
        let Still::Runs(name) = joining.still().await else {
            return None;
        };
        if asked.elapsed() >= settles {
            return Some(name);
        }
        tokio::time::sleep(settles / 4).await;
    }
}

/// What a try over `joining` that ended with `code`, no dropped way's,
/// ends the command with, or none where it is to be joined again. It
/// ends it at once where the try ended well, as a join does when its
/// session's program ends, where Ctrl+C ended it, where it ended as
/// a join does whose pi host let the conversation go back to plain
/// pi ([`hold::holder::RELEASED`]), and where nobody
/// [stays](Joining::stays); and otherwise if the node says the session
/// ended, or doesn't say, within `waits.settles`, unless the node
/// then leads the join on from a hold its session stands in no more
/// ([`Joining::led`]): it puts the terminal back, says where it is
/// led, one line ([`led_on_line`]), and is to be joined again at
/// once, no key asked for. It is asked where it leads while `leads`,
/// the leads followed since a try last held, are fewer than
/// [`LED_MOST`], and a key or Ctrl+C is heard before its answer;
/// the terminal is read for a key no more before the line is said
/// ([`Hearing::left`]), and a key heard until then closes the window
/// still, so the join that follows is typed at whole.
/// A join that ended
/// as a release does keeps no window whatever the node lists, as a
/// join of a host on this machine keeps none: what runs in the
/// window next reads a release by that code alone, and a window that
/// stayed kept the code from it until a key (the lead's ruling of 11
/// December 2026). Where somebody stays it puts the terminal back,
/// drops what was typed and not yet read, which was meant for the
/// program joined and would else be read by what runs in the window
/// next, and says so, one line ([`released`]); the node is not
/// asked whether the session runs. A join that is its hold's own
/// has asked of a carry of its session before any of this, as after
/// every try that ended so, and where one takes the session has
/// waited for it. Any words that end so for
/// another reason close a window that Return would have joined
/// again. A session still
/// listed running then keeps the window, which puts the terminal back,
/// says so and the code, then what Return does there and that Ctrl+C
/// or Ctrl+D closes it, a line each ([`ACTS`]), and joins again at
/// Return. Ctrl+C there ends
/// it with [`INTERRUPTED`] whatever the try ended with, handed over
/// as a signal or as a key: closing the window is the person's own
/// choice, and what started the window must not read it as the
/// join's failure. Ctrl+D there, the end of what is typed on a
/// terminal read by the line and a key on one read by the
/// character, is the person's own close too and ends it the
/// same. A terminal that has gone ends it with the code,
/// where the hang-up signal it sends as it goes has not ended the
/// command first. A key is heard from
/// the moment the try has ended, so Ctrl+C or Ctrl+D closes the window while
/// it still finds out whether the session runs, though a Return
/// typed then joins nothing; it is heard while the node is asked
/// as between asks, before the node's answer where both come
/// together, and an ask still unanswered then is left behind and
/// not waited out. While it stays it
/// asks the node again every `waits.settles`, and ends with the code,
/// saying so, once the node says the session ended: a home node holds
/// a room's word of an end before carrying it out, so a session that
/// truly ended is still listed as the window comes to stay. A node
/// that no longer says closes nothing: one started again lists no
/// session of another machine until its link carries it. But the
/// window says so, once, and says the session listed again if it is:
/// a node lists another machine's session until it carries out its
/// end and then no more, never as ended, so a session listed no
/// longer has most likely ended.
async fn ends_with(
    on: &str,
    joining: &mut impl Joining,
    waits: Waits,
    code: i32,
    interrupted: &mut (impl Future<Output = ()> + Unpin),
    leads: &mut usize,
) -> Option<u8> {
    let ended = u8::try_from(code).unwrap_or(1);
    if code == i32::from(hold::holder::RELEASED) && joining.stays(code) {
        joining.reset();
        joining.asks(&released(on));
        return Some(ended);
    }
    if code == 0 || code == i32::from(INTERRUPTED) || !joining.stays(code) {
        return Some(ended);
    }
    // Heard from here, before the window says whether it stays: a
    // person who closes it while it finds out has closed it.
    let returns = Arc::new(AtomicBool::new(false));
    let mut pressed = joining.hears(Arc::clone(&returns));
    let runs = tokio::select! {
        biased;
        key = &mut pressed.key => return closes(key.unwrap_or(Key::Gone), ended),
        () = &mut *interrupted => return Some(INTERRUPTED),
        name = outlives(&mut *joining, waits.settles) => name,
    };
    let Some(mut name) = runs else {
        if *leads >= LED_MOST {
            return Some(ended);
        }
        let led = tokio::select! {
            biased;
            key = &mut pressed.key => return closes(key.unwrap_or(Key::Gone), ended),
            () = &mut *interrupted => return Some(INTERRUPTED),
            led = joining.led() => led,
        };
        let Some(led) = led else {
            return Some(ended);
        };
        let heard = tokio::select! {
            biased;
            () = &mut *interrupted => return Some(INTERRUPTED),
            heard = pressed.left() => heard,
        };
        if let Some(key) = heard {
            return closes(key, ended);
        }
        *leads += 1;
        joining.reset();
        joining.say(&led_on_line(on, &led));
        return None;
    };
    joining.reset();
    joining.asks(&staying(&name, on, code));
    returns.store(true, Ordering::Release);
    acts(&mut *joining);
    // Whether the last line said is that the node lists it.
    let mut listed = true;
    loop {
        // A key is heard before all else that came with it: what the
        // person chose is not lost to the node's word of the session.
        tokio::select! {
            biased;
            key = &mut pressed.key => return closes(key.unwrap_or(Key::Gone), ended),
            () = &mut *interrupted => return Some(INTERRUPTED),
            () = tokio::time::sleep(waits.settles) => {}
        }
        let still = tokio::select! {
            biased;
            key = &mut pressed.key => return closes(key.unwrap_or(Key::Gone), ended),
            () = &mut *interrupted => return Some(INTERRUPTED),
            still = joining.still() => still,
        };
        match still {
            Still::Ended(name) => {
                joining.say(&format!("{name} has ended."));
                return Some(ended);
            }
            Still::Unknown if listed => {
                listed = false;
                joining.say(&format!(
                    "This machine's node no longer says whether {} runs on {on}; it may have \
                     ended.",
                    quoted(&name)
                ));
                acts(&mut *joining);
            }
            Still::Runs(runs) if !listed => {
                listed = true;
                name = runs;
                joining.say(&staying(&name, on, code));
                acts(&mut *joining);
            }
            Still::Unknown | Still::Runs(_) => {}
        }
    }
}

/// Joins over `joining` until a try ends otherwise than as a dropped way
/// does, answering the code it ended with, unless its window stays to
/// be joined again ([`ends_with`]). After each drop it asks whether the
/// session still runs and
/// puts the terminal back, answering 0 once it has ended, and
/// otherwise tries again after a wait:
/// `waits.first`, doubling with each drop in a row up to `waits.most`,
/// and `first` again after a try that held, whose drop is a link lost
/// anew. As each try begins, and not before, it says when the link to
/// `on` was lost and which try this is ([`Lost`]): what the try
/// before said, why it failed among it, stands through the wait
/// where its person can read it, and is cleared only then. One line
/// is said a try, so no faster than the least wait.
/// Ctrl+C, as `interrupted` resolves, ends it with [`INTERRUPTED`].
/// By whichever of those ends it comes to, a terminal that reads
/// other than it did as the command began, set by the join to hand
/// keys over as typed or left so by a program that put nothing
/// back, is put back as it was then ([`terminal_put_back`]), its
/// modes read here before the first try; a join that is killed
/// puts nothing back.
pub async fn rejoin(
    on: &str,
    joining: &mut impl Joining,
    waits: Waits,
    interrupted: impl Future<Output = ()>,
) -> io::Result<u8> {
    terminal_kept();
    let ended = tries(on, joining, waits, interrupted).await;
    terminal_put_back();
    ended
}

/// What [`rejoin`] ends with, before the terminal is put back.
async fn tries(
    on: &str,
    joining: &mut impl Joining,
    waits: Waits,
    interrupted: impl Future<Output = ()>,
) -> io::Result<u8> {
    let mut interrupted = std::pin::pin!(interrupted);
    let mut wait = waits.first;
    let mut lost: Option<Lost> = None;
    // The leads followed since a try last held ([`LED_MOST`]).
    let mut leads = 0;
    loop {
        let began = tokio::time::Instant::now();
        let code = tokio::select! {
            code = joining.join() => code?,
            () = &mut interrupted => return Ok(INTERRUPTED),
        };
        // A try that held joined its hold: the leads before it
        // count no more.
        if began.elapsed() >= waits.held {
            leads = 0;
        }
        if code != DROPPED {
            let ends =
                ends_with(on, &mut *joining, waits, code, &mut interrupted, &mut leads).await;
            if let Some(ended) = ends {
                return Ok(ended);
            }
            wait = waits.first;
            lost = None;
            continue;
        }
        if began.elapsed() >= waits.held {
            wait = waits.first;
            lost = None;
        }
        let at = joining.now();
        let still = joining.still().await;
        joining.reset();
        if let Still::Ended(name) = still {
            joining.say(&format!("{name} has ended."));
            return Ok(0);
        }
        let lost = lost.get_or_insert_with(|| Lost {
            on: on.to_owned(),
            at,
            tries: 0,
            was: 0,
        });
        tokio::select! {
            () = tokio::time::sleep(wait) => {}
            () = &mut interrupted => return Ok(INTERRUPTED),
            // Nobody reads a terminal that has hung up, so it is
            // tried for no more.
            () = terminal_hung_up() => return Ok(u8::try_from(HUNG_UP).unwrap_or(1)),
        }
        lost.tries += 1;
        joining.counts(lost);
        wait = (wait * 2).min(waits.most);
    }
}

#[cfg(test)]
mod tests {
    use std::collections::VecDeque;

    use tokio::time::Instant;

    use super::*;

    /// A join whose tries end as scripted, each with its code after
    /// running as long as it says, and whose node says the session ended
    /// at the ask numbered `ends_at`, if any, or lists no such session
    /// where `unlisted`. Nobody is at its terminal while `keys` is
    /// none; somebody is otherwise, who answers each time it stays
    /// with the next of them, and presses nothing once none is left.
    #[derive(Default)]
    struct Scripted {
        tries: VecDeque<(i32, Duration)>,
        tried: Vec<Instant>,
        said: Vec<String>,
        told: Vec<String>,
        /// When each line of a lost link was said.
        counted: Vec<Instant>,
        asked: usize,
        ends_at: Option<usize>,
        unlisted: bool,
        /// The ask from which the node no longer lists the session.
        unlisted_from: Option<usize>,
        /// The ask from which it lists it again.
        listed_again_from: Option<usize>,
        /// The session's title, where it isn't Harbour work.
        titled: Option<&'static str>,
        keys: Option<VecDeque<Key>>,
        /// What would say the key a window that stays still waits for.
        unpressed: Option<oneshot::Sender<Key>>,
        /// The ask the node is a second in answering, and the key
        /// the person presses as it is asked.
        presses_at: Option<(usize, Key)>,
        /// Whether the node answers that ask at once all the same.
        prompt: bool,
        /// When its test began, which its clock counts from.
        began: Option<Instant>,
        /// How many times what was typed and not yet heard was
        /// dropped, as a line was said that asks.
        dropped: usize,
        /// Where its node leads it on each time it is asked, if
        /// anywhere.
        leads: Option<Led>,
        /// How many times its node was asked where it leads.
        led: usize,
        /// The key the person presses as its node says where it
        /// leads.
        presses_as_led: Option<Key>,
    }

    impl Scripted {
        fn ending(tries: &[(i32, u64)]) -> Self {
            Self {
                tries: tries
                    .iter()
                    .map(|&(code, lasts)| (code, Duration::from_secs(lasts)))
                    .collect(),
                began: Some(Instant::now()),
                ..Self::default()
            }
        }

        /// The seconds between one try and the next.
        fn gaps(&self) -> Vec<u64> {
            self.tried
                .windows(2)
                .map(|two| (two[1] - two[0]).as_secs())
                .collect()
        }
    }

    impl Joining for Scripted {
        async fn join(&mut self) -> io::Result<i32> {
            self.tried.push(Instant::now());
            let (code, lasts) = self.tries.pop_front().expect("a try scripted");
            tokio::time::sleep(lasts).await;
            Ok(code)
        }

        fn still(&mut self) -> impl Future<Output = Still> {
            self.asked += 1;
            let again = self
                .listed_again_from
                .is_some_and(|from| self.asked >= from);
            let unlisted = self.unlisted
                || (self.unlisted_from.is_some_and(|from| self.asked >= from) && !again);
            let title = self.titled.unwrap_or("Harbour work").to_owned();
            let slow = match self.presses_at {
                Some((at, key)) if at == self.asked => {
                    let unpressed = self.unpressed.take().expect("a key is waited for");
                    unpressed.send(key).expect("its answer is waited for");
                    !self.prompt
                }
                _ => false,
            };
            let answer = if unlisted {
                Still::Unknown
            } else if Some(self.asked) == self.ends_at {
                Still::Ended(title)
            } else {
                Still::Runs(title)
            };
            async move {
                if slow {
                    tokio::time::sleep(Duration::from_secs(1)).await;
                }
                answer
            }
        }

        fn led(&mut self) -> impl Future<Output = Option<Led>> {
            self.led += 1;
            // The key is typed as the answer is waited for, not as
            // it is asked: a key typed before is heard before it.
            let pressing = (self.presses_as_led.take())
                .map(|key| (key, self.unpressed.take().expect("a key is waited for")));
            let leads = self.leads.clone();
            async move {
                if let Some((key, unpressed)) = pressing {
                    unpressed.send(key).expect("its answer is waited for");
                }
                leads
            }
        }

        fn reset(&mut self) {
            self.told.push("(reset)".to_owned());
        }

        fn say(&mut self, line: &str) {
            self.said.push(line.to_owned());
            self.told.push(line.to_owned());
        }

        /// A clock that read midnight as the test began.
        fn now(&self) -> String {
            let since = self.began.map_or(0, |began| began.elapsed().as_secs());
            let (hours, minutes, seconds) = (since / 3600, since / 60 % 60, since % 60);
            format!("{hours:02}:{minutes:02}:{seconds:02}")
        }

        fn counts(&mut self, lost: &mut Lost) {
            self.counted.push(Instant::now());
            self.say(&lost.rows().join("\n"));
        }

        fn stays(&self, _code: i32) -> bool {
            self.keys.is_some()
        }

        fn hears(&mut self, _returns: Arc<AtomicBool>) -> Hearing {
            let (answer, answered) = oneshot::channel();
            self.unpressed = Some(answer);
            Hearing {
                key: answered,
                leaves: None,
            }
        }

        fn asks(&mut self, line: &str) {
            self.dropped += 1;
            self.say(line);
            if let Some(key) = self.keys.as_mut().and_then(VecDeque::pop_front) {
                let unpressed = self.unpressed.take().expect("a key is waited for");
                unpressed.send(key).expect("its answer is waited for");
            }
        }
    }

    fn never() -> std::future::Pending<()> {
        std::future::pending()
    }

    /// The one line a join keeps of a link to skiff it lost `at`
    /// seconds into its test, at the try numbered `tries` since, its
    /// two rows a new line apart.
    fn lost(at: u64, tries: u32) -> String {
        format!(
            "Lost the link to skiff at 00:00:{at:02}.\n\
             Trying again (try {tries}). Ctrl+C closes this window."
        )
    }

    #[tokio::test(start_paused = true)]
    async fn waits_double_from_a_second_to_at_most_thirty() {
        let mut joining = Scripted::ending(&[
            (DROPPED, 0),
            (DROPPED, 0),
            (DROPPED, 0),
            (DROPPED, 0),
            (DROPPED, 0),
            (DROPPED, 0),
            (DROPPED, 0),
            (0, 0),
        ]);

        let ended = rejoin("skiff", &mut joining, Waits::default(), never()).await;

        assert_eq!(ended.expect("it joins"), 0, "the last try ended well");
        assert_eq!(
            joining.gaps(),
            [1, 2, 4, 8, 16, 30, 30],
            "each wait doubles, up to 30 seconds"
        );
        assert_eq!(
            joining.said,
            (1..=7).map(|tries| lost(0, tries)).collect::<Vec<_>>(),
            "saying so once for each try again, each counted"
        );
    }

    #[tokio::test(start_paused = true)]
    async fn a_try_that_held_waits_only_a_second_again() {
        let mut joining = Scripted::ending(&[
            (DROPPED, 0),
            (DROPPED, 0),
            (DROPPED, 50),
            (DROPPED, 0),
            (0, 0),
        ]);

        rejoin("skiff", &mut joining, Waits::default(), never())
            .await
            .expect("it joins");

        assert_eq!(
            joining.gaps(),
            [1, 2, 50 + 1, 2],
            "a join that held 50 seconds waits a second once it drops, then doubles again"
        );
    }

    // SSH gives each address it tries the whole of its bound, so a try
    // at a machine of two addresses, the way down, ends after twice
    // the bound: as long as a join that held was taken to be, and its
    // drop waited a second again however many had failed before it.
    #[tokio::test(start_paused = true)]
    async fn a_try_that_died_connecting_at_each_of_two_addresses_is_no_join_that_held() {
        let bound: u64 = (CONNECTS_WITHIN.split_once('='))
            .and_then(|(_, seconds)| seconds.parse().ok())
            .expect("a bound in seconds");
        let dead = 2 * bound;
        let mut joining =
            Scripted::ending(&[(DROPPED, dead), (DROPPED, dead), (DROPPED, dead), (0, 0)]);

        rejoin("skiff", &mut joining, Waits::default(), never())
            .await
            .expect("it joins");

        assert_eq!(
            joining.gaps(),
            [dead + 1, dead + 2, dead + 4],
            "each wait doubles after a try as long as SSH's bound at two addresses"
        );
    }

    // Joel's home (9 December 2026): the network was down some three
    // minutes and each window on a session elsewhere said a line of
    // SSH's and a line of its own a try, one beneath the other, none
    // saying when the link went or how long it had been tried for.
    // One line says both: when the link was lost, which stays as it
    // was said first, and the tries since, which count.
    #[tokio::test(start_paused = true)]
    async fn a_link_lost_is_said_with_when_it_was_lost_and_a_count_of_the_tries_since() {
        let mut joining = Scripted::ending(&[(DROPPED, 0), (DROPPED, 3), (DROPPED, 0), (0, 0)]);

        rejoin("skiff", &mut joining, Waits::default(), never())
            .await
            .expect("it joins");

        assert_eq!(
            joining.said,
            [lost(0, 1), lost(0, 2), lost(0, 3)],
            "the time is the first drop's, though the second came four seconds on"
        );
    }

    // A try that held is a link found again: the drop that ends it is
    // a link lost anew, with its own time and its tries counted from
    // one.
    #[tokio::test(start_paused = true)]
    async fn a_link_lost_after_a_try_held_is_said_with_its_own_time_and_counted_from_one() {
        let mut joining = Scripted::ending(&[(DROPPED, 0), (DROPPED, 50), (DROPPED, 0), (0, 0)]);

        rejoin("skiff", &mut joining, Waits::default(), never())
            .await
            .expect("it joins");

        assert_eq!(
            joining.said,
            [lost(0, 1), lost(51, 1), lost(51, 2)],
            "the try that held 50 seconds ended 51 seconds in, and its drop is the first of its own"
        );
    }

    // Our council (000099): said as a try ended, the line cleared
    // what that try had said the moment it failed, and nobody could
    // read why. Said as the next begins, the wait between is the
    // failed try's to be read in.
    #[tokio::test(start_paused = true)]
    async fn the_line_of_a_lost_link_is_said_as_the_try_it_counts_begins() {
        let mut joining = Scripted::ending(&[(DROPPED, 0), (DROPPED, 3), (DROPPED, 0), (0, 0)]);

        rejoin("skiff", &mut joining, Waits::default(), never())
            .await
            .expect("it joins");

        assert_eq!(
            joining.counted,
            joining.tried[1..],
            "each line is said the moment its try begins, once the wait before it is over, \
             and never as the try before it ends"
        );
    }

    #[tokio::test(start_paused = true)]
    async fn a_code_other_than_a_drop_is_passed_on() {
        let mut joining = Scripted::ending(&[(DROPPED, 0), (3, 0)]);

        let ended = rejoin("skiff", &mut joining, Waits::default(), never()).await;

        assert_eq!(ended.expect("it joins"), 3, "as the join there ended");
        assert_eq!(joining.tried.len(), 2, "tried once more after the drop");
    }

    #[tokio::test(start_paused = true)]
    async fn a_session_ended_there_ends_the_join_well() {
        let mut joining = Scripted {
            ends_at: Some(1),
            ..Scripted::ending(&[(DROPPED, 0)])
        };

        let ended = rejoin("skiff", &mut joining, Waits::default(), never()).await;

        assert_eq!(ended.expect("it ends"), 0, "an ended session ends it well");
        assert_eq!(joining.said, ["Harbour work has ended."], "saying which");
        assert_eq!(joining.tried.len(), 1, "never trying again");
    }

    #[tokio::test(start_paused = true)]
    async fn ctrl_c_while_waiting_ends_the_join() {
        let mut joining = Scripted::ending(&[(DROPPED, 0), (0, 0)]);
        let pressed = tokio::time::sleep(Duration::from_millis(500));

        let ended = rejoin("skiff", &mut joining, Waits::default(), pressed).await;

        assert_eq!(
            ended.expect("it ends"),
            INTERRUPTED,
            "as a shell says Ctrl+C"
        );
        assert_eq!(joining.tried.len(), 1, "never trying again");
    }

    #[tokio::test(start_paused = true)]
    async fn the_terminal_is_put_back_before_each_line_said() {
        let mut joining = Scripted {
            ends_at: Some(2),
            ..Scripted::ending(&[(DROPPED, 0), (DROPPED, 0)])
        };

        rejoin("skiff", &mut joining, Waits::default(), never())
            .await
            .expect("it ends");

        assert_eq!(
            joining.told,
            [
                "(reset)",
                lost(0, 1).as_str(),
                "(reset)",
                "Harbour work has ended."
            ],
            "so a line isn't drawn on the screen the join there left, and Ctrl+C reads as itself"
        );
    }

    /// What a window says as it stays on a session still running whose
    /// join ended with 7, before it says what the person may do.
    const STAYS: &str = "\"Harbour work\" is still listed on skiff, and its join ended with 7.";

    /// What a window that stays says once the node no longer says
    /// whether its session runs, before it says what the person may do.
    const UNSAID: &str = "This machine's node no longer says whether \"Harbour work\" runs \
                          on skiff; it may have ended.";

    /// What a person may do at a window that stays, said a line each
    /// after either.
    const RETURN: &str = "Return joins it again.";
    const CLOSES: &str = "Ctrl+C or Ctrl+D closes this window.";

    // Joel (2026-12-09): two windows on sessions in rooms closed
    // themselves, the sessions still running, and nothing was left to
    // say which sessions they had been.
    #[tokio::test(start_paused = true)]
    async fn a_join_ended_while_its_session_runs_stays_until_return_joins_it_again() {
        let mut joining = Scripted {
            keys: Some(VecDeque::from([Key::Return])),
            ends_at: Some(6),
            ..Scripted::ending(&[(7, 0), (0, 0)])
        };

        let ended = rejoin("skiff", &mut joining, Waits::default(), never()).await;

        assert_eq!(
            ended.expect("it ends"),
            0,
            "as the join that Return asked for ended, its session ended too"
        );
        assert_eq!(
            joining.told,
            ["(reset)", STAYS, RETURN, CLOSES],
            "saying which session it was and how its join ended, on a terminal put back"
        );
        assert_eq!(
            joining.gaps(),
            [2],
            "joined again as Return was pressed, the node given two seconds to say it ended"
        );
        assert_eq!(joining.keys, Some(VecDeque::new()), "Return was read once");
    }

    /// What a window says as it is led on from the hold 0e500e50 to
    /// the hold 7bf12940 its session stands in now.
    const LED: &str = "Joining 7bf12940 on skiff in place of 0e500e50: \"Harbour work\" stood in \
                       0e500e50 before, and this machine's node says it is held as 7bf12940 now.";

    /// The lead that line says.
    fn lead_said() -> Led {
        Led {
            was: "0e500e50".to_owned(),
            now: "7bf12940".to_owned(),
            name: "Harbour work".to_owned(),
        }
    }

    // Seen on a room on 11 December 2026: a join from another machine
    // by the id of a hold a boot had ended found nothing held there
    // and closed its window, though the session was back in another
    // hold and its row said both. The join there runs as the
    // provider's account and is led nowhere by that machine's node,
    // so it is this machine's node that leads it: the window says
    // where, once, and joins the hold the session stands in.
    #[tokio::test(start_paused = true)]
    async fn a_join_of_a_hold_its_session_left_is_led_on_to_the_one_it_stands_in_and_says_so() {
        let mut joining = Scripted {
            keys: Some(VecDeque::new()),
            unlisted: true,
            leads: Some(lead_said()),
            ..Scripted::ending(&[(1, 0), (0, 0)])
        };

        let ended = rejoin("skiff", &mut joining, Waits::default(), never()).await;

        assert_eq!(ended.expect("it ends"), 0, "as the join it was led to did");
        assert_eq!(
            joining.told,
            ["(reset)", LED],
            "said once, on a terminal put back, before the hold is joined"
        );
        assert_eq!(joining.gaps(), [0], "joined at once, no key asked for");
        assert_eq!(joining.led, 1, "the node asked once where it leads");
    }

    // A row says the hold its session stands in now, so one lead
    // reaches it. A node that leads on at every try, as one whose
    // rows say what no hold bears out, is followed three times
    // running and no further: the window then ends as where no row
    // leads, with the code of its last try.
    #[tokio::test(start_paused = true)]
    async fn a_join_led_on_at_every_try_is_led_three_times_running_and_no_further() {
        let mut joining = Scripted {
            keys: Some(VecDeque::new()),
            unlisted: true,
            leads: Some(lead_said()),
            ..Scripted::ending(&[(1, 0), (1, 0), (1, 0), (7, 0)])
        };

        let ended = rejoin("skiff", &mut joining, Waits::default(), never()).await;

        assert_eq!(ended.expect("it ends"), 7, "the code of its fourth try");
        assert_eq!(
            joining.told,
            ["(reset)", LED, "(reset)", LED, "(reset)", LED],
            "each lead said, and nothing of the fourth try"
        );
        assert_eq!(joining.led, 3, "the node is asked no fourth time");
    }

    // The three count only tries that joined nothing: a try that
    // held, as a window open through a second boot, is led on again
    // as the first was.
    #[tokio::test(start_paused = true)]
    async fn a_join_led_on_three_times_is_led_on_again_after_a_try_that_held() {
        let mut joining = Scripted {
            keys: Some(VecDeque::new()),
            unlisted: true,
            leads: Some(lead_said()),
            ..Scripted::ending(&[(1, 0), (1, 0), (1, 0), (1, 45), (0, 0)])
        };

        let ended = rejoin("skiff", &mut joining, Waits::default(), never()).await;

        assert_eq!(ended.expect("it ends"), 0, "as the join it was led to did");
        assert_eq!(joining.led, 4, "led on once more after the try that held");
        assert_eq!(joining.gaps(), [0, 0, 0, 45], "each joined at once");
    }

    // A key is heard until the terminal is read for one no more:
    // Ctrl+C typed as the node says where it leads closes the
    // window, as Ctrl+C typed while it finds out whether the
    // session runs does, and no hold is joined.
    #[tokio::test(start_paused = true)]
    async fn ctrl_c_heard_as_a_join_is_led_on_closes_its_window_and_joins_nothing() {
        let mut joining = Scripted {
            keys: Some(VecDeque::new()),
            unlisted: true,
            leads: Some(lead_said()),
            presses_as_led: Some(Key::CtrlC),
            ..Scripted::ending(&[(1, 0)])
        };

        let ended = rejoin("skiff", &mut joining, Waits::default(), never()).await;

        assert_eq!(
            ended.expect("it ends"),
            INTERRUPTED,
            "as Ctrl+C closes a window"
        );
        assert!(
            joining.told.is_empty(),
            "no lead is said: {:?}",
            joining.told
        );
        assert_eq!(joining.tried.len(), 1, "and no hold is joined");
    }

    /// What a window says as it closes on a join that ended with 3.
    const RELEASED: &str = "The pi host on skiff let the conversation go back to plain pi, so \
                            this window isn't kept to join it again: its join ended with 3, \
                            which is how the host says so.";

    // What runs in a window next reads a release by a join's ending
    // with 3 alone, and a window that stayed on such a join kept the
    // code from it: its session was listed still, so it said Return
    // joins it again and ended with nothing until a key (the lead's
    // ruling of 11 December 2026: a far join that ended 3 ends at
    // once, as one on this machine does). On the code before this it
    // stays, and the wait here ends the case.
    #[tokio::test(start_paused = true)]
    async fn a_join_that_ended_as_a_release_does_closes_at_once_and_says_so_once() {
        let mut joining = Scripted {
            keys: Some(VecDeque::new()),
            ..Scripted::ending(&[(3, 0)])
        };

        let within = Duration::from_secs(3600);
        let ended = tokio::time::timeout(
            within,
            rejoin("skiff", &mut joining, Waits::default(), never()),
        )
        .await;

        let ended = ended.expect("never: it ends at once, its session listed or not");
        assert_eq!(ended.expect("it ends"), 3, "as its join ended");
        assert_eq!(
            joining.told,
            ["(reset)", RELEASED],
            "one line, on a terminal put back, and no word of Return"
        );
        assert_eq!(joining.asked, 0, "its node is asked nothing of the session");
        assert_eq!(joining.tried.len(), 1, "and it is joined no more");
    }

    // What was typed at a join that has ended was meant for the
    // program joined, and a window that stays drops it before it
    // says anything. One that closed on a release dropped nothing,
    // so what was typed at the session as its host let it go was
    // left for what ran in the window next to read (our council
    // 000015 of 11 December 2026).
    #[tokio::test(start_paused = true)]
    async fn a_join_that_ended_as_a_release_does_drops_what_was_typed_at_it() {
        let mut joining = Scripted {
            keys: Some(VecDeque::new()),
            ..Scripted::ending(&[(3, 0)])
        };

        let ended = rejoin("skiff", &mut joining, Waits::default(), never()).await;

        assert_eq!(ended.expect("it ends"), 3, "as its join ended");
        assert_eq!(joining.dropped, 1, "dropped once, as its line is said");
        assert_eq!(
            joining.told,
            ["(reset)", RELEASED],
            "and the line is said as it was"
        );
    }

    // A join nobody is at ends with 3 as with any code, saying
    // nothing and asking its node nothing: the code alone tells what
    // started it that its pi host let the conversation go.
    #[tokio::test(start_paused = true)]
    async fn a_join_nobody_is_at_that_ended_as_a_release_does_ends_so_saying_nothing() {
        let mut joining = Scripted::ending(&[(3, 0)]);

        let ended = rejoin("skiff", &mut joining, Waits::default(), never()).await;

        assert_eq!(ended.expect("it ends"), 3, "as its join ended");
        assert_eq!(
            joining.told, [""; 0],
            "nothing is said where nobody reads it"
        );
        assert_eq!(joining.asked, 0, "and its node is asked nothing");
    }

    // A join that ended otherwise than as a drop, its window staying
    // until Return joined it again, lost no link: a drop after it is
    // a link lost anew, counted from one.
    #[tokio::test(start_paused = true)]
    async fn a_link_lost_after_return_joined_a_window_again_is_counted_from_one() {
        let mut joining = Scripted {
            keys: Some(VecDeque::from([Key::Return])),
            ends_at: Some(8),
            ..Scripted::ending(&[(DROPPED, 0), (7, 0), (DROPPED, 0), (0, 0)])
        };

        let ended = rejoin("skiff", &mut joining, Waits::default(), never()).await;

        assert_eq!(ended.expect("it ends"), 0, "its session ended");
        let lost: Vec<&str> = (joining.said.iter())
            .filter_map(|line| line.strip_prefix("Lost the link to skiff at "))
            .filter_map(|line| line.split_once(".\n").map(|(_, counted)| counted))
            .collect();
        assert_eq!(
            lost, ["Trying again (try 1). Ctrl+C closes this window."; 2],
            "a link lost before the window stayed and one lost after, each its first try"
        );
    }

    #[tokio::test(start_paused = true)]
    async fn ctrl_c_closes_a_window_that_stays() {
        let mut joining = Scripted {
            keys: Some(VecDeque::new()),
            ..Scripted::ending(&[(7, 0)])
        };
        let pressed = tokio::time::sleep(Duration::from_secs(60));

        let ended = rejoin("skiff", &mut joining, Waits::default(), pressed).await;

        assert_eq!(
            ended.expect("it ends"),
            INTERRUPTED,
            "as a shell says Ctrl+C"
        );
        assert_eq!(
            joining.said,
            [STAYS, RETURN, CLOSES],
            "having said what it stayed for"
        );
        assert_eq!(joining.tried.len(), 1, "never joining again");
    }

    #[tokio::test(start_paused = true)]
    async fn ctrl_c_closes_a_window_still_asking_whether_its_session_runs() {
        let mut joining = Scripted {
            keys: Some(VecDeque::new()),
            ..Scripted::ending(&[(7, 0)])
        };
        let pressed = tokio::time::sleep(Duration::from_secs(1));

        let ended = rejoin("skiff", &mut joining, Waits::default(), pressed).await;

        assert_eq!(
            ended.expect("it ends"),
            INTERRUPTED,
            "as a shell says Ctrl+C"
        );
        assert_eq!(joining.said, [""; 0], "with nothing yet to say");
    }

    #[tokio::test(start_paused = true)]
    async fn a_window_whose_terminal_went_as_it_stayed_ends_as_its_join_did() {
        let mut joining = Scripted {
            keys: Some(VecDeque::from([Key::Gone])),
            ..Scripted::ending(&[(7, 0)])
        };

        let ended = rejoin("skiff", &mut joining, Waits::default(), never()).await;

        assert_eq!(ended.expect("it ends"), 7, "as the join there ended");
        assert_eq!(
            joining.said,
            [STAYS, RETURN, CLOSES],
            "having said what it stayed for"
        );
        assert_eq!(joining.tried.len(), 1, "with nobody left to join it again");
    }

    // KP0L6A (2026-12-09): Ctrl+C handed over as a key closed a window
    // that stays with its join's code, as a terminal gone does, so the
    // person's own choice to close a window read as its join's
    // failure to whatever started it.
    #[tokio::test(start_paused = true)]
    async fn ctrl_c_as_a_key_closes_a_window_that_stays_as_ctrl_c_does() {
        let mut joining = Scripted {
            keys: Some(VecDeque::from([Key::CtrlC])),
            ..Scripted::ending(&[(137, 0)])
        };

        let ended = rejoin("skiff", &mut joining, Waits::default(), never()).await;

        assert_eq!(
            ended.expect("it ends"),
            INTERRUPTED,
            "as a shell says Ctrl+C, whatever its join ended with"
        );
        assert_eq!(joining.said.len(), 3, "having said what it stayed for");
        assert_eq!(joining.tried.len(), 1, "and never joined again");
    }

    // Council 000066 (F2, F8, F13, F18): a key was heard only between
    // one ask of the node and the next, so Ctrl+C pressed as the node
    // was asked, where its answer was that the session ended, closed
    // the window with its join's code all the same. A key is heard
    // through the ask.
    #[tokio::test(start_paused = true)]
    async fn ctrl_c_as_a_key_pressed_as_the_node_is_asked_closes_a_window_as_ctrl_c_does() {
        let mut joining = Scripted {
            keys: Some(VecDeque::new()),
            presses_at: Some((6, Key::CtrlC)),
            ends_at: Some(6),
            ..Scripted::ending(&[(7, 0)])
        };

        let ended = rejoin("skiff", &mut joining, Waits::default(), never()).await;

        assert_eq!(
            ended.expect("it ends"),
            INTERRUPTED,
            "as a shell says Ctrl+C, though the node then says it ended"
        );
        assert_eq!(
            joining.said,
            [STAYS, RETURN, CLOSES],
            "saying no more than it stayed for"
        );
        assert_eq!(joining.asked, 6, "at the first ask made as it stays");
    }

    // EBA482F1 (2026-12-09): a home node holds a room's word that its
    // session ended for twenty seconds before carrying it out, so a
    // session that truly ended is still listed running as its window
    // comes to stay, and what the window says of it must not stand.
    #[tokio::test(start_paused = true)]
    async fn a_window_that_stays_closes_once_the_node_says_its_session_ended() {
        let mut joining = Scripted {
            keys: Some(VecDeque::new()),
            ends_at: Some(8),
            ..Scripted::ending(&[(7, 0)])
        };
        let began = Instant::now();

        let ended = rejoin("skiff", &mut joining, Waits::default(), never()).await;

        assert_eq!(ended.expect("it ends"), 7, "as the join there ended");
        assert_eq!(
            joining.said,
            [STAYS, RETURN, CLOSES, "Harbour work has ended."],
            "what it stayed for is taken back as soon as the node says otherwise"
        );
        assert_eq!(
            began.elapsed().as_secs(),
            8,
            "the node asked every two seconds as it stays, its third answer the end"
        );
        assert_eq!(joining.tried.len(), 1, "with nothing left to join again");
    }

    #[tokio::test(start_paused = true)]
    async fn a_join_that_ended_well_closes_its_window_though_its_session_is_listed() {
        let mut joining = Scripted {
            keys: Some(VecDeque::new()),
            ..Scripted::ending(&[(0, 0)])
        };
        let began = Instant::now();

        let ended = rejoin("skiff", &mut joining, Waits::default(), never()).await;

        assert_eq!(ended.expect("it ends"), 0, "as the join there ended");
        assert_eq!(
            (joining.asked, began.elapsed()),
            (0, Duration::ZERO),
            "at once and unasked: a join ends well as its session's program does, and a \
             home node lists a room's session as running for twenty seconds more"
        );
        assert_eq!(joining.told, [""; 0], "and the window says nothing");
    }

    #[tokio::test(start_paused = true)]
    async fn a_session_that_ended_as_its_join_failed_closes_its_window_saying_no_more() {
        let mut joining = Scripted {
            keys: Some(VecDeque::new()),
            ends_at: Some(3),
            ..Scripted::ending(&[(7, 0)])
        };

        let ended = rejoin("skiff", &mut joining, Waits::default(), never()).await;

        assert_eq!(ended.expect("it ends"), 7, "as the join there ended");
        assert_eq!(
            joining.told, [""; 0],
            "its end reaching the node a moment after the join's keeps no window"
        );
        assert_eq!(joining.tried.len(), 1, "nor is it joined again");
    }

    #[tokio::test(start_paused = true)]
    async fn a_window_that_stays_outlasts_a_node_that_no_longer_says() {
        let mut joining = Scripted {
            keys: Some(VecDeque::new()),
            unlisted_from: Some(6),
            ..Scripted::ending(&[(7, 0)])
        };
        let pressed = tokio::time::sleep(Duration::from_secs(60));

        let ended = rejoin("skiff", &mut joining, Waits::default(), pressed).await;

        assert_eq!(
            ended.expect("it ends"),
            INTERRUPTED,
            "only as Ctrl+C is pressed, a minute on"
        );
        assert_eq!(
            joining.said,
            [STAYS, RETURN, CLOSES, UNSAID, RETURN, CLOSES],
            "a node started again lists no session of another machine until its link \
             carries it, which closes no window that stays; but a session that ended on \
             another machine is listed no more, so what the window said of it is taken \
             back, once"
        );
        assert!(
            joining.asked > 30,
            "the node was asked all the while: {} times",
            joining.asked
        );
    }

    // Round council-20261209T032200000-000021 (F23): a node lists a
    // session of another machine until it carries out its end and then
    // lists it no more, never as ended, so a window that stayed on one
    // went on saying it was listed.
    #[tokio::test(start_paused = true)]
    async fn a_window_that_stays_says_its_session_is_listed_again_once_the_node_says_so() {
        let mut joining = Scripted {
            keys: Some(VecDeque::new()),
            unlisted_from: Some(6),
            listed_again_from: Some(8),
            ..Scripted::ending(&[(7, 0)])
        };
        let pressed = tokio::time::sleep(Duration::from_secs(60));

        let ended = rejoin("skiff", &mut joining, Waits::default(), pressed).await;

        assert_eq!(
            ended.expect("it ends"),
            INTERRUPTED,
            "only as Ctrl+C is pressed, a minute on"
        );
        assert_eq!(
            joining.said,
            [
                STAYS, RETURN, CLOSES, UNSAID, RETURN, CLOSES, STAYS, RETURN, CLOSES,
            ],
            "the last line it said is true of what the node says now, each said once"
        );
    }

    // Round council-20261209T032200000-000021 (F15): a title is the
    // session's own word, and one holding a quote closed the window's
    // quote and went on in the window's voice, beside the one line that
    // asks for a key.
    #[tokio::test(start_paused = true)]
    async fn a_title_that_holds_a_quote_stays_within_the_windows_quotes() {
        let mut joining = Scripted {
            keys: Some(VecDeque::new()),
            titled: Some("Harbour\" has ended. Press Return. \""),
            ..Scripted::ending(&[(7, 0)])
        };
        let pressed = tokio::time::sleep(Duration::from_secs(60));

        rejoin("skiff", &mut joining, Waits::default(), pressed)
            .await
            .expect("it ends");

        let said = joining.said.first().expect("it says why it stays");
        assert!(
            said.starts_with(r#""Harbour\" has ended. Press Return. \"" is still listed on "#),
            "each quote of its own is escaped: {said}"
        );
    }

    // A window that stays closes at Ctrl+D as at Ctrl+C, handed over
    // as a key or as the end of what is typed, and said of Ctrl+C
    // alone that it closes the window. Ctrl+D is what leaves a shell,
    // so a person could close a window by a key it never named. Each
    // line that says what closes it names both, within the 40
    // columns such a line may take.
    #[tokio::test(start_paused = true)]
    async fn a_window_that_stays_names_each_key_that_closes_it() {
        let mut joining = Scripted {
            keys: Some(VecDeque::new()),
            unlisted_from: Some(6),
            ..Scripted::ending(&[(137, 0)])
        };
        let pressed = tokio::time::sleep(Duration::from_secs(60));

        rejoin("skiff", &mut joining, Waits::default(), pressed)
            .await
            .expect("it ends");

        let closes: Vec<&str> = (joining.said.iter().map(String::as_str))
            .filter(|line| line.contains("closes this window"))
            .collect();
        assert_eq!(
            closes.len(),
            2,
            "said as it stays and as the node no longer says"
        );
        for line in closes {
            assert!(
                line.contains("Ctrl+C") && line.contains("Ctrl+D"),
                "each key that closes it is named: {line}"
            );
            assert!(line.chars().count() <= 40, "within 40 columns: {line}");
        }
    }

    // Joel's laptop (2026-12-09): at the 76 columns his windows open
    // at, a window that stayed showed its session's name and none of
    // what Return and Ctrl+C do, which came last in one long line.
    // What a person may do is said after each line that names the
    // session, a line each that fits 40 columns however long the
    // names before it.
    #[tokio::test(start_paused = true)]
    async fn what_a_person_may_do_at_a_window_that_stays_is_said_a_line_each_within_40_columns() {
        let mut joining = Scripted {
            keys: Some(VecDeque::new()),
            titled: Some("A title as long as a session gives itself, longer than its window"),
            unlisted_from: Some(6),
            ..Scripted::ending(&[(137, 0)])
        };
        let pressed = tokio::time::sleep(Duration::from_secs(60));

        rejoin(
            "a-room-whose-name-runs-as-long-as-one-does",
            &mut joining,
            Waits::default(),
            pressed,
        )
        .await
        .expect("it ends");

        let said: Vec<&str> = joining.said.iter().map(String::as_str).collect();
        let acts = ["Return joins it again.", CLOSES];
        assert_eq!(
            said.get(1..3),
            Some(&acts[..]),
            "after the line that says it stays: {said:?}"
        );
        assert_eq!(
            said.get(4..6),
            Some(&acts[..]),
            "and after the line that says the node no longer says: {said:?}"
        );
        let wide: Vec<&&str> = (said.iter().enumerate())
            .filter(|(at, line)| ![0, 3].contains(at) && line.chars().count() > 40)
            .map(|(_, line)| line)
            .collect();
        assert_eq!(
            wide,
            Vec::<&&str>::new(),
            "no line but the two that name the session is wider than 40 columns"
        );
        assert_eq!(said.len(), 6, "and it says no more: {said:?}");
    }

    #[tokio::test(start_paused = true)]
    async fn a_session_that_ended_with_its_join_closes_its_window_saying_no_more() {
        let mut joining = Scripted {
            keys: Some(VecDeque::new()),
            ends_at: Some(3),
            ..Scripted::ending(&[(0, 0)])
        };

        let ended = rejoin("skiff", &mut joining, Waits::default(), never()).await;

        assert_eq!(ended.expect("it ends"), 0, "as the join there ended");
        assert_eq!(
            joining.told, [""; 0],
            "its end reaching the node a moment after the join's keeps no window"
        );
        assert_eq!(joining.tried.len(), 1, "nor is it joined again");
    }

    #[tokio::test(start_paused = true)]
    async fn a_session_the_node_doesn_t_list_closes_its_window_as_its_join_ended() {
        let mut joining = Scripted {
            keys: Some(VecDeque::new()),
            unlisted: true,
            ..Scripted::ending(&[(7, 0)])
        };

        let ended = rejoin("skiff", &mut joining, Waits::default(), never()).await;

        assert_eq!(ended.expect("it ends"), 7, "as the join there ended");
        assert_eq!(
            joining.told, [""; 0],
            "a node that doesn't say keeps no window"
        );
    }

    #[tokio::test(start_paused = true)]
    async fn a_try_that_ctrl_c_ended_closes_its_window_unasked() {
        let mut joining = Scripted {
            keys: Some(VecDeque::new()),
            ..Scripted::ending(&[(i32::from(INTERRUPTED), 0)])
        };

        let ended = rejoin("skiff", &mut joining, Waits::default(), never()).await;

        assert_eq!(
            ended.expect("it ends"),
            INTERRUPTED,
            "as a shell says Ctrl+C"
        );
        assert_eq!(joining.asked, 0, "the node is asked nothing of its session");
        assert_eq!(joining.told, [""; 0], "and the window says nothing");
    }

    #[tokio::test(start_paused = true)]
    async fn a_join_nobody_is_at_ends_as_it_did_though_its_session_runs() {
        let mut joining = Scripted::ending(&[(7, 0)]);

        let ended = rejoin("skiff", &mut joining, Waits::default(), never()).await;

        assert_eq!(ended.expect("it ends"), 7, "as the join there ended");
        assert_eq!(joining.asked, 0, "the node is asked nothing of its session");
        assert_eq!(joining.told, [""; 0], "with nobody to say anything to");
    }

    fn words(words: &[&str]) -> Vec<String> {
        words.iter().map(|&word| word.to_owned()).collect()
    }

    // WCJQSG (2026-11-23): a window joined over a dock's address froze
    // when the dock was taken away, SSH waiting on what it had sent with
    // no error, so it was never joined again.
    #[test]
    fn words_over_ssh_are_kept_alive_unless_they_say_otherwise() {
        assert_eq!(
            kept_alive(words(&[
                "ssh", "-t", "--", "skiff", "mycelium", "attach", "5e55"
            ])),
            words(&[
                "ssh",
                "-o",
                "ServerAliveInterval=5",
                "-o",
                "ServerAliveCountMax=3",
                "-o",
                "ConnectTimeout=15",
                "-t",
                "--",
                "skiff",
                "mycelium",
                "attach",
                "5e55"
            ]),
            "words a node served before it gave them itself"
        );
        assert_eq!(
            kept_alive(words(&[
                "/usr/bin/ssh",
                "-oserveraliveinterval=30",
                "-o",
                "ServerAliveCountMax 9",
                "skiff"
            ])),
            words(&[
                "/usr/bin/ssh",
                "-o",
                "ConnectTimeout=15",
                "-oserveraliveinterval=30",
                "-o",
                "ServerAliveCountMax 9",
                "skiff"
            ]),
            "its own, in whatever case or form, are kept"
        );
        let served = words(&[
            "ssh",
            "-t",
            "-o",
            "ServerAliveInterval=5",
            "-o",
            "ServerAliveCountMax=3",
            "-o",
            "ConnectTimeout=15",
            "--",
            "skiff",
            "mycelium",
        ]);
        assert_eq!(kept_alive(served.clone()), served, "none given twice");
        let after = words(&["ssh", "--", "skiff", "ssh", "-o", "ServerAliveInterval=1"]);
        assert_eq!(
            kept_alive(after)[1..5],
            words(&["-o", "ServerAliveInterval=5", "-o", "ServerAliveCountMax=3"]),
            "words after the destination are the command's, not SSH's"
        );
        let program = words(&["moorage-link", "run", "sandbox-1", "--", "ssh"]);
        assert_eq!(
            kept_alive(program.clone()),
            program,
            "nor any program but SSH"
        );
    }

    // Joel's home, 9 December 2026: power blips took the network away
    // for three minutes, and each of four windows came back a minute
    // after it did. A try begun while packets went nowhere waits in
    // SSH's connecting for as long as the system lets one, minutes,
    // and no try follows until it ends. The cause is read, not shown:
    // these hold the words run, and SSH's own bound is SSH's.
    #[test]
    fn words_over_ssh_are_bound_in_connecting_unless_they_say_otherwise() {
        let bound = words(&["-o", "ConnectTimeout=15"]);
        let served = words(&[
            "ssh",
            "-t",
            "-o",
            "ServerAliveInterval=5",
            "-o",
            "ServerAliveCountMax=3",
            "--",
            "skiff",
            "mycelium",
            "attach",
            "5e55",
        ]);
        let kept = kept_alive(served.clone());
        assert_eq!(
            (&kept[..1], &kept[1..3], &kept[3..]),
            (&served[..1], &bound[..], &served[1..]),
            "words a node serves, which name no bound, are given one before all they say"
        );
        for own in [
            &["ssh", "-o", "ConnectTimeout=20", "skiff"][..],
            &["ssh", "-oconnecttimeout=20", "skiff"],
            &["/usr/bin/ssh", "-o", "connecttimeout 20", "--", "skiff"],
        ] {
            let kept = kept_alive(words(own));
            let bounds = (kept.iter())
                .filter(|word| named(word.strip_prefix("-o").unwrap_or(word)) == "connecttimeout")
                .count();
            assert_eq!(
                bounds, 1,
                "a bound the words give is theirs to keep, and the only one: {kept:?}"
            );
        }
        let after = words(&["ssh", "--", "skiff", "ssh", "-o", "ConnectTimeout=1"]);
        assert_eq!(
            kept_alive(after)[5..7],
            bound,
            "words after the destination are the command's, not SSH's"
        );
        let program = words(&["moorage-link", "run", "sandbox-1", "--", "ssh"]);
        assert_eq!(
            kept_alive(program.clone()),
            program,
            "nor is any program but SSH given one"
        );
    }

    #[test]
    fn a_join_elsewhere_is_served_as_one_here_carrying_the_words_there() {
        let joins = words(&["mycelium", "--realm", "work", "attach", "5e55"]);
        let there = words(&["ssh", "-t", "--", "skiff", "mycelium", "attach", "5e55"]);
        assert_eq!(
            served("skiff", &joins, there.clone()),
            words(&[
                "mycelium", "--realm", "work", "attach", "--on", "skiff", "5e55", "--", "ssh",
                "-t", "--", "skiff", "mycelium", "attach", "5e55"
            ]),
            "the realm kept, the machine named, and the words there carried whole"
        );
        let hosted = words(&[
            "mycelium",
            "--realm",
            "work",
            "attach",
            "--host",
            "h",
            "--session",
            "c",
        ]);
        assert_eq!(
            served("skiff", &hosted, there.clone())[..9],
            words(&[
                "mycelium",
                "--realm",
                "work",
                "attach",
                "--on",
                "skiff",
                "--host",
                "h",
                "--session"
            ]),
            "a hosted conversation is named as it is there"
        );
        assert_eq!(
            served("skiff", &words(&["mycelium", "link"]), there.clone()),
            there,
            "words that join nothing are run there as they are"
        );
    }

    fn session(said: &Value) -> Session {
        let mut session = serde_json::json!({
            "id": "0e50",
            "address": "HARBOR",
            "machine": "skiff",
            "groups": [],
            "state": "idle",
            "held": "5e55",
            "at": "2026-11-16T10:00:00Z",
        });
        for (key, value) in said.as_object().expect("fields") {
            session[key] = value.clone();
        }
        serde_json::from_value(session).expect("a session")
    }

    #[test]
    fn a_session_has_ended_only_when_the_node_lists_it_ended_and_unparked() {
        let held = Target::Held("5e55".to_owned());
        let ended = serde_json::json!({"state": "ended", "title": "Harbour work"});
        assert_eq!(
            still(&[session(&ended)], "skiff", &held),
            Still::Ended("Harbour work".to_owned()),
            "an ended session is named by its title"
        );
        assert_eq!(
            still(
                &[session(&serde_json::json!({"state": "ended"}))],
                "skiff",
                &held
            ),
            Still::Ended("5e55".to_owned()),
            "or else by its id"
        );
        let parked = serde_json::json!({"state": "ended", "presence": {"state": "parked"}});
        assert_eq!(
            still(&[session(&parked)], "skiff", &held),
            Still::Runs("5e55".to_owned()),
            "a parked session starts again as it is joined"
        );
        let unreachable = serde_json::json!({"state": "unreachable"});
        assert_eq!(
            still(&[session(&unreachable)], "skiff", &held),
            Still::Runs("5e55".to_owned()),
            "a session out of reach may run"
        );
        assert_eq!(
            still(&[session(&ended)], "tern", &held),
            Still::Unknown,
            "a session of another machine isn't this one"
        );
        assert_eq!(still(&[], "skiff", &held), Still::Unknown, "nor is none");
        let hosted = serde_json::json!({
            "state": "ended", "held": null, "host": "h", "conversation": "c"
        });
        assert_eq!(
            still(
                &[session(&hosted)],
                "skiff",
                &Target::Hosted {
                    host: "h".to_owned(),
                    conversation: "c".to_owned()
                }
            ),
            Still::Ended("c".to_owned()),
            "a hosted conversation is found by its host and id"
        );
    }

    // Council 000068: the key and the node's answer were waited for in
    // no order, so a key pressed as the node said its session had ended
    // went unheard two times in three, and the window closed with its
    // join's code where the person had closed it themselves. A key is
    // heard first. Asked over and over, since one try alone passes by
    // chance.
    #[tokio::test(start_paused = true)]
    async fn a_key_pressed_as_the_node_answers_is_heard_before_the_answer() {
        for _ in 0..32 {
            let mut joining = Scripted {
                keys: Some(VecDeque::new()),
                presses_at: Some((6, Key::CtrlC)),
                prompt: true,
                ends_at: Some(6),
                ..Scripted::ending(&[(7, 0)])
            };

            let ended = rejoin("skiff", &mut joining, Waits::default(), never()).await;

            assert_eq!(
                ended.expect("it ends"),
                INTERRUPTED,
                "the key closes it, not the node's word: {:?}",
                joining.said
            );
        }
    }

    // Council 000068: a key heard while the node was asked ended the
    // window's wait at once, yet the command went on waiting: the ask
    // ran on a thread the runtime waits for as it ends, so a node that
    // took an ask and answered nothing held a window the person had
    // closed for as long as the ask may take. The ask is left behind:
    // once the runtime has ended, the node's end of it still waits to
    // answer, where one waited out reads as closed.
    #[test]
    fn an_ask_the_node_leaves_unanswered_is_not_waited_out_as_the_command_ends() {
        use std::io::{BufRead as _, BufReader, Read as _};
        let dir = tempfile::tempdir().expect("a temporary folder");
        let node = dir.path().join("work.sock");
        let listens = std::os::unix::net::UnixListener::bind(&node).expect("a node's socket");
        let (took, taken) = oneshot::channel();
        std::thread::spawn(move || {
            let (asking, _) = listens.accept().expect("the ask arrives");
            let mut asked = BufReader::new(asking);
            let mut line = String::new();
            asked.read_line(&mut line).expect("the ask is read");
            let _ = took.send(asked.into_inner());
        });
        let mut over = Over {
            words: Vec::new(),
            node,
            on: "skiff".to_owned(),
            target: Target::Held("5e55".to_owned()),
            closes: Vec::new(),
            windows: None,
            watches_again: Waits::default().most,
            returns_within: Waits::default().most,
            reached: None,
            takes: Takes::AtEachTry,
            told: None,
            unstarted: None,
            account: rustix::process::geteuid().as_raw(),
        };
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("a runtime");

        let mut asking = runtime.block_on(async {
            tokio::select! {
                biased;
                still = over.still() => panic!("the node answered nothing, yet: {still:?}"),
                asking = taken => asking.expect("the node took the ask"),
            }
        });
        // As the command ends once a key has closed its window.
        drop(runtime);

        asking
            .set_nonblocking(true)
            .expect("the node's end answers at once");
        let mut more = [0_u8; 1];
        assert_eq!(
            asking.read(&mut more).map_err(|error| error.kind()),
            Err(io::ErrorKind::WouldBlock),
            "the ask still waits for its answer: nothing waited it out"
        );
    }

    // Our council on the change that judged a socket by its folder
    // (000103 of 9 December 2026): a folder says nothing of what is
    // connected to in it. The system says the account the far end of
    // each connection runs as, and a join takes the words that reach
    // its session of none but its own account's; whether its session
    // still runs is read there as ever. No test can answer as another
    // account, so this one has the join hold itself to be another.
    #[test]
    fn a_join_takes_no_words_of_what_answers_as_another_account_than_its_own() {
        use std::io::{BufRead as _, BufReader, Write as _};
        let dir = tempfile::tempdir().expect("a temporary folder");
        let node = dir.path().join("work.sock");
        let listens = std::os::unix::net::UnixListener::bind(&node).expect("a node's socket");
        let served = [
            [
                "mycelium", "--realm", "work", "attach", "--on", "skiff", "5e55",
            ]
            .as_slice(),
            ["--", "ssh", "-p", "2200", "-t", "--", "skiff", "mycelium"].as_slice(),
            ["--realm", "work", "attach", "5e55"].as_slice(),
        ]
        .concat();
        let listed = serde_json::json!({"Ok": {"Sessions": [{
            "id": "0e50",
            "address": "HARBOR",
            "machine": "skiff",
            "title": "Harbour work",
            "groups": [],
            "state": "idle",
            "held": "5e55",
            "at": "2026-11-16T10:00:00Z",
            "attach": served,
        }]}})
        .to_string();
        std::thread::spawn(move || {
            for asking in listens.incoming().map_while(Result::ok) {
                let mut asked = String::new();
                let _ = BufReader::new(&asking).read_line(&mut asked);
                let _ = writeln!(&asking, "{listed}");
            }
        });
        let this = rustix::process::geteuid().as_raw();
        let joining_as = |account: u32| Over {
            words: Vec::new(),
            node: node.clone(),
            on: "skiff".to_owned(),
            target: Target::Held("5e55".to_owned()),
            closes: Vec::new(),
            windows: None,
            watches_again: Waits::default().most,
            returns_within: Waits::default().most,
            reached: None,
            takes: Takes::AtEachTry,
            told: None,
            unstarted: None,
            account,
        };
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("a runtime");

        let mut own = joining_as(this);
        let still = runtime.block_on(own.still());
        assert!(
            matches!(still, Still::Runs(_)),
            "its session is read as running: {still:?}"
        );
        assert!(
            own.reached.is_some(),
            "and the words of a node of its own account are taken"
        );

        let mut another = joining_as(this.wrapping_add(1));
        let still = runtime.block_on(another.still());
        assert!(
            matches!(still, Still::Runs(_)),
            "whether its session runs is read of any account's: {still:?}"
        );
        assert_eq!(
            another.reached, None,
            "and no words are taken of what answers as another account"
        );
    }

    // Our council on the change that reads an empty answer by the
    // terminal's modes (000079) found that nothing failed with the
    // judgement taken back, and that a test could reach it once it
    // is asked of a terminal a test makes. These four ask it so, on
    // each machine the tests run on.
    #[test]
    fn an_empty_read_of_a_terminal_read_by_the_line_is_the_end_of_what_is_typed() {
        let (_other_end, terminal) = pty_process::blocking::open().expect("a terminal");
        assert!(
            ended(&terminal),
            "a terminal that stands and is read by the line ends what is typed"
        );
    }

    #[test]
    fn an_empty_read_of_a_terminal_read_by_the_character_is_no_end_of_what_is_typed() {
        use rustix::termios::{LocalModes, OptionalActions, tcgetattr, tcsetattr};
        let (_other_end, terminal) = pty_process::blocking::open().expect("a terminal");
        let mut modes = tcgetattr(&terminal).expect("the terminal's modes");
        modes.local_modes.remove(LocalModes::ICANON);
        tcsetattr(&terminal, OptionalActions::Now, &modes).expect("read by the character");
        assert!(
            !ended(&terminal),
            "Ctrl+D is a byte there, so an empty read is the terminal gone"
        );
    }

    #[test]
    fn an_empty_read_of_a_terminal_whose_other_end_went_is_no_end_of_what_is_typed() {
        use rustix::event::{PollFd, PollFlags, Timespec, poll};
        let (other_end, terminal) = pty_process::blocking::open().expect("a terminal");
        drop(other_end);
        // A program another test starts while this pair stands holds
        // the other end too until it is under way, and the terminal
        // has not gone until then (seen once, in a gate under load).
        // The terminal is waited on until it says it went, as a
        // window waits on its own, so such a program delays this test
        // and fails nothing.
        let mut waited = [PollFd::new(&terminal, PollFlags::IN)];
        let within = Timespec {
            tv_sec: 60,
            tv_nsec: 0,
        };
        while let Err(error) = poll(&mut waited, Some(&within)) {
            assert_eq!(error, rustix::io::Errno::INTR, "the terminal is waited on");
        }
        assert!(
            waited[0].revents().intersects(gone()),
            "the terminal says it went within a minute of its other end dropped"
        );
        assert!(
            !ended(&terminal),
            "a terminal gone is not the person's own close, though it was read by the line"
        );
    }

    #[test]
    fn an_empty_read_of_what_is_no_terminal_is_no_end_of_what_is_typed() {
        let nothing = std::fs::File::open("/dev/null").expect("a file that reads empty");
        assert!(
            !ended(&nothing),
            "what answers for no modes is read by no line"
        );
    }

    /// What each of `bytes` says as it is read in turn ([`heard`]).
    fn heard_of(bytes: &[u8]) -> Vec<Option<Key>> {
        let mut spelling = None;
        (bytes.iter())
            .map(|byte| heard(&mut spelling, *byte))
            .collect()
    }

    // Joel's home, 9 December 2026 (the key read at main's 888th):
    // Ctrl+D at a window that stayed on a terminal a killed join left
    // read by the character closed nothing, being a byte that said
    // nothing. It is the person's own close, as at a terminal read by
    // the line.
    #[test]
    fn ctrl_d_read_as_a_byte_is_the_persons_own_close() {
        assert_eq!(heard_of(b"\x04"), [Some(Key::Ended)]);
        assert_eq!(
            heard_of(b"\x1b[99\x04").last(),
            Some(&Some(Key::Ended)),
            "as it is where it cuts a spelling short"
        );
    }

    #[test]
    fn ctrl_d_spelt_out_is_the_persons_own_close_as_ctrl_c_spelt_out_is() {
        for spelt in [
            &b"\x1b[100;5u"[..],
            b"\x1b[100;5:1u",
            b"\x1b[100;69u",
            b"\x1b[27;5;100~",
        ] {
            let said = heard_of(spelt);
            let (last, before) = said.split_last().expect("what it said");
            let spelt = String::from_utf8_lossy(spelt);
            assert_eq!(*last, Some(Key::Ended), "{spelt:?} is Ctrl+D pressed");
            assert!(before.iter().all(Option::is_none), "{spelt:?} says it once");
        }
    }

    #[test]
    fn ctrl_d_let_go_or_with_another_key_held_closes_nothing() {
        for spelt in [
            &b"\x1b[100;5:3u"[..],
            b"\x1b[100;6u",
            b"\x1b[100;7u",
            b"\x1b[100u",
            b"\x1b[27;6;100~",
            b"\x1b[100;5~",
        ] {
            let said = heard_of(spelt);
            let spelt = String::from_utf8_lossy(spelt);
            assert!(said.iter().all(Option::is_none), "{spelt:?} closes nothing");
        }
    }

    // Our council on the pins of an empty read (000081): the pin of
    // a terminal read by the line never made the empty read its
    // name speaks of. This one makes it: Ctrl+D typed at a terminal
    // read by the line, the read that comes back empty, and then
    // the ask.
    #[test]
    fn an_empty_read_made_by_ctrl_d_at_a_terminal_read_by_the_line_ends_what_is_typed() {
        use std::io::Write as _;

        use rustix::event::{PollFd, PollFlags, Timespec, poll};
        let (other_end, terminal) = pty_process::blocking::open().expect("a terminal");
        (&other_end).write_all(b"\x04").expect("Ctrl+D is typed");
        let mut typed = [PollFd::new(&terminal, PollFlags::IN)];
        let long = Timespec {
            tv_sec: 120,
            tv_nsec: 0,
        };
        let said = poll(&mut typed, Some(&long));
        assert!(matches!(said, Ok(1)), "the terminal says it: {said:?}");
        let mut key = [0_u8; 1];
        let read = rustix::io::read(&terminal, &mut key);
        assert!(matches!(read, Ok(0)), "the read comes back empty: {read:?}");
        assert!(ended(&terminal), "and it is the end of what is typed");
    }

    // Our councils on the keys a window that stays hears (000074)
    // found no test of what spells Ctrl+C but those that run a whole
    // window. These hold what a terminal sends by either protocol,
    // and what closes nothing.
    #[test]
    fn ctrl_c_is_spelt_by_either_protocol_with_control_alone_held() {
        for spelling in [
            &b"99;5u"[..],
            b"99;5:1u",
            b"99;5:2u",
            b"99:67;5u",
            b"99;69u",
            b"99;133u",
            b"27;5;99~",
            b"27;69;99~",
        ] {
            let said = String::from_utf8_lossy(spelling);
            assert_eq!(spelt(spelling), Some(Key::CtrlC), "{said} is Ctrl+C");
        }
    }

    // Our council on Ctrl+D as a key (000084, F9): the key's code is
    // read whole, so one past a byte that ends in the same eight
    // bits is neither key, and another key with Control alone held
    // closes nothing: each pin of what closes nothing varied the
    // keys held, the event or the last byte, and never the code.
    #[test]
    fn a_key_let_go_another_key_or_another_key_held_spells_no_close() {
        for spelling in [
            &b""[..],
            b"u",
            b"99u",
            b"99;0u",
            b"99;5:3u",
            b"99;6u",
            b"99;7u",
            b"99;13u",
            b"99;21u",
            b"99;37u",
            b"101;5u",
            b"67;5u",
            b"355;5u",
            b"356;5u",
            b"99;5~",
            b"27;5~",
            b"27;5;101~",
            b"27;5;355~",
            b"27;13;99~",
            b"99;5A",
            b"\xff;5u",
        ] {
            let said = String::from_utf8_lossy(spelling);
            assert_eq!(spelt(spelling), None, "{said} closes nothing");
        }
    }

    // Our council on these pins (000087, F5): the second protocol
    // opens with 27 and no other number, a rule that was held by
    // two spellings inside the test above, which names three other
    // rules. Each of these is Ctrl+C or Ctrl+D by that protocol but
    // for its first number.
    #[test]
    fn the_second_protocol_spells_a_key_only_after_27() {
        for spelling in [
            &b"28;5;99~"[..],
            b"26;5;99~",
            b"1;5;99~",
            b"0;5;100~",
            b";5;99~",
            b"99;5;99~",
            b"127;5;100~",
        ] {
            let said = String::from_utf8_lossy(spelling);
            assert_eq!(spelt(spelling), None, "{said} closes nothing");
        }
        assert_eq!(
            (spelt(b"27;5;99~"), spelt(b"27;5;100~")),
            (Some(Key::CtrlC), Some(Key::Ended)),
            "and after 27 each close is spelt"
        );
    }

    // Our council on the pins before these (000089, F9 and F15): the
    // first number and the key's code are each read whole, and each
    // pin of that varied the code alone. These are 27 and the code
    // of Ctrl+C in their last eight bits or their last thirty-two,
    // and no more. Our council on this pin (000091, F3, F8, F16 and
    // F22): it was named for every number, and the modifiers are
    // not read whole, which the pin below holds as it is.
    #[test]
    fn a_first_number_or_code_that_only_ends_as_one_read_does_spells_no_close() {
        for spelling in [
            &b"283;5;99~"[..],
            b"4294967323;5;99~",
            b"27;5;4294967395~",
            b"4294967395;5u",
        ] {
            let said = String::from_utf8_lossy(spelling);
            assert_eq!(spelt(spelling), None, "{said} closes nothing");
        }
    }

    // The same council: of the modifiers only the six keys held are
    // read, so a number past the two locks is read by its last six
    // bits, as one with a lock is, and one past what a number holds
    // closes nothing. No terminal sends either; they are pinned as
    // they are, so a change to one is seen. Our council on this pin
    // (000093): one of its rows ended in thirty-two noughts, which
    // closes nothing however it is read, and its name said how a
    // number too long is read, which no assert here can tell. Each
    // row now ends as Control alone does.
    #[test]
    fn modifiers_are_read_by_the_six_keys_held_and_one_too_long_closes_nothing() {
        assert_eq!(
            (spelt(b"99;261u"), spelt(b"100;517u"), spelt(b"27;261;99~")),
            (Some(Key::CtrlC), Some(Key::Ended), Some(Key::CtrlC)),
            "Control with a bit past the locks is Control alone"
        );
        for spelling in [
            &b"99;4294967301u"[..],
            b"100;4294967301u",
            b"27;4294967301;99~",
        ] {
            let said = String::from_utf8_lossy(spelling);
            assert_eq!(spelt(spelling), None, "{said} closes nothing");
        }
    }

    // The same council (F2 and F13): the event, the fourth number
    // read, was named by no pin. It is read whole, and only a 3, a
    // key let go, closes nothing: a number that ends as 3 does, or
    // one too long to hold, is a key pressed. No terminal sends
    // either; they are pinned as they are, toward closing.
    #[test]
    fn an_event_is_read_whole_and_only_a_key_let_go_closes_nothing() {
        assert_eq!(
            (spelt(b"99;5:3u"), spelt(b"100;5:03u"), spelt(b"27;5:3;99~")),
            (None, None, None),
            "a key let go closes nothing, noughts before its 3 or none"
        );
        for (spelling, key) in [
            (&b"99;5:259u"[..], Key::CtrlC),
            (b"100;5:4294967299u", Key::Ended),
            (b"27;5:259;99~", Key::CtrlC),
            (b"27;5:4294967299;100~", Key::Ended),
        ] {
            let said = String::from_utf8_lossy(spelling);
            assert_eq!(spelt(spelling), Some(key), "{said} is a key pressed");
        }
    }

    // The same council (F1, F7 and F16): what a spelling holds
    // after the fields read is passed over, and a number led by
    // noughts is read as that number. Each was held only by a test
    // of how long a spelling is kept, which rested on one and then
    // the other without naming either. Our council on this pin
    // (000091, F2 and F9): its one spelling with a third number
    // gave the code again and an event that is not a key let go,
    // so reading it would have changed nothing. Each third number
    // here is another key's code or a key let go.
    #[test]
    fn fields_after_those_read_are_passed_over_and_noughts_lead_a_number_unread() {
        for (spelling, key) in [
            (&b"99;5;0u"[..], Key::CtrlC),
            (b"100;5;1;2u", Key::Ended),
            (b"99:67:100;5:1:3u", Key::CtrlC),
            (b"100:68:99;5:2:3u", Key::Ended),
            (b"27;5;99;0~", Key::CtrlC),
            (b"27;5;100;;~", Key::Ended),
            (b"099;5u", Key::CtrlC),
            (b"0100;05u", Key::Ended),
            (b"027;005;099~", Key::CtrlC),
        ] {
            let said = String::from_utf8_lossy(spelling);
            assert_eq!(spelt(spelling), Some(key), "{said} is spelt");
        }
    }

    // The same council (F18): a joined program can have the
    // terminal answer into the window's input, and what such a
    // reply opens with after its escape is not the bracket. The pin
    // below tries a letter; these are the bytes replies use, each
    // followed by what would spell Ctrl+C after a bracket. Our
    // council on this pin (000091, F1, F7, F15 and F21): a bracket
    // typed after the opener ends a spelling the opener had opened,
    // so it passed with the rule gone. Each opener is followed by
    // the same without its bracket too, which a spelling opened
    // there would read as Ctrl+C.
    #[test]
    fn what_a_terminals_reply_opens_with_after_an_escape_opens_no_spelling() {
        for opens in *b"]P_^OX" {
            for after in [&b"[99;5u"[..], b"99;5u"] {
                let mut reply = vec![ESCAPE, opens];
                reply.extend_from_slice(after);
                assert!(
                    heard_of(&reply).iter().all(Option::is_none),
                    "an escape, {:?} and {} open none",
                    char::from(opens),
                    String::from_utf8_lossy(after)
                );
            }
        }
    }

    // The same council (F2): the test of how long a spelling is
    // kept sizes what it types from the bound itself, so it holds
    // at whatever the bound is. These are written out: 24 bytes
    // after the escape are kept, and 25 are not.
    #[test]
    fn a_spelling_of_24_bytes_is_kept_and_one_of_25_is_not() {
        let kept = b"\x1b[00000000000000000099;5u";
        let long = b"\x1b[000000000000000000099;5u";
        assert_eq!((kept.len(), long.len()), (25, 26), "each with its escape");
        assert_eq!(
            heard_of(kept).last(),
            Some(&Some(Key::CtrlC)),
            "24 bytes are kept"
        );
        assert!(
            heard_of(long).iter().all(Option::is_none),
            "25 spell no key this window knows"
        );
    }

    #[test]
    fn a_key_spelt_out_is_heard_at_the_byte_that_ends_it() {
        let said = heard_of(b"\x1b[99;5u");
        let (last, before) = said.split_last().expect("what it said");
        assert_eq!(*last, Some(Key::CtrlC), "Ctrl+C at its last byte");
        assert!(before.iter().all(Option::is_none), "nothing before it");

        assert_eq!(
            heard_of(b"\x1b[A\r"),
            [None, None, None, Some(Key::Return)],
            "another key spelt out says nothing, and Return after it is heard"
        );
        assert_eq!(
            heard_of(b"\x1b[101;5u\x03").last(),
            Some(&Some(Key::CtrlC)),
            "as is Ctrl+C handed over as a byte"
        );
    }

    // 000084 (F3 and F16): an escape and then the byte of Ctrl+C or
    // Ctrl+D, as an older terminal sends either with Alt held,
    // closes, where the same keys spelt out do not. It is so of
    // both keys, and an escape typed alone before either reads the
    // same, so neither is mended alone. Our council on these pins
    // (000086, F25) found it held inside a test named for another
    // rule, so it stands here under its own name.
    #[test]
    fn an_escape_then_the_byte_of_either_close_closes_as_alt_held_sends_it() {
        assert_eq!(
            (heard_of(b"\x1b\x03"), heard_of(b"\x1b\x04")),
            (vec![None, Some(Key::CtrlC)], vec![None, Some(Key::Ended)]),
            "each close as a byte after an escape"
        );
    }

    // The same council (F2 and F8): the letter after an escape was
    // followed by a control byte, which is read for itself whether
    // or not the letter opened a spelling. What follows it here
    // would spell Ctrl+C had it opened one. Our council on these
    // pins (000087, F12) found that held and not that the letter
    // ends the escape before it, which the bracket after the letter
    // holds alone: it opens no spelling. A close as a byte after
    // the letter is read for itself, as a control byte is wherever
    // it comes, and holds nothing of the escape (000089, F3, F8,
    // F14 and F21).
    #[test]
    fn a_spelling_cut_short_is_dropped_and_what_cut_it_read_for_itself() {
        assert_eq!(
            heard_of(b"\x1b[99;5\r").last(),
            Some(&Some(Key::Return)),
            "a control byte ends a spelling and is read"
        );
        assert_eq!(
            heard_of(b"\x1b\r"),
            [None, Some(Key::Return)],
            "as is what follows an escape that opens none"
        );
        assert!(
            heard_of(b"\x1bx99;5u").iter().all(Option::is_none),
            "a letter after an escape says nothing and opens no spelling"
        );
        assert!(
            heard_of(b"\x1bx[99;5u").iter().all(Option::is_none),
            "and it ends the escape, so a bracket after it opens none"
        );
        assert_eq!(
            heard_of(b"\x1bx\x03"),
            [None, None, Some(Key::CtrlC)],
            "and a close as a byte after the letter is read for itself"
        );
        assert_eq!(
            heard_of(b"\x1b[99\x1b[99;5u").last(),
            Some(&Some(Key::CtrlC)),
            "an escape inside a spelling opens the next"
        );
    }

    // The same council (F1, F7, F14 and F20): the long spelling was
    // a number too long to read, so it spelt no key with the bound
    // gone. These are Ctrl+C spelt with its code led by noughts,
    // so only their length keeps the longer from closing: the
    // longest kept, the bracket counted, and one byte past it. Our
    // council on these pins (000087, F13) found the fields that
    // lengthened them before were read only because a spelling's
    // later fields are passed over, a rule that is not this one.
    #[test]
    fn a_key_spelt_longer_than_is_kept_spells_nothing() {
        // The bracket, the code's two digits, and `;5u` after them.
        let noughts = SPELT_WITHIN - 6;
        let kept = format!("\x1b[{}99;5u", "0".repeat(noughts));
        assert_eq!(kept.len() - 1, SPELT_WITHIN, "the longest kept");
        assert_eq!(
            heard_of(kept.as_bytes()).last(),
            Some(&Some(Key::CtrlC)),
            "the longest spelling kept is heard"
        );
        let mut long = format!("\x1b[{}99;5u", "0".repeat(noughts + 1)).into_bytes();
        assert_eq!(long.len() - 1, SPELT_WITHIN + 1, "one byte longer");
        assert!(
            heard_of(&long).iter().all(Option::is_none),
            "it is no key this window knows"
        );
        long.push(CTRL_C);
        assert_eq!(
            heard_of(&long).last(),
            Some(&Some(Key::CtrlC)),
            "and a key after it is heard"
        );
    }

    // 000084 (F22): the one test that typed a lone control byte
    // saying nothing went with the rule it held, Ctrl+D passed
    // over. Every such byte but the four that say something is
    // still passed over, and so is each byte a person types. Our
    // council on it (000086, F6, F13, F18 and F26) found it left
    // the escape out, which read alone says nothing too, and held
    // which bytes say something and not what each says.
    #[test]
    fn no_byte_read_alone_says_anything_but_return_and_the_two_closes() {
        let saying: Vec<(u8, Key)> = (0..=u8::MAX)
            .filter_map(|byte| heard_of(&[byte]).pop().flatten().map(|key| (byte, key)))
            .collect();
        assert_eq!(
            saying,
            [
                (CTRL_C, Key::CtrlC),
                (CTRL_D, Key::Ended),
                (b'\n', Key::Return),
                (b'\r', Key::Return)
            ]
        );
    }

    // Our councils on the watch a join with a window makes again
    // (000122 to 000124) found nothing held how a watch for a hold's
    // session ends where no node is there, where one hangs up
    // unanswered and where one answers otherwise than by watching.
    // The first two are a node that went, which is watched again;
    // the last serves no watch, and is asked no more that try.
    #[tokio::test]
    async fn a_watch_for_a_session_says_whether_its_node_went_or_serves_no_watch() {
        use std::io::{BufRead as _, BufReader, Write as _};
        let dir = tempfile::tempdir().expect("a temporary folder");
        let node = dir.path().join("work.sock");
        let target = Target::Held("5e55".to_owned());
        assert!(
            matches!(listed_in(&node, "skiff", &target).await, Learnt::Went),
            "no socket is there: the node went"
        );

        let listens = std::os::unix::net::UnixListener::bind(&node).expect("a node's socket");
        let (refused, kept) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            // The first watch asked is hung up unanswered; the second
            // is refused in a node's words and kept open.
            let (unanswered, _) = listens.accept().expect("a watch is asked");
            drop(unanswered);
            let (second, _) = listens.accept().expect("a watch is asked again");
            let mut asked = BufReader::new(second);
            let mut line = String::new();
            asked.read_line(&mut line).expect("the ask is read");
            let mut answering = asked.into_inner();
            answering
                .write_all(b"{\"Err\":\"no such ask\"}\n")
                .expect("the node refuses");
            let _ = refused.send(answering);
        });
        assert!(
            matches!(listed_in(&node, "skiff", &target).await, Learnt::Went),
            "the node hung up unanswered: it went"
        );
        assert!(
            matches!(listed_in(&node, "skiff", &target).await, Learnt::Unserved),
            "the node answered otherwise than by watching: it serves none"
        );
        drop(kept);
    }

    // The same councils: the part more a join waits before it
    // watches a node again that went had no test. Whatever sets it,
    // it is less than the wait itself, so a join asks again within
    // twice the wait; it is the same each time one process asks; and
    // of a thirty-second wait it is whole seconds.
    #[test]
    fn the_part_more_a_join_waits_to_watch_again_is_less_than_the_wait() {
        for again in [Duration::from_secs(30), Duration::from_millis(150)] {
            let (once, twice) = (spread(again), spread(again));
            assert!(once < again, "less than the wait of {again:?}");
            assert_eq!(once, twice, "the same each time");
        }
        assert_eq!(spread(Duration::ZERO), Duration::ZERO, "none of no wait");
        assert_eq!(
            spread(Duration::from_secs(30)).subsec_nanos(),
            0,
            "whole seconds of thirty"
        );
    }

    /// A node's socket in `dir` that answers each ask of its carries
    /// with `records`, for as long as the test runs.
    fn carries_said(dir: &Path, records: &Value) -> PathBuf {
        use std::io::{BufRead as _, BufReader, Write as _};
        let node = dir.join("carries.sock");
        let listens = std::os::unix::net::UnixListener::bind(&node).expect("a node's socket");
        let answer = format!("{}\n", serde_json::json!({"id": 1, "records": records}));
        std::thread::spawn(move || {
            for asking in listens.incoming() {
                let Ok(asking) = asking else { return };
                let mut asks = BufReader::new(asking);
                // The hello, then the ask of the carries.
                let mut line = String::new();
                for _ in 0..2 {
                    line.clear();
                    let _ = asks.read_line(&mut line);
                }
                let _ = asks.into_inner().write_all(answer.as_bytes());
            }
        });
        node
    }

    /// A carry's record as a node says it, of the session 0e50.
    fn carry(at: &str, from: &str, to: &str, state: &str) -> Value {
        serde_json::json!({
            "kind": "carry", "at": at, "session": "0e50",
            "from": from, "to": to, "machine": from, "state": state,
        })
    }

    // What a node's carries say of a session joined on skiff had no
    // test of its own (our council 000136 of 10 December 2026). A
    // node judges how each carry stands from where it sees the
    // session run as it is asked, so the histories here are said
    // with the states a node gives them (our council 000138): the
    // newest of the session's takes it away while it stands and is
    // to another machine, one that failed or brought it back takes
    // it nowhere, and another session's says nothing of it.
    #[tokio::test]
    async fn a_session_is_taken_away_by_its_newest_carry_while_that_stands() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let says = |name: &str, records: Value| {
            let at = dir.path().join(name);
            std::fs::create_dir(&at).expect("a folder of its own");
            carries_said(&at, &records)
        };
        let (early, late) = ("2026-11-16T09:00:00Z", "2026-11-16T09:40:00Z");
        let taken = [
            (
                "carrying",
                serde_json::json!([carry(early, "skiff", "kestrel", "carrying")]),
            ),
            // Carried on: seen on tern, its first carry reads stuck.
            (
                "onward",
                serde_json::json!([
                    carry(early, "skiff", "kestrel", "stuck"),
                    carry(late, "kestrel", "tern", "arrived"),
                ]),
            ),
        ];
        for (name, records) in taken {
            let node = says(name, records);
            assert!(
                matches!(
                    carried(&node, "0e50", "skiff", None).await,
                    Carried::Taken { .. }
                ),
                "{name}: a carry takes it from skiff"
            );
        }
        let mut other = carry(early, "skiff", "kestrel", "arrived");
        other["session"] = serde_json::json!("a771");
        let nowhere = [
            ("none", serde_json::json!([])),
            (
                "failed",
                serde_json::json!([
                    carry(early, "skiff", "kestrel", "back"),
                    carry(late, "skiff", "kestrel", "failed"),
                ]),
            ),
            // Brought back: seen on skiff, its carry away reads back.
            (
                "back",
                serde_json::json!([
                    carry(early, "skiff", "kestrel", "back"),
                    carry(late, "kestrel", "skiff", "arrived"),
                ]),
            ),
            (
                "stuck",
                serde_json::json!([carry(early, "skiff", "kestrel", "stuck")]),
            ),
            ("another", serde_json::json!([other])),
        ];
        for (name, records) in nowhere {
            let node = says(name, records);
            assert!(
                matches!(
                    carried(&node, "0e50", "skiff", None).await,
                    Carried::Nowhere
                ),
                "{name}: no carry takes it from skiff"
            );
        }
    }

    /// Where a node that says `records` leads the session 0e50 from
    /// skiff, read through the ask a join makes of a node of its
    /// own under `dir`, and the account that answered.
    async fn led(dir: &Path, name: &str, records: Value) -> (Option<String>, Option<u32>) {
        let at = dir.join(name);
        std::fs::create_dir(&at).expect("a folder of its own");
        let node = carries_said(&at, &records);
        match carried(&node, "0e50", "skiff", None).await {
            Carried::Taken { to, by } => (to, by),
            Carried::Nowhere => panic!("{name}: no carry takes it from skiff"),
            Carried::Unheard => panic!("{name}: its node was never heard"),
        }
    }

    /// Five times a carry is ordered at, each later than the last.
    const ORDERED: [&str; 5] = [
        "2026-11-16T09:00:00Z",
        "2026-11-16T09:20:00Z",
        "2026-11-16T09:40:00Z",
        "2026-11-16T09:50:00Z",
        "2026-11-16T09:55:00Z",
    ];

    // Where a session's carries lead it had no case of its own: the
    // windows that follow or stay each take seconds, and read only
    // whether one moved (3FF1KI and our council 000139 of 10 December
    // 2026). Each history here is one a carry takes the session by,
    // read through the ask a join makes, which says too which
    // account answered.
    #[tokio::test]
    async fn a_sessions_carries_lead_it_from_the_machine_joined_to_where_the_last_is_to() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let [first, second, third, fourth, _] = ORDERED;
        let mut undated = carry(first, "skiff", "kestrel", "stuck");
        undated.as_object_mut().expect("a record").remove("at");
        let histories = [
            (
                "once",
                serde_json::json!([carry(first, "skiff", "kestrel", "carrying")]),
                "kestrel",
            ),
            (
                "onward",
                serde_json::json!([
                    carry(first, "skiff", "kestrel", "stuck"),
                    carry(second, "kestrel", "tern", "arrived"),
                ]),
                "tern",
            ),
            // A node lists its carries by the machine that ordered
            // each, never by when: they are put in order here.
            (
                "newest-first",
                serde_json::json!([
                    carry(second, "kestrel", "tern", "arrived"),
                    carry(first, "skiff", "kestrel", "stuck"),
                ]),
                "tern",
            ),
            // The newest from the machine joined begins them: one
            // that failed before it led nowhere.
            (
                "again",
                serde_json::json!([
                    carry(first, "skiff", "kestrel", "failed"),
                    carry(second, "skiff", "tern", "carrying"),
                ]),
                "tern",
            ),
            // Away from kestrel, back to it and away again.
            (
                "round",
                serde_json::json!([
                    carry(first, "skiff", "kestrel", "stuck"),
                    carry(second, "kestrel", "tern", "stuck"),
                    carry(third, "tern", "kestrel", "stuck"),
                    carry(fourth, "kestrel", "osprey", "arrived"),
                ]),
                "osprey",
            ),
            // One that says no time counts as the oldest, wherever
            // it is listed.
            (
                "undated-first",
                serde_json::json!([carry(second, "kestrel", "tern", "arrived"), undated]),
                "tern",
            ),
        ];
        let this = rustix::process::geteuid().as_raw();
        for (name, records, leads) in histories {
            let (to, by) = led(dir.path(), name, records).await;
            assert_eq!(to.as_deref(), Some(leads), "{name}: where they lead");
            assert_eq!(by, Some(this), "{name}: answered as this account");
        }
    }

    // A carry that those from the machine joined don't lead to, or
    // lead past, leads the session no further: one between two
    // other machines; one ordered later from a machine the carries
    // say the session went on from, as a seat left there that says
    // its id orders (our council 000140 of 10 December 2026); one
    // from where the session was led, ordered before it was led
    // there (3FF1KI), or saying no time, which counts as before;
    // one that says no machine it is to. Of two from one machine
    // that each led on, the older takes it (our council 000142).
    #[tokio::test]
    async fn a_carry_a_sessions_own_lead_past_leads_it_no_further() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let [first, second, third, fourth, fifth] = ORDERED;
        let mut unsaid = carry(second, "kestrel", "tern", "stuck");
        unsaid.as_object_mut().expect("a record").remove("to");
        let mut undated = carry(second, "kestrel", "tern", "stuck");
        undated.as_object_mut().expect("a record").remove("at");
        let histories = [
            (
                "beside",
                serde_json::json!([
                    carry(first, "skiff", "kestrel", "stuck"),
                    carry(second, "osprey", "wren", "arrived"),
                ]),
                "kestrel",
            ),
            (
                "behind-it",
                serde_json::json!([
                    carry(first, "skiff", "kestrel", "stuck"),
                    carry(second, "kestrel", "tern", "stuck"),
                    carry(third, "tern", "osprey", "stuck"),
                    carry(fourth, "kestrel", "wren", "arrived"),
                ]),
                "osprey",
            ),
            (
                "older-from-there",
                serde_json::json!([
                    carry(first, "kestrel", "tern", "stuck"),
                    carry(second, "skiff", "kestrel", "carrying"),
                ]),
                "kestrel",
            ),
            (
                "undated-from-there",
                serde_json::json!([carry(first, "skiff", "kestrel", "carrying"), undated]),
                "kestrel",
            ),
            (
                "unsaid",
                serde_json::json!([
                    carry(first, "skiff", "kestrel", "stuck"),
                    unsaid,
                    carry(third, "kestrel", "tern", "arrived"),
                ]),
                "tern",
            ),
            (
                "two-led-on",
                serde_json::json!([
                    carry(first, "skiff", "kestrel", "stuck"),
                    carry(second, "kestrel", "tern", "stuck"),
                    carry(third, "tern", "osprey", "stuck"),
                    carry(fourth, "kestrel", "wren", "stuck"),
                    carry(fifth, "wren", "tern", "arrived"),
                ]),
                "osprey",
            ),
        ];
        for (name, records, leads) in histories {
            let (to, _) = led(dir.path(), name, records).await;
            assert_eq!(to.as_deref(), Some(leads), "{name}: where they lead");
        }
    }

    // Carries lead a session nowhere from the machine joined where
    // none is from it, where its own was refused, where the newest
    // from it says no machine it is to, and where they end on it
    // again: there and back, whatever is ordered later from the
    // machine it came back from (our council 000140).
    #[tokio::test]
    async fn carries_that_end_on_the_machine_joined_or_never_left_it_lead_nowhere() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let [first, second, third, ..] = ORDERED;
        let mut unsaid = carry(second, "skiff", "kestrel", "stuck");
        unsaid.as_object_mut().expect("a record").remove("to");
        let histories = [
            (
                "begins-unsaid",
                serde_json::json!([
                    carry(first, "skiff", "kestrel", "stuck"),
                    unsaid,
                    carry(third, "osprey", "wren", "arrived"),
                ]),
            ),
            (
                "elsewhere",
                serde_json::json!([carry(first, "osprey", "kestrel", "arrived")]),
            ),
            (
                "refused",
                serde_json::json!([
                    carry(first, "skiff", "kestrel", "refused"),
                    carry(second, "osprey", "kestrel", "arrived"),
                ]),
            ),
            (
                "back",
                serde_json::json!([
                    carry(first, "skiff", "kestrel", "stuck"),
                    carry(second, "kestrel", "skiff", "stuck"),
                    carry(third, "osprey", "wren", "arrived"),
                ]),
            ),
            (
                "back-and-behind-it",
                serde_json::json!([
                    carry(first, "skiff", "kestrel", "stuck"),
                    carry(second, "kestrel", "skiff", "stuck"),
                    carry(third, "kestrel", "wren", "arrived"),
                ]),
            ),
        ];
        for (name, records) in histories {
            let (to, _) = led(dir.path(), name, records).await;
            assert_eq!(to, None, "{name}: they lead nowhere");
        }
    }

    // A carry ordered from where the last led was taken to have
    // moved the session though it never did: one whose step failed
    // reads carrying, then stuck, once the session is seen on a
    // third machine, since a node judges it from that listing. A
    // carry ordered again from the same machine to another was then
    // passed over, and a window stayed that main had followed (our
    // council 000139 of 10 December 2026). Where none from where
    // the last led itself led on, the newest of them takes the
    // session on.
    #[tokio::test]
    async fn a_carry_ordered_again_from_where_the_last_led_takes_the_session_on() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let records = serde_json::json!([
            carry("2026-11-16T09:00:00Z", "skiff", "kestrel", "stuck"),
            carry("2026-11-16T09:20:00Z", "kestrel", "tern", "stuck"),
            carry("2026-11-16T09:40:00Z", "kestrel", "osprey", "arrived"),
        ]);
        let (to, _) = led(dir.path(), "again", records).await;
        assert_eq!(
            to.as_deref(),
            Some("osprey"),
            "the carry to tern never took it there"
        );
        // Only a carry ordered after one shows that one led on: a
        // carry from tern ordered before the one to tern shows
        // nothing of it (our council 000143).
        let records = serde_json::json!([
            carry("2026-11-16T09:00:00Z", "skiff", "kestrel", "stuck"),
            carry("2026-11-16T09:10:00Z", "tern", "wren", "stuck"),
            carry("2026-11-16T09:20:00Z", "kestrel", "tern", "stuck"),
            carry("2026-11-16T09:40:00Z", "kestrel", "osprey", "arrived"),
        ]);
        let (to, _) = led(dir.path(), "again-past-an-older", records).await;
        assert_eq!(
            to.as_deref(),
            Some("osprey"),
            "a carry from tern ordered before it took nothing on"
        );
    }

    // When each carry was ordered was read as the letters its
    // record says, and a node stamps to the part of a second it
    // reads: of two in one second, one on the second read as the
    // newer, whichever it was (KP0L6A and our council 000140 of 10
    // December 2026). A carry on ordered half a second after the
    // one it follows then led nowhere; and where the one it
    // follows read stuck, as a node says it half an hour on, no
    // carry was seen to take the session at all (our council
    // 000142).
    #[tokio::test]
    async fn carries_ordered_within_one_second_lead_in_the_order_of_their_times() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let records = serde_json::json!([
            carry("2026-11-16T09:00:00Z", "skiff", "kestrel", "stuck"),
            carry("2026-11-16T09:00:00.5Z", "kestrel", "tern", "arrived"),
        ]);
        let (to, _) = led(dir.path(), "within", records).await;
        assert_eq!(to.as_deref(), Some("tern"), "the carry on is the newer");
    }

    // The newest carry from the machine joined begins them whatever
    // the older ones showed of the session; a carry of another
    // session counts for nothing in where they lead; and one whose
    // time reads as none counts as the oldest, as one that says
    // none does (our council 000144 of 10 December 2026).
    #[tokio::test]
    async fn carries_lead_by_the_newest_from_the_machine_joined_and_the_sessions_own_alone() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let [first, second, third, ..] = ORDERED;
        let mut anothers = carry(second, "kestrel", "tern", "arrived");
        anothers["session"] = serde_json::json!("77aa");
        let histories = [
            (
                "anew",
                serde_json::json!([
                    carry(first, "skiff", "kestrel", "stuck"),
                    carry(second, "kestrel", "tern", "stuck"),
                    carry(third, "skiff", "wren", "arrived"),
                ]),
                "wren",
            ),
            (
                "anothers",
                serde_json::json!([carry(first, "skiff", "kestrel", "carrying"), anothers]),
                "kestrel",
            ),
            (
                "unread-from-there",
                serde_json::json!([
                    carry("soon", "kestrel", "tern", "stuck"),
                    carry(first, "skiff", "kestrel", "carrying"),
                ]),
                "kestrel",
            ),
        ];
        for (name, records, leads) in histories {
            let (to, _) = led(dir.path(), name, records).await;
            assert_eq!(to.as_deref(), Some(leads), "{name}: where they lead");
        }
    }

    // A window is moved at once only on the word of the join's own
    // account, and nothing failed with that taken out (KP0L6A and our
    // council 000139 of 10 December 2026). No test can answer as
    // another account, so what is read of an answer is held here.
    #[test]
    fn carries_lead_a_window_only_where_its_own_account_said_them() {
        let taken = |to: Option<&str>, by| Carried::Taken {
            to: to.map(str::to_owned),
            by,
        };
        assert!(taken(Some("kestrel"), Some(7)).leads_to("kestrel", 7));
        assert!(
            !taken(Some("kestrel"), Some(8)).leads_to("kestrel", 7),
            "another account's word"
        );
        assert!(
            !taken(Some("kestrel"), None).leads_to("kestrel", 7),
            "no account said"
        );
        assert!(
            !taken(Some("tern"), Some(7)).leads_to("kestrel", 7),
            "they lead elsewhere"
        );
        assert!(
            !taken(None, Some(7)).leads_to("kestrel", 7),
            "they lead nowhere"
        );
        assert!(!Carried::Nowhere.leads_to("kestrel", 7), "none takes it");
        assert!(!Carried::Unheard.leads_to("kestrel", 7), "none was heard");
    }

    /// A window of kitty's, as a join tells its node.
    fn kitty() -> Window {
        Window {
            terminal: "kitty".to_owned(),
            id: "7".to_owned(),
            within: None,
            app_id: None,
            joined_at: None,
        }
    }

    /// How long after `began` each time a join told the node at `node`
    /// of its window, within `within`: the node, at `listens`, keeps
    /// each word and lets its connection go after `stands`, the first
    /// word after the first of them, and so on, every word past them
    /// after the last. The clock is paused, so it runs on whenever the
    /// runtime is idle: each time leans on the kernel handing a word
    /// over the socket before the runtime parks, which on a loaded
    /// room may come late and read as a wait gone long.
    async fn told_at(
        listens: &tokio::net::UnixListener,
        stands: &[Duration],
        within: Duration,
    ) -> Vec<Duration> {
        let began = Instant::now();
        let mut asked = Vec::new();
        while let Ok(Ok((asking, _))) =
            tokio::time::timeout_at(began + within, listens.accept()).await
        {
            asked.push(began.elapsed());
            let (reading, mut writing) = asking.into_split();
            let mut line = String::new();
            let mut reading = tokio::io::BufReader::new(reading);
            reading
                .read_line(&mut line)
                .await
                .expect("the word is read");
            let mut kept = serde_json::to_vec(&Reply::Ok(Response::Joined)).expect("an answer");
            kept.push(b'\n');
            writing.write_all(&kept).await.expect("the word is kept");
            let stand = stands.get(asked.len() - 1).or(stands.last());
            tokio::time::sleep(stand.copied().unwrap_or_default()).await;
        }
        asked
    }

    // A test lead's row of 10 December 2026, and a lead's word of the
    // 9th to guard against herds: a node that keeps a join's word of
    // its window and lets it go at once was told again a second on,
    // every time, by every join on the machine, for as long as that
    // went on. A word kept for less than a try that held waits on
    // doubling, as one the node never heard does.
    #[tokio::test(start_paused = true)]
    async fn a_node_that_lets_a_kept_window_go_at_once_is_told_again_ever_more_slowly() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let node = dir.path().join("work.sock");
        let listens = tokio::net::UnixListener::bind(&node).expect("a node's socket");
        let target = Target::Held("5e55".to_owned());
        let told = tells(node, "skiff", &target, kitty(), Waits::default());

        let asked = told_at(&listens, &[Duration::ZERO], Duration::from_secs(60)).await;
        drop(told);

        // 1, 2, 4, 8 and 16 s apart, each a part of a second more:
        // six in a minute, where a second apart would be thirty.
        assert!(
            (5..=7).contains(&asked.len()),
            "told again ever more slowly, not a second apart: {asked:?}"
        );
    }

    /// How long after the node let it go a join told it of its window
    /// a third time, beyond the wait's part of a second, where the node
    /// let the first word go at once, so the wait doubled to 2 s, and
    /// kept the second `kept`; with each time it was told, to say.
    async fn told_again_after(kept: Duration) -> (Option<Duration>, Vec<Duration>) {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let node = dir.path().join("work.sock");
        let listens = tokio::net::UnixListener::bind(&node).expect("a node's socket");
        let target = Target::Held("5e55".to_owned());
        let told = tells(node, "skiff", &target, kitty(), Waits::default());

        let asked = told_at(&listens, &[Duration::ZERO, kept], Duration::from_secs(60)).await;
        drop(told);
        let apart = Duration::from_millis(u64::from(std::process::id() % 1000));
        let again = (asked.get(1).zip(asked.get(2))).and_then(|(second, third)| {
            third
                .checked_sub(*second)?
                .checked_sub(kept)?
                .checked_sub(apart)
        });
        (again, asked)
    }

    #[tokio::test(start_paused = true)]
    async fn a_node_that_kept_a_window_as_long_as_a_try_holds_is_told_again_a_second_on() {
        // Kept a second past a try's `held` of 45 s: the first wait
        // again, not the 2 s the doubling had come to.
        let (again, asked) = told_again_after(Duration::from_secs(46)).await;
        assert_eq!(
            again,
            Some(Duration::from_secs(1)),
            "told again a second on: {asked:?}"
        );
    }

    #[tokio::test(start_paused = true)]
    async fn a_node_that_let_a_window_go_just_short_of_a_try_holding_waits_on_doubling() {
        // A test lead's row of 10 December 2026: kept a second short
        // of a try's `held`, the wait goes on as the doubling had
        // come to, 2 s, not back to the first.
        let (again, asked) = told_again_after(Duration::from_secs(44)).await;
        assert_eq!(
            again,
            Some(Duration::from_secs(2)),
            "told again as it doubled: {asked:?}"
        );
    }

    // A test lead's row of 10 December 2026: the exact times of the
    // cases of a join's telling are counted from these waits, so a
    // change to one says here first which of them it moves. A window
    // asks whether its session runs for `settles`, and the case of
    // Ctrl+C pressed a second into that asking leans on it being
    // longer than a second.
    #[test]
    fn the_waits_a_join_tells_its_window_by_are_a_second_doubling_to_thirty() {
        let waits = Waits::default();

        assert_eq!(
            (waits.first, waits.most, waits.held, waits.settles),
            (
                Duration::from_secs(1),
                Duration::from_secs(30),
                Duration::from_secs(45),
                Duration::from_secs(2)
            ),
            "first, most, held and settles"
        );
    }

    #[tokio::test(start_paused = true)]
    async fn a_node_that_says_on_after_keeping_a_window_is_read_to_its_end() {
        // A test lead's row of 10 December 2026: what a node says
        // after it keeps a word is read as bytes, so a long line,
        // none of it text, is read through to the node letting it
        // go, and a word kept 46 s is told again a second on, as one
        // that said nothing more. Read as lines, that first line
        // would end the reading at once, and the join would ask again
        // while the node still kept its word.
        let dir = tempfile::tempdir().expect("a temporary folder");
        let node = dir.path().join("work.sock");
        let listens = tokio::net::UnixListener::bind(&node).expect("a node's socket");
        let target = Target::Held("5e55".to_owned());
        let told = tells(node, "skiff", &target, kitty(), Waits::default());

        let (asking, _) = listens.accept().await.expect("told at once");
        let (reading, mut writing) = asking.into_split();
        let mut line = String::new();
        tokio::io::BufReader::new(reading)
            .read_line(&mut line)
            .await
            .expect("the word is read");
        let mut kept = serde_json::to_vec(&Reply::Ok(Response::Joined)).expect("an answer");
        kept.push(b'\n');
        kept.resize(kept.len() + 65536, 0xff);
        kept.push(b'\n');
        writing.write_all(&kept).await.expect("the word is kept");
        tokio::time::sleep(Duration::from_secs(46)).await;
        let gone = Instant::now();
        drop(writing);

        let (_asking, _) = listens.accept().await.expect("told again");
        let again = gone.elapsed();
        drop(told);

        let apart = Duration::from_millis(u64::from(std::process::id() % 1000));
        assert_eq!(
            again,
            Duration::from_secs(1) + apart,
            "told again a second on, as a word kept that long"
        );
    }

    /// How long after `began` each time a join told the node at
    /// `listens` of its window, within a minute, where the node gave
    /// each word `answer` and let its connection go.
    async fn answered_at(listens: &tokio::net::UnixListener, answer: &Reply) -> Vec<Duration> {
        let mut said = serde_json::to_vec(answer).expect("an answer");
        said.push(b'\n');
        said_at(listens, &said).await
    }

    /// How long after `began` each time a join told the node at
    /// `listens` of its window, within a minute, where the node read
    /// each word, said `said` back as it stands, none of it a reply
    /// if so made, and let its connection go. Like [`told_at`], each
    /// time leans on the kernel handing a word over before the paused
    /// clock jumps on.
    async fn said_at(listens: &tokio::net::UnixListener, said: &[u8]) -> Vec<Duration> {
        let began = Instant::now();
        let mut asked = Vec::new();
        while let Ok(Ok((asking, _))) =
            tokio::time::timeout_at(began + Duration::from_secs(60), listens.accept()).await
        {
            asked.push(began.elapsed());
            let (reading, mut writing) = asking.into_split();
            let mut line = String::new();
            let mut reading = tokio::io::BufReader::new(reading);
            reading
                .read_line(&mut line)
                .await
                .expect("the word is read");
            writing.write_all(said).await.expect("the word is answered");
        }
        asked
    }

    /// Whether the telling `told` has ended of itself, as a return
    /// and not a panic, within a second.
    async fn telling_returned(told: &mut Told) -> bool {
        matches!(
            tokio::time::timeout(Duration::from_secs(1), &mut told.0).await,
            Ok(Ok(()))
        )
    }

    #[tokio::test(start_paused = true)]
    async fn a_node_that_refuses_a_window_is_told_of_it_once() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let node = dir.path().join("work.sock");
        let listens = tokio::net::UnixListener::bind(&node).expect("a node's socket");
        let target = Target::Held("5e55".to_owned());
        let mut told = tells(node, "skiff", &target, kitty(), Waits::default());

        let refusal = Reply::Err("no such session".to_owned());
        let asked = answered_at(&listens, &refusal).await;

        assert_eq!(asked, [Duration::ZERO], "told once, then not again");
        assert!(
            telling_returned(&mut told).await,
            "the telling ends with the refusal"
        );
    }

    #[tokio::test(start_paused = true)]
    async fn a_node_that_answers_a_window_otherwise_than_joined_is_told_of_it_once() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let node = dir.path().join("work.sock");
        let listens = tokio::net::UnixListener::bind(&node).expect("a node's socket");
        let target = Target::Held("5e55".to_owned());
        let mut told = tells(node, "skiff", &target, kitty(), Waits::default());

        let otherwise = Reply::Ok(Response::Sessions(Vec::new()));
        let asked = answered_at(&listens, &otherwise).await;

        assert_eq!(asked, [Duration::ZERO], "told once, then not again");
        assert!(
            telling_returned(&mut told).await,
            "the telling ends with the answer"
        );
    }

    #[tokio::test(start_paused = true)]
    async fn a_node_not_yet_there_is_told_of_a_window_as_the_doubling_comes_to_it() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let node = dir.path().join("work.sock");
        let target = Target::Held("5e55".to_owned());
        let told = tells(node.clone(), "skiff", &target, kitty(), Waits::default());

        // Tried at once, then 1, 2 and 4 s on, each with its part of a
        // second: none of them reaches a node that comes at 10 s, so
        // the next, 8 s and a part on, is the first it hears.
        tokio::time::sleep(Duration::from_secs(10)).await;
        let listens = tokio::net::UnixListener::bind(&node).expect("a node's socket");
        let asked = told_at(
            &listens,
            &[Duration::from_secs(60)],
            Duration::from_secs(30),
        )
        .await;
        drop(told);

        let apart = Duration::from_millis(u64::from(std::process::id() % 1000));
        // Heard first 15 s and four parts on, 5 s and four parts
        // after the node came.
        assert_eq!(
            asked,
            [Duration::from_secs(5) + apart * 4],
            "heard first when the doubling came to it: {asked:?}"
        );
    }

    #[tokio::test(start_paused = true)]
    async fn a_node_that_answers_a_window_with_no_reply_is_told_of_it_once() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let node = dir.path().join("work.sock");
        let listens = tokio::net::UnixListener::bind(&node).expect("a node's socket");
        let target = Target::Held("5e55".to_owned());
        let mut told = tells(node, "skiff", &target, kitty(), Waits::default());

        let asked = said_at(&listens, b"no reply at all\n").await;

        assert_eq!(asked, [Duration::ZERO], "told once, then not again");
        assert!(
            telling_returned(&mut told).await,
            "the telling ends with the line"
        );
    }

    #[tokio::test(start_paused = true)]
    async fn a_node_that_takes_a_window_and_says_nothing_is_told_of_it_again() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let node = dir.path().join("work.sock");
        let listens = tokio::net::UnixListener::bind(&node).expect("a node's socket");
        let target = Target::Held("5e55".to_owned());
        let told = tells(node, "skiff", &target, kitty(), Waits::default());

        // Let go with nothing said, as a node going would: not
        // reached, so tried again as the doubling comes to it.
        let asked = said_at(&listens, b"").await;
        drop(told);

        let apart = Duration::from_millis(u64::from(std::process::id() % 1000));
        let tries = [0, 1, 3, 7, 15, 31].map(Duration::from_secs);
        let doubled: Vec<Duration> = (0u32..)
            .zip(tries)
            .map(|(each, at)| at + apart * each)
            .collect();
        assert_eq!(asked, doubled, "told again as it doubled");
    }

    /// Writes the record of the hold `win1` kept in `dir`, saying
    /// `joined` terminals are joined to it, whole under another name
    /// first as a holder writes it.
    fn recorded_as(dir: &Path, joined: u32) {
        let said = serde_json::json!({
            "id": "win1",
            "command": ["mycelium"],
            "folder": dir,
            "holder": 1,
            "pid": 1,
            "since": "2026-11-16T10:00:00Z",
            "joined": joined,
        });
        let writing = dir.join(".win1.json");
        std::fs::write(&writing, said.to_string()).expect("the record is written");
        std::fs::rename(&writing, dir.join("win1.json")).expect("the record is named");
    }

    /// A stand-in node's one watch, taken a step at a time.
    struct OneWatch {
        /// Told once the watch was asked of it.
        asked: mpsc::UnboundedReceiver<()>,
        /// Tells it to go on.
        goes: std::sync::mpsc::Sender<()>,
        /// Its end of the watch, still open, once it went on.
        went: std::sync::mpsc::Receiver<std::os::unix::net::UnixStream>,
    }

    /// A stand-in node at `dir`'s `work.sock` that takes one watch,
    /// and once told to go on answers it and lists `listed` where
    /// any, both in one write so that both lie in the socket at
    /// once (a node writes its answer and then its listing), or
    /// else says nothing.
    fn node_of_one_watch(dir: &Path, listed: Option<String>) -> OneWatch {
        use std::io::{BufRead as _, BufReader, Write as _};
        let listens = std::os::unix::net::UnixListener::bind(dir.join("work.sock"));
        let listens = listens.expect("a node's socket");
        let (tells, asked) = mpsc::unbounded_channel();
        let (goes, told) = std::sync::mpsc::channel();
        let (hands, went) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let (watching, _) = listens.accept().expect("the watch arrives");
            let mut ask = String::new();
            let read = BufReader::new(&watching).read_line(&mut ask);
            read.expect("the ask is read");
            let _ = tells.send(());
            let _ = told.recv();
            if let Some(listed) = listed {
                let answer = serde_json::json!({"Ok": "Watching"});
                let answered = (&watching).write_all(format!("{answer}\n{listed}\n").as_bytes());
                answered.expect("the watch is answered");
            }
            let _ = hands.send(watching);
        });
        OneWatch { asked, goes, went }
    }

    /// A join of `5e55` on skiff that is the program of the hold
    /// `win1` kept in `dir`, its record judged its own already,
    /// asking the node at `dir`'s `work.sock`; and what tells it
    /// that its hold's files changed.
    fn join_of_a_hold(dir: &Path) -> (Over, mpsc::UnboundedSender<()>) {
        let (tell, changed) = mpsc::unbounded_channel();
        let watching = crate::watching::watcher(|_: notify::Result<notify::Event>| {});
        let windows = Windows {
            dir: dir.to_owned(),
            id: "win1".to_owned(),
            parent: 1,
            judged: true,
            seat: None,
            learning: None,
            elsewhere: None,
            gone: 0,
            refused: None,
            dropped: false,
            changed,
            _watching: watching.expect("a watcher"),
        };
        let over = Over {
            words: Vec::new(),
            node: dir.join("work.sock"),
            on: "skiff".to_owned(),
            target: Target::Held("5e55".to_owned()),
            closes: Vec::new(),
            windows: Some(windows),
            watches_again: Waits::default().most,
            returns_within: Waits::default().most,
            reached: None,
            takes: Takes::AtEachTry,
            told: None,
            unstarted: None,
            account: rustix::process::geteuid().as_raw(),
        };
        (over, tell)
    }

    /// What the wait of `over` for a window ends with where, inside
    /// one turn of the join and before it looks at either, its node
    /// goes on with the watch it was asked and its hold's record
    /// comes to say a window is open. The node is waited for on the
    /// join's own thread, so the runtime looks at no socket between
    /// the node's going on and the join's look at its record.
    fn waits_as_its_window_opens(
        over: &mut Over,
        mut watch: OneWatch,
        tell: &mpsc::UnboundedSender<()>,
    ) -> Option<i32> {
        let dir = over.node.parent().expect("the node's folder").to_owned();
        let opens = async move {
            watch.asked.recv().await.expect("the node is asked");
            watch.goes.send(()).expect("the node goes on");
            let kept = watch.went.recv().expect("the node went on");
            recorded_as(&dir, 1);
            tell.send(()).expect("the join is told");
            kept
        };
        waits_beside(over, opens)
    }

    /// What the wait of `over` for a window ends with, on a runtime
    /// of one thread as a join's is, where `beside` is turned before
    /// the join each time the two are, until it ends with a node's
    /// end of the watch, which is kept open to the end.
    fn waits_beside(
        over: &mut Over,
        beside: impl Future<Output = std::os::unix::net::UnixStream>,
    ) -> Option<i32> {
        use std::task::Poll;
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("a runtime");
        runtime.block_on(async {
            let opens = beside;
            let waits = over.waits_for_a_window();
            tokio::pin!(opens, waits);
            // The node's end of the watch, kept open to the end.
            let mut kept = None;
            let waited = std::future::poll_fn(|turn| {
                if kept.is_none()
                    && let Poll::Ready(end) = opens.as_mut().poll(turn)
                {
                    kept = Some(end);
                }
                waits.as_mut().poll(turn)
            });
            let within = Duration::from_secs(20);
            let ended = tokio::time::timeout(within, waited).await;
            let ended = ended.expect("the wait for a window ends");
            assert!(kept.is_some(), "the join waited until its node had gone on");
            ended
        })
    }

    // A window found open waits for no word its node has not said
    // yet: one that took the join's watch and has said nothing is
    // not waited for, and the join goes on knowing no session,
    // which the try that follows watches for.
    #[test]
    fn a_window_found_open_waits_for_no_node_that_has_said_nothing() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        recorded_as(dir.path(), 0);
        let watch = node_of_one_watch(dir.path(), None);
        let (mut over, tell) = join_of_a_hold(dir.path());

        let ended = waits_as_its_window_opens(&mut over, watch, &tell);

        assert_eq!(ended, None, "the window is joined");
        let seen = over
            .windows
            .as_ref()
            .and_then(|windows| windows.seat.as_ref());
        assert_eq!(seen, None, "no session was seen");
        assert!(
            !hold::named::seat(dir.path(), "win1").exists(),
            "and none is kept"
        );
    }

    /// What a node says as a watch begins where it lists the session
    /// `0e50`, titled, in the hold `5e55` on skiff as `state`.
    fn listing_it_as(state: &str) -> String {
        let listed = serde_json::json!({"SessionsChanged": {"sessions": [{
            "id": "0e50",
            "address": "HARBOR",
            "machine": "skiff",
            "title": "Harbour work",
            "groups": [],
            "state": state,
            "held": "5e55",
            "at": "2026-11-16T10:00:00Z",
        }]}});
        listed.to_string()
    }

    // 10 December 2026: the runtime marks a socket as holding
    // something between a task's turns and never within one, and
    // one not so marked is not read, while a hold's record is read
    // as it stands. A join held up inside one turn, its node
    // answering and its window opening meanwhile, so found the
    // window open with the node's listing unread in the socket, and
    // went on knowing no session: an older seat kept beside the
    // hold was believed for that whole try, and a session learnt
    // from a kept seat went by its hold's id (2 of 1800 runs of
    // the window cases; 9 of some 700 runs of two of them, 64 at
    // once). Here the node answers and the window opens inside one
    // turn of the join, before it looks at either.
    #[test]
    fn a_window_found_open_finds_the_session_its_node_listed_already() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        recorded_as(dir.path(), 0);
        let watch = node_of_one_watch(dir.path(), Some(listing_it_as("idle")));
        let (mut over, tell) = join_of_a_hold(dir.path());

        let ended = waits_as_its_window_opens(&mut over, watch, &tell);

        assert_eq!(ended, None, "the window is joined");
        let seen = over
            .windows
            .as_ref()
            .and_then(|windows| windows.seat.as_ref());
        assert_eq!(
            seen.map(|seat| (seat.id.as_str(), seat.name.as_str())),
            Some(("0e50", "Harbour work")),
            "the session its node had listed was seen, by its title"
        );
        let kept = std::fs::read_to_string(hold::named::seat(dir.path(), "win1"));
        assert_eq!(
            kept.ok().as_deref(),
            Some("0e50 skiff 5e55\n"),
            "and is kept beside the hold"
        );
    }

    // The same turn, the node having listed the session as ended:
    // the join says so and ends its hold, as it does where it reads
    // its node's word before its window opens. It found the window
    // open first, and ran its words at a session that had ended.
    #[test]
    fn a_window_found_open_ends_on_the_end_its_node_said_already() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        recorded_as(dir.path(), 0);
        let watch = node_of_one_watch(dir.path(), Some(listing_it_as("ended")));
        let (mut over, tell) = join_of_a_hold(dir.path());

        let ended = waits_as_its_window_opens(&mut over, watch, &tell);

        assert_eq!(ended, Some(0), "the hold ends, its session having ended");
        assert!(
            !hold::named::seat(dir.path(), "win1").exists(),
            "and no session is kept"
        );
    }

    // What the last read as a window is found open may end the
    // watch by is a move falling due too: the node had listed the
    // session in its hold and then on kestrel, with no words that
    // join it there, and the time such a listing stands before it
    // is taken for a move ran out inside the turn the window opened
    // in. The join takes the move as due, keeping the machine it
    // can't follow to so that is said once, and joins the window as
    // it would have a turn earlier; the line it says is not held
    // here. Without that last read the move is not heard before the
    // window is joined. The join is turned after
    // what goes on beside it: it has read all its node said by the
    // second turn after that was written, and it looks at its record
    // before the runtime has looked at its clock, which is stopped
    // and moved by hand, so the case waits out no time.
    #[test]
    fn a_window_found_open_is_joined_where_a_move_fell_due_that_cant_be_followed() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        recorded_as(dir.path(), 0);
        let there = serde_json::json!({"SessionsChanged": {"sessions": [{
            "id": "0e50",
            "address": "HARBOR",
            "machine": "kestrel",
            "title": "Harbour work",
            "groups": [],
            "state": "idle",
            "held": "ke57",
            "at": "2026-11-16T10:05:00Z",
        }]}});
        let listed = format!("{}\n{there}", listing_it_as("idle"));
        let mut watch = node_of_one_watch(dir.path(), Some(listed));
        let (mut over, tell) = join_of_a_hold(dir.path());
        // A listing elsewhere stands five seconds before it is a move.
        over.returns_within = Duration::from_secs(5) * FOLLOWED_AFTER_PART;
        let (record, tell) = (dir.path().to_owned(), &tell);
        let opens = async move {
            watch.asked.recv().await.expect("the node is asked");
            watch.goes.send(()).expect("the node goes on");
            let kept = watch.went.recv().expect("the node went on");
            tokio::task::yield_now().await;
            tokio::task::yield_now().await;
            recorded_as(&record, 1);
            tell.send(()).expect("the join is told");
            tokio::time::pause();
            tokio::time::advance(Duration::from_millis(5001)).await;
            kept
        };

        let ended = waits_beside(&mut over, opens);

        assert_eq!(ended, None, "the window is joined");
        let seen = over
            .windows
            .as_ref()
            .and_then(|windows| windows.seat.as_ref());
        assert_eq!(
            seen.map(|seat| (seat.id.as_str(), seat.unreached.as_deref())),
            Some(("0e50", Some("kestrel"))),
            "the move was taken as due, to a machine it can't follow to"
        );
    }

    // 10 December 2026 (our council 000153): what writes a seat
    // again that couldn't be written went on for the session it
    // began with, whatever the join came to know since, and a try
    // that began knowing another made nothing of its own to write
    // that while the older stood. So the older session was the one
    // written once the seat could be, and nothing wrote the newer
    // before a try after that. Here a session's seat can't be
    // written, the join comes to know another, the seat can be
    // written again, and a try begins. The seat is read a moment
    // before the newer is due: what was to write the older, left
    // standing beside what writes the newer, had written by then,
    // and the case passed all the same since the newer is written
    // last (our council 000154).
    #[tokio::test(start_paused = true)]
    async fn a_seat_unwritten_is_written_as_the_session_known_since() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (mut over, _tell) = join_of_a_hold(dir.path());
        let mut windows = over.windows.take().expect("the hold's windows");
        let (node, target) = (over.node.clone(), over.target.clone());
        let seat = hold::named::seat(dir.path(), "win1");
        // A folder under the name a seat is written by first, so no
        // write of it lands.
        let writing = dir.path().join(".win1.seat");
        std::fs::create_dir(&writing).expect("the seat's first name is taken");
        // What writes it again tries each 30 to 59 seconds.
        let again = Duration::from_secs(30);
        windows.seat = Some(Seat::of("0e50", "Harbour work".to_owned()));
        windows.learns(&node, "skiff", &target, again);
        tokio::time::sleep(again * 5 / 2).await;
        assert!(!seat.exists(), "the seat couldn't be written");

        windows.seat = Some(Seat::of("0e51", "Harbour work".to_owned()));
        std::fs::remove_dir(&writing).expect("the name is free again");
        windows.learns(&node, "skiff", &target, again);
        let due = again + spread(again);
        tokio::time::sleep(due.saturating_sub(Duration::from_millis(1))).await;
        assert!(!seat.exists(), "the older session is written by nothing");
        tokio::time::sleep(Duration::from_millis(2)).await;

        let kept = std::fs::read_to_string(&seat);
        assert_eq!(
            kept.ok().as_deref(),
            Some("0e51 skiff 5e55\n"),
            "the session known since is the one kept"
        );
    }

    // The same loss while a join's words run (our council 000153):
    // what was still to write the session the try began with slept
    // on while the try's watch heard another in the hold and kept
    // that, then woke and wrote its older one over it. Here the
    // join knows a session whose seat wasn't written as its window
    // opened, its node lists another in the hold while its words
    // run, which it keeps, and the last window on the hold then
    // closes. The clock is stopped after that and moved past the
    // hour and more the older one was to be written after, so the
    // case waits out no time.
    #[test]
    fn a_session_heard_as_words_run_is_not_written_over_by_an_older_one() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        recorded_as(dir.path(), 1);
        let listed = listing_it_as("idle").replace("0e50", "0e51");
        let mut watch = node_of_one_watch(dir.path(), Some(listed));
        let (mut over, tell) = join_of_a_hold(dir.path());
        let mut windows = over.windows.take().expect("the hold's windows");
        windows.seat = Some(Seat::of("0e50", "Harbour work".to_owned()));
        let (node, target) = (over.node.clone(), over.target.clone());
        let seat = hold::named::seat(dir.path(), "win1");
        let hour = Duration::from_secs(3600);
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("a runtime");

        let stopped = runtime.block_on(async {
            windows.learns(&node, "skiff", &target, hour);
            let mut words = tokio::process::Command::new("sleep");
            let words = words.arg("1000").kill_on_drop(true).spawn();
            let mut words = words.expect("words that run");
            let closes = async {
                watch.asked.recv().await.expect("the node is asked");
                watch.goes.send(()).expect("the node goes on");
                let kept = watch.went.recv().expect("the node went on");
                let heard = Some("0e51 skiff 5e55\n");
                while std::fs::read_to_string(&seat).ok().as_deref() != heard {
                    tokio::task::yield_now().await;
                }
                recorded_as(dir.path(), 0);
                tell.send(()).expect("the join is told");
                kept
            };
            let runs = over.runs_watched(&mut words, &mut windows);
            let both = async { tokio::join!(closes, runs) };
            let ended = tokio::time::timeout(Duration::from_secs(20), both).await;
            // The node's end of the watch, open until the words' wait ended.
            let (_kept, stopped) = ended.expect("the session is kept and the wait ends");
            tokio::time::pause();
            tokio::time::sleep(hour * 3).await;
            stopped
        });

        assert!(
            matches!(stopped, Ok(Stopped::Closed)),
            "the last window closed"
        );
        let kept = std::fs::read_to_string(&seat);
        assert_eq!(
            kept.ok().as_deref(),
            Some("0e51 skiff 5e55\n"),
            "the session heard is still the one kept"
        );
    }

    // Where the watch of a try hears another session and its
    // write fails, the try after writes the one heard (KP0L6A's
    // row of 10 December 2026). That what was to write the older
    // is let go as the other is heard is held by the case above
    // and not here, where the try after lets it go too. The
    // seat's own name holds a folder here, so no seat can be named,
    // and the name a seat is written by first is a pipe this case
    // reads: what the join wrote there is waited for, on no clock,
    // and is all that shows its watch heard. The name is then freed
    // and a try begins; the clock is stopped and moved past the
    // hour and more the newer is written after.
    #[test]
    fn a_session_heard_that_cant_be_kept_is_written_by_the_try_after() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        recorded_as(dir.path(), 1);
        let listed = listing_it_as("idle").replace("0e50", "0e51");
        let mut watch = node_of_one_watch(dir.path(), Some(listed));
        let (mut over, tell) = join_of_a_hold(dir.path());
        let mut windows = over.windows.take().expect("the hold's windows");
        windows.seat = Some(Seat::of("0e50", "Harbour work".to_owned()));
        let (node, target) = (over.node.clone(), over.target.clone());
        let seat = hold::named::seat(dir.path(), "win1");
        std::fs::create_dir_all(seat.join("full")).expect("the seat's name is taken");
        let writing = dir.path().join(".win1.seat");
        let made = std::process::Command::new("mkfifo").arg(&writing).status();
        assert!(made.expect("mkfifo runs").success(), "a pipe is made");
        let (reads, mut read) = mpsc::unbounded_channel();
        let piped = writing.clone();
        std::thread::spawn(move || reads.send(std::fs::read_to_string(piped)));
        let hour = Duration::from_secs(3600);
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("a runtime");

        let stopped = runtime.block_on(async {
            windows.learns(&node, "skiff", &target, hour);
            let mut words = tokio::process::Command::new("sleep");
            let words = words.arg("1000").kill_on_drop(true).spawn();
            let mut words = words.expect("words that run");
            let closes = async {
                watch.asked.recv().await.expect("the node is asked");
                watch.goes.send(()).expect("the node goes on");
                let kept = watch.went.recv().expect("the node went on");
                let wrote = read.recv().await.expect("the join's write is read");
                assert_eq!(
                    wrote.ok().as_deref(),
                    Some("0e51 skiff 5e55\n"),
                    "the session heard was written, to a seat that can't be named"
                );
                recorded_as(dir.path(), 0);
                tell.send(()).expect("the join is told");
                kept
            };
            let runs = over.runs_watched(&mut words, &mut windows);
            let both = async { tokio::join!(closes, runs) };
            let ended = tokio::time::timeout(Duration::from_secs(20), both).await;
            // The node's end of the watch, open until the words' wait ended.
            let (_kept, stopped) = ended.expect("the session is heard and the wait ends");
            assert!(!writing.exists(), "the join took the pipe away");
            std::fs::remove_dir_all(&seat).expect("the seat's name is free again");
            windows.learns(&node, "skiff", &target, hour);
            tokio::time::pause();
            tokio::time::sleep(hour * 3).await;
            stopped
        });

        assert!(
            matches!(stopped, Ok(Stopped::Closed)),
            "the last window closed"
        );
        let kept = std::fs::read_to_string(&seat);
        assert_eq!(
            kept.ok().as_deref(),
            Some("0e51 skiff 5e55\n"),
            "the try after wrote the session heard"
        );
    }

    /// The row of a session on skiff that stood in the hold 0e500e50
    /// before and stands in 7bf12940 now, with the words its node
    /// says join it there and whatever else `said` says of it.
    fn back_in_another_hold(said: &Value) -> Value {
        let served = [
            [
                "mycelium", "--realm", "work", "attach", "--on", "skiff", "7bf12940",
            ]
            .as_slice(),
            ["--", "ssh", "-p", "2200", "-t", "--", "skiff", "mycelium"].as_slice(),
            ["--realm", "work", "attach", "7bf12940"].as_slice(),
        ]
        .concat();
        let mut row = serde_json::json!({
            "id": "0e50",
            "address": "HARBOR",
            "machine": "skiff",
            "title": "Harbour work",
            "groups": [],
            "state": "idle",
            "held": "7bf12940",
            "held_before": ["0e500e50"],
            "at": "2026-11-16T10:00:00Z",
            "attach": served,
        });
        for (key, value) in said.as_object().expect("fields") {
            row[key] = value.clone();
        }
        row
    }

    /// Where `rows`, a node's, lead a join of the hold 0e500e50 on
    /// skiff: the hold and the name the line would say.
    fn led_by(rows: &[Value]) -> Option<(String, String)> {
        let sessions: Vec<Session> = rows
            .iter()
            .map(|row| serde_json::from_value(row.clone()).expect("a session"))
            .collect();
        led_on(&sessions, "skiff", &Target::Held("0e500e50".to_owned()))
            .map(|(led, _)| (led.now, led.name))
    }

    // Where a node's rows lead a join had no case of its own (our
    // council 000019 of 11 December 2026; 3FF1KI the same day): the
    // terminal cases each take seconds and show one row that leads
    // and three that don't. Each row here is read as a join reads
    // its node's answer.
    #[test]
    fn a_nodes_rows_lead_a_join_only_by_one_row_alone_on_its_machine() {
        let none = serde_json::json!({});
        let led = |name: &str| Some(("7bf12940".to_owned(), name.to_owned()));

        assert_eq!(led_by(&[back_in_another_hold(&none)]), led("Harbour work"));
        assert_eq!(
            led_by(&[back_in_another_hold(&serde_json::json!({"title": null}))]),
            led("7bf12940"),
            "a session with no title is named by the hold it stands in"
        );
        assert_eq!(
            led_by(&[back_in_another_hold(&serde_json::json!({"title": "  "}))]),
            led("7bf12940"),
            "as is one whose title is blank"
        );
        let elsewhere = back_in_another_hold(&serde_json::json!({"machine": "kestrel"}));
        assert_eq!(
            led_by(&[back_in_another_hold(&none), elsewhere.clone()]),
            led("Harbour work"),
            "a row of another machine that says the hold counts for nothing"
        );
        let nowhere = [
            ("no row", vec![]),
            ("a row of another machine alone", vec![elsewhere]),
            (
                "a row that stands in the hold named",
                vec![
                    back_in_another_hold(&none),
                    back_in_another_hold(&serde_json::json!({
                        "id": "0e51", "held": "0e500e50", "held_before": [],
                    })),
                ],
            ),
            (
                "a row that says it stood in the hold it stands in",
                vec![back_in_another_hold(
                    &serde_json::json!({"held": "0e500e50"}),
                )],
            ),
            (
                "two rows that say the hold",
                vec![
                    back_in_another_hold(&none),
                    back_in_another_hold(&serde_json::json!({"id": "0e51", "held": "7bf12941"})),
                ],
            ),
            (
                "a row that never stood in the hold",
                vec![back_in_another_hold(
                    &serde_json::json!({"held_before": ["0e500e51"]}),
                )],
            ),
            (
                "a row that stands in no hold",
                vec![back_in_another_hold(&serde_json::json!({"held": null}))],
            ),
            (
                "a row in a hold whose id no holder could have",
                vec![back_in_another_hold(
                    &serde_json::json!({"held": "../7bf12940"}),
                )],
            ),
            (
                "a row that says no words",
                vec![back_in_another_hold(&serde_json::json!({"attach": null}))],
            ),
            (
                "a row whose words join another hold",
                vec![back_in_another_hold(
                    &serde_json::json!({"held": "7bf12941"}),
                )],
            ),
        ];
        for (name, rows) in nowhere {
            assert_eq!(led_by(&rows), None, "{name} leads nowhere");
        }
    }

    /// A node's socket in `dir` that answers every ask with `rows`
    /// as its sessions.
    fn node_listing(dir: &Path, rows: &[Value]) -> PathBuf {
        use std::io::{BufRead as _, BufReader, Write as _};
        let node = dir.join("work.sock");
        let listens = std::os::unix::net::UnixListener::bind(&node).expect("a node's socket");
        let listed = serde_json::json!({"Ok": {"Sessions": rows}}).to_string();
        std::thread::spawn(move || {
            for asking in listens.incoming().map_while(Result::ok) {
                let mut asked = String::new();
                let _ = BufReader::new(&asking).read_line(&mut asked);
                let _ = writeln!(&asking, "{listed}");
            }
        });
        node
    }

    // A lead is words run here, and nothing failed with the account
    // taken out of it (KP0L6A and our council 000019 of 11 December
    // 2026). No test can answer as another account, so this one has
    // the join hold itself to be another, as the case of a try's
    // words does.
    #[test]
    fn a_join_is_led_only_by_what_answers_as_its_own_account() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let node = node_listing(dir.path(), &[back_in_another_hold(&serde_json::json!({}))]);
        let this = rustix::process::geteuid().as_raw();
        let joining_as = |account: u32| Over {
            words: Vec::new(),
            node: node.clone(),
            on: "skiff".to_owned(),
            target: Target::Held("0e500e50".to_owned()),
            closes: Vec::new(),
            windows: None,
            watches_again: Waits::default().most,
            returns_within: Waits::default().most,
            reached: None,
            takes: Takes::AtEachTry,
            told: None,
            unstarted: None,
            account,
        };
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("a runtime");

        let mut own = joining_as(this);
        let led = runtime.block_on(own.led());
        assert_eq!(
            led.map(|led| (led.was, led.now, led.name)),
            Some((
                "0e500e50".to_owned(),
                "7bf12940".to_owned(),
                "Harbour work".to_owned()
            )),
            "a node of its own account leads it"
        );
        assert_eq!(own.target, Target::Held("7bf12940".to_owned()));
        assert!(own.reached.is_some(), "and its words are taken");

        let mut another = joining_as(this.wrapping_add(1));
        assert_eq!(
            runtime.block_on(another.led()),
            None,
            "what answers as another account leads nowhere"
        );
        assert_eq!(another.target, Target::Held("0e500e50".to_owned()));
        assert_eq!(another.reached, None, "and no words are taken of it");

        let mut kept = Over {
            takes: Takes::WhereItMoved,
            ..joining_as(this)
        };
        assert_eq!(
            runtime.block_on(kept.led()),
            None,
            "a join that keeps the words it was given is led nowhere"
        );
        assert_eq!(kept.target, Target::Held("0e500e50".to_owned()));
    }

    // A hold's own program joins for whoever joins that hold: it
    // follows its session by its own watch and is led nowhere.
    #[tokio::test]
    async fn a_holds_own_join_is_led_nowhere() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        node_listing(dir.path(), &[back_in_another_hold(&serde_json::json!({}))]);
        let (mut over, _tell) = join_of_a_hold(dir.path());
        over.target = Target::Held("0e500e50".to_owned());

        assert_eq!(over.led().await, None);
        assert_eq!(over.target, Target::Held("0e500e50".to_owned()));
    }
}
