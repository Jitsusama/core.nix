use crate::waiting::SetOnLeaving;
use disk_guard::commands::{Job, Ran, fed, run, stoppable, streamed};
use std::ffi::OsString;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Receiver;
use std::time::{Duration, Instant};

/// The scheduling policy the guard runs under here, which a command not
/// started idle keeps: not always the default, since a Nix build runs at
/// the policy its daemon is given, batch on some machines.
#[cfg(target_os = "linux")]
pub(crate) fn guards_policy() -> u32 {
    // SAFETY: sched_getscheduler only reads the calling thread's policy.
    let policy = unsafe { libc::sched_getscheduler(0) };
    assert!(policy >= 0, "{}", std::io::Error::last_os_error());
    u32::try_from(policy).unwrap()
}

fn job(words: &[&str]) -> Job {
    Job {
        argv: words.iter().map(OsString::from).collect(),
        cwd: None,
        env: Vec::new(),
        timeout: Duration::from_secs(10),
        limit: 1 << 20,
        idle: false,
    }
}

/// The scheduling policy a command ran under, from its own stat line.
#[cfg(target_os = "linux")]
fn policy(job: &Job) -> u32 {
    let output = finished(run(job).unwrap());
    let stat = String::from_utf8(output.stdout).unwrap();
    let after_name = stat.rsplit_once(')').unwrap().1;
    // Field 41 of the line, counted from the state, which is field 3.
    after_name
        .split_whitespace()
        .nth(41 - 3)
        .unwrap()
        .parse()
        .unwrap()
}

#[test]
#[cfg(target_os = "linux")]
fn a_thread_put_at_idle_priority_says_it_is_and_no_other_does_for_it() {
    use disk_guard::commands::{at_idle, idle};
    // A thread of its own, since none comes back from idle.
    let lowered = std::thread::spawn(|| {
        let before = at_idle();
        idle();
        (before, at_idle())
    });
    let (before, after) = lowered.join().unwrap();
    assert!(after, "idle once it was put there");
    // Read apart from what is asked: a thread is idle by its policy.
    let idle_here =
        guards_policy() & !(libc::SCHED_RESET_ON_FORK as u32) == libc::SCHED_IDLE as u32;
    assert_eq!(
        at_idle(),
        idle_here,
        "a thread beside it is as its policy says"
    );
    assert_eq!(before, idle_here, "as the one lowered was before");
}

#[test]
#[cfg(target_os = "linux")]
fn an_idle_command_runs_at_idle_priority_and_any_other_as_the_guard_does() {
    let mut job = job(&["cat", "/proc/self/stat"]);
    assert_eq!(policy(&job), guards_policy());
    job.idle = true;
    assert_eq!(policy(&job), libc::SCHED_IDLE as u32);
}

fn finished(ran: Ran) -> disk_guard::commands::Output {
    match ran {
        Ran::Finished(output) => output,
        other => panic!("{other:?}"),
    }
}

/// A command a guard runs on a thread of its own until it is asked
/// to stop: the ask, whether the guard is back, and what it says the
/// command ran as once it is.
struct Started {
    stop: Arc<AtomicBool>,
    over: Arc<AtomicBool>,
    ran: Receiver<std::io::Result<Ran>>,
}

/// Runs `job` on a thread of its own, with `grace` to end once it is
/// asked to stop. On a thread no case joins, so a guard that never
/// comes back fails the wait for it and not the case's whole time.
fn started(job: Job, grace: Duration) -> Started {
    let (stop, over) = (Arc::default(), Arc::default());
    let (says, ran) = std::sync::mpsc::channel();
    let (asked, left): (Arc<AtomicBool>, Arc<AtomicBool>) = (Arc::clone(&stop), Arc::clone(&over));
    std::thread::spawn(move || {
        // Over however the guard leaves, so one that waits on the
        // command doesn't wait out a guard that failed.
        let _over = SetOnLeaving(&left);
        // A case that failed hears nothing more, and needn't.
        let _ = says.send(stoppable(&job, &asked, grace));
    });
    Started { stop, over, ran }
}

impl Started {
    /// Asks the command to stop once `ready` returns, which is handed
    /// whether the guard is back, so one that waits on the command
    /// needn't wait on once it has ended by itself; and when it asked.
    /// It asks however `ready` leaves: a waiter taken as hung leaves
    /// no command running on to its own end.
    fn asked_once(&self, ready: impl FnOnce(&AtomicBool)) -> Instant {
        let _stop = SetOnLeaving(&self.stop);
        ready(&self.over);
        Instant::now()
    }

