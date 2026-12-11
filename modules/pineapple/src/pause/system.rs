//! Running the machine's own programs for a stop, each to a limit, so a
//! machine that doesn't answer can't hold Joel's act up.

use std::io::Read;
use std::path::Path;
use std::process::{Child, Command, ExitStatus, Stdio};
use std::thread::JoinHandle;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use super::words::says;

/// Runs a program to its end: what it printed, or why it failed.
pub trait Runs {
    /// Runs `program` with `args`, answering its output when it exits 0.
    ///
    /// # Errors
    ///
    /// What it said, or why it couldn't run, when it didn't exit 0.
    fn run(&mut self, program: &Path, args: &[String]) -> Result<String, String>;

    /// Runs each program with its args, answering each as `run` would, in
    /// the order given: one after another, unless the runner can run them
    /// all at once.
    fn run_all(&mut self, runs: &[(&Path, &[String])]) -> Vec<Result<String, String>> {
        runs.iter()
            .map(|(program, args)| self.run(program, args))
            .collect()
    }

    /// The time now, in milliseconds since the epoch, as a failure is
    /// counted from once its run answers and as a stop or its resume
    /// is stamped when it is sent to another machine; none where the
    /// caller's own time stands for it, as a runner whose runs take
    /// no time.
    fn now_ms(&self) -> Option<u64> {
        None
    }

    /// Waits `long` before something another holds is asked for again,
    /// as the pause folder's lock is once a machine has answered
    /// (src/pause/later.rs); a runner whose waits take no time waits
    /// none.
    fn rest(&mut self, long: Duration) {
        std::thread::sleep(long);
    }
}

/// The machine's own programs, each given at most `limit` before it's
/// killed.
pub struct System {
    /// How long each program is given.
    pub limit: Duration,
}

/// How what a run killed at its limit says begins.
const NO_ANSWER: &str = "no answer in ";

/// Whether `why` a run failed is that it gave no answer by its limit, so
/// that another run of its program would likely wait as long.
pub(super) fn unanswered(why: &str) -> bool {
    why.starts_with(NO_ANSWER)
}

/// How often a program running is looked at, to end it at its limit.
const LOOKED: Duration = Duration::from_millis(10);

/// The most programs run at once, each holding two pipes and two threads
/// reading them, so a long list can't spend the daemon's own.
pub const AT_ONCE: usize = 16;

impl Runs for System {
    fn run(&mut self, program: &Path, args: &[String]) -> Result<String, String> {
        self.run_all(&[(program, args)])
            .pop()
            .unwrap_or_else(|| Err("nothing ran".to_owned()))
    }

    /// Starts the programs [`AT_ONCE`] at a time and waits for each lot
    /// together, each given the same `limit` from its lot's start, so one
    /// that doesn't answer holds none of the others up past it.
    fn run_all(&mut self, runs: &[(&Path, &[String])]) -> Vec<Result<String, String>> {
        runs.chunks(AT_ONCE)
            .flat_map(|lot| self.run_together(lot))
            .collect()
    }

    /// The wall clock, read once the last lot of a give has answered or
    /// been killed, so a run killed at its limit counts its minute from
    /// then at the soonest; as each machine is sent a stop or its
    /// resume; and once a resume's asks are done, which its next try
    /// is counted from.
    fn now_ms(&self) -> Option<u64> {
        let since = SystemTime::now().duration_since(UNIX_EPOCH).ok()?;
        u64::try_from(since.as_millis()).ok()
    }
}

