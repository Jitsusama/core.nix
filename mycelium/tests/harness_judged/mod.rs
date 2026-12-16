//! What the cases of `harness_told.rs` judge a real node by, with
//! the cases that hold it: which lines of a node's journal say a
//! reading of its link wasn't done in time, a case that judged
//! nothing run anew until it judges or failed once its runs and its
//! wait are out, an asking of a node ended where the node doesn't
//! answer or as its case lets it go, and what the socket that
//! stands in for a node gone deaf tells of an asking.

use std::fs;
use std::os::unix::fs::DirBuilderExt;
use std::os::unix::process::ExitStatusExt;
use std::path::Path;
use std::process::{Child, Stdio};
use std::sync::{Arc, OnceLock, mpsc};
use std::time::{Duration, Instant};

use super::PATIENCE;
use super::process::mycelium;

/// Says `words` aloud, where whoever reads a run's output sees
/// them, a line's end after them.
pub fn aloud(words: &str) {
    use std::io::Write;
    let said = std::io::stderr().write_all(format!("{words}\n").as_bytes());
    said.expect("said aloud");
}

/// What a line of a node's journal opens the name of its link
/// with, where a measure says how a reading of it went (`LINK` in
/// `src/facts/built_from.rs`).
const LINK_READ: &str = "the link of this machine's sessions' harness at ";

/// Whether `line` is one a node's measure says of a reading of its
/// link that wasn't done within its second, or of that reading's
/// end (`Reads::within` in `src/facts/work_disk/in_time.rs`): what
/// a machine too busy to read in a second has it say. The node
/// opens the link's name so in those two lines and no other, so a
/// line reworded after that opening is still found here. The
/// opening is a copy, kept in step by hand with `LINK` in
/// `src/facts/built_from.rs`: a line more that a node came to
/// open so would be read as a late reading's too.
pub fn of_a_late_reading(line: &str) -> bool {
    line.contains(LINK_READ)
}

/// An asking of the node under a home that is begun: `mycelium
/// machine` run, what it prints read on a thread of its own.
pub struct Asking {
    runs: Child,
    prints: mpsc::Receiver<std::io::Result<Vec<u8>>>,
    ended: Ended,
}

/// How an asking let go was ended, as its `Drop` keeps it for a
/// case to ask after: the signal its process ended by, once that
/// `Drop` had told it to stop and waited for it, and no signal
/// where it had ended by itself before that. Nothing is kept of an
/// asking left running, or told to stop and never waited for.
type Ended = Arc<OnceLock<Option<i32>>>;

/// The signal an asking is told to stop by (`Child::kill`): the
/// same number on Linux and on a Mac.
const KILLED: i32 = 9;

impl Asking {
    /// Begins an asking of the node under `home`.
    pub fn of(home: &Path) -> Self {
        use std::io::Read;
        let mut asking = mycelium(home, &["machine"]);
        // What the asking says of why it fails is let through to
        // whoever reads the run.
        asking.stdout(Stdio::piped()).stderr(Stdio::inherit());
        let mut runs = asking.spawn().expect("mycelium runs");
        let mut out = runs.stdout.take().expect("what it prints is read");
        let (done, prints) = mpsc::channel();
        std::thread::spawn(move || {
            let mut all = Vec::new();
            let read = out.read_to_end(&mut all);
            let _ = done.send(read.map(|_| all));
        });
        let ended = Ended::default();
        Self {
            runs,
            prints,
            ended,
        }
    }

    /// Where its `Drop` keeps how the asking was ended: a case
    /// takes this before it lets the asking go, and asks after.
    fn ended(&self) -> Ended {
        Arc::clone(&self.ended)
    }

    /// What it prints, or none where it hadn't ended `within`: it
    /// is then ended as it is let go here (its `Drop`), so an
    /// asking no node answers stands in a case's way no longer
    /// than that.
    pub fn printed(mut self, within: Duration) -> Option<Vec<u8>> {
        let all = self.prints.recv_timeout(within).ok()?;
        self.runs.wait().expect("the asking ends");
        Some(all.expect("what it printed is read whole"))
    }
}

// An asking let go is ended with it, however its case ends: one
// that fails before it reads what its asking printed leaves no
// asking behind it, and one whose wait is out ([`Asking::printed`])
// is ended here and nowhere else.
impl Drop for Asking {
    fn drop(&mut self) {
        // One that can't be told to stop is not waited for, which
        // would have its case wait as long as it runs: an asking
        // nothing answers never ends by itself.
        if self.runs.kill().is_ok() {
            let ended = self.runs.wait().ok();
            let _ = self.ended.set(ended.and_then(|ended| ended.signal()));
        }
    }
}

