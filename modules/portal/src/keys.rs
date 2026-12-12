//! Keys on their way to the cell. The portal reads every key itself, since
//! some are its own, so a key meant for the cell is written again as the
//! cell's own terminal would have sent it: in the keyboard modes the cell
//! asked for, which are rarely the ones the window's terminal is in. pi
//! asks for kitty's keyboard protocol and tells Shift+Return from Return
//! by it; a shell asks for nothing and reads the oldest spellings.
//!
//! Long because how each key is spelt in each mode a cell asks for is
//! tested here beside it, a key's bytes being all a case holds it to.

use alacritty_terminal::term::TermMode;
use crossterm::event::{
    Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers, KeyboardEnhancementFlags,
};
use terminput::{Encoding, KittyFlags};
use terminput_crossterm::to_terminput;

/// The byte every escape sequence starts with.
const ESCAPE: u8 = 0x1b;

/// The keyboard protocol flags the cell asked for, in the encoder's bits.
fn kitty(mode: TermMode) -> KittyFlags {
    [
        (
            TermMode::DISAMBIGUATE_ESC_CODES,
            KittyFlags::DISAMBIGUATE_ESCAPE_CODES,
        ),
        (TermMode::REPORT_EVENT_TYPES, KittyFlags::REPORT_EVENT_TYPES),
        (
            TermMode::REPORT_ALTERNATE_KEYS,
            KittyFlags::REPORT_ALTERNATE_KEYS,
        ),
        (
            TermMode::REPORT_ALL_KEYS_AS_ESC,
            KittyFlags::REPORT_ALL_KEYS_AS_ESCAPE_CODES,
        ),
    ]
    .into_iter()
    .filter(|(asked, _)| mode.contains(*asked))
    .fold(KittyFlags::empty(), |flags, (_, flag)| flags | flag)
}

/// What the window's own terminal is asked to report, given what the
/// cell asked of its: always enough to tell Escape and a modified key
/// from the letters they once shared a spelling with, since the portal's
/// own keys need that, and a key's release only where the cell wants it.
/// Every key as an escape code is never asked for: the window's terminal
/// would then send text as codes without the text they type, and the
/// cell is better sent what was typed. Nor are a key's other spellings:
/// a terminal that sends them has Shift folded into the letter by the
/// reader here, so Ctrl+Shift+P would reach the cell as Ctrl+P, and the
/// encoder writes the shifted spelling itself for a cell that asked.
pub fn asked_of_terminal(mode: TermMode) -> KeyboardEnhancementFlags {
    let mut flags = KeyboardEnhancementFlags::DISAMBIGUATE_ESCAPE_CODES;
    if mode.contains(TermMode::REPORT_EVENT_TYPES) {
        flags |= KeyboardEnhancementFlags::REPORT_EVENT_TYPES;
    }
    flags
}

/// A key or a paste as the cell's terminal would send it in the cell's
/// modes; nothing for what the cell didn't ask to hear, as a key's
/// release, or what a terminal never sends, as a resize. What the mouse
/// did is spelt by `mouse` and where the focus is by `focus`, which
/// the window says to a cell by what it has told it: both are nothing
/// here.
pub fn typed(event: &Event, mode: TermMode) -> Option<Vec<u8>> {
    match event {
        Event::Key(key) => key_typed(*key, mode),
        Event::Paste(text) => Some(pasted(text, mode)),
        Event::FocusGained | Event::FocusLost | Event::Mouse(_) | Event::Resize(..) => None,
    }
}

/// That its terminal has the focus, or has lost it, as a terminal
/// says either to a program that asked to hear.
pub fn focus(has: bool) -> Vec<u8> {
    let says = if has { b'I' } else { b'O' };
    vec![ESCAPE, b'[', says]
}

fn encoded(event: &Event, encoding: Encoding, room: usize) -> Option<Vec<u8>> {
    let event = to_terminput(event.clone()).ok()?;
    let mut bytes = vec![0; room];
    let written = event.encode(&mut bytes, encoding).ok()?;
    bytes.truncate(written);
    (!bytes.is_empty()).then_some(bytes)
}

/// Whether a key is Return, Tab or Backspace, which kitty's protocol
/// leaves as they always were while they're pressed alone, so a shell
/// can still be typed into after a program that asked for the protocol
/// dies without giving it back; only a cell that asked for every key as
/// an escape code hears them otherwise.
fn stays_plain(key: &KeyEvent, flags: KittyFlags) -> bool {
    matches!(key.code, KeyCode::Enter | KeyCode::Tab | KeyCode::Backspace)
        && key.modifiers.is_empty()
        && !flags.contains(KittyFlags::REPORT_ALL_KEYS_AS_ESCAPE_CODES)
}

