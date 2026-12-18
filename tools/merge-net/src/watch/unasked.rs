//! A machine that can't ask nix.
//!
//! The net builds a check by asking the nix store on its own machine,
//! through the daemon's socket. On 18 December that machine had no
//! daemon from 14:47:41 to 14:54:16Z. Every run that began in those
//! minutes ended with exit 1, and last on nix's own line that it
//! couldn't connect to the socket: "Connection refused". The net kept
//! 52 of them as failures, named two merges as having broken checks
//! they hadn't, called a main not green, and let checks go unrun
//! where they had "last failed".
//!
//! Such a run built nothing and says nothing of its check. `world.rs`
//! reads it as it reads one the store here shut out (`built.rs`): no
//! failure, no record, and sent again. And since every run on the
//! machine ends so until its daemon is back, a run sent again two
//! minutes on would spend its sends inside the outage, so the run
//! waits here until `nix store info` answers. The net says once when
//! its machine stopped answering, once more should that last half an
//! hour, for the machine's keeper to act on, and once when nix
//! answers again. An outage that has lasted half an hour is told as
//! a finding too (`unwatched.rs`), once, since no round watches main
//! while its runs wait and the log alone reaches no session.
//!
//! The words are nix's own, as nix 2.35 says them: of a socket no
//! daemon listens at, and of one that isn't there. Another reason, as
//! a socket the net's user may not open, is a machine set up wrong,
//! which no wait mends, and isn't read. A line saying a build failed
//! outranks the words, as it outranks a store that shut a run out:
//! that run got in, and its failure is the check's.
//!
//! A line that reads so while `nix store info` answers was said of
//! another store, or of a daemon already back: nothing is said of an
//! outage, and the run is sent again by its count as before.

use std::sync::{Mutex, MutexGuard, PoisonError};

/// How nix's own line begins when it can't reach a store's socket.
const NO_SOCKET: &str = "error: cannot connect to socket at '";

/// How that line ends where no daemon listens at the socket, and where
/// the socket isn't there.
const AWAY: [&str; 2] = ["': Connection refused", "': No such file or directory"];

/// How many seconds pass between a waiting run's asks of nix.
const ASKS_EVERY: u64 = 15;

/// How many seconds nix goes unanswering before the net says it once
/// more, in words the machine's keeper acts on.
const LONG: u64 = 30 * 60;

/// How the store here kept a run that ended on those words from
/// building, as the net's journal says it after "the nix store here".
pub const WHY: &str = "couldn't be reached at its socket";

/// Whether `line`, with nothing before it, is nix saying that no
/// daemon answers at a store's socket.
pub fn names(line: &str) -> bool {
    line.strip_prefix(NO_SOCKET)
        .is_some_and(|rest| AWAY.iter().any(|end| rest.ends_with(end)))
}

/// Nix's line saying so among the lines a run wrote, where no line
/// says a build failed, which outranks it. Only nix's own lines are
/// read: a build's come with its name before them.
pub fn said(own: impl IntoIterator<Item = impl AsRef<str>>) -> Option<String> {
    let mut said = None;
    for line in own {
        let line = line.as_ref().trim_start();
        if crate::world::FAILED_BUILDS
            .iter()
            .any(|start| line.starts_with(start))
        {
            return None;
        }
        if said.is_none() && names(line) {
            said = Some(line.to_owned());
        }
    }
    said
}

/// A run that ended on nix's line `line`: the commit it ran at, and
/// the log that holds the line.
pub struct Run<'a> {
    pub line: &'a str,
    pub commit: &'a str,
    pub log: &'a std::path::Path,
}

/// What a run that waits for nix asks of the world around it.
pub struct Asking<'a> {
    /// Whether the nix store here answers now.
    pub answers: &'a dyn Fn() -> bool,
    /// Whether nothing needs the run now.
    pub dropped: &'a dyn Fn() -> bool,
    /// Wait this many seconds.
    pub wait: &'a dyn Fn(u64),
    /// The time now, in seconds.
    pub now: &'a dyn Fn() -> u64,
    /// Say a line in the net's log.
    pub say: &'a dyn Fn(&str),
    /// Write the finding of an outage that has lasted long, giving the
    /// head no round watches past.
    pub tell: &'a dyn Fn(&Long) -> Result<String, String>,
}

/// An outage that has lasted [`LONG`] seconds, as it is told: when it
/// began, how many runs wait on it, and the time now.
pub struct Long {
    pub since: u64,
    pub runs: u64,
    pub now: u64,
}