/// A socket where a node's would be under `home`, that takes one
/// asking in and never answers it. What it tells: first whether
/// the asking said a whole line of what it asks, then whether it
/// hung up, which an asking does only as its process ends. It
/// reads for no longer than a start has, so an asking that never
/// hangs up is told as one and hangs no run. That tells an asking
/// ended from one left running only while an asking waits for its
/// answer longer than a start has: `mycelium machine` waits with no
/// bound (`Client::connect` in `src/client.rs`), and the day it is
/// given one shorter than that it hangs up by itself, so the cases
/// here that ask whether it was ended ask how it ended too
/// ([`Ended`]). Why it tells a no is said where a failed case's
/// reader sees it.
fn deaf(home: &Path) -> mpsc::Receiver<bool> {
    let folder = home.join("r").join("mycelium");
    let mut private = fs::DirBuilder::new();
    private.recursive(true).mode(0o700);
    private.create(&folder).expect("made");
    let deaf = std::os::unix::net::UnixListener::bind(folder.join("work.sock"));
    let deaf = deaf.expect("a socket that never answers");
    let (telling, told) = mpsc::channel();
    std::thread::spawn(move || tells(&deaf, &telling));
    told
}

/// What [`deaf`]'s socket tells of the one asking it takes in.
fn tells(deaf: &std::os::unix::net::UnixListener, telling: &mpsc::Sender<bool>) {
    use std::io::{BufRead, Read};
    // A wait run out is said as what it is: an asking still there.
    let why = |error: &std::io::Error| match error.kind() {
        std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut => {
            format!("the asking was still there after {PATIENCE:?}")
        }
        _ => error.to_string(),
    };
    let took = deaf.accept();
    let taken = took.map_err(|error| format!("took no asking in: {error}"));
    let taken = taken.and_then(|(asking, _)| {
        // A Mac refuses a socket its wait once the far end has
        // closed, where Linux takes it (`unset_for_an_end_gone` in
        // `src/client.rs`). The read that follows then ends at
        // once, so that refusal is passed over, on a Mac alone:
        // elsewhere it is a fault and said as its own, of an
        // asking that was taken in.
        let refused = asking.set_read_timeout(Some(PATIENCE)).err();
        let passed = |error: &std::io::Error| {
            cfg!(target_os = "macos") && error.kind() == std::io::ErrorKind::InvalidInput
        };
        if let Some(error) = refused.filter(|error| !passed(error)) {
            return Err(format!(
                "took an asking in and was refused its wait on it: {error}"
            ));
        }
        // What the asking had said is kept where its line's read
        // fails, so a wait run out on half a line is told with
        // that half.
        let mut asking = std::io::BufReader::new(asking);
        let mut asked = String::new();
        let read = asking.read_line(&mut asked).map(drop);
        Ok((asking, asked, read))
    });
    let whole = match &taken {
        Ok((_, asked, Ok(()))) if asked.ends_with('\n') => true,
        Ok((_, asked, Ok(()))) => {
            eprintln!("a socket that never answers was said no whole line: {asked:?}");
            false
        }
        Ok((_, asked, Err(error))) => {
            let said = why(error);
            eprintln!(
                "a socket that never answers read no whole line of an asking: {said}, having \
                 said {asked:?}"
            );
            false
        }
        Err(error) => {
            eprintln!("a socket that never answers {error}");
            false
        }
    };
    let _ = telling.send(whole);
    // An asking whose line's read failed is read no further: it is
    // told as not hung up, why having been said above.
    let hung_up = match taken {
        Ok((mut asking, _, Ok(()))) => match asking.read_to_end(&mut Vec::new()) {
            Ok(_) => true,
            Err(error) => {
                let said = why(&error);
                eprintln!("a socket that never answers saw no asking hang up: {said}");
                false
            }
        },
        Ok((_, _, Err(_))) | Err(_) => false,
    };
    let _ = telling.send(hung_up);
}