impl System {
    /// Starts every program at once and waits for them together, each
    /// given `limit` from the start. One that ended is answered once what
    /// it printed is read, or at the limit as unknown, as a program it
    /// started may still hold its output open.
    fn run_together(&self, runs: &[(&Path, &[String])]) -> Vec<Result<String, String>> {
        let began = Instant::now();
        let (mut running, mut answers): (Vec<_>, Vec<_>) = runs
            .iter()
            .map(|(program, args)| match start(program, args) {
                Ok(one) => (Some(one), None),
                Err(why) => (None, Some(Err(why))),
            })
            .unzip();
        while answers.iter().any(Option::is_none) {
            let late = began.elapsed() >= self.limit;
            for (slot, answer) in running.iter_mut().zip(&mut answers) {
                let Some(one) = slot else { continue };
                // Ended and read, or answered without its readers, which
                // are left to end with the pipes, as one of its own
                // children may hold them.
                let ended = match one.child.try_wait() {
                    Ok(Some(status)) if one.read() => Ok(status),
                    Ok(Some(status)) if late => Err(Err(unread(status))),
                    Ok(None) if late => {
                        // Killed at its limit; it may have ended meanwhile,
                        // which is as good.
                        let _ = one.child.kill();
                        let _ = one.child.wait();
                        Err(Err(format!("{NO_ANSWER}{} s", self.limit.as_secs())))
                    }
                    Ok(_) => continue,
                    Err(error) => {
                        let _ = one.child.kill();
                        let _ = one.child.wait();
                        Err(Err(error.to_string()))
                    }
                };
                if let Some(one) = slot.take() {
                    *answer = Some(match ended {
                        Ok(status) => one.answer(status),
                        Err(said) => said,
                    });
                }
            }
            if answers.iter().any(Option::is_none) {
                std::thread::sleep(LOOKED);
            }
        }
        answers.into_iter().flatten().collect()
    }
}

/// A program started, with the readers of what it prints.
struct Running {
    child: Child,
    out: JoinHandle<Vec<u8>>,
    err: JoinHandle<Vec<u8>>,
}

/// How what a run of `program` that couldn't start here says begins: the
/// system refused it, as one whose arguments are too long, so nothing of
/// it reached anywhere.
#[must_use]
pub fn unstarted(program: &Path) -> String {
    format!("{} can't run: ", program.to_string_lossy())
}

/// Starts `program` with `args`, reading what it prints as it runs, since
/// a program printing more than a pipe holds waits for its reader and
/// would otherwise never end.
fn start(program: &Path, args: &[String]) -> Result<Running, String> {
    let mut child = Command::new(program)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|error| format!("{}{error}", unstarted(program)))?;
    match (drain(child.stdout.take()), drain(child.stderr.take())) {
        (Ok(out), Ok(err)) => Ok(Running { child, out, err }),
        (out, err) => {
            // Ended, so a reader that did start ends with the pipe.
            let _ = child.kill();
            let _ = child.wait();
            let why = out.err().or_else(|| err.err()).unwrap_or_default();
            Err(format!(
                "{} couldn't be read as it ran: {why}",
                program.to_string_lossy()
            ))
        }
    }
}

/// What a program that ended as `status` answers while what it printed is
/// still held open at the limit, as by a program it started: never a
/// success, since a caller reading its words would take none for nothing
/// printed, such as no agents' work running; and never ending in its
/// status, since a 255 so ending reads as the command never running there
/// (src/pause/reach.rs), when it may have begun.
fn unread(status: ExitStatus) -> String {
    format!(
        "it ended ({status}), but what it printed was still held open at the \
         limit, so what it did there is unknown"
    )
}

impl Running {
    /// Whether all it printed is read, so answering it waits on nothing.
    fn read(&self) -> bool {
        self.out.is_finished() && self.err.is_finished()
    }

    /// What it printed, once it exited 0 as `status` says, or what it said
    /// when it didn't.
    fn answer(self, status: ExitStatus) -> Result<String, String> {
        let out = String::from_utf8_lossy(&self.out.join().unwrap_or_default()).into_owned();
        if status.success() {
            return Ok(out);
        }
        let err = String::from_utf8_lossy(&self.err.join().unwrap_or_default()).into_owned();
        // Errors that say nothing give way to what it printed, and
        // are kept beside it for what they may name.
        let said = if err.lines().any(says) {
            err
        } else {
            format!("{out}\n{err}")
        };
        Err(format!("{} ({status})", spoken(&said)))
    }
}

