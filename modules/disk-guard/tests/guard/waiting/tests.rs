//! The cases of `waiting`: what takes a wait as hung, what a long
//! wait says, and what its working thread does.

use super::{
    FIRST, HUNG, LONGEST, SAID, SOONER, SUITE, SetOnLeaving, Waited, Working, beside, heard,
    heard_through, hung, kept, read, still, told, until,
};
use std::io::Write;
use std::panic::Location;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

/// `whole`, short of it by `by`, which is no more than it.
fn short(whole: Duration, by: Duration) -> Duration {
    whole
        .checked_sub(by)
        .expect("a time short of another by more than itself")
}

/// What a failure caught as it unwound said.
fn said(failed: Result<(), Box<dyn std::any::Any + Send>>) -> String {
    let failed = failed.expect_err("it went on with its patience spent");
    failed
        .downcast_ref::<String>()
        .cloned()
        .unwrap_or_else(|| "a failure that said nothing".to_owned())
}

#[test]
fn a_wait_ends_at_the_look_that_finds_what_it_waits_for() {
    let mut looks = 0;
    until("a fourth look", || {
        looks += 1;
        looks == 4
    });
    assert_eq!(looks, 4, "it looked on until it was so and no further");
    let (says, hears) = std::sync::mpsc::channel();
    let sender = std::thread::spawn(move || says.send(7));
    assert_eq!(heard("a seven", &hears), 7, "what was sent");
    sender.join().unwrap().unwrap();
}

#[test]
fn a_wait_pauses_a_quarter_longer_each_look_up_to_its_longest() {
    let mut waited = Waited::pausing(LONGEST * 16 / 25);
    let mut pauses = Vec::new();
    for _ in 0..4 {
        pauses.push(waited.pause);
        waited.lengthens();
    }
    assert_eq!(
        pauses,
        [LONGEST * 16 / 25, LONGEST * 4 / 5, LONGEST, LONGEST],
        "a quarter longer each time, to the longest"
    );
    let mut quick = Waited::pausing(FIRST * 4);
    quick.pauses(|| "nothing: the wait has only begun".to_owned());
    assert_eq!(quick.pause, FIRST * 5, "a pause taken lengthens the next");
}

#[test]
fn a_wait_goes_on_until_as_much_was_given_since_it_began_as_it_has_patience_for() {
    static OWN: Working = Working::new(true);
    let says = |given: Duration| OWN.given.store(kept(given), Ordering::Relaxed);
    // Begun with an hour given already, which is none of its own.
    let (hour, nearly) = (Duration::from_hours(1), HUNG.saturating_sub(FIRST));
    says(hour);
    let mut waited = Waited::judged_by(FIRST, &OWN);
    assert_eq!(waited.patience, HUNG, "a wait has the patience all have");
    let unmet = || "a word that never comes".to_owned();
    assert_eq!(waited.goes_on(unmet), Duration::ZERO, "none given yet");
    // One given more patience goes on past where the others end.
    let mut patient = Waited::judged_by(FIRST, &OWN);
    patient.patience = HUNG * 2;
    says(hour + nearly);
    waited.pauses(unmet);
    assert_eq!(waited.goes_on(unmet), nearly, "short of its patience");
    says(short(hour + HUNG * 2, FIRST));
    assert_eq!(patient.goes_on(unmet), HUNG + nearly, "within its own");
    let failed = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        waited.goes_on(unmet);
    }));
    assert_eq!(
        said(failed),
        hung(short(HUNG * 2, FIRST), false, "a word that never comes"),
        "what a hung wait says"
    );
}