    /// What the guard says the command ran as, waited for as `back`.
    #[track_caller]
    fn ran(&self, back: &str) -> Ran {
        crate::waiting::heard(back, &self.ran).unwrap()
    }
}

#[test]
fn a_command_that_ends_by_itself_frees_the_one_waiting_to_stop_it() {
    // No time of the job's own ends it, where ten seconds have killed
    // a shell a busy builder was slow to start.
    let mut job = job(&["true"]);
    job.timeout = Duration::from_hours(1);
    let started = started(job, Duration::from_secs(1));
    started.asked_once(|over| {
        crate::waiting::until("the job to be over", || over.load(Ordering::Relaxed));
    });
    let ran = started.ran("the guard to come back from a command that ended");
    assert_eq!(finished(ran).status, Some(0), "it ended unasked");
}

// A waiter that failed before it asked left the command to run to
// its own end, the case held with it: a minute here, and an hour
// where the command is a shell that waits to be stopped.
#[test]
fn a_waiter_that_fails_still_asks_the_command_it_waited_on_to_stop() {
    let mut job = job(&["sleep", "60"]);
    job.timeout = Duration::from_hours(1);
    let started = started(job, Duration::from_hours(1));
    let failed = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        started.asked_once(|_| panic!("a waiter taken as hung"));
    }));
    assert!(failed.is_err(), "the waiter failed");
    let ran = started.ran("the guard to stop the command its waiter failed on");
    assert!(matches!(ran, Ran::Stopped), "{ran:?}");
}

#[test]
fn a_stopped_command_is_asked_to_end_and_given_its_grace() {
    let dir = tempfile::tempdir().unwrap();
    let said = dir.path().join("said");
    let trapped = dir.path().join("trapped");
    // Stopped once its trap is set, since a loaded builder once asked it
    // before the shell had read that far, and the shell ended unheard.
    let script = format!(
        "trap 'sleep 0.3; echo ended > {}; exit 0' TERM; : > {}; sleep 600 & wait",
        said.display(),
        trapped.display()
    );
    // No time of the job's own ends it: the shell has as long as a
    // busy builder takes to set its trap, where ten seconds once
    // killed it first, and the stop is what ends it.
    let mut job = job(&["sh", "-c", &script]);
    job.timeout = Duration::from_hours(1);
    // A grace no builder's pace reaches. What the trap wrote says the
    // shell was asked and let end. A guard that waits its grace out,
    // or never asks, isn't back as the shell ends, and the wait for
    // it is taken as hung: no time told the two apart on every
    // builder, and by half a ten-minute grace a guard that did
    // nothing wrong failed where the shell took five minutes over
    // its few turns.
    let started = started(job, Duration::from_hours(1));
    started.asked_once(|over| {
        // Or the shell to have ended with none set, which the
        // asserts below then say.
        crate::waiting::until("the shell to have set its trap", || {
            trapped.exists() || over.load(Ordering::Relaxed)
        });
    });
    let ran = started.ran("the guard to come back as the shell it asked to end ends");
    assert!(matches!(ran, Ran::Stopped), "{ran:?}");
    assert_eq!(std::fs::read_to_string(&said).unwrap(), "ended\n");
}