/// What a failed run said, ending on its last line that says something:
/// each line after that one is set ahead of the rest, without the
/// blanks about it, and one of blanks alone goes. How it ended is set
/// after this: set after a line that draws nothing, a colour's end or
/// a title on a line of its own, it would make of that one a line
/// that says something, of no work or of whatever its title names, and
/// so change which work is told as left (src/pause/units.rs). Such a
/// line is moved and not dropped, since a title still names its work,
/// and where it stands among the lines is nothing that reading goes
/// by; what a machine couldn't be given is told line by line, and
/// leaves each such line out (`without_begun`, src/pause/reach.rs).
fn spoken(said: &str) -> String {
    let (mut end, mut at) = (0, 0);
    for line in said.split_inclusive('\n') {
        at += line.len();
        if says(line) {
            end = at;
        }
    }
    let (told, after) = said.split_at(end);
    let after = after.lines().map(str::trim);
    let mut lines: Vec<&str> = after.filter(|line| !line.is_empty()).collect();
    lines.push(told.trim());
    lines.join("\n")
}

/// Reads all a pipe gives, on a thread of its own, or why no thread could
/// be started.
fn drain(pipe: Option<impl Read + Send + 'static>) -> Result<JoinHandle<Vec<u8>>, String> {
    std::thread::Builder::new()
        .spawn(move || {
            let mut read = Vec::new();
            if let Some(mut pipe) = pipe {
                // What couldn't be read is said as nothing; the exit says
                // whether it ran.
                let _ = pipe.read_to_end(&mut read);
            }
            read
        })
        .map_err(|error| error.to_string())
}

#[cfg(test)]
mod tests {
    use std::path::Path;
    use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

    use super::super::carry::node::SIGNALLED;
    use super::super::reach::{BEGUN, didnt_run};
    use super::{AT_ONCE, Runs, System, unanswered, unstarted};

    /// `sh -c` running `line`.
    fn sh(line: &str) -> Vec<String> {
        vec!["-c".to_owned(), line.to_owned()]
    }

    #[test]
    fn programs_run_together_answer_each_in_turn_and_none_waits_on_another() {
        let mut system = System {
            limit: Duration::from_secs(4),
        };
        let first = sh("sleep 2; echo one");
        let hung = sh("sleep 30");
        let failing = sh("sleep 2; echo no >&2; exit 3");
        let began = Instant::now();
        let answers = system.run_all(&[
            (Path::new("sh"), &first),
            (Path::new("sh"), &hung),
            (Path::new("sh"), &failing),
            (Path::new("/nowhere/at/all"), &first),
        ]);
        let took = began.elapsed();
        assert_eq!(
            answers[0],
            Ok("one\n".to_owned()),
            "the first answered: {answers:?}"
        );
        assert_eq!(
            answers[1],
            Err("no answer in 4 s".to_owned()),
            "the hung one ended at its limit: {answers:?}"
        );
        let unanswered: Vec<bool> = answers
            .iter()
            .map(|answer| answer.as_ref().is_err_and(|why| unanswered(why)))
            .collect();
        assert_eq!(
            unanswered,
            [false, true, false, false],
            "which alone reads as a program that gave no answer"
        );
        assert!(
            answers[2]
                .as_ref()
                .is_err_and(|why| why.starts_with("no (") && why.contains('3')),
            "the failing one said why: {answers:?}"
        );
        assert!(
            answers[3]
                .as_ref()
                .is_err_and(|why| why.starts_with(&unstarted(Path::new("/nowhere/at/all")))),
            "one that couldn't start said so: {answers:?}"
        );
        // One after another they'd take 2 + 4 + 2 seconds; together, the
        // limit's 4.
        assert!(
            took < Duration::from_secs(6),
            "all waited on together, within the one limit: {took:?}"
        );
    }