fn key_typed(mut key: KeyEvent, mode: TermMode) -> Option<Vec<u8>> {
    let flags = kitty(mode);
    if stays_plain(&key, flags) {
        // Nor is one of them ever said released.
        return (key.kind != KeyEventKind::Release)
            .then(|| {
                key.kind = KeyEventKind::Press;
                encoded(&Event::Key(key), Encoding::Xterm, 8)
            })
            .flatten();
    }
    if !flags.contains(KittyFlags::REPORT_EVENT_TYPES) {
        match key.kind {
            KeyEventKind::Press => {}
            // A key held down types again, as it does in any terminal.
            KeyEventKind::Repeat => key.kind = KeyEventKind::Press,
            KeyEventKind::Release => return None,
        }
    }
    let encoding = if flags.is_empty() {
        if let Some(bytes) = controlled(&key) {
            return Some(bytes);
        }
        Encoding::Xterm
    } else {
        Encoding::Kitty(flags)
    };
    let mut bytes = ended_once(encoded(&Event::Key(key), encoding, 64)?);
    // An arrow, Home or End alone is spelt with an O in the bracket's
    // place while the cell has its cursor keys in application mode, as
    // vi and less ask.
    if mode.contains(TermMode::APP_CURSOR)
        && let [ESCAPE, bracket @ b'[', b'A'..=b'D' | b'H' | b'F'] = bytes.as_mut_slice()
    {
        *bracket = b'O';
    }
    Some(bytes)
}

/// A key's sequence with the tilde that ends it at its end. The encoder
/// writes Page Up and Page Down, for a cell that asked for kitty's
/// protocol, with their tilde ahead of what is held and whether the key
/// was let go, and a `u` after: `5~;5:3u` where kitty sends `5;5:3~`.
/// A cell reads the tilde as the key's end and the rest as typed, so pi
/// scrolled a page and found `;5u` in its box. The tilde is moved to
/// the end, where it takes the `u`'s place; no other key's sequence has
/// one before its end.
fn ended_once(mut bytes: Vec<u8>) -> Vec<u8> {
    let last = bytes.len().saturating_sub(1);
    if let Some(early) = bytes.iter().position(|byte| *byte == b'~')
        && bytes[last] == b'u'
    {
        bytes[last] = b'~';
        bytes.remove(early);
    }
    bytes
}

/// Ctrl with a key, as a cell that asked for no protocol reads it: the
/// one byte terminals have always sent, after an escape where Alt is
/// held too. The window's terminal says the key itself, since it's asked
/// to tell such keys apart, and the byte is worked out here because the
/// encoder knows it for letters and digits only, which would leave a
/// shell deaf to Ctrl+\ and Ctrl+]. With Shift held the terminal names
/// the key under the symbol, as `-` for Ctrl+_, and the symbol is read
/// as an American keyboard has it, the one layout that can be known
/// here; a letter's byte is the same with Shift or without.
fn controlled(key: &KeyEvent) -> Option<Vec<u8>> {
    let KeyCode::Char(pressed) = key.code else {
        return None;
    };
    let held = key.modifiers;
    let others = held.difference(KeyModifiers::CONTROL | KeyModifiers::ALT | KeyModifiers::SHIFT);
    if !held.contains(KeyModifiers::CONTROL) || !others.is_empty() {
        return None;
    }
    let shifted = held.contains(KeyModifiers::SHIFT);
    let byte = match (pressed.to_ascii_lowercase(), shifted) {
        (' ' | '@' | '2', _) => 0x00,
        (letter @ 'a'..='z', _) => u8::try_from(letter).ok()? - b'a' + 1,
        ('[' | '3', false) => 0x1b,
        ('\\' | '4', false) => 0x1c,
        (']' | '5', false) => 0x1d,
        ('^' | '6', _) => 0x1e,
        ('_' | '-', _) | ('/' | '7', false) => 0x1f,
        ('?', _) | ('8', false) | ('/', true) => 0x7f,
        _ => return None,
    };
    let alt = held.contains(KeyModifiers::ALT);
    Some(if alt { vec![ESCAPE, byte] } else { vec![byte] })
}

