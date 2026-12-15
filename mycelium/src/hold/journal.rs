//! Where a holder says how each run of its program ended, so a program
//! that dies is never gone in silence. A held program's terminal is the
//! holder's own, and a window it showed in may have closed long before,
//! so what it said last can be read nowhere else. Forty pi sessions ended
//! within minutes of each other one night with no trace in either
//! journal, and why took an hour to find (2026-11-11).
//!
//! On a machine with systemd's journal, each end is an entry of its own,
//! with the fields `systemd` itself gives a unit's end (`EXIT_CODE`,
//! `EXIT_STATUS`) beside the hold's; elsewhere, or when the journal
//! won't take it, it is a line on the holder's standard error, which a
//! node's holder shares with the node, so it lands on the node's log.
//!
//! Long because its tests, over half of it, each fill or read a socket
//! of their own to hold a bound or a wait by.

use std::io;
use std::os::unix::net::UnixDatagram;
use std::os::unix::process::ExitStatusExt;
use std::path::{Path, PathBuf};
use std::process::ExitStatus;
use std::time::Duration;

use super::holder::{PARKED, RELEASED, UNASKED, UNASKED_BELOW, UNASKED_SIGNAL};

/// Where the journal takes entries in its own form.
const JOURNAL_SOCKET: &str = "/run/systemd/journal/socket";

/// How one run of a held program ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum How {
    /// It exited with this code.
    Exited(i32),
    /// It parked, to start again once woken.
    Parked,
    /// It exited as one that parks does with its wake already
    /// written, as a pi following a newly laid harness leaves it, so
    /// its holder starts it again at once and it stands parked only
    /// if that start fails. Its holder says so, since its exit alone
    /// reads as a park's. The holder sees that a wake stood, not who
    /// wrote it: one a steer or a link wrote reads the same, whenever
    /// in the run it landed.
    Again,
    /// It quit though nobody asked it to, by its own code or, as a pi
    /// whose exit a name lookup held does, by [`UNASKED_SIGNAL`], and is
    /// started again unless it has quit so too often.
    Unasked {
        /// Whether it quit so by the signal rather than its code.
        by_signal: bool,
    },
    /// It quit unasked by that signal below a first process of its own,
    /// as a worker's session runs, which said so by its own exit
    /// ([`UNASKED_BELOW`]): started again as the others are. Read from
    /// its exit alone, as they are, so a run that said it parks or was
    /// asked to end, and ended so, is journalled the same.
    UnaskedBelow,
    /// A signal ended it, leaving a core or not.
    Killed {
        /// The signal's number.
        signal: i32,
        /// Whether it left a core.
        core: bool,
    },
}

impl How {
    /// How a run that ended as `status` ended.
    #[must_use]
    pub fn of(status: ExitStatus) -> Self {
        match (status.code(), status.signal()) {
            (Some(PARKED), _) => Self::Parked,
            (Some(UNASKED), _) => Self::Unasked { by_signal: false },
            (None, Some(UNASKED_SIGNAL)) => Self::Unasked { by_signal: true },
            (Some(UNASKED_BELOW), _) => Self::UnaskedBelow,
            (Some(code), _) => Self::Exited(code),
            (None, signal) => Self::Killed {
                signal: signal.unwrap_or_default(),
                core: status.core_dumped(),
            },
        }
    }
}

/// One run of a held program ending, as its holder says it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ended {
    /// The hold's id.
    pub id: String,
    /// The realm it is held in.
    pub realm: String,
    /// The run's process.
    pub pid: u32,
    /// The program that ran, as it was named.
    pub program: String,
    /// How it ended.
    pub how: How,
}