    #[test]
    fn more_programs_than_run_at_once_go_in_lots() {
        let mut system = System {
            limit: Duration::from_secs(4),
        };
        let each: Vec<Vec<String>> = (0..=AT_ONCE)
            .map(|at| sh(&format!("sleep 1; echo {at}")))
            .collect();
        let runs: Vec<(&Path, &[String])> = each
            .iter()
            .map(|one| (Path::new("sh"), one.as_slice()))
            .collect();
        let began = Instant::now();
        let answers = system.run_all(&runs);
        let took = began.elapsed();
        let said: Vec<Result<String, String>> =
            (0..=AT_ONCE).map(|at| Ok(format!("{at}\n"))).collect();
        assert_eq!(
            answers, said,
            "each answered in the order asked, across lots"
        );
        assert!(
            took >= Duration::from_secs(2),
            "the one past {AT_ONCE} waited for the lot before it: {took:?}"
        );
    }

    #[test]
    fn one_ended_whose_child_holds_its_output_is_answered_at_the_limit() {
        let mut system = System {
            limit: Duration::from_secs(1),
        };
        let leaving = sh("sleep 5 & echo done");
        let hung = sh("sleep 5");
        let began = Instant::now();
        let answers = system.run_all(&[(Path::new("sh"), &leaving), (Path::new("sh"), &hung)]);
        let took = began.elapsed();
        assert!(
            answers[0]
                .as_ref()
                .is_err_and(|why| why.contains("still held open")),
            "it ended well, but its words unread aren't taken for none: {answers:?}"
        );
        assert_eq!(
            answers[1],
            Err("no answer in 1 s".to_owned()),
            "the hung one was killed: {answers:?}"
        );
        assert!(
            took < Duration::from_secs(3),
            "neither waited on the output its child holds: {took:?}"
        );
    }

    #[test]
    fn one_begun_that_failed_with_its_output_held_isnt_taken_for_never_run() {
        let mut system = System {
            limit: Duration::from_secs(1),
        };
        let begun = sh(&format!("echo '{BEGUN}' >&2; sleep 5 & exit 255"));
        let answers = system.run_all(&[(Path::new("sh"), &begun)]);
        assert!(
            answers[0].as_ref().is_err_and(|why| !didnt_run(why)),
            "its words unread, it may have begun, so it isn't read as never run: {answers:?}"
        );
    }