// A fault that hangs one wait most often hangs every case that waits
// on the same, and each kept the run its whole two minutes more.
#[test]
fn a_wait_is_taken_as_hung_a_tenth_as_soon_once_another_of_its_run_was() {
    static OWN: Working = Working::new(true);
    static OTHER: Working = Working::new(true);
    let says = |given: Duration| OWN.given.store(kept(given), Ordering::Relaxed);
    let unmet = || "a word that never comes".to_owned();
    let (first, next) = (
        Waited::judged_by(FIRST, &OWN),
        Waited::judged_by(FIRST, &OWN),
    );
    let sooner = HUNG / SOONER;
    says(sooner);
    assert_eq!(next.goes_on(unmet), sooner, "none was taken as hung yet");
    says(HUNG);
    let failed = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        first.goes_on(unmet);
    }));
    assert_eq!(
        said(failed),
        hung(HUNG, false, "a word that never comes"),
        "the first, at its whole patience"
    );
    // One under way as the first was taken, with as much given: the
    // run is red, and a wait begun before the verdict keeps it no
    // longer than one begun after.
    let failed = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        next.goes_on(unmet);
    }));
    assert_eq!(
        said(failed),
        hung(HUNG, true, "a word that never comes"),
        "one under way as the first was taken, at a tenth from its next look"
    );
    // Begun now, with as much given already as hung the first.
    let (mut later, last) = (
        Waited::judged_by(FIRST, &OWN),
        Waited::judged_by(FIRST, &OWN),
    );
    says(short(HUNG + sooner, FIRST));
    assert_eq!(
        later.goes_on(unmet),
        short(sooner, FIRST),
        "short of a tenth"
    );
    // Its word names the patience it is held to now: naming the two
    // minutes, the log of a red run said each wait left had ten
    // times as long as it did.
    later.says_from = Duration::ZERO;
    let word = later.word(short(sooner, FIRST), unmet, Location::caller());
    let word = word.expect("a word at the first look of a wait that says from its start");
    assert!(
        word.ends_with("of the 12 s it is taken as hung at"),
        "a wait taken as hung a tenth as soon says another patience: {word}"
    );
    says(HUNG + sooner);
    let failed = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        last.goes_on(unmet);
    }));
    assert_eq!(
        said(failed),
        hung(sooner, true, "a word that never comes"),
        "one after it, at a tenth, saying why so soon"
    );
    OTHER
        .given
        .store(kept(short(HUNG, FIRST)), Ordering::Relaxed);
    let apart = Waited::judged_by(FIRST, &OTHER);
    OTHER
        .given
        .store(kept(short(HUNG * 2, FIRST * 2)), Ordering::Relaxed);
    assert_eq!(
        apart.goes_on(unmet),
        short(HUNG, FIRST),
        "a wait judged by another thread keeps its whole patience"
    );
}

// A real wait took its word of what was given through three changes
// of unit, and no case held any: read a thousand times too slow no
// wait was ever hung, and a thousand times too fast a healthy wait
// on a loaded builder was. The changes are held here, each alone:
// that the working thread keeps what its clock told, only the case
// below over a real thread shows, and from one side.
#[test]
fn what_a_working_thread_was_given_is_read_as_it_was_kept() {
    let given = Duration::new(3, 250_000_007);
    assert_eq!(read(kept(given)), given, "to the nanosecond");
    let clock = libc::timespec {
        tv_sec: 3,
        tv_nsec: 250_000_007,
    };
    assert_eq!(told(&clock), given, "what a thread's clock told, whole");
    let waited = Waited::begun();
    assert!(
        std::ptr::eq(waited.working, &raw const SUITE),
        "a case's wait is judged by the suite's working thread"
    );
    assert!(!SUITE.stands_in, "which a thread works for");
}

// The one case that takes a wait as hung by a thread that works. A
// thread is given no more processor than time passes, on any host,
// so a wait hung before its patience in plain time read too much.
// On a host that gives the thread none it never ends, as no wait is
// hung there, and says in the build's log what it waits for.
#[test]
fn a_wait_is_taken_as_hung_by_what_a_thread_that_works_was_given() {
    static OWN: Working = Working::new(false);
    let patience = Duration::from_millis(20);
    let began = std::time::Instant::now();
    let mut waited = Waited::judged_by(FIRST, &OWN);
    waited.patience = patience;
    let failed = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        loop {
            waited.pauses(|| "what never comes".to_owned());
        }
    }));
    let said = said(failed);
    let passed = began.elapsed();
    assert!(
        said.starts_with("taken as hung: the suite's working thread has been given ")
            && said.ends_with("and there still wasn't what never comes"),
        "{said}"
    );
    assert!(
        passed >= patience,
        "taken as hung {passed:?} on, before its thread could have been given {patience:?}"
    );
}

