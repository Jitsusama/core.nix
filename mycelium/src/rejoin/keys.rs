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

#[cfg(test)]
mod tests {
    use super::*;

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

    // No case set a terminal's hang-up against a key (our council on
    // the change that cut a join's parts out, 12 December 2026). A
    // terminal that hangs up has gone, whatever was typed at it: a
    // close typed and not yet read, or half spelt, ends the window as
    // its join ended. [`typed`] reads this process's own terminal, so
    // the test runs itself again as a process that reads one made
    // here and ends as the window would.
    #[test]
    fn a_terminal_that_hangs_up_with_a_key_typed_or_half_spelt_has_gone() {
        use rustix::event::{PollFd, PollFlags, poll};
        use rustix::termios::{LocalModes, OptionalActions, tcgetattr, tcsetattr};
        const NAME: &str = "a_terminal_that_hangs_up_with_a_key_typed_or_half_spelt_has_gone";
        const READS: &str = "MYCELIUM_TEST_READS";
        if std::env::var_os(READS).is_some() {
            let (_stands, left) = std::os::unix::net::UnixStream::pair().expect("a pair");
            let key = typed(&AtomicBool::new(true), &left).expect("a key, the pair standing");
            std::process::exit(closes(key, 7).map_or(0, i32::from));
        }
        let (_, tests) = module_path!().split_once("::").expect("in a crate");
        let mut reader = std::process::Command::new(std::env::current_exe().expect("this test"));
        reader.arg(format!("{tests}::{NAME}"));
        reader.args(["--exact", "--nocapture"]).env(READS, "1");
        reader.stdout(std::process::Stdio::null());
        // The keys typed, whether the reader has taken them before the
        // terminal hangs up, and what the window then ends with.
        for (keys, taken, ends) in [
            (&b"\x03"[..], false, 7),
            (b"\x1b[99;5", true, 7),
            // Spelt whole, the same key is the person's own close.
            (b"\x1b[99;5u", true, i32::from(INTERRUPTED)),
        ] {
            let (other_end, terminal) = pty_process::blocking::open().expect("a terminal");
            let mut modes = tcgetattr(&terminal).expect("the terminal's modes");
            modes.local_modes -= LocalModes::ICANON | LocalModes::ISIG | LocalModes::ECHO;
            tcsetattr(&terminal, OptionalActions::Now, &modes).expect("keys come as typed");
            let wrote = rustix::io::write(&other_end, keys);
            assert_eq!(wrote, Ok(keys.len()), "the keys are typed");
            let waits = || rustix::io::ioctl_fionread(&terminal).expect("how much waits there");
            let mut says = [PollFd::new(&terminal, PollFlags::IN)];
            while waits() < keys.len() as u64 {
                let _ = poll(&mut says, None);
            }
            let read = rustix::io::fcntl_dupfd_cloexec(&terminal, 0).expect("the terminal again");
            reader.stdin(read);
            let mut reading = if taken {
                let mut reading = reader.spawn().expect("the reader starts");
                while waits() > 0 {
                    let ended = reading.try_wait().expect("the reader is asked after");
                    assert!(ended.is_none() || waits() == 0, "it ended with keys unread");
                    std::thread::yield_now();
                }
                drop(other_end);
                reading
            } else {
                drop(other_end);
                // No reader comes before the terminal says it went: a
                // program another test starts may hold its other end.
                while !poll(&mut says, None).is_ok_and(|_| says[0].revents().intersects(gone())) {
                    std::thread::yield_now();
                }
                reader.spawn().expect("the reader starts")
            };
            let ended = reading.wait().expect("the reader ends").code();
            let keys = keys.escape_ascii();
            assert_eq!(ended, Some(ends), "{keys}, taken first: {taken}");
        }
    }
}