    #[test]
    fn how_a_failed_run_ended_is_set_after_its_last_line_that_says_something() {
        let mut system = System {
            limit: Duration::from_secs(5),
        };
        for (name, script, said, holds) in [
            (
                "a colour's end",
                r"printf 'caf\303\251s \303\251t\303\251\n\033[0m\n' >&2; exit 1",
                "\u{1b}[0m\ncaf\u{e9}s \u{e9}t\u{e9} (exit status: 1)",
                "a line that only ends a colour is set ahead, so the status joins the \
                 cause, whose wide characters are cut nowhere",
            ),
            (
                "a title after a cause",
                "printf 'Failed to freeze unit timed.service: Device or resource busy\\n\
                 \\033]0;freeze work-1-2.scope\\007\\n' >&2; exit 1",
                "\u{1b}]0;freeze work-1-2.scope\u{7}\n\
                 Failed to freeze unit timed.service: Device or resource busy (exit status: 1)",
                "a title after the cause is kept, ahead of it, so the work it names is \
                 still named and the status joins the cause: what the case of work named \
                 by a line that says nothing reads in tests/pause/frozen.rs",
            ),
            (
                "a title",
                r"printf '\033]0;freeze timed.service\007' >&2; exit 3",
                "\u{1b}]0;freeze timed.service\u{7}\n (exit status: 3)",
                "a title alone says nothing, so the status stands on a line of its own \
                 that names no work",
            ),
            (
                "nothing",
                "exit 3",
                " (exit status: 3)",
                "a run that said nothing is told by its status alone",
            ),
            (
                "a title over words printed",
                r"printf 'listed\n'; printf '\033]0;x\007\n' >&2; exit 1",
                "\u{1b}]0;x\u{7}\nlisted (exit status: 1)",
                "errors that say nothing give way to what it printed, and are kept",
            ),
            (
                "words printed alone",
                r"printf 'listed\n'; exit 1",
                "listed (exit status: 1)",
                "with no errors, what was printed is what it said",
            ),
            (
                "a cause between colours' ends over words printed",
                r"printf 'listed\n'; printf '\033[0m\na cause\n\033[0m\n' >&2; exit 1",
                "\u{1b}[0m\n\u{1b}[0m\na cause (exit status: 1)",
                "one line of the errors saying something, wherever it stands among \
                 them, is enough for them to be what it said",
            ),
            (
                "a title over words that end no line",
                r"printf 'listed'; printf '\033]0;freeze work-1-2.scope\007' >&2; exit 1",
                "\u{1b}]0;freeze work-1-2.scope\u{7}\nlisted (exit status: 1)",
                "errors kept beside what was printed stand on lines of their own, so a \
                 title joins no line that says something",
            ),
            (
                "lines of nothing among the rest",
                r"printf 'first\n\033[0m\nlast\n \033[0m \n\033]0;t\007\n \t\n' >&2; exit 1",
                "\u{1b}[0m\n\u{1b}]0;t\u{7}\nfirst\n\u{1b}[0m\nlast (exit status: 1)",
                "only the lines after the last that says something are set ahead, in \
                 their order and without the blanks about them; one between two that \
                 say something stays, and a line of blanks goes",
            ),
            (
                "a cause over words printed",
                r"printf 'listed\n'; printf 'a cause\n' >&2; exit 1",
                "a cause (exit status: 1)",
                "errors that say something are told, and what it printed isn't",
            ),
            (
                "a coloured cause",
                r"printf '\n\033[1ma cause\033[0m\nand more\n\n' >&2; exit 1",
                "\u{1b}[1ma cause\u{1b}[0m\nand more (exit status: 1)",
                "lines that say something are kept as they stand, each on its own line",
            ),
        ] {
            let answers = system.run_all(&[(Path::new("sh"), &sh(script))]);
            assert_eq!(answers, [Err(said.to_owned())], "{name}: {holds}");
        }
    }

    #[test]
    fn a_run_a_signal_ended_names_it_as_the_reading_of_one_unsent_takes_it() {
        let mut system = System {
            limit: Duration::from_secs(5),
        };
        for (signal, said) in [
            ("KILL", "cut off (signal: 9 (SIGKILL))"),
            ("34", "cut off (signal: 34)"),
        ] {
            let script = format!(r"printf 'cut off\n' >&2; kill -{signal} $$");
            let answers = system.run_all(&[(Path::new("sh"), &sh(&script))]);
            assert_eq!(
                (answers, said.contains(SIGNALLED)),
                (vec![Err(said.to_owned())], true),
                "a run ended by signal {signal} names it after what it said, with \
                 its name where it has one, opening as the reading of a run or an \
                 act never sent takes a signal to open (src/pause/carry/node.rs)"
            );
        }
    }

    #[test]
    fn the_time_a_run_answers_is_the_wall_clock_in_milliseconds() {
        let wall = || {
            let since = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .expect("after the epoch");
            u64::try_from(since.as_millis()).expect("fits")
        };
        let system = System {
            limit: Duration::from_secs(1),
        };
        let before = wall();
        let now = system.now_ms().expect("the wall clock reads");
        let after = wall();
        assert!(
            (before..=after).contains(&now),
            "{now} is read between {before} and {after}"
        );
    }
}