/// What a paste sends: the text between the marks a cell that asked for
/// them reads a paste by, and otherwise the text as typed, each line
/// ended as Return ends one. No escape in the text is sent on, so nothing
/// pasted can end the paste early and be read as keys; and typed, it
/// keeps no control character but its tabs and line ends, since a cell
/// reading keys would take each of the others as a key pressed.
fn pasted(text: &str, mode: TermMode) -> Vec<u8> {
    if mode.contains(TermMode::BRACKETED_PASTE) {
        let safe = text.replace(char::from(ESCAPE), "");
        let room = safe.len() + 12;
        encoded(&Event::Paste(safe), Encoding::Xterm, room).unwrap_or_default()
    } else {
        text.replace("\r\n", "\r")
            .replace('\n', "\r")
            .chars()
            .filter(|typed| !typed.is_control() || matches!(typed, '\r' | '\t'))
            .collect::<String>()
            .into_bytes()
    }
}

fn is_press(key: &KeyEvent) -> bool {
    key.kind != KeyEventKind::Release
}

/// Whether a key stops the typing into the cell at once. Where the
/// window's terminal `tells` Shift+Escape from Escape it is Escape
/// alone, as Escape leaves Insert in his editor (Joel, 2026-12-10:
/// "escape to be what puts you in normal mode, and shift+esc be what
/// cancels a pi operation"). Where it can't, every Escape is still
/// the cell's, and only a Shift+Escape that does arrive stops it.
pub fn stops_typing(key: &KeyEvent, tells: bool) -> bool {
    let held = if tells {
        KeyModifiers::NONE
    } else {
        KeyModifiers::SHIFT
    };
    is_press(key) && key.code == KeyCode::Esc && key.modifiers == held
}

/// The Escape a cell is sent for Shift+Escape, pressed, held or let
/// go as that was, where the window's terminal `tells` the two apart:
/// the cell's program hears Escape alone, as it did before Escape
/// became the window's. Nothing for any other key.
pub fn cells_escape(key: &KeyEvent, tells: bool) -> Option<Event> {
    let asks = tells && key.code == KeyCode::Esc && key.modifiers == KeyModifiers::SHIFT;
    asks.then_some(Event::Key(KeyEvent {
        modifiers: KeyModifiers::NONE,
        ..*key
    }))
}

/// Whether a terminal tells Shift+Escape from Escape once it's asked to
/// say its keys apart, going by the name it gives itself in `TERM`:
/// the ones that speak the keyboard protocol the window asks for. The
/// name is read rather than the terminal asked, since one that answers
/// nothing would hold the window's opening for as long as the question
/// waits; a terminal not known by name is taken not to, so the chord
/// the line names for it is one every terminal delivers.
pub fn tells_shift_escape(term: Option<&str>) -> bool {
    const TELL: [&str; 4] = ["kitty", "ghostty", "foot", "alacritty"];
    term.is_some_and(|term| TELL.iter().any(|name| term.contains(name)))
}

/// Whether a key is Ctrl+\, the first of Vim's own two keys out of a
/// terminal, for a terminal that can't tell Shift+Escape from Escape.
/// Such a terminal sends it as the byte Ctrl+4 also sends, which is how
/// it's then read.
pub fn starts_leaving(key: &KeyEvent) -> bool {
    is_press(key)
        && key.modifiers == KeyModifiers::CONTROL
        && matches!(key.code, KeyCode::Char('\\' | '4'))
}

/// Whether a key is Ctrl+N, the second of the two.
pub fn ends_leaving(key: &KeyEvent) -> bool {
    is_press(key) && key.modifiers == KeyModifiers::CONTROL && key.code == KeyCode::Char('n')
}

/// Whether a key is Alt+N, pressed or let go: the one chord that goes
/// to the next cell that needs Joel from wherever the keys are. It is
/// free in pi, in his Neovim and on his desktop (the key map lists
/// none that starts so); a shell in a cell gives up its own use of
/// it, a search of its history.
pub fn is_next(key: &KeyEvent) -> bool {
    key.modifiers == KeyModifiers::ALT && key.code == KeyCode::Char('n')
}

/// Whether a key is Alt+N pressed, which asks for that cell.
pub fn asks_next(key: &KeyEvent) -> bool {
    is_press(key) && is_next(key)
}