impl Ended {
    /// What it says, in a line, each name kept to it, so none can end
    /// its entry's `MESSAGE` and start a field of its own.
    #[must_use]
    pub fn line(&self) -> String {
        let how = match self.how {
            How::Exited(code) => format!("exited {code}"),
            How::Parked => format!("parked (exit {PARKED})"),
            How::Again => {
                format!("quit with its wake written, to start again at once (exit {PARKED})")
            }
            How::Unasked { by_signal: false } => format!("quit unasked (exit {UNASKED})"),
            How::Unasked { by_signal: true } => format!(
                "quit unasked (signal {UNASKED_SIGNAL}, {})",
                signal_name(UNASKED_SIGNAL)
            ),
            // The exit its holder saw, and the signal it stands for.
            How::UnaskedBelow => format!(
                "quit unasked (exit {UNASKED_BELOW}, as a first process says signal \
                 {UNASKED_SIGNAL}, {})",
                signal_name(UNASKED_SIGNAL)
            ),
            How::Killed { signal, core } => format!(
                "was killed by signal {signal} ({}){}",
                signal_name(signal),
                if core { ", leaving a core" } else { "" }
            ),
        };
        format!(
            "held {} in {}: {} (pid {}) {how}",
            one_line(&self.id),
            one_line(&self.realm),
            one_line(&self.program),
            self.pid
        )
    }

    /// Its entry in the journal's own form: one field a line, in the
    /// words `systemd` gives a unit's end, warning of a failure and
    /// erring on a signal. A viewer's attach whose host released its
    /// conversation ([`RELEASED`]) ended as asked, so it is no failure.
    #[must_use]
    pub fn entry(&self) -> String {
        let fine = |code| code == 0 || code == i32::from(RELEASED);
        let (code, status, priority) = match self.how {
            How::Exited(code) => ("exited", code.to_string(), if fine(code) { 6 } else { 4 }),
            How::Parked | How::Again => ("exited", PARKED.to_string(), 6),
            // A program quitting unasked gave up on something, so it warns,
            // whether or not it is started again.
            How::Unasked { by_signal: false } => ("exited", UNASKED.to_string(), 4),
            How::Unasked { by_signal: true } => {
                ("killed", signal_name(UNASKED_SIGNAL).to_owned(), 4)
            }
            How::UnaskedBelow => ("exited", UNASKED_BELOW.to_string(), 4),
            How::Killed { signal, core } => (
                if core { "dumped" } else { "killed" },
                signal_name(signal).to_owned(),
                3,
            ),
        };
        [
            ("MESSAGE", self.line()),
            ("PRIORITY", priority.to_string()),
            ("SYSLOG_IDENTIFIER", "mycelium".to_owned()),
            ("MYCELIUM_HELD", one_line(&self.id)),
            ("MYCELIUM_REALM", one_line(&self.realm)),
            ("MYCELIUM_PROGRAM", one_line(&self.program)),
            ("MYCELIUM_PROGRAM_PID", self.pid.to_string()),
            ("EXIT_CODE", code.to_owned()),
            ("EXIT_STATUS", status),
        ]
        .iter()
        .flat_map(|(field, value)| [*field, "=", value.as_str(), "\n"])
        .collect()
    }
}

/// A held program parked for quitting unasked too often, rather than
/// started again: said apart from its run's end, which reads as any
/// unasked quit's, since a terminal's holder has no log but the journal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TooOften {
    /// The hold's id.
    pub id: String,
    /// The realm it is held in.
    pub realm: String,
    /// The program that ran, as it was named.
    pub program: String,
    /// How many times it quit unasked, this last included.
    pub quits: usize,
    /// Within how long.
    pub within: Duration,
}

impl TooOften {
    /// What it says, in a line.
    #[must_use]
    pub fn line(&self) -> String {
        format!(
            "held {} in {}: {} quit unasked {} times within {} s, so it is parked until a \
             key in its window starts it",
            self.id,
            self.realm,
            one_line(&self.program),
            self.quits,
            self.within.as_secs()
        )
    }

    /// Its entry in the journal's own form, warning, since a program left
    /// parked by its own quits needs someone to look.
    #[must_use]
    pub fn entry(&self) -> String {
        [
            ("MESSAGE", self.line()),
            ("PRIORITY", "4".to_owned()),
            ("SYSLOG_IDENTIFIER", "mycelium".to_owned()),
            ("MYCELIUM_HELD", one_line(&self.id)),
            ("MYCELIUM_REALM", one_line(&self.realm)),
            ("MYCELIUM_PROGRAM", one_line(&self.program)),
            ("MYCELIUM_PARKED", "too-often".to_owned()),
        ]
        .iter()
        .flat_map(|(field, value)| [*field, "=", value.as_str(), "\n"])
        .collect()
    }
}