impl Long {
    /// Why no round watches main, as its finding says it.
    pub fn why(&self) -> String {
        format!(
            "this machine has not asked nix since {}: `nix store info` doesn't answer, {} \
             waiting on it, and main is unread since then. It is over once the net's log \
             says 'this machine asks nix again'; until then, ask this machine's keeper to \
             start its nix daemon",
            clock(self.since),
            counted(self.runs)
        )
    }
}

/// How far an outage that has lasted long is told.
#[derive(Clone, Copy)]
enum Told {
    /// It hasn't lasted long, so nothing more is said of it.
    NotYet,
    /// The log says it has, and its finding isn't written; whether the
    /// log says that as well.
    Said { unwritten_said: bool },
    /// The log says it has, and its finding is written.
    Written,
}

/// The time a machine stopped answering, the runs that ended unasked
/// since, and how far it is told as one that has lasted long.
struct Outage {
    since: u64,
    runs: u64,
    told: Told,
}

/// The outage a net's machine is in, if any: one for every run of the
/// net, so each line is said once however many runs wait.
pub struct Away(Mutex<Option<Outage>>);

impl Away {
    pub const fn new() -> Self {
        Self(Mutex::new(None))
    }

    fn outage(&self) -> MutexGuard<'_, Option<Outage>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Wait, for `run`, until the nix store here answers or nothing
    /// needs the run, saying when the machine stopped answering, that
    /// it has for long, and when it answers again, each once for all
    /// the runs that wait. A store that answers at once is waited for
    /// by no one. Where another run's ask ended the outage and this
    /// run's next finds nix away again, it begins the next outage, so
    /// no run waits on one that was never said.
    pub fn rested(&self, run: &Run<'_>, asking: &Asking<'_>) {
        let mut waiting = false;
        loop {
            if (asking.answers)() {
                self.answered(asking);
                return;
            }
            if waiting && self.outage().is_some() {
                self.lasted(asking);
            } else {
                self.joined(run, asking);
                waiting = true;
            }
            if (asking.dropped)() {
                return;
            }
            (asking.wait)(ASKS_EVERY);
        }
    }

    /// Count `run` in the outage, beginning one, and saying so, where
    /// none stands. The time said is when the net saw a run end so,
    /// which is after the daemon stopped.
    fn joined(&self, run: &Run<'_>, asking: &Asking<'_>) {
        let mut outage = self.outage();
        if let Some(outage) = outage.as_mut() {
            outage.runs += 1;
            return;
        }
        let since = (asking.now)();
        *outage = Some(Outage {
            since,
            runs: 1,
            told: Told::NotYet,
        });
        drop(outage);
        (asking.say)(&format!(
            "this machine can't ask nix, seen since {}: a run at {} ended on nix's own line \
             `{}`, which {} holds, and `nix store info` doesn't answer. A run that ends so \
             is not run and counts as no failure: each waits, and is sent again once nix \
             answers. Where it goes on, ask this machine's keeper to start its nix daemon",
            clock(since),
            run.commit.get(..12).unwrap_or(run.commit),
            run.line,
            run.log.display()
        ));
    }

    /// Say, once, that the outage has lasted `LONG` seconds, where it
    /// has, and tell it as a finding, once. A finding that couldn't be
    /// written is said so once, and tried at each ask after. The
    /// outage is held throughout, so that of the runs asking at once
    /// one alone says and tells it.
    fn lasted(&self, asking: &Asking<'_>) {
        let now = (asking.now)();
        let mut outage = self.outage();
        let Some(outage) = outage
            .as_mut()
            .filter(|outage| now.saturating_sub(outage.since) >= LONG)
        else {
            return;
        };
        let (since, runs) = (outage.since, outage.runs);
        if matches!(outage.told, Told::NotYet) {
            (asking.say)(&format!(
                "this machine has not asked nix since {}, {} minutes now: `nix store info` \
                 still doesn't answer, {} waiting on it, and main is unread since then. The \
                 net goes on waiting; ask this machine's keeper to start its nix daemon",
                clock(since),
                now.saturating_sub(since) / 60,
                counted(runs)
            ));
            outage.told = Told::Said {
                unwritten_said: false,
            };
        }
        let Told::Said { unwritten_said } = outage.told else {
            return;
        };
        match (asking.tell)(&Long { since, runs, now }) {
            Ok(passed) => {
                (asking.say)(&format!(
                    "this outage is told as a finding: no round watches main past {passed}"
                ));
                outage.told = Told::Written;
            }
            Err(error) => {
                if !unwritten_said {
                    (asking.say)(&format!(
                        "the finding that says this machine has not asked nix couldn't be \
                         written, so each ask tries again: {error}"
                    ));
                }
                outage.told = Told::Said {
                    unwritten_said: true,
                };
            }
        }
    }