/// Whether what the terminal said is Ctrl+V, which has pi paste
/// what the clipboard holds: whether it was pressed, rather than
/// held on or let go, and nothing for anything else.
pub fn pastes(event: &Event) -> Option<bool> {
    let Event::Key(key) = event else {
        return None;
    };
    let is = key.modifiers == KeyModifiers::CONTROL && key.code == KeyCode::Char('v');
    is.then_some(key.kind == KeyEventKind::Press)
}

/// Whether what the terminal said is Ctrl+Z, pressed, held on or
/// let go: the key a program stops itself at, to be woken by the
/// shell it runs under. pi binds it so, and a session in a cell
/// runs under no shell: stopped, its screen is blank, it echoes
/// what is typed and no key wakes it.
pub fn suspends(event: &Event) -> bool {
    let Event::Key(key) = event else {
        return false;
    };
    key.modifiers == KeyModifiers::CONTROL && key.code == KeyCode::Char('z')
}

#[cfg(test)]
mod tests {
    use crossterm::event::KeyEventState;

    use super::*;

    #[test]
    fn only_a_terminal_known_to_tell_shift_escape_apart_is_taken_to() {
        for told in [
            "xterm-kitty",
            "xterm-ghostty",
            "foot",
            "foot-extra",
            "alacritty",
        ] {
            assert!(tells_shift_escape(Some(told)), "{told} tells it apart");
        }
        for untold in [
            None,
            Some(""),
            Some("xterm-256color"),
            Some("tmux-256color"),
        ] {
            assert!(!tells_shift_escape(untold), "{untold:?} isn't known to");
        }
    }

    /// The modes pi asks its terminal for: kitty's protocol with a key's
    /// release and its other spellings, and a paste between its marks.
    fn pi() -> TermMode {
        TermMode::DISAMBIGUATE_ESC_CODES
            | TermMode::REPORT_EVENT_TYPES
            | TermMode::REPORT_ALTERNATE_KEYS
            | TermMode::BRACKETED_PASTE
    }

    fn key(code: KeyCode, modifiers: KeyModifiers) -> Event {
        Event::Key(KeyEvent::new(code, modifiers))
    }

    /// An escape sequence: the escape, a bracket, and the rest as text.
    fn sequence(rest: &str) -> Vec<u8> {
        [&[ESCAPE, b'['], rest.as_bytes()].concat()
    }

    const NONE: KeyModifiers = KeyModifiers::NONE;
    const SHIFT: KeyModifiers = KeyModifiers::SHIFT;
    const ALT: KeyModifiers = KeyModifiers::ALT;
    const CONTROL: KeyModifiers = KeyModifiers::CONTROL;

    fn kind(code: KeyCode, modifiers: KeyModifiers, kind: KeyEventKind) -> Event {
        Event::Key(KeyEvent::new_with_kind(code, modifiers, kind))
    }

    const KINDS: [KeyEventKind; 3] = [
        KeyEventKind::Press,
        KeyEventKind::Repeat,
        KeyEventKind::Release,
    ];

    /// What a cell in `mode` is sent for a key pressed, held and let
    /// go, the escape said as `E` and nothing as nothing.
    fn said(code: KeyCode, modifiers: KeyModifiers, mode: TermMode) -> [String; 3] {
        KINDS.map(|how| {
            let bytes = typed(&kind(code, modifiers, how), mode).unwrap_or_default();
            String::from_utf8_lossy(&bytes).replace(char::from(ESCAPE), "E")
        })
    }