#[test]
fn a_stopped_command_that_wont_end_is_killed_after_its_grace() {
    let dir = tempfile::tempdir().unwrap();
    let trapped = dir.path().join("trapped");
    // Asked once it ignores the ask: asked a tenth of a second after
    // its start, a shell a loaded builder had not yet run died of the
    // ask, and the case passed with no kill. It outlasts the job's
    // hour, so only the grace's end brings the guard back as stopped,
    // and it is gone an hour after that where a run was ended with it
    // left: in a group of its own and deaf to the ask, one that
    // looped for ever stayed until someone killed it by hand. It says
    // its number, whole as the name appears, and becomes the sleep,
    // so the number is the sleep's as well.
    let script = "trap '' TERM; echo $$ > \"$1.new\"; mv \"$1.new\" \"$1\"; exec sleep 7200";
    let mut job = job(&["sh", "-c", script, "sh", trapped.to_str().unwrap()]);
    job.timeout = Duration::from_hours(1);
    let grace = Duration::from_millis(300);
    let started = started(job, grace);
    let asked = started.asked_once(|over| {
        crate::waiting::until("the shell to ignore being asked to end", || {
            trapped.exists() || over.load(Ordering::Relaxed)
        });
    });
    let ran = started.ran("the guard to kill the shell that won't end");
    let took = asked.elapsed();
    assert!(
        trapped.exists(),
        "the shell ended before it ignored the ask"
    );
    assert!(matches!(ran, Ran::Stopped), "{ran:?}");
    // Killed, and waited for before the guard is back: a guard that
    // said stopped at its grace's end and killed nothing passed, and
    // left the shell its two hours.
    let shell = std::fs::read_to_string(&trapped).unwrap();
    let shell = shell.trim();
    assert!(
        !shell.is_empty() && !std::path::Path::new("/proc").join(shell).exists(),
        "the shell that ignored the ask, {shell:?}, is there still: nothing killed it"
    );
    // No less on any builder, the guard counting the grace from its
    // ask, which it sends after it saw this one, timed before it.
    // That makes the bound sound and is not held by it: counted from
    // before the ask was seen, the grace is short by a window two
    // system calls wide, which no case opens.
    assert!(took >= grace, "killed {took:?} on, before its grace");
}

#[test]
fn a_command_never_stopped_finishes_as_any_other() {
    let stop = AtomicBool::new(false);
    let ran = stoppable(&job(&["echo", "done"]), &stop, Duration::from_secs(1)).unwrap();
    assert_eq!(finished(ran).stdout, b"done\n");
}

#[test]
fn a_commands_output_and_status_are_read() {
    let output = finished(run(&job(&["sh", "-c", "echo out; echo err >&2; exit 3"])).unwrap());
    assert_eq!(output.status, Some(3));
    assert_eq!(output.stdout, b"out\n");
    assert_eq!(output.stderr, b"err\n");
    assert!(!output.truncated, "said cut short, under its limit");
}

#[test]
fn it_runs_where_and_with_what_it_is_told() {
    let dir = tempfile::tempdir().unwrap();
    let mut job = job(&["sh", "-c", "pwd; echo \"$GUARD_TEST\""]);
    job.cwd = Some(dir.path().to_owned());
    job.env = vec![(OsString::from("GUARD_TEST"), OsString::from("given"))];
    let output = finished(run(&job).unwrap());
    let real = dir.path().canonicalize().unwrap();
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        format!("{}\ngiven\n", real.display())
    );
}

#[test]
fn it_reads_nothing_from_the_guard() {
    let output = finished(run(&job(&["cat"])).unwrap());
    assert_eq!(output.status, Some(0));
    assert_eq!(output.stdout, b"");
}

#[test]
fn output_past_the_limit_is_cut_and_the_rest_drained() {
    let mut job = job(&["head", "-c", "5000000", "/dev/zero"]);
    job.limit = 1000;
    let output = finished(run(&job).unwrap());
    assert_eq!(output.status, Some(0));
    assert_eq!(output.stdout.len(), 1000);
    assert!(output.truncated, "cut at its limit, not said to be");
}

#[test]
fn output_handed_on_as_it_comes_is_all_of_it_in_order_whatever_the_limit() {
    // Far past the limit and a pipe's own room, so it comes in pieces.
    let script = "i=0; while [ $i -lt 20000 ]; do echo line $i; i=$((i+1)); done; echo last >&2";
    let mut job = job(&["sh", "-c", script]);
    job.limit = 1000;
    let mut handed: Vec<u8> = Vec::new();
    let mut pieces = 0;
    let mut sink = |piece: &[u8]| {
        pieces += 1;
        handed.extend_from_slice(piece);
        Ok(())
    };
    let never = AtomicBool::new(false);
    let output = finished(streamed(&job, &never, Duration::ZERO, &mut sink).unwrap());
    assert_eq!(output.status, Some(0));
    assert_eq!(output.stdout, b"", "none of it is kept");
    assert!(!output.truncated, "and none is said to be cut");
    assert_eq!(output.stderr, b"last\n", "its error stream is kept as ever");
    let lines: Vec<String> = (0..20000).map(|line| format!("line {line}\n")).collect();
    assert_eq!(
        String::from_utf8(handed).unwrap(),
        lines.concat(),
        "in order"
    );
    assert!(pieces > 1, "in more than one piece: {pieces}");
}