    /// End the outage, where one stands, saying that nix answers again.
    fn answered(&self, asking: &Asking<'_>) {
        let ended = self.outage().take();
        let Some(outage) = ended else {
            return;
        };
        let now = (asking.now)();
        (asking.say)(&format!(
            "this machine asks nix again: `nix store info` answered at {}, {} s after {}; {} \
             ended unasked meanwhile, each sent again and none counted as a failure",
            clock(now),
            now.saturating_sub(outage.since),
            clock(outage.since),
            counted(outage.runs)
        ));
    }
}

/// How many runs `runs` are, in words: "1 run", "2 runs".
fn counted(runs: u64) -> String {
    if runs == 1 {
        "1 run".to_owned()
    } else {
        format!("{runs} runs")
    }
}

/// The time of day `at`, in seconds since 1970, falls on, as
/// `14:47:41Z`.
fn clock(at: u64) -> String {
    let of_day = at % 86_400;
    format!(
        "{:02}:{:02}:{:02}Z",
        of_day / 3_600,
        of_day % 3_600 / 60,
        of_day % 60
    )
}

#[cfg(test)]
mod tests {
    use std::cell::{Cell, RefCell};
    use std::path::Path;

    use super::*;

    /// Nix's own last line of each of the 52 runs of 18 December.
    const REFUSED: &str = "error: cannot connect to socket at \
                           '/nix/var/nix/daemon-socket/socket': Connection refused";

    /// The same of a door's socket that isn't there.
    const GONE: &str = "error: cannot connect to socket at '/run/nix-untrusted/worker.sock': \
                        No such file or directory";

    #[test]
    fn nixs_own_line_of_a_daemon_away_or_a_socket_gone_is_read_and_no_line_like_it() {
        let under_a_trace =
            format!("error:\n       \u{2026} while evaluating\n\n       {REFUSED}\n");
        for log in [
            format!("nix-offload: no builder is lent, so this builds here\n{REFUSED}\n"),
            format!("{GONE}\n"),
            under_a_trace,
        ] {
            let line = said(log.lines());
            assert!(
                line.as_deref() == Some(REFUSED) || line.as_deref() == Some(GONE),
                "a run nix couldn't reach its daemon for wasn't read so, or its line \
                 isn't given whole: {line:?} of {log}"
            );
        }
        for log in [
            // A build's own line comes with its name before it, and a
            // failed build's last lines as nix quotes them.
            format!("a-check> {REFUSED}\n"),
            format!("       > {REFUSED}\n"),
            // A build that ran and failed is the check's, whatever
            // else the run met.
            format!("{REFUSED}\nerror: Cannot build '/nix/store/aaa-a-check.drv'.\n"),
            format!("error: builder for '/nix/store/aaa-a-check.drv' failed\n{REFUSED}\n"),
            format!("       Reason: builder failed with exit code 1.\n{GONE}\n"),
            // Another reason, and words after the reason, aren't read.
            "error: cannot connect to socket at '/s': Permission denied\n".to_owned(),
            format!("{REFUSED} by a rule\n"),
            "error: cannot connect to socket\n".to_owned(),
        ] {
            assert_eq!(
                said(log.lines()),
                None,
                "a run that failed of itself, or that nix said something else of, was \
                 read as one whose machine couldn't ask nix: {log}"
            );
        }
    }

    /// A world whose nix answers as `answers` says, an ask at a time
    /// and then as its last, whose clock goes on by what is waited,
    /// and which needs the run until `dropped_after` waits: what was
    /// said, and how many waits were had. Its first `unwritten`
    /// findings can't be written, and `told` holds each it was asked
    /// to write: since when, of how many runs, and when.
    struct Stood {
        answers: RefCell<Vec<bool>>,
        now: Cell<u64>,
        waits: Cell<u64>,
        dropped_after: u64,
        said: RefCell<Vec<String>>,
        unwritten: usize,
        told: RefCell<Vec<(u64, u64, u64)>>,
    }