    /// Page Up over pi scrolled its transcript and typed `u` into its
    /// box, and `;1:3u` once let go, and with Ctrl `;5u` and `;5:3u`:
    /// the tilde that ends the key's sequence was written mid-way and
    /// a `u` at the end, so pi read a Page Up and then text (Joel,
    /// 2026-12-09: "ctrl-pgup prints control characters into the pi
    /// text box while scrolling up").
    #[test]
    fn pi_is_sent_a_page_key_pressed_held_and_let_go_as_kitty_spells_it() {
        assert_eq!(
            said(KeyCode::PageUp, NONE, pi()),
            ["E[5~", "E[5;1:2~", "E[5;1:3~"],
            "Page Up"
        );
        assert_eq!(
            said(KeyCode::PageUp, CONTROL, pi()),
            ["E[5;5~", "E[5;5:2~", "E[5;5:3~"],
            "Ctrl+Page Up"
        );
        assert_eq!(
            said(KeyCode::PageDown, SHIFT, pi()),
            ["E[6;2~", "E[6;2:2~", "E[6;2:3~"],
            "Shift+Page Down"
        );
        // A cell that asked for no release hears the press again for
        // a key held, and nothing for one let go.
        assert_eq!(
            said(KeyCode::PageDown, ALT, TermMode::DISAMBIGUATE_ESC_CODES),
            ["E[6;3~", "E[6;3~", ""],
            "Alt+Page Down, no release asked for"
        );
        // The keys beside them were spelt right, and are still.
        assert_eq!(
            said(KeyCode::Delete, NONE, pi()),
            ["E[3~", "E[3;1:2~", "E[3;1:3~"],
            "Delete"
        );
        assert_eq!(
            said(KeyCode::Home, CONTROL, pi()),
            ["E[1;5H", "E[1;5:2H", "E[1;5:3H"],
            "Ctrl+Home"
        );
        assert_eq!(
            said(KeyCode::F(5), NONE, pi()),
            ["E[15~", "E[15;1:2~", "E[15;1:3~"],
            "F5"
        );
        // And a shell, which asked for no protocol, as it always was.
        assert_eq!(
            said(KeyCode::PageUp, CONTROL, TermMode::empty()),
            ["E[5;5~", "E[5;5~", ""],
            "Ctrl+Page Up to a shell"
        );
    }

    /// Whether what a cell is sent for a key is text alone, or one
    /// sequence and nothing after it: the escape, a bracket, numbers
    /// parted by `;` and `:`, and the one letter or tilde that ends
    /// it. Anything after that end a cell reads as typed.
    fn whole(sent: &str) -> bool {
        let Some(rest) = sent.strip_prefix("E[") else {
            return !sent.contains('E');
        };
        let numbers = |one: char| one.is_ascii_digit() || matches!(one, ';' | ':');
        let end = rest.trim_start_matches(numbers);
        end.len() == 1
            && end
                .chars()
                .all(|one| one.is_ascii_alphabetic() || one == '~')
    }

    #[test]
    fn no_key_a_cell_that_asked_for_the_protocol_is_sent_has_text_after_its_sequence() {
        assert!(whole("E[5;5:3~") && whole("a") && whole(""), "whole ones");
        assert!(!whole("E[5~;5u") && !whole("E[5~u"), "text after the end");
        let named = [
            KeyCode::Backspace,
            KeyCode::Enter,
            KeyCode::Left,
            KeyCode::Right,
            KeyCode::Up,
            KeyCode::Down,
            KeyCode::Home,
            KeyCode::End,
            KeyCode::PageUp,
            KeyCode::PageDown,
            KeyCode::Tab,
            KeyCode::BackTab,
            KeyCode::Delete,
            KeyCode::Insert,
            KeyCode::Esc,
            KeyCode::CapsLock,
            KeyCode::ScrollLock,
            KeyCode::NumLock,
            KeyCode::PrintScreen,
            KeyCode::Pause,
            KeyCode::Menu,
            KeyCode::KeypadBegin,
            KeyCode::Char('a'),
            KeyCode::Char('/'),
        ];
        let keys = named.into_iter().chain((1..=24).map(KeyCode::F));
        let held = [NONE, SHIFT, CONTROL, ALT, CONTROL | SHIFT, CONTROL | ALT];
        let every = pi() | TermMode::REPORT_ALL_KEYS_AS_ESC;
        let modes = [TermMode::DISAMBIGUATE_ESC_CODES, pi(), every];
        let mut broken = Vec::new();
        for code in keys {
            for (modifiers, mode) in held.iter().flat_map(|held| modes.map(|mode| (*held, mode))) {
                for (sent, how) in said(code, modifiers, mode).iter().zip(KINDS) {
                    if !whole(sent) {
                        broken.push(format!("{code:?} {modifiers:?} {how:?}: {sent}"));
                    }
                }
            }
        }
        assert_eq!(
            broken,
            Vec::<String>::new(),
            "keys a cell would read text after"
        );
    }