#[test]
fn a_sink_that_fails_ends_the_command_and_its_failure_is_given() {
    // It would print for a minute; the sink refuses its first piece.
    let job = job(&["sh", "-c", "echo one; sleep 60; echo two"]);
    let mut taken = 0;
    let mut sink = |_: &[u8]| {
        taken += 1;
        Err(std::io::Error::other("not what was asked for"))
    };
    let began = test_pace::Timed::start();
    let never = AtomicBool::new(false);
    let failed = streamed(&job, &never, Duration::ZERO, &mut sink).unwrap_err();
    assert_eq!(failed.to_string(), "not what was asked for");
    let bound = Duration::from_secs(5);
    assert!(
        began.within(bound),
        "the command ran on: {}",
        began.said(bound)
    );
    assert_eq!(taken, 1, "nothing more is handed to a sink that failed");
}

#[test]
fn a_command_that_writes_faster_than_its_sink_takes_still_ends_at_a_stop_and_its_deadline() {
    // Its pipe never runs dry, so only a reader that looks up between
    // pieces sees the stop, or that its time is over.
    let mut job = job(&[
        "sh",
        "-c",
        "while :; do echo a line a sink is slow to take; done",
    ]);
    let stop = AtomicBool::new(false);
    let mut taken = 0;
    let mut slow = |_: &[u8]| {
        taken += 1;
        stop.store(taken > 3, Ordering::Relaxed);
        // Slower than a shell fills a pipe, which is the whole case.
        std::thread::sleep(Duration::from_millis(2));
        Ok(())
    };
    let began = test_pace::Timed::start();
    let ran = streamed(&job, &stop, Duration::ZERO, &mut slow).unwrap();
    let bound = Duration::from_secs(10);
    assert!(matches!(ran, Ran::Stopped), "{ran:?}");
    assert!(began.within(bound), "ran on: {}", began.said(bound));
    job.timeout = Duration::from_millis(300);
    let never = AtomicBool::new(false);
    let mut slow = |_: &[u8]| {
        // As slow as above, with no stop to see: only its time ends it.
        std::thread::sleep(Duration::from_millis(2));
        Ok(())
    };
    let began = test_pace::Timed::start();
    let ran = streamed(&job, &never, Duration::ZERO, &mut slow).unwrap();
    assert!(matches!(ran, Ran::TimedOut), "{ran:?}");
    assert!(began.within(bound), "ran on: {}", began.said(bound));
}

/// Whether the process at `pid` that started at `began`, in clock ticks
/// since boot as its stat line's 22nd field says, is gone: nothing at the
/// pid, a zombie or a dead one there, or another process started there
/// since, as a busy builder's pids come round again. Any other failed
/// read is no answer, so a look between states is looked again rather
/// than taken as gone.
fn gone(pid: u32, began: &str) -> Option<bool> {
    let stat = match std::fs::read_to_string(format!("/proc/{pid}/stat")) {
        Ok(stat) => stat,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Some(true),
        Err(error) if error.raw_os_error() == Some(libc::ESRCH) => return Some(true),
        Err(_) => return None,
    };
    let state = stat.rsplit(')').next()?.split_whitespace().next();
    let dead = matches!(state, Some("Z" | "X" | "x"));
    Some(dead || start_time(&stat).is_some_and(|start| start != began))
}

/// When a process started, from its stat line: the 22nd field, counted
/// from after the name in brackets, which may hold spaces, the state
/// being the third.
fn start_time(stat: &str) -> Option<&str> {
    stat.rsplit(')').next()?.split_whitespace().nth(19)
}