    impl Stood {
        /// From 14:47:41Z, as on 18 December.
        fn new(answers: &[bool], dropped_after: u64) -> Self {
            Self {
                answers: RefCell::new(answers.to_vec()),
                now: Cell::new(14 * 3_600 + 47 * 60 + 41),
                waits: Cell::new(0),
                dropped_after,
                said: RefCell::default(),
                unwritten: 0,
                told: RefCell::default(),
            }
        }

        fn rested(&self, away: &Away, commit: &str) {
            let answers = || {
                let mut answers = self.answers.borrow_mut();
                if answers.len() > 1 {
                    answers.remove(0)
                } else {
                    answers[0]
                }
            };
            let wait = |seconds: u64| {
                self.waits.set(self.waits.get() + 1);
                self.now.set(self.now.get() + seconds);
            };
            let tell = |long: &Long| {
                let mut told = self.told.borrow_mut();
                told.push((long.since, long.runs, long.now));
                if told.len() > self.unwritten {
                    Ok("aff744d828ce".to_owned())
                } else {
                    Err("No space left on device".to_owned())
                }
            };
            away.rested(
                &Run {
                    line: REFUSED,
                    commit,
                    log: Path::new("logs/a-check-1.log"),
                },
                &Asking {
                    answers: &answers,
                    dropped: &|| self.waits.get() >= self.dropped_after,
                    wait: &wait,
                    now: &|| self.now.get(),
                    say: &|what| self.said.borrow_mut().push(what.to_owned()),
                    tell: &tell,
                },
            );
        }
    }

    #[test]
    fn runs_wait_until_nix_answers_and_the_outage_is_said_once_with_when_it_began_and_ended() {
        let away = Away::new();
        // The first run is let go after two waits, the outage standing;
        // the second asks once more, waits, and is answered.
        let first = Stood::new(&[false], 2);
        first.rested(&away, "9df20423cb5bf3185e860aeda7f8a6f43acfc75a");
        let second = Stood::new(&[false, true], u64::MAX);
        second.now.set(first.now.get());
        second.rested(&away, "edd3ee3584b4d581c9252695d5ac60b74fb946b7");
        // A run that ends so after nix is back begins nothing.
        let after = Stood::new(&[true], u64::MAX);
        after.rested(&away, "aff744d828ce0d90bba1921e0462a625be872de7");
        assert_eq!(
            (
                first.said.take(),
                second.said.take(),
                after.said.take(),
                [first.waits.get(), second.waits.get(), after.waits.get()],
            ),
            (
                vec![format!(
                    "this machine can't ask nix, seen since 14:47:41Z: a run at 9df20423cb5b \
                     ended on nix's own line `{REFUSED}`, which logs/a-check-1.log holds, and `nix \
                     store info` doesn't answer. A run that ends so is not run and counts as \
                     no failure: each waits, and is sent again once nix answers. Where it \
                     goes on, ask this machine's keeper to start its nix daemon"
                )],
                vec![
                    "this machine asks nix again: `nix store info` answered at 14:48:26Z, 45 \
                     s after 14:47:41Z; 2 runs ended unasked meanwhile, each sent again and \
                     none counted as a failure"
                        .to_owned()
                ],
                Vec::new(),
                [2, 1, 0],
            ),
            "an outage wasn't said once as it began and once as it ended, with its times \
             and its runs, or a run didn't wait for nix's answer and no longer"
        );
    }

    #[test]
    fn a_run_waiting_past_an_outage_another_runs_ask_ended_begins_the_next_one() {
        let away = Away::new();
        // The first run's asks find nix away, away again and back; at
        // its first wait a second run ends so and finds nix answering,
        // as a daemon that comes back for a moment would have it.
        let first = Stood::new(&[false, false, true], u64::MAX);
        let second = Stood::new(&[true], u64::MAX);
        let said = RefCell::new(Vec::new());
        let answers = || first.answers.borrow_mut().remove(0);
        let wait = |seconds: u64| {
            if first.waits.get() == 0 {
                second.now.set(first.now.get() + 5);
                second.rested(&away, "edd3ee3584b4d581c9252695d5ac60b74fb946b7");
                said.borrow_mut().extend(second.said.take());
            }
            first.waits.set(first.waits.get() + 1);
            first.now.set(first.now.get() + seconds);
        };
        away.rested(
            &Run {
                line: REFUSED,
                commit: "9df20423cb5bf3185e860aeda7f8a6f43acfc75a",
                log: Path::new("logs/a-check-1.log"),
            },
            &Asking {
                answers: &answers,
                dropped: &|| false,
                wait: &wait,
                now: &|| first.now.get(),
                say: &|what| said.borrow_mut().push(what.to_owned()),
                tell: &|_| Ok(String::new()),
            },
        );
        // Each line up to its first colon that ends a clause.
        let opened = |line: &String| {
            line.split_once(": ")
                .map_or_else(|| line.clone(), |(opening, _)| opening.to_owned())
        };
        let said: Vec<String> = said.take().iter().map(opened).collect();
        assert_eq!(
            (said, first.waits.get()),
            (
                vec![
                    "this machine can't ask nix, seen since 14:47:41Z".to_owned(),
                    "this machine asks nix again".to_owned(),
                    "this machine can't ask nix, seen since 14:47:56Z".to_owned(),
                    "this machine asks nix again".to_owned(),
                ],
                2,
            ),
            "a run that waited on past an outage another run's ask had ended waited on \
             one nothing said, or didn't wait for nix's answer"
        );
    }

