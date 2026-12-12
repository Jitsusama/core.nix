//! The keys a person types at a window that hears them ([`Key`]):
//! each byte read as its terminal hands it over, plain or spelt out
//! after an escape, until one says anything ([`typed`]). Two windows
//! hear them. One stays on a join that ended, and what a key closes
//! it with is here ([`closes`]). The other waits on a carry, and
//! what a key closes that one with is `waited.rs`'s.

use std::sync::atomic::{AtomicBool, Ordering};

use super::INTERRUPTED;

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
pub(super) const CTRL_C: u8 = 3;

/// Ctrl+D as such a terminal hands it over: read by the line, a
/// terminal ends what is typed at it and hands no byte over.
pub(super) const CTRL_D: u8 = 4;

/// The byte that opens a key spelt out as a control sequence.
pub(super) const ESCAPE: u8 = 0x1b;

/// The most bytes of a key spelt out that are kept: a longer one
/// spells no key this window knows.
pub(super) const SPELT_WITHIN: usize = 24;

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
pub(super) fn spelt(spelling: &[u8]) -> Option<Key> {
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
pub(super) fn heard(spelling: &mut Option<Vec<u8>>, byte: u8) -> Option<Key> {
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
pub(super) fn gone() -> rustix::event::PollFlags {
    use rustix::event::PollFlags;
    PollFlags::HUP | PollFlags::ERR | PollFlags::NVAL
}

/// Whether a read of `terminal` that came back empty is the end of
/// what is typed there: it answers for its modes, is read by the
/// line, and says no hang-up asked again at once. An ask a signal
/// cut short says nothing either way and is asked again, as where
/// a terminal is waited on.
pub(super) fn ended(terminal: &impl std::os::fd::AsFd) -> bool {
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
///
/// [`Joining::hears`]: super::Joining::hears
/// [`Hearing`]: super::Hearing
pub(super) fn typed(returns: &AtomicBool, left: &std::os::unix::net::UnixStream) -> Option<Key> {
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
pub(super) fn closes(key: Key, ended: u8) -> Option<u8> {
    match key {
        Key::Return => None,
        Key::CtrlC | Key::Ended => Some(INTERRUPTED),
        Key::Gone => Some(ended),
    }
}