#[test]
fn a_command_past_its_time_is_killed_with_everything_it_started() {
    let dir = tempfile::tempdir().unwrap();
    let pid_file = dir.path().join("pid");
    // The shell says its child's stat line as well as its pid, for when
    // the child started, which a process at that pid later can't share.
    // Its read and echo are builtins, so it starts nothing more inside the
    // timeout. The child outsleeps the wait below, so it can't pass by
    // ending on its own.
    let to = pid_file.display();
    let said = format!("read -r stat < /proc/$!/stat; echo $! \"$stat\" > {to}");
    let script = format!("sleep 120 & {said}; sleep 120");
    let mut job = job(&["sh", "-c", &script]);
    job.timeout = Duration::from_millis(500);
    let started = test_pace::Timed::start();
    let ran = run(&job).unwrap();
    assert!(matches!(ran, Ran::TimedOut), "{ran:?}");
    assert!(
        started.within(Duration::from_secs(5)),
        "the timeout came late: {}",
        started.said(Duration::from_secs(5))
    );
    let said = std::fs::read_to_string(&pid_file).unwrap();
    // A system with no /proc says the pid alone, and has nothing to look in.
    let (pid, stat) = said.trim().split_once(' ').unwrap_or((said.trim(), ""));
    let pid: u32 = pid.parse().unwrap();
    let began = start_time(stat).unwrap_or_default();
    if cfg!(target_os = "linux") {
        assert!(!began.is_empty(), "no start time said: {said}");
    }
    // Killed is gone at once, but its exit has to be run: a sandbox build
    // at low weight on a machine at load 27 waited past 2 s for it on 28
    // October, so the bound is wide and the wait ends as soon as it's gone.
    // The look that saw it gone is the verdict: one more, at load above 60
    // on 5 December, read it there again.
    let deadline = Instant::now() + Duration::from_secs(30);
    let went = || loop {
        if gone(pid, began) == Some(true) {
            return true;
        }
        if Instant::now() > deadline {
            return false;
        }
        std::thread::sleep(Duration::from_millis(20));
    };
    assert!(went(), "the command's own child outlived it: {said}");
}

#[test]
fn a_child_holding_the_output_open_cant_hold_the_guard() {
    // It leaves its group, so killing the group misses it, and it keeps
    // the output pipe open.
    let mut job = job(&["sh", "-c", "setsid sleep 3 & exit 0"]);
    // Held short of the three seconds the left child holds the output, which
    // a guard reading it to its end waits out.
    let started = test_pace::Timed::start().short_of(Duration::from_secs(3));
    // The shell's 300 ms to run and exit at idle, stretched by this host's
    // pace, and the guard's 200 ms GRACE past its exit: a busy host's slow
    // shell is still Finished, and the timeout stays short of the three
    // held seconds, so a guard reading the output to its end times out.
    job.timeout = started.allowed(Duration::from_millis(300)) + Duration::from_millis(200);
    let ran = run(&job).unwrap();
    // Finished once the shell's exit is GRACE old, not timed out: a guard
    // that gave up on the held output at its time would be quick too.
    assert!(matches!(ran, Ran::Finished(_)), "{ran:?}");
    assert!(
        started.within(Duration::from_secs(2)),
        "the left child held the guard: {}",
        started.said(Duration::from_secs(2))
    );
}

/// The guard blocks its stop signals in every thread, so it stops only
/// between steps; a command it starts answers them still, so a stop's
/// SIGTERM to the unit ends what a step is waiting on at once.
#[cfg(target_os = "linux")]
#[test]
fn a_command_answers_the_stop_signals_its_guard_blocks() {
    let mask = std::thread::spawn(|| {
        // SAFETY: set is a valid sigset_t, filled before it's read.
        unsafe {
            let mut set = std::mem::zeroed::<libc::sigset_t>();
            libc::sigemptyset(&raw mut set);
            for signal in [libc::SIGTERM, libc::SIGINT, libc::SIGHUP] {
                libc::sigaddset(&raw mut set, signal);
            }
            assert_eq!(
                libc::pthread_sigmask(libc::SIG_BLOCK, &raw const set, std::ptr::null_mut()),
                0
            );
        }
        let output = finished(run(&job(&["grep", "^SigBlk", "/proc/self/status"])).unwrap());
        String::from_utf8(output.stdout).unwrap()
    })
    .join()
    .unwrap();
    assert_eq!(mask.trim(), "SigBlk:\t0000000000000000");
}

/// A stop asked during a pass, waiting while the guard blocks it, means no
/// new command starts: systemd signals the unit once, so a command started
/// after it would run on unasked until systemd kills it.
#[cfg(target_os = "linux")]
#[test]
fn no_command_starts_once_a_stop_is_waiting() {
    let (refused, ran) = std::thread::spawn(|| {
        // SAFETY: set is a valid sigset_t; the signal goes to this thread,
        // which blocks it, and is taken back before the thread ends.
        unsafe {
            let mut set = std::mem::zeroed::<libc::sigset_t>();
            libc::sigemptyset(&raw mut set);
            libc::sigaddset(&raw mut set, libc::SIGTERM);
            libc::pthread_sigmask(libc::SIG_BLOCK, &raw const set, std::ptr::null_mut());
            libc::pthread_kill(libc::pthread_self(), libc::SIGTERM);
            let marker = tempfile::tempdir().unwrap();
            let made = marker.path().join("ran");
            let started = run(&job(&["touch", made.to_str().unwrap()]));
            let ran = made.exists();
            let mut taken = 0;
            libc::sigwait(&raw const set, &raw mut taken);
            (started.is_err(), ran)
        }
    })
    .join()
    .unwrap();
    assert!(refused, "a command started with a stop waiting");
    assert!(!ran, "the command ran");
}