    #[test]
    fn a_line_read_so_while_nix_answers_begins_no_outage_and_waits_for_nothing() {
        let away = Away::new();
        let stood = Stood::new(&[true], u64::MAX);
        stood.rested(&away, "9df20423cb5bf3185e860aeda7f8a6f43acfc75a");
        assert_eq!(
            (stood.said.take(), stood.waits.get()),
            (Vec::new(), 0),
            "a run whose line was said of another store, with nix answering here, was \
             said as an outage of this machine's or waited for one"
        );
    }

    #[test]
    fn an_outage_of_half_an_hour_is_said_once_more_for_its_keeper_and_waited_on_still() {
        let away = Away::new();
        // Unanswered for 125 asks, half an hour at the 120th wait.
        let mut answers = vec![false; 125];
        answers.push(true);
        let stood = Stood::new(&answers, u64::MAX);
        stood.rested(&away, "9df20423cb5bf3185e860aeda7f8a6f43acfc75a");
        let said = stood.said.take();
        assert_eq!(
            (
                said.len(),
                said.get(1).map(String::as_str),
                said.get(2).map(String::as_str),
                stood.told.take(),
                stood.waits.get()
            ),
            (
                4,
                Some(
                    "this machine has not asked nix since 14:47:41Z, 30 minutes now: `nix \
                     store info` still doesn't answer, 1 run waiting on it, and main is \
                     unread since then. The net goes on waiting; ask this machine's keeper \
                     to start its nix daemon"
                ),
                Some("this outage is told as a finding: no round watches main past aff744d828ce"),
                vec![(53_261, 1, 55_061)],
                125,
            ),
            "an outage half an hour long wasn't said once more and told once as a \
             finding, between its beginning and its end, or the run stopped waiting: \
             {said:?}"
        );
    }

    #[test]
    fn a_long_outages_finding_that_cant_be_written_is_said_once_and_tried_at_each_ask() {
        let away = Away::new();
        // Half an hour at the 120th wait; the finding is written at
        // the third try, and nix answers three asks after that.
        let mut answers = vec![false; 125];
        answers.push(true);
        let mut stood = Stood::new(&answers, u64::MAX);
        stood.unwritten = 2;
        stood.rested(&away, "9df20423cb5bf3185e860aeda7f8a6f43acfc75a");
        let said = stood.said.take();
        assert_eq!(
            (
                said.get(2..4),
                said.len(),
                stood.told.take(),
                Long {
                    since: 53_261,
                    runs: 2,
                    now: 55_061
                }
                .why(),
            ),
            (
                Some(
                    [
                        "the finding that says this machine has not asked nix couldn't be \
                         written, so each ask tries again: No space left on device"
                            .to_owned(),
                        "this outage is told as a finding: no round watches main past \
                         aff744d828ce"
                            .to_owned(),
                    ]
                    .as_slice()
                ),
                5,
                vec![
                    (53_261, 1, 55_061),
                    (53_261, 1, 55_076),
                    (53_261, 1, 55_091)
                ],
                "this machine has not asked nix since 14:47:41Z: `nix store info` doesn't \
                 answer, 2 runs waiting on it, and main is unread since then. It is over \
                 once the net's log says 'this machine asks nix again'; until then, ask \
                 this machine's keeper to start its nix daemon"
                    .to_owned(),
            ),
            "a finding that couldn't be written wasn't said so once and tried at each \
             ask until it was, or was written again after, or its why reads otherwise: \
             {said:?}"
        );
    }
}