/// An asking of the node under `home` that has reached a socket
/// that never answers it ([`deaf`]) and said a whole line of what
/// it asks, with what that socket tells next: whether the asking
/// hung up.
fn unanswered(home: &Path) -> (Asking, mpsc::Receiver<bool>) {
    let told = deaf(home);
    let asking = Asking::of(home);
    assert_eq!(
        told.recv_timeout(PATIENCE * 2),
        Ok(true),
        "the asking reaches the socket and says a whole line of what it asks"
    );
    (asking, told)
}

// An asking no node answers is ended once its wait is out and said
// as none, so a case that asks a node gone deaf fails saying so and
// holds its run no longer: a socket that takes the asking in and
// never answers it stands where a node's would. No clock decides
// it: the asking is waited for until it has reached the socket and
// said a whole line of what it asks, however busy the machine, and
// only then given a wait, of nothing, since nothing answers however
// long it is. The
// socket's own end then reads until the asking hangs up, which it
// does only as its process ends; an asking still there after as
// long as a start has is let go, so one whose wait was lost, or
// that wasn't ended as it was let go, fails this case and hangs no
// run. What ends it is its `Drop`, as in the case below: this one
// holds that a wait run out is said as none. How it ended is asked
// too, which no wait of the asking's own answers for: by the signal
// its `Drop` stops it with, and waited for.
#[test]
fn an_asking_no_node_answers_is_ended_once_its_wait_is_out() {
    let home = tempfile::tempdir().expect("a home");
    let (asking, told) = unanswered(home.path());
    let ended = asking.ended();
    assert_eq!(
        asking.printed(Duration::ZERO),
        None,
        "an asking never answered prints nothing, its wait out"
    );
    assert_eq!(
        ended.get(),
        Some(&Some(KILLED)),
        "and it was told to stop as its wait ran out, and waited for: nothing kept is one \
         left running or never waited for, and no signal one that ended by itself"
    );
    assert_eq!(
        told.recv_timeout(PATIENCE * 2),
        Ok(true),
        "and its process was ended, so its end of the socket hung up"
    );
}

// An asking let go unread is ended with it: a case that fails
// before it reads what its asking printed leaves none behind. The
// socket's own end tells it as in the case above, reading until the
// asking hangs up, which it does only as its process ends, and how
// it ended is asked first: told to stop as the asking is let go and
// waited for, by no wait of its own.
#[test]
fn an_asking_let_go_unread_is_ended_with_it() {
    let home = tempfile::tempdir().expect("a home");
    let (asking, told) = unanswered(home.path());
    let ended = asking.ended();
    drop(asking);
    assert_eq!(
        ended.get(),
        Some(&Some(KILLED)),
        "it was told to stop as it was let go, and waited for: nothing kept is one left \
         running or never waited for, and no signal one that ended by itself"
    );
    assert_eq!(
        told.recv_timeout(PATIENCE * 2),
        Ok(true),
        "and its process was ended as it was let go, so its end of the socket hung up"
    );
}

// The socket that never answers tells an asking that said a whole
// line of what it asks from one that didn't: one that says half a
// line and hangs up is told as no whole line, so a case that waits
// on that word is held by an asking that asked, not by one that
// reached the socket and ended. It is then told as hung up, as an
// asking that was ended is.
#[test]
fn a_socket_that_never_answers_tells_half_a_line_from_a_whole_one() {
    use std::io::Write;
    let home = tempfile::tempdir().expect("a home");
    let told = deaf(home.path());
    let socket = home.path().join("r").join("mycelium").join("work.sock");
    let mut asking = std::os::unix::net::UnixStream::connect(socket).expect("reached");
    asking.write_all(b"{\"half").expect("half a line is said");
    drop(asking);
    assert_eq!(
        told.recv_timeout(PATIENCE * 2),
        Ok(false),
        "half a line and a hang-up is no whole line of what an asking asks"
    );
    assert_eq!(
        told.recv_timeout(PATIENCE * 2),
        Ok(true),
        "and an asking that said half a line and went is told as hung up"
    );
}

/// How many runs a case has at the least before it fails as one
/// that judged nothing ([`judged`]).
const RUNS: u32 = 3;

/// Runs a case, `once`, until it judges: one that ends with none,
/// its node having said a reading of its link wasn't done in time
/// (`ask`), judged nothing, so it is run anew, its nodes started
/// again and that said aloud. No case is passed unjudged: it fails,
/// and says so, where no run judged in [`RUNS`] of them nor for as
/// long as a start has, so the last run may end later than that.
/// A case is named with the line it is judged from, which tells
/// one part of a case from the next.
#[track_caller]
pub fn judged<Once: Fn() -> Option<()>>(once: Once) {
    let case = std::any::type_name::<Once>();
    let case = format!(
        "{case}, judged from line {}",
        std::panic::Location::caller().line()
    );
    judged_within(&case, PATIENCE, aloud, once);
}