/// A stop that comes while a command runs ends it at once, by SIGKILL, and
/// it's said to have stopped: the unit sends its stop to the guard alone,
/// since Nix sent SIGTERM mid-delete aborted and dumped core.
#[cfg(target_os = "linux")]
#[test]
fn a_stop_that_comes_while_a_command_runs_kills_it() {
    let (sender, receiver) = std::sync::mpsc::channel();
    let worker = std::thread::spawn(move || {
        // SAFETY: set is a valid sigset_t; the signal comes to this thread,
        // which blocks it, and is taken back before the thread ends.
        unsafe {
            let mut set = std::mem::zeroed::<libc::sigset_t>();
            libc::sigemptyset(&raw mut set);
            libc::sigaddset(&raw mut set, libc::SIGTERM);
            libc::pthread_sigmask(libc::SIG_BLOCK, &raw const set, std::ptr::null_mut());
            sender.send(libc::pthread_self()).unwrap();
            let started = Instant::now();
            let ran = run(&job(&["sleep", "30"])).unwrap();
            let took = started.elapsed();
            let mut taken = 0;
            libc::sigwait(&raw const set, &raw mut taken);
            (ran, took)
        }
    });
    let thread = receiver.recv().unwrap();
    std::thread::sleep(Duration::from_millis(300));
    // SAFETY: the worker blocks SIGTERM, so it waits for the worker to take it.
    unsafe { libc::pthread_kill(thread, libc::SIGTERM) };
    let (ran, took) = worker.join().unwrap();
    assert!(matches!(ran, Ran::Stopped), "{ran:?}");
    assert!(
        took < Duration::from_secs(5),
        "ran on {took:?} after the stop"
    );
}

#[test]
fn a_command_that_reads_little_of_its_input_still_says_what_it_did() {
    // Past what a pipe holds, so the writer is left with most of it, and
    // its write breaks off once the command has gone.
    let input = vec![b'x'; 1 << 20];
    let output = finished(fed(&job(&["head", "-c1"]), &input).unwrap());
    assert_eq!(output.status, Some(0), "{output:?}");
    assert_eq!(output.stdout, b"x", "read other than its first byte");
}

#[test]
fn a_command_that_answers_as_it_reads_has_all_its_input_and_answers_read() {
    // Past what a pipe holds each way, so a writer that wrote it all
    // before reading would wait on a command waiting on it.
    let input = vec![b'x'; 256 << 10];
    let started = test_pace::Timed::start();
    let output = finished(fed(&job(&["cat"]), &input).unwrap());
    assert_eq!(output.status, Some(0), "{output:?}");
    assert_eq!(
        output.stdout.len(),
        input.len(),
        "lost some of what it said"
    );
    assert!(
        started.within(Duration::from_secs(5)),
        "writing and reading waited on each other: it {}",
        started.said(Duration::from_secs(5))
    );
}

#[test]
fn a_command_that_never_reads_its_input_is_killed_at_its_time() {
    let mut job = job(&["sleep", "30"]);
    job.timeout = Duration::from_millis(500);
    // Held short of the command's thirty seconds, which a writer blocked on
    // its input waits out before the command is killed.
    let started = test_pace::Timed::start().short_of(Duration::from_secs(30));
    let ran = fed(&job, &vec![b'x'; 1 << 20]).unwrap();
    assert!(matches!(ran, Ran::TimedOut), "{ran:?}");
    assert!(
        started.within(Duration::from_secs(5)),
        "a writer blocked on its input held it: it {}",
        started.said(Duration::from_secs(5))
    );
}

#[test]
fn a_missing_program_is_an_error() {
    run(&job(&["/nonexistent/program"])).expect_err("ran a missing program");
    let empty = Job {
        argv: Vec::new(),
        ..job(&[])
    };
    run(&empty).expect_err("ran an empty command line");
}