/// How many characters of a broken attach's session, and of its fault's
/// words, an entry keeps: one is the command's own word and the other
/// an error's, neither chosen here, and the journal takes an entry only
/// as one datagram. Its realm and host are kept to as many. So the
/// longest entry is under 40,000 bytes, which a datagram takes: each of
/// the four is said twice, in its field and in the line, and a
/// character escapes to nine bytes at the most.
pub const WORDS_AT_MOST: usize = 512;

/// An attach to a session in a pi host that broke: its join ended in a
/// fault, where a host lets a window go in words of its own. The window
/// said why and may have closed on it, as a launcher's does, so the
/// fault could be read nowhere afterwards (2026-12-10).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Broke {
    /// The realm the host is of.
    pub realm: String,
    /// The pi host it joined through.
    pub host: String,
    /// The session it joined, as the command named it.
    pub session: String,
    /// The fault's words.
    pub why: String,
}

impl Broke {
    /// What it says, in a line, each word kept to it ([`kept`]).
    #[must_use]
    pub fn line(&self) -> String {
        format!(
            "attach to {} through the pi host {} of {} broke: {}",
            kept(&self.session),
            kept(&self.host),
            kept(&self.realm),
            kept(&self.why)
        )
    }

    /// Its entry in the journal's own form, erring, since the window
    /// shows nothing of the session it was opened for; each of its
    /// words a field of its own, so a search finds every attach that
    /// broke on one host, or for one session.
    #[must_use]
    pub fn entry(&self) -> String {
        [
            ("MESSAGE", self.line()),
            ("PRIORITY", "3".to_owned()),
            ("SYSLOG_IDENTIFIER", "mycelium".to_owned()),
            ("MYCELIUM_REALM", kept(&self.realm)),
            ("MYCELIUM_HOST", kept(&self.host)),
            ("MYCELIUM_SESSION", kept(&self.session)),
            ("MYCELIUM_BROKE", kept(&self.why)),
        ]
        .iter()
        .flat_map(|(field, value)| [*field, "=", value.as_str(), "\n"])
        .collect()
    }
}

/// `text` as an entry of a broken attach keeps it: whole where it is at
/// most [`WORDS_AT_MOST`] characters, and else its opening with how
/// many more there were; then each control and format character
/// escaped, as a line of the log is ([`crate::lines::tell`]), a line
/// break among them. Escaped rather than made a space, as a held
/// program's name is ([`one_line`]), since these words are read to
/// learn what went wrong, and a control left in a value is one its
/// reader's terminal may obey. Cut first, so the count is of the
/// characters the words had and no escape is cut in two.
fn kept(text: &str) -> String {
    let all = text.chars().count();
    if all <= WORDS_AT_MOST {
        return crate::declared::controls_escaped(text);
    }
    let opening: String = text.chars().take(WORDS_AT_MOST).collect();
    format!(
        "{} (and {} more characters)",
        crate::declared::controls_escaped(&opening),
        all - WORDS_AT_MOST
    )
}

/// `text` with no line breaks, which the journal's simple form can't
/// hold in a value.
fn one_line(text: &str) -> String {
    text.replace(['\n', '\r'], " ")
}

/// A signal's name as `kill -l` says it, for those a program is likeliest
/// to end by, or a question mark.
fn signal_name(signal: i32) -> &'static str {
    // Their numbers differ between Linux and macOS, so they come from
    // the system's own.
    const USR1: i32 = rustix::process::Signal::USR1.as_raw();
    const USR2: i32 = rustix::process::Signal::USR2.as_raw();
    match signal {
        1 => "HUP",
        2 => "INT",
        3 => "QUIT",
        4 => "ILL",
        6 => "ABRT",
        7 => "BUS",
        8 => "FPE",
        9 => "KILL",
        11 => "SEGV",
        13 => "PIPE",
        14 => "ALRM",
        15 => "TERM",
        USR1 => "USR1",
        USR2 => "USR2",
        _ => "?",
    }
}

/// Where a holder says how each run of its program ended.
pub trait Journal: Send + Sync {
    /// Says `ended`.
    fn ended(&self, ended: &Ended);