/// [`judged`] of the case named `case`, with `patience` for as long
/// as a start has and each run anew said by `says`.
fn judged_within<Once: Fn() -> Option<()>>(
    case: &str,
    patience: Duration,
    says: impl Fn(&str),
    once: Once,
) {
    let until = Instant::now() + patience;
    let mut runs = 1;
    while once().is_none() {
        assert!(
            runs < RUNS || Instant::now() < until,
            "{case} judged nothing in {runs} runs: at each a reading of its node's link wasn't \
             done within its second"
        );
        says(&format!(
            "{case} is run anew: a reading of its node's link wasn't done within its second"
        ));
        runs += 1;
    }
}

// What decides that a case judged nothing is how a node opens the
// name of its link where it says how a reading of it went: the two
// lines a measure says of a reading not done in time are such
// lines, and so is one that says other words after that opening;
// the work disk's line of the same shape, the line a node says as
// it takes the link it is told and the line that says a build's
// file can't be read are not. The lines are copies, kept in step
// by hand with the library's own cases of them.
#[test]
fn a_line_of_a_links_late_reading_is_told_by_how_the_node_opens_its_links_name() {
    let late = [
        "the link of this machine's sessions' harness at /a/current wasn't read within 1 s, so \
         its measure says none of it and begins no other read until that one ends",
        "the read of the link of this machine's sessions' harness at /a/current that wasn't \
         done within 1 s has ended, so it is read anew",
        "the link of this machine's sessions' harness at /a/current was late, in other words",
    ];
    for line in late {
        assert!(of_a_late_reading(line), "a late reading's line: {line}");
    }
    let other = [
        "this machine's work disk at /a/data wasn't read within 1 s, so its measure says none \
         of it and begins no other read until that one ends",
        "mycelium: kestrel's node is told /a/current as the link its sessions' harness stands at",
        "/a/current/share/agentic-harness/commit can't be read: Not a directory (os error 20), \
         so this machine says nothing of the commit its harness was built from",
    ];
    for line in other {
        assert!(!of_a_late_reading(line), "no late reading's line: {line}");
    }
}

// A case that judged nothing is run anew until it judges, past its
// three runs while its wait lasts, and one that judges is run no
// more: a body that judges only at its fifth run is run five times,
// each of its four runs anew said. Its wait is a day, which no run
// outlasts, so no clock decides how many runs it has.
#[test]
fn a_case_that_judged_nothing_is_run_anew_until_it_judges() {
    let (runs, said) = (std::cell::Cell::new(0), std::cell::RefCell::new(Vec::new()));
    let says = |words: &str| said.borrow_mut().push(words.to_owned());
    judged_within("a case", Duration::from_secs(86_400), says, || {
        runs.set(runs.get() + 1);
        (runs.get() > RUNS + 1).then_some(())
    });
    assert_eq!(
        runs.get(),
        RUNS + 2,
        "run anew past its three runs while its wait lasts, and no more once it judged"
    );
    assert_eq!(
        said.into_inner(),
        ["a case is run anew: a reading of its node's link wasn't done within its second"; 4],
        "and each of its runs anew is said"
    );
}

// A case that never judges is passed by nothing: its wait out, it
// fails once it has had its three runs, saying how many it had.
// The wait is one over all its runs, begun before the first: the
// first run here outlasts it, so a wait begun anew at each run
// would have the case run a fourth time. One run past its three
// fails it in other words, so that, and a case let run for ever,
// fails here and hangs no run.
#[test]
#[should_panic(expected = "a case judged nothing in 3 runs: at each a reading of its node's link")]
fn a_case_that_never_judges_fails_once_its_runs_and_its_wait_are_out() {
    let runs = std::cell::Cell::new(0);
    let wait = Duration::from_millis(20);
    judged_within(
        "a case",
        wait,
        |_| (),
        || {
            runs.set(runs.get() + 1);
            assert!(runs.get() <= RUNS, "it was run past the runs it has");
            if runs.get() == 1 {
                // The case's whole wait passes here, so it is out
                // before its second run begins.
                std::thread::sleep(wait);
            }
            None
        },
    );
}