    #[test]
    fn pi_is_sent_its_keys_as_kitty_spells_them() {
        let mode = pi();
        let sent = |code, modifiers| typed(&key(code, modifiers), mode);
        assert_eq!(sent(KeyCode::Enter, NONE), Some(vec![b'\r']), "Return");
        assert_eq!(
            sent(KeyCode::Enter, SHIFT),
            Some(sequence("13;2u")),
            "Shift+Return"
        );
        assert_eq!(
            sent(KeyCode::Enter, ALT),
            Some(sequence("13;3u")),
            "Alt+Return"
        );
        assert_eq!(sent(KeyCode::Esc, NONE), Some(sequence("27u")), "Escape");
        assert_eq!(
            sent(KeyCode::Char('c'), CONTROL),
            Some(sequence("99;5u")),
            "Ctrl+C"
        );
        assert_eq!(
            sent(KeyCode::Char('-'), CONTROL),
            Some(sequence("45;5u")),
            "Ctrl+-"
        );
        assert_eq!(sent(KeyCode::Tab, NONE), Some(vec![b'\t']), "Tab");
        assert_eq!(
            sent(KeyCode::BackTab, SHIFT),
            Some(sequence("9;2u")),
            "Shift+Tab"
        );
        assert_eq!(
            sent(KeyCode::Backspace, NONE),
            Some(vec![0x7f]),
            "Backspace"
        );
        assert_eq!(sent(KeyCode::Up, NONE), Some(sequence("A")), "Up");
        assert_eq!(sent(KeyCode::Up, ALT), Some(sequence("1;3A")), "Alt+Up");
        assert_eq!(
            sent(KeyCode::Char('p'), CONTROL | SHIFT),
            Some(sequence("112:80;6u")),
            "Ctrl+Shift+P"
        );
    }

    #[test]
    fn text_is_sent_as_the_text_it_types() {
        let mode = pi();
        let sent = |code, modifiers| typed(&key(code, modifiers), mode);
        assert_eq!(sent(KeyCode::Char('a'), NONE), Some(b"a".to_vec()));
        assert_eq!(sent(KeyCode::Char('A'), SHIFT), Some(b"A".to_vec()));
        assert_eq!(sent(KeyCode::Char('?'), SHIFT), Some(b"?".to_vec()));
        assert_eq!(sent(KeyCode::Char(' '), NONE), Some(b" ".to_vec()));
        assert_eq!(
            sent(KeyCode::Char('\u{e9}'), NONE),
            Some("\u{e9}".as_bytes().to_vec())
        );
    }

    #[test]
    fn a_shell_is_sent_the_oldest_spellings() {
        let mode = TermMode::empty();
        let sent = |code, modifiers| typed(&key(code, modifiers), mode);
        assert_eq!(sent(KeyCode::Esc, NONE), Some(vec![ESCAPE]), "Escape");
        assert_eq!(sent(KeyCode::Char('c'), CONTROL), Some(vec![3]), "Ctrl+C");
        assert_eq!(
            sent(KeyCode::Char('x'), ALT),
            Some(vec![ESCAPE, b'x']),
            "Alt+X"
        );
        assert_eq!(sent(KeyCode::Enter, NONE), Some(vec![b'\r']), "Return");
        assert_eq!(sent(KeyCode::Up, NONE), Some(sequence("A")), "Up");
        assert_eq!(sent(KeyCode::Delete, NONE), Some(sequence("3~")), "Delete");
        assert_eq!(
            sent(KeyCode::BackTab, SHIFT),
            Some(sequence("Z")),
            "Shift+Tab"
        );
        // Each as the window's terminal reports it under kitty's
        // protocol, which the portal always asks of it, against the
        // byte a shell's line editor reads the key by.
        for (pressed, byte) in [
            ('4', 0x1c),
            ('\\', 0x1c),
            (' ', 0x00),
            ('[', 0x1b),
            (']', 0x1d),
            ('_', 0x1f),
            ('/', 0x1f),
            ('a', 0x01),
            ('z', 0x1a),
            ('^', 0x1e),
            ('?', 0x7f),
        ] {
            assert_eq!(
                sent(KeyCode::Char(pressed), CONTROL),
                Some(vec![byte]),
                "Ctrl+{pressed}"
            );
        }
        // A symbol over another key comes named by the key under it,
        // with Shift.
        for (under, byte, symbol) in [('-', 0x1f, '_'), ('6', 0x1e, '^'), ('2', 0x00, '@')] {
            assert_eq!(
                sent(KeyCode::Char(under), CONTROL | SHIFT),
                Some(vec![byte]),
                "Ctrl+{symbol}"
            );
        }
        assert_eq!(
            sent(KeyCode::Char('/'), CONTROL | SHIFT),
            Some(vec![0x7f]),
            "Ctrl+?"
        );
        assert_eq!(
            sent(KeyCode::Char('\\'), CONTROL | ALT),
            Some(vec![ESCAPE, 0x1c]),
            "Ctrl+Alt+\\"
        );
    }