    /// Says the program was parked for quitting unasked too often.
    fn too_often(&self, parked: &TooOften);
}

/// The machine's journal, or the holder's standard error where there is
/// none.
#[derive(Debug, Clone)]
pub struct SystemJournal {
    socket: PathBuf,
}

impl SystemJournal {
    /// The machine's own journal.
    #[must_use]
    pub fn here() -> Self {
        Self::at(Path::new(JOURNAL_SOCKET))
    }

    /// A journal taking entries on `socket`.
    #[must_use]
    pub fn at(socket: &Path) -> Self {
        Self {
            socket: socket.to_owned(),
        }
    }

    /// Says an attach to a session in a pi host broke. No holder says
    /// it, so it is no part of [`Journal`], which each holder's
    /// stand-in would have to learn. Where the journal won't take it
    /// at once, as on a machine with none or where its socket is
    /// full, nothing more is said: the attach's own window is told the
    /// fault as its command ends, as no end of a held program is, so
    /// standard error would be told it a second time. It is sent
    /// without waiting, as a holder's entries are not: the fault is
    /// returned to the window only after this, and a journal that
    /// reads nothing would else hold the window's line back with it.
    pub fn broke(&self, broke: &Broke) {
        let _ = self.send_unwaited(&broke.entry());
    }

    /// Sends `entry` where the journal takes it now, and fails where
    /// it would have to wait.
    fn send_unwaited(&self, entry: &str) -> io::Result<()> {
        let unwaited = UnixDatagram::unbound()?;
        unwaited.set_nonblocking(true)?;
        unwaited.send_to(entry.as_bytes(), &self.socket).map(drop)
    }

    fn send(&self, entry: &str) -> io::Result<()> {
        UnixDatagram::unbound()?
            .send_to(entry.as_bytes(), &self.socket)
            .map(drop)
    }
}

impl Journal for SystemJournal {
    fn ended(&self, ended: &Ended) {
        if self.send(&ended.entry()).is_err() {
            // Nothing is left to say it to when even standard error is
            // gone. Said in one write, as the holder's own lines are
            // (holder.rs's logs), so another holder's can't split it.
            crate::lines::tell(said_instead(ended).trim_end_matches('\n'));
        }
    }

    fn too_often(&self, parked: &TooOften) {
        if self.send(&parked.entry()).is_err() {
            // As with an end, standard error is all that's left.
            said!("mycelium: {}", parked.line());
        }
    }
}

