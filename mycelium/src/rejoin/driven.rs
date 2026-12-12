//! A join run from a terminal here as the loop drives it: what
//! [`Over`] answers each thing [`Joining`] asks, the sessions its
//! node lists for it ([`listed_by`]), and how far it takes the words
//! its node says reach its session ([`Takes`]).

use std::io;
use std::os::unix::process::ExitStatusExt;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;

use tokio::sync::oneshot;

use super::hung::{hangs_up, hung_up, terminal_has_hung_up, terminal_hung_up};
use super::keys::typed;
use super::listed::{led_on, reached_now};
use super::over::{Over, Stopped, no_words, started};
use super::terminal::{keys_come_as_typed, sets_unasked, terminal_put_back};
use super::{
    ASKED_WITHIN, DROPPED, HUNG_UP, Hearing, INTERRUPTED, Joining, Led, Lost, RESET, Still, Target,
    still,
};
use crate::client::Client;
use crate::hold;
use crate::record::Session;
use crate::wire::{Request, Response};

/// What a join says as a try begins that runs other words than the
/// last did, this machine's node having said them since.
const BY_THE_NODES_WORDS: &str = "Joining by the node's words of now.";

/// What a join says where the node's words of now name `program`,
/// which can't be started here for `error`.
fn unstarted_line(program: &str, error: &io::Error) -> String {
    format!("{program} can't be started here ({error}), so this join runs the words it ran last.")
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