    #[test]
    fn a_chord_with_no_byte_of_its_own_is_left_to_the_encoder() {
        // Shift makes these another symbol, which never had a byte, and
        // a key held with Super is no chord a shell was ever sent.
        for (pressed, modifiers, chord) in [
            ('[', CONTROL | SHIFT, "Ctrl+{"),
            ('\\', CONTROL | SHIFT, "Ctrl+|"),
            ('8', CONTROL | SHIFT, "Ctrl+*"),
            ('1', CONTROL, "Ctrl+1"),
            ('a', CONTROL | KeyModifiers::SUPER, "Super+Ctrl+A"),
            ('a', SHIFT, "Shift+A"),
        ] {
            assert_eq!(
                controlled(&KeyEvent::new(KeyCode::Char(pressed), modifiers)),
                None,
                "{chord} was given a byte"
            );
            // And what the cell is sent for it is no one byte either,
            // but with Super, which the oldest spellings can't say and
            // the encoder drops: a desktop keeps those chords itself.
            let sent = typed(&key(KeyCode::Char(pressed), modifiers), TermMode::empty());
            if modifiers.contains(KeyModifiers::SUPER) {
                assert_eq!(sent, Some(vec![1]), "{chord} isn't sent as Ctrl+A is");
                continue;
            }
            assert!(
                sent.as_ref()
                    .is_none_or(|sent| sent.len() != 1 || sent[0] >= 0x20),
                "{chord} reached the cell as a control: {sent:?}"
            );
        }
    }

    #[test]
    fn a_shifted_chord_keeps_its_shift_as_the_window_s_terminal_reports_it() {
        // What the reader here makes of kitty's Ctrl+Shift+P while the
        // terminal isn't asked for a key's other spellings.
        let chord = key(KeyCode::Char('p'), CONTROL | SHIFT);
        assert_eq!(typed(&chord, pi()), Some(sequence("112:80;6u")));
        assert!(
            !asked_of_terminal(pi()).contains(KeyboardEnhancementFlags::REPORT_ALTERNATE_KEYS),
            "the terminal is asked for other spellings, which fold Shift into the letter"
        );
    }

    #[test]
    fn an_arrow_alone_is_spelt_for_application_cursor_keys() {
        let mode = TermMode::APP_CURSOR;
        assert_eq!(
            typed(&key(KeyCode::Up, NONE), mode),
            Some(vec![ESCAPE, b'O', b'A'])
        );
        assert_eq!(
            typed(&key(KeyCode::End, NONE), mode),
            Some(vec![ESCAPE, b'O', b'F'])
        );
        assert_eq!(
            typed(&key(KeyCode::Up, ALT), mode),
            Some(sequence("1;3A")),
            "a modified arrow keeps its bracket"
        );
    }

    #[test]
    fn a_release_is_sent_only_to_a_cell_that_asked_for_it() {
        let released = Event::Key(KeyEvent {
            code: KeyCode::Char('a'),
            modifiers: NONE,
            kind: KeyEventKind::Release,
            state: KeyEventState::NONE,
        });
        assert_eq!(typed(&released, TermMode::empty()), None);
        assert_eq!(typed(&released, TermMode::DISAMBIGUATE_ESC_CODES), None);
        assert_eq!(typed(&released, pi()), Some(sequence("97;1:3u")));
    }

    #[test]
    fn a_held_key_types_again_where_the_cell_hears_no_repeats() {
        let held = Event::Key(KeyEvent {
            code: KeyCode::Char('a'),
            modifiers: NONE,
            kind: KeyEventKind::Repeat,
            state: KeyEventState::NONE,
        });
        assert_eq!(typed(&held, TermMode::empty()), Some(b"a".to_vec()));
    }

    #[test]
    fn a_paste_goes_between_its_marks_only_where_the_cell_asked() {
        let paste = Event::Paste("one\ntwo".to_owned());
        assert_eq!(
            typed(&paste, TermMode::BRACKETED_PASTE),
            Some([&[ESCAPE], b"[200~one\ntwo".as_slice(), &[ESCAPE], b"[201~"].concat())
        );
        assert_eq!(
            typed(&paste, TermMode::empty()),
            Some(b"one\rtwo".to_vec()),
            "a line of a plain paste ends as Return ends one"
        );
    }