// With a patience of nothing this passed whatever its looks counted:
// it holds the whole patience, all of it given since the wait began.
#[test]
#[should_panic(
    expected = "taken as hung: the suite's working thread has been given 120.0 s of processor \
                time since the wait began, and there still wasn't an answer"
)]
fn a_wait_on_a_sender_that_says_nothing_is_taken_as_hung_as_any_other() {
    static OWN: Working = Working::new(true);
    let (says, hears) = std::sync::mpsc::channel::<u8>();
    let spent = Waited::judged_by(FIRST, &OWN);
    OWN.given.store(kept(HUNG), Ordering::Relaxed);
    // To the build's log: looks at fault that never fail say so there.
    heard_through(spent, "an answer", &hears, &mut std::io::stderr());
    drop(says);
}

#[test]
#[should_panic(expected = "its sender ended with no word of an answer")]
fn a_wait_on_a_sender_that_ended_without_a_word_fails_at_once() {
    let (says, hears) = std::sync::mpsc::channel::<u8>();
    drop(says);
    heard("an answer", &hears);
}

/// A build's log that hands each piece written to it on to `heard`.
struct Heard(std::sync::mpsc::Sender<String>);

impl Write for Heard {
    fn write(&mut self, piece: &[u8]) -> std::io::Result<usize> {
        // One that nobody hears any more is nothing a wait turns on.
        let _ = self.0.send(String::from_utf8_lossy(piece).into_owned());
        Ok(piece.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

// A long wait's word is spaced by its looks: at every pause it kept a
// hung build from ever going silent, which is what ends one where
// the working thread is given too little to fail the wait.
#[test]
fn a_long_wait_says_what_it_still_waits_for_after_twice_as_many_silent_looks_each_time() {
    static OWN: Working = Working::new(true);
    let mut waited = Waited::judged_by(short(SAID, FIRST), &OWN);
    let at = Location::caller();
    let says = |waited: &mut Waited| {
        let word = waited.word(Duration::from_secs(3), || "a late word".to_owned(), at);
        word.is_some()
    };
    assert!(!says(&mut waited), "before a pause of ten seconds");
    waited.pause = SAID;
    let said: Vec<bool> = (0..12).map(|_| says(&mut waited)).collect();
    let spaced = [1, 0, 1, 0, 0, 1, 0, 0, 0, 0, 1, 0].map(|word| word == 1);
    assert_eq!(said, spaced, "at once, then after one, two and four");
    let word = still(Duration::from_secs(3), HUNG, "a late word", at);
    let case = "a_long_wait_says_what_it_still_waits_for_after_twice_as_many_silent_looks";
    assert!(
        word.starts_with("disk-guard's suite still waits for a late word, in waiting::")
            && word.contains(case)
            && word.contains(&format!(" at {}:{}: ", file!(), at.line()))
            && word.ends_with(
                "given 3.0 s of processor time since the wait began, of the 120 s it is \
                 taken as hung at"
            ),
        "{word}"
    );
}

// A wait on a sender said nothing however long it grew, so the first
// one hung on a builder that ends its build from outside left no word.
#[test]
fn a_wait_on_a_sender_says_what_it_still_waits_for_as_one_that_pauses_does() {
    static OWN: Working = Working::new(true);
    let (says, hears) = std::sync::mpsc::channel();
    let (logs, logged) = std::sync::mpsc::channel();
    let mut waited = Waited::judged_by(FIRST, &OWN);
    // From its first look, where a real wait says so from its tenth second.
    waited.says_from = Duration::ZERO;
    // The sender answers once the wait has said it still waits.
    let sender = std::thread::spawn(move || {
        let word: String = heard("the wait's word in its log", &logged);
        says.send(7).unwrap();
        word
    });
    let below = line!() + 1;
    let sent = heard_through(waited, "a seven", &hears, &mut Heard(logs));
    assert_eq!(sent, 7, "what was sent");
    let word = sender.join().unwrap();
    // The place is the case's own line, which each helper from the
    // case down to the look hands on: one that didn't named a line of
    // the helpers' file for every wait in a build's log.
    assert!(
        word.starts_with("disk-guard's suite still waits for a seven, in waiting::")
            && word.contains(&format!(" at {}:{below}: ", file!())),
        "{word}"
    );
}

// The thread took a core for the whole run where a wait's end didn't
// take its count back, and a wait begun while it slept had nothing
// to be taken as hung by where its start didn't wake it; no case
// told either, and the one over the thread passed on any other
// case's wait. So this holds a thread of its own, through waits the
// suite's thread judges: a fault in it fails here by name. That the
// thread rests once it is told to, no case shows: only time tells a
// thread that sleeps from one that spins, and no case turns on time.
#[test]
fn a_working_thread_works_for_a_wait_is_told_to_rest_at_its_end_and_wakes_for_the_next() {
    static OWN: Working = Working::new(false);
    let waited = Waited::judged_by(FIRST, &OWN);
    let first = OWN.given();
    until(
        "a working thread of the case's own to be given processor",
        || OWN.given() > first,
    );
    let slept = OWN.slept.load(Ordering::Relaxed);
    drop(waited);
    until("that thread to find no wait under way", || {
        OWN.slept.load(Ordering::Relaxed) > slept
    });
    // At rest, it says no more of what it was given until it is woken.
    let stood = OWN.given();
    let _again = Waited::judged_by(FIRST, &OWN);
    until("that thread to work again for the next wait", || {
        OWN.given() > stood
    });
    assert_eq!(
        OWN.thread().map(|(_, lowered)| *lowered),
        Some(cfg!(target_os = "linux")),
        "it works at idle priority wherever what is waited on does"
    );
}

// A working thread that ended left what it was given standing still,
// so no wait was hung again and none said why.
#[test]
#[should_panic(expected = "the suite's working thread ended, so no wait is taken as hung by it")]
fn a_wait_whose_working_thread_ended_fails_saying_so() {
    static OWN: Working = Working::new(false);
    let ended = std::thread::spawn(|| ());
    until("a thread that does nothing to end", || ended.is_finished());
    assert!(
        OWN.thread.set((ended, false)).is_ok(),
        "it had no thread yet"
    );
    Waited::judged_by(FIRST, &OWN).pauses(|| "a word".to_owned());
}

// Each side told the other it was done only as it returned, so a
// waiter taken as hung left the work to its stand-in's ten minutes,
// and work that failed left its waiter to be taken as hung.
#[test]
fn a_side_that_fails_tells_the_one_beside_it_that_it_left() {
    for waiter_fails in [true, false] {
        let told = AtomicBool::new(false);
        let fails = |_: &AtomicBool| panic!("a side that failed");
        let hears = |left: &AtomicBool| {
            until("the side beside it to have left", || {
                left.load(Ordering::Relaxed)
            });
            told.store(true, Ordering::Relaxed);
        };
        let failed = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            if waiter_fails {
                beside(fails, hears);
            } else {
                beside(hears, fails);
            }
        }));
        assert!(failed.is_err(), "the failure is the case's too");
        assert!(
            told.load(Ordering::Relaxed),
            "the other side wasn't told, the waiter the one that failed ({waiter_fails})"
        );
    }
}

// A wait's word names its case by its thread's name, and a waiter
// beside its case waits on a thread of its own: unnamed, its word
// said nothing of which case it waited for.
#[test]
fn a_waiter_beside_its_case_bears_the_cases_name() {
    let name = || std::thread::current().name().map(str::to_owned);
    let (says, said) = std::sync::mpsc::channel();
    beside(
        move |_| {
            // The case holds the other end until this side is done.
            says.send(name()).unwrap();
        },
        |_| (),
    );
    let waiter = said.recv().expect("the waiter's side never ran");
    assert!(
        waiter.is_some() && waiter == name(),
        "a waiter beside its case is named {waiter:?}, the case {:?}",
        name()
    );
}

#[test]
fn a_flag_is_set_as_its_holder_leaves_by_a_failure_too() {
    let (left, failed) = (AtomicBool::new(false), AtomicBool::new(false));
    drop(SetOnLeaving(&left));
    assert!(left.load(Ordering::Relaxed), "set as its holder returned");
    let unwound = std::panic::catch_unwind(|| {
        let _set = SetOnLeaving(&failed);
        panic!("a waiter taken as hung");
    });
    assert!(unwound.is_err(), "the holder failed");
    assert!(failed.load(Ordering::Relaxed), "set as its holder failed");
}
