//! The terminal this process reads, as the command found it: its
//! modes kept as the command began ([`terminal_kept`]), set to hand
//! each key over as typed where a hold's own program hears keys and
//! where a window waits on a carry ([`keys_come_as_typed`]), and put
//! back as each try begins and as the command ends
//! ([`terminal_put_back`]). A join that is killed puts nothing back.

use std::sync::atomic::{AtomicBool, Ordering};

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
///
/// [`rejoin`]: super::rejoin
static AS_BEGUN: std::sync::Mutex<Option<rustix::termios::Termios>> = std::sync::Mutex::new(None);

/// Whether the terminal this process reads was set to hand each
/// key over as typed and is yet to be put back.
static AS_TYPED: AtomicBool = AtomicBool::new(false);

/// Keeps the modes the terminal this process reads has now as those
/// it had as the command began; none where what is read is no
/// terminal.
pub(super) fn terminal_kept() {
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
///
/// [`rejoin`]: super::rejoin
pub(super) fn terminal_put_back() {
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
pub(super) fn sets_unasked(terminal: std::os::fd::BorrowedFd<'_>) -> bool {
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
pub(super) fn keys_come_as_typed() {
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