    #[test]
    fn a_paste_typed_out_presses_no_key_of_its_own() {
        let keys = String::from_utf8(vec![b'a', ESCAPE, b'[', b'A', 3, b'\t', b'b']).expect("text");
        assert_eq!(
            typed(&Event::Paste(keys), TermMode::empty()),
            Some(b"a[A\tb".to_vec()),
            "an escape or a control character in a plain paste was sent on"
        );
    }

    #[test]
    fn a_paste_can_t_end_itself_early() {
        let ending = String::from_utf8([&[ESCAPE], b"[201~".as_slice()].concat()).expect("text");
        let paste = Event::Paste(format!("safe{ending}rm -rf"));
        let sent = typed(&paste, TermMode::BRACKETED_PASTE).expect("it's sent");
        let escapes = sent.split(|byte| *byte == ESCAPE).count() - 1;
        assert_eq!(escapes, 2, "an escape inside the paste was sent on");
    }

    #[test]
    fn the_focus_is_spelt_as_a_terminal_says_it_and_is_no_key() {
        assert_eq!(focus(true), sequence("I"));
        assert_eq!(focus(false), sequence("O"));
        // What the terminal says of its own is the window's to tell.
        for event in [Event::FocusGained, Event::FocusLost] {
            assert_eq!(typed(&event, TermMode::FOCUS_IN_OUT), None, "{event:?}");
        }
    }

    #[test]
    fn the_window_s_terminal_always_tells_escape_from_a_letter() {
        assert_eq!(
            asked_of_terminal(TermMode::empty()),
            KeyboardEnhancementFlags::DISAMBIGUATE_ESCAPE_CODES
        );
        assert!(
            asked_of_terminal(pi()).contains(KeyboardEnhancementFlags::REPORT_EVENT_TYPES),
            "pi asks for a key's release, and the terminal isn't asked for it"
        );
        assert!(
            !asked_of_terminal(TermMode::REPORT_ALL_KEYS_AS_ESC)
                .contains(KeyboardEnhancementFlags::REPORT_ALL_KEYS_AS_ESCAPE_CODES),
            "the terminal is asked for every key as an escape code"
        );
    }

    #[test]
    fn escape_stops_the_typing_where_the_terminal_tells_it_from_shift_escape() {
        let stops = |tells| {
            [NONE, SHIFT, CONTROL]
                .map(|held| stops_typing(&KeyEvent::new(KeyCode::Esc, held), tells))
        };
        assert_eq!(stops(true), [true, false, false], "Escape alone");
        assert_eq!(stops(false), [false, true, false], "as it was");
        let let_go = KeyEvent::new_with_kind(KeyCode::Esc, NONE, KeyEventKind::Release);
        assert!(!stops_typing(&let_go, true), "a key let go stops nothing");
    }

    #[test]
    fn shift_escape_is_the_cells_escape_where_the_terminal_tells_the_two_apart() {
        for kind in [
            KeyEventKind::Press,
            KeyEventKind::Repeat,
            KeyEventKind::Release,
        ] {
            let shifted = KeyEvent::new_with_kind(KeyCode::Esc, SHIFT, kind);
            let alone = KeyEvent::new_with_kind(KeyCode::Esc, NONE, kind);
            assert_eq!(
                cells_escape(&shifted, true),
                Some(Event::Key(alone)),
                "{kind:?}: Escape alone, pressed or let go as it was"
            );
            assert_eq!(cells_escape(&shifted, false), None, "{kind:?}: untold");
            assert_eq!(cells_escape(&alone, true), None, "{kind:?}: Escape");
        }
        let other = KeyEvent::new(KeyCode::Enter, SHIFT);
        assert_eq!(cells_escape(&other, true), None, "another key");
        let both = KeyEvent::new(KeyCode::Esc, SHIFT | CONTROL);
        assert_eq!(cells_escape(&both, true), None, "with Ctrl held too");
    }

    #[test]
    fn vim_s_two_keys_out_of_a_terminal_are_known_however_they_re_sent() {
        let starts = [('\\', CONTROL), ('4', CONTROL), ('\\', NONE)]
            .map(|(key, held)| starts_leaving(&KeyEvent::new(KeyCode::Char(key), held)));
        assert_eq!(starts, [true, true, false]);
        let ends =
            [CONTROL, NONE].map(|held| ends_leaving(&KeyEvent::new(KeyCode::Char('n'), held)));
        assert_eq!(ends, [true, false]);
    }
}