/// What standard error is told of `ended` when the journal can't be:
/// its line, with its line end, escaped so no control in the program's
/// words reaches whoever reads the log. Escaped as text, not as bytes as
/// the holder's quotes of a program's output are, as a line is text
/// whose printable letters read as themselves.
fn said_instead(ended: &Ended) -> String {
    format!("mycelium: {}\n", ended.line().escape_debug())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ended(how: How) -> Ended {
        Ended {
            id: "trial1".to_owned(),
            realm: "harbour".to_owned(),
            pid: 42,
            program: "pi".to_owned(),
            how,
        }
    }

    // A worker's session runs below a first process of its own, which
    // ends with 128 and the number of the signal that ended its pi: the
    // journal said such a quit as an exit like any other.
    #[test]
    fn a_quit_unasked_that_a_first_process_says_names_its_code_and_signal() {
        let below = 128 + UNASKED_SIGNAL;
        let said = ended(How::of(ExitStatus::from_raw(below << 8)));
        let line = said.line();
        assert!(
            line.contains(&format!("quit unasked (exit {below}, "))
                && line.ends_with(&format!("signal {UNASKED_SIGNAL}, USR2)")),
            "it says what its holder saw and the signal that may mean: {line}"
        );
        let entry = said.entry();
        assert!(
            entry.contains(&format!("EXIT_CODE=exited\nEXIT_STATUS={below}\n"))
                && entry.contains("PRIORITY=4\n"),
            "and warns still, in the words of an exit, which it was: {entry}"
        );
        let other = 128 + rustix::process::Signal::USR1.as_raw();
        assert_eq!(
            How::of(ExitStatus::from_raw(other << 8)),
            How::Exited(other),
            "another signal's number is an exit as any is"
        );
    }

    #[test]
    fn a_park_for_quitting_too_often_warns_naming_its_bound_and_what_wakes_it() {
        let parked = TooOften {
            id: "trial1".to_owned(),
            realm: "harbour".to_owned(),
            program: "pi\n--session tern".to_owned(),
            quits: 4,
            within: Duration::from_secs(60),
        };
        let entry = parked.entry();
        assert!(
            entry.contains("PRIORITY=4\n") && entry.contains("MYCELIUM_PARKED=too-often\n"),
            "it warns, marked as this park: {entry:?}"
        );
        assert!(
            entry.contains(
                "MESSAGE=held trial1 in harbour: pi --session tern quit unasked 4 times \
                 within 60 s, so it is parked until a key in its window starts it\n"
            ),
            "its line says the bound and the key, on one line: {entry:?}"
        );
    }

    #[test]
    fn each_end_is_said_in_the_words_systemd_gives_a_units_end() {
        let killed = ended(How::Killed {
            signal: 9,
            core: false,
        });
        assert_eq!(
            killed.line(),
            "held trial1 in harbour: pi (pid 42) was killed by signal 9 (KILL)",
            "a kill says its signal by name"
        );
        let entry = killed.entry();
        for field in [
            "PRIORITY=3\n",
            "EXIT_CODE=killed\n",
            "EXIT_STATUS=KILL\n",
            "MYCELIUM_HELD=trial1\n",
            "MYCELIUM_PROGRAM_PID=42\n",
        ] {
            assert!(entry.contains(field), "{field:?} in {entry:?}");
        }
        assert!(
            ended(How::Exited(3)).entry().contains("PRIORITY=6\n"),
            "a released viewer is no failure"
        );
        let failed = ended(How::Exited(1)).entry();
        assert!(
            failed.contains("EXIT_CODE=exited\nEXIT_STATUS=1\n") && failed.contains("PRIORITY=4\n"),
            "a failure warns: {failed:?}"
        );
        assert!(
            ended(How::Parked).line().ends_with("parked (exit 75)"),
            "a park says it parked"
        );
        let again = ended(How::Again).entry();
        assert!(
            again.contains("EXIT_CODE=exited\nEXIT_STATUS=75\n") && again.contains("PRIORITY=6\n"),
            "a start made again at once is the exit a park is, and no failure"
        );
        let unasked = ended(How::of(ExitStatus::from_raw(UNASKED << 8)));
        assert!(
            unasked.line().ends_with("quit unasked (exit 79)")
                && unasked.entry().contains("EXIT_STATUS=79\n")
                && unasked.entry().contains("PRIORITY=4\n"),
            "an unasked quit says so, and warns"
        );
        let signalled = ended(How::of(ExitStatus::from_raw(UNASKED_SIGNAL)));
        assert!(
            signalled
                .line()
                .ends_with(&format!("quit unasked (signal {UNASKED_SIGNAL}, USR2)")),
            "one quitting so by its signal says so too: {}",
            signalled.line()
        );
        assert!(
            signalled
                .entry()
                .contains("EXIT_CODE=killed\nEXIT_STATUS=USR2\n")
                && signalled.entry().contains("PRIORITY=4\n"),
            "and warns as the code does, not erring as a kill: {}",
            signalled.entry()
        );
        assert_eq!(
            How::of(ExitStatus::from_raw(rustix::process::Signal::USR1.as_raw())),
            How::Killed {
                signal: rustix::process::Signal::USR1.as_raw(),
                core: false
            },
            "another signal is a kill"
        );
        let dumped = ended(How::Killed {
            signal: 11,
            core: true,
        });
        assert!(
            dumped
                .entry()
                .contains("EXIT_CODE=dumped\nEXIT_STATUS=SEGV\n"),
            "a core is said: {}",
            dumped.entry()
        );
        let odd = Ended {
            program: "pi\nrm".to_owned(),
            ..ended(How::Exited(0))
        };
        assert!(
            odd.entry().contains("MYCELIUM_PROGRAM=pi rm\n"),
            "a value keeps to its line: {}",
            odd.entry()
        );
        let named = Ended {
            id: "trial1\nPRIORITY=0".to_owned(),
            realm: "harbour\rX".to_owned(),
            ..ended(How::Exited(0))
        };
        assert!(
            named
                .entry()
                .starts_with("MESSAGE=held trial1 PRIORITY=0 in harbour X: pi (pid 42)"),
            "a name keeps to the message's line: {}",
            named.entry()
        );
    }

    // The council after the line was first said (000079): a holder
    // sees that a wake stood as its program quit, never who wrote it,
    // and the line said the program quit meaning to start again. A
    // steer or a link's wake that lands as a session parks stands
    // there too, so the line says only what the holder saw.
    #[test]
    fn a_start_made_again_at_once_says_only_what_its_holder_saw() {
        let line = ended(How::Again).line();
        assert!(
            line.ends_with("quit with its wake written, to start again at once (exit 75)"),
            "{line:?}"
        );
    }

    #[test]
    fn standard_error_is_told_an_end_escaped_in_one_line() {
        let odd = Ended {
            program: "pi\x1b]0;caught\x07 \u{e9}".to_owned(),
            ..ended(How::Exited(1))
        };
        assert_eq!(
            said_instead(&odd),
            "mycelium: held trial1 in harbour: pi\\u{1b}]0;caught\\u{7} \u{e9} (pid 42) exited 1\n",
            "its controls escaped, its letters as they are, its line end with it"
        );
    }

    /// A stand-in journal listening at `socket`, read for five
    /// seconds at most: an entry its socket didn't take is dropped
    /// or said elsewhere, so a case that waited on it without end
    /// would hang where it should fail saying none came.
    fn listening(socket: &Path) -> UnixDatagram {
        let journal = UnixDatagram::bind(socket).expect("a journal listening");
        journal
            .set_read_timeout(Some(Duration::from_secs(5)))
            .expect("a journal read within a bound");
        journal
    }

    #[test]
    fn an_end_reaches_the_journal_as_one_entry() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let socket = dir.path().join("journal");
        let journal = listening(&socket);
        SystemJournal::at(&socket).ended(&ended(How::Exited(3)));
        let mut said = vec![0; 4096];
        let read = journal.recv(&mut said).expect("an entry");
        let entry = String::from_utf8_lossy(&said[..read]);
        assert_eq!(
            entry,
            ended(How::Exited(3)).entry(),
            "the whole entry, in one datagram"
        );
    }

    fn broke(session: &str, why: &str) -> Broke {
        Broke {
            realm: "harbour".to_owned(),
            host: "harbour-attended".to_owned(),
            session: session.to_owned(),
            why: why.to_owned(),
        }
    }

    // A hosted seat's window failed as it joined, and only the window
    // said why: it closed, and the machine's journal held no word of it
    // (10 December 2026). The session is the command's own word and the
    // fault an error's, so neither may end its field's line and start a
    // field of its own, nor carry a control to whoever reads the entry.
    #[test]
    fn a_broken_attach_is_an_entry_whose_words_each_keep_to_one_line() {
        let entry = broke(
            "tern\nPRIORITY=0",
            "unexpected end of file\r\nMYCELIUM_HELD=x \x1b]0;caught\x07 \u{e9}",
        )
        .entry();
        assert_eq!(
            entry,
            "MESSAGE=attach to tern\\nPRIORITY=0 through the pi host harbour-attended of \
             harbour broke: unexpected end of file\\r\\nMYCELIUM_HELD=x \
             \\u{1b}]0;caught\\u{7} \u{e9}\n\
             PRIORITY=3\n\
             SYSLOG_IDENTIFIER=mycelium\n\
             MYCELIUM_REALM=harbour\n\
             MYCELIUM_HOST=harbour-attended\n\
             MYCELIUM_SESSION=tern\\nPRIORITY=0\n\
             MYCELIUM_BROKE=unexpected end of file\\r\\nMYCELIUM_HELD=x \
             \\u{1b}]0;caught\\u{7} \u{e9}\n",
            "it errs, each word a field of its own, its controls escaped and its \
             letters as they are"
        );
    }

    #[test]
    fn a_broken_attach_keeps_the_opening_of_long_words_and_says_how_many_more() {
        let long = "\u{e9}".repeat(WORDS_AT_MOST + 7);
        let opening = "\u{e9}".repeat(WORDS_AT_MOST);
        let entry = broke(&long, &long).entry();
        for field in ["MYCELIUM_SESSION", "MYCELIUM_BROKE"] {
            assert!(
                entry.contains(&format!("{field}={opening} (and 7 more characters)\n")),
                "{field} is cut by characters, saying so: {entry:?}"
            );
        }
        let whole = "\u{e9}".repeat(WORDS_AT_MOST);
        assert!(
            broke("tern", &whole)
                .entry()
                .ends_with(&format!("MYCELIUM_BROKE={whole}\n")),
            "words of the length kept are whole"
        );
        let edge = "a".repeat(WORDS_AT_MOST - 1);
        assert!(
            broke("tern", &format!("{edge}\n"))
                .entry()
                .ends_with(&format!("MYCELIUM_BROKE={edge}\\n\n")),
            "a control at the cut is counted as the one character it was"
        );
    }

    #[test]
    fn a_broken_attach_reaches_the_journal_as_one_entry() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let socket = dir.path().join("journal");
        let journal = listening(&socket);
        let broke = broke("tern", "Connection reset by peer (os error 104)");
        SystemJournal::at(&socket).broke(&broke);
        let mut said = vec![0; 4096];
        let read = journal.recv(&mut said).expect("an entry");
        assert_eq!(
            String::from_utf8_lossy(&said[..read]),
            broke.entry(),
            "the whole entry, in one datagram"
        );
        journal
            .set_nonblocking(true)
            .expect("a journal that says when it holds no more");
        assert_eq!(
            journal.recv(&mut said).map_err(|none| none.kind()),
            Err(io::ErrorKind::WouldBlock),
            "and no second one"
        );
    }

    // The attach's own window has said the fault by then, which no end
    // of a held program has, so standard error isn't told it a second
    // time, and the attach ends as it would have.
    #[test]
    fn a_broken_attach_the_journal_wont_take_is_said_nowhere_else() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        SystemJournal::at(&dir.path().join("none")).broke(&broke("tern", "reset"));
        assert_eq!(
            crate::lines::written(),
            Vec::<Vec<u8>>::new(),
            "no line of the log, said or told"
        );
    }

    // A keeper's row on the cases above: the controls they lay are a
    // line feed, a return, an escape and a bell. The note on what is
    // kept says each format character too, and the separators that
    // break a line though no control: none was laid.
    #[test]
    fn a_broken_attach_has_each_format_character_and_line_separator_escaped() {
        let entry = broke(
            "tern",
            "left\u{202e}right\u{200b} \u{85}\u{2028}\u{2029}end",
        )
        .entry();
        assert!(
            entry.ends_with(
                "MYCELIUM_BROKE=left\\u{202e}right\\u{200b} \\u{85}\\u{2028}\\u{2029}end\n"
            ),
            "one that turns the line, one unseen, and each that breaks it: {entry:?}"
        );
        assert_eq!(entry.lines().count(), 7, "a field a line: {entry:?}");
    }

    // The same keeper's row: the cut was cased for the session and the
    // fault's words alone, not for the realm, the host or the line
    // that holds all four.
    #[test]
    fn a_broken_attach_cuts_its_realm_and_host_too_and_its_line_holds_each_as_cut() {
        let long = "\u{e9}".repeat(WORDS_AT_MOST + 7);
        let cut = format!("{} (and 7 more characters)", "\u{e9}".repeat(WORDS_AT_MOST));
        let entry = Broke {
            realm: long.clone(),
            host: long.clone(),
            session: long.clone(),
            why: long,
        }
        .entry();
        for field in ["MYCELIUM_REALM", "MYCELIUM_HOST"] {
            assert!(
                entry.contains(&format!("\n{field}={cut}\n")),
                "{field} is cut as the others are: {entry:?}"
            );
        }
        assert!(
            entry.starts_with(&format!(
                "MESSAGE=attach to {cut} through the pi host {cut} of {cut} broke: {cut}\n"
            )),
            "and the line says each as its field does: {entry:?}"
        );
    }

    // The same row: that no escape is cut in two, and that what lies
    // past the cut is counted and not said, stood on how the cut is
    // written and on no case.
    #[test]
    fn a_broken_attach_says_nothing_of_what_lies_past_its_cut_but_its_count() {
        let kept = "a".repeat(WORDS_AT_MOST);
        assert!(
            broke("tern", &format!("{kept}\n\x1b]0;caught\x07"))
                .entry()
                .ends_with(&format!("MYCELIUM_BROKE={kept} (and 12 more characters)\n")),
            "controls past the cut are counted as the characters they were"
        );
        let edge = "a".repeat(WORDS_AT_MOST - 1);
        assert!(
            broke("tern", &format!("{edge}\n\x1b"))
                .entry()
                .ends_with(&format!(
                    "MYCELIUM_BROKE={edge}\\n (and 1 more characters)\n"
                )),
            "one at the cut is escaped whole, the next left out"
        );
    }

    // Three keepers' row: the longest entry the cut allows was summed
    // by a reader and sent by no case, and one a datagram won't take is
    // dropped unsaid. Each word here is as long as is kept, of a
    // character that escapes to the most bytes any does, nine.
    // Linux's alone: the journal's path and the room one of its
    // datagrams has are Linux's. A Mac has neither: every send there
    // falls to standard error in words, and its kernel takes no
    // datagram this long on a socket of the case's own.
    #[cfg(target_os = "linux")]
    #[test]
    fn the_longest_broken_attach_reaches_the_journal_in_one_datagram() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let socket = dir.path().join("journal");
        let journal = listening(&socket);
        let longest = "\u{e0001}".repeat(WORDS_AT_MOST + 1_000_000);
        let broke = Broke {
            realm: longest.clone(),
            host: longest.clone(),
            session: longest.clone(),
            why: longest,
        };
        let entry = broke.entry();
        assert!(
            (8 * 9 * WORDS_AT_MOST..40_000).contains(&entry.len()),
            "each word twice at nine bytes a character, and little more: {}",
            entry.len()
        );
        SystemJournal::at(&socket).broke(&broke);
        let mut said = vec![0; 2 * entry.len()];
        let read = journal.recv(&mut said).expect("an entry");
        assert_eq!(
            String::from_utf8_lossy(&said[..read]),
            entry,
            "whole, in one datagram"
        );
    }

    // A keeper's row: the entry was sent as a holder's are, on a socket
    // that waits, and before the fault is returned, so a journal whose
    // socket is full and whose reader is stuck held the window's own
    // line back, where before the window showed the fault at once.
    #[test]
    fn a_broken_attach_is_not_held_by_a_journal_that_reads_nothing() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let socket = dir.path().join("journal");
        let journal = UnixDatagram::bind(&socket).expect("a journal listening");
        // A sender stops at what it may itself have unread, well before
        // the journal holds all it will, so the journal is full only once
        // a sender that has sent nothing is turned away.
        let mut fillers = Vec::new();
        let mut count = 0;
        loop {
            let filler = UnixDatagram::unbound().expect("a socket to fill it by");
            filler
                .set_nonblocking(true)
                .expect("a filler that stops where it would wait");
            let before = count;
            while filler.send_to(&[b'x'; 1024], &socket).is_ok() {
                count += 1;
                assert!(count < 1_000_000, "a journal that reads nothing fills");
            }
            fillers.push(filler);
            if count == before {
                break;
            }
        }
        let (done, ended) = std::sync::mpsc::channel();
        let full = SystemJournal::at(&socket);
        let sender = std::thread::spawn(move || {
            full.broke(&broke("tern", "reset"));
            let _ = done.send(());
        });
        let came_back = ended.recv_timeout(Duration::from_secs(5));
        // A sender that waits is let go, so its thread ends either way.
        journal
            .set_nonblocking(true)
            .expect("a journal that says when it holds no more");
        let mut entry = vec![0; 4096];
        while !sender.is_finished() {
            let _ = journal.recv(&mut entry);
            std::thread::yield_now();
        }
        sender.join().expect("a sender that ends");
        // Held till here, so nothing they sent left the journal early.
        drop(fillers);
        assert_eq!(
            came_back,
            Ok(()),
            "it came back at once, the journal having taken {count} and no more"
        );
    }
}
