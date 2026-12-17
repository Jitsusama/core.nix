//! What Joel's clipboard holds on the machine the portal runs on,
//! read as pi's own paste reads it: a picture of a kind pi takes,
//! else words. pi reads the clipboard of the machine it runs on, so
//! over a cell on another machine its Ctrl+V found nothing and said
//! nothing (Joel, 2026-12-12: "i cannot paste in screenshots, ctrl-v
//! does nothing. we need this to work regardless of where the cell
//! is"). The portal runs where he is, so it reads the clipboard
//! there, on a thread of its own, so a key never waits on it.
//!
//! Only a portal on a Wayland desktop reads one. Through ssh the
//! clipboard it could read is a machine's he isn't at, and with no
//! Wayland display there's no `wl-paste` to ask: which of the two
//! it is the window is told, so it can say why nothing was pasted
//! (window/pasting.rs).
//!
//! What the clipboard calls a picture is a word from outside, so it
//! is held to the mark a picture of that kind opens with, and to a
//! size, before anything is done with it. The size is held as it is
//! read: a byte past the most is the last one read, and the reader
//! is let go there, so of a clipboard of any size the most is kept
//! and no more, and a few times the most is held while it is read.

use std::process::Command;
use std::sync::mpsc::{self, Sender};
use std::thread;
use std::time::Duration;

use crate::shell::{self, Unanswered};

/// The most bytes taken off the clipboard: a screen copied whole
/// is a few megabytes, and what crosses to another machine crosses
/// a link others share.
pub const MOST: usize = 16 * 1024 * 1024;

/// How long the clipboard has to answer each ask.
const PATIENCE: Duration = Duration::from_secs(5);

/// What a picture of some kind opens with: bytes at its start, and
/// more a few bytes on where its kind has them.
type Mark = (&'static [u8], Option<(usize, &'static [u8])>);

/// The kinds of picture pi's own paste takes, in the order it
/// prefers them, how a file of each is named, and its mark.
const KINDS: [(&str, &str, Mark); 4] = [
    ("image/png", "png", (b"\x89PNG\r\n\x1a\n", None)),
    ("image/jpeg", "jpg", (b"\xff\xd8\xff", None)),
    ("image/webp", "webp", (b"RIFF", Some((8, b"WEBP")))),
    ("image/gif", "gif", (b"GIF8", Some((5, b"a")))),
];

/// The kinds the clipboard says words by.
const WORDS: [&str; 4] = ["text/plain", "utf8_string", "string", "text"];

/// Why a portal reads no clipboard where it runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unread {
    /// It runs through ssh: the clipboard it could read is a
    /// machine's he isn't at.
    Ssh,
    /// It runs on no Wayland desktop: there's no `wl-paste` to ask.
    Desk,
}

/// The program that reads the clipboard of the desktop the portal
/// runs on, or why it reads none where it runs; `set` says what
/// the environment names a variable.
pub fn here(set: impl Fn(&str) -> Option<String>) -> Result<&'static str, Unread> {
    let named = |name: &str| set(name).is_some_and(|value| !value.is_empty());
    if named("SSH_CONNECTION") || named("SSH_TTY") {
        return Err(Unread::Ssh);
    }
    if named("WAYLAND_DISPLAY") {
        Ok("wl-paste")
    } else {
        Err(Unread::Desk)
    }
}

/// What the clipboard held.
#[derive(Debug, PartialEq, Eq)]
pub enum Held {
    /// A picture, with how a file of its kind is named.
    Picture {
        ends: &'static str,
        bytes: Vec<u8>,
    },
    Words(String),
    Nothing,
}

/// One read of the clipboard asked for, for the cell at `address`,
/// by the program that reads it: its words `times` over, as a
/// count before his editor's `p` puts a register in that often.
#[derive(Debug, PartialEq, Eq)]
pub struct Ask {
    pub with: &'static str,
    pub address: String,
    pub times: u32,
}

/// What a read gave for the cell at `address`: why not, where it
/// gave nothing to say.
#[derive(Debug, PartialEq, Eq)]
pub struct Read {
    pub address: String,
    pub held: Result<Held, String>,
}

/// Starts the thread that reads the clipboard at each ask sent it,
/// in the order sent, and says what each read held.
pub fn reading(heard: impl Fn(Read) + Send + 'static) -> Sender<Ask> {
    reading_by(Command::new, heard)
}

/// As [`reading`] starts it, the program each ask names made by
/// `reader`.
fn reading_by(
    reader: impl Fn(&'static str) -> Command + Send + 'static,
    heard: impl Fn(Read) + Send + 'static,
) -> Sender<Ask> {
    let (said, all) = mpsc::channel::<Ask>();
    thread::spawn(move || {
        for Ask {
            with,
            address,
            times,
        } in all
        {
            let held = read(|| reader(with), PATIENCE);
            let held = held.and_then(|held| over(held, times));
            heard(Read { address, held });
        }
    });
    said
}

/// A kind as the clipboard lists it, less what follows a `;` and
/// in small letters, as pi reads one.
fn base(kind: &str) -> String {
    let kind = kind.split(';').next().unwrap_or(kind);
    kind.trim().to_ascii_lowercase()
}

/// Whether `bytes` open as a picture with `mark` does.
fn opens_as(bytes: &[u8], (start, later): Mark) -> bool {
    let further = |(at, mark): (usize, &[u8])| {
        let rest = bytes.get(at..);
        rest.is_some_and(|rest| rest.starts_with(mark))
    };
    bytes.starts_with(start) && later.is_none_or(further)
}

/// Why what is copied isn't pasted where it is past [`MOST`]: it is
/// never cut to fit. How long it is whole isn't said, since it was
/// read no further than a byte past.
fn past_the_most() -> String {
    let most = MOST >> 20;
    format!("what is copied is past {most} MiB, the most that is pasted")
}

/// What was held with its words `times` over, as one run of words;
/// a picture, or nothing, is what it was.
///
/// # Errors
///
/// Why not, where the words that often are past [`MOST`].
fn over(held: Held, times: u32) -> Result<Held, String> {
    let Held::Words(words) = held else {
        return Ok(held);
    };
    let often = usize::try_from(times.max(1)).unwrap_or(usize::MAX);
    match words.len().checked_mul(often) {
        Some(all) if all <= MOST => Ok(Held::Words(words.repeat(often))),
        _ => {
            let most = MOST >> 20;
            Err(format!(
                "what is copied {times} times over is past {most} MiB, the most that is pasted"
            ))
        }
    }
}

/// What `reader` gives when asked with `words`, where it ended well
/// `within` its time; nothing where it ended otherwise, which is
/// how it says the clipboard is empty. It is read a byte past
/// [`MOST`] and no further, and one read that far is past the most
/// however it then ended, cut off as it was.
fn asked(mut reader: Command, words: &[&str], within: Duration) -> Result<Option<Vec<u8>>, String> {
    let name = reader.get_program().to_string_lossy().into_owned();
    reader.args(words);
    match shell::bounded(reader, within, MOST.saturating_add(1)) {
        Ok(said) if said.stdout.len() > MOST => Err(past_the_most()),
        Ok(said) if said.status.success() => Ok(Some(said.stdout)),
        Ok(_) => Ok(None),
        Err(Unanswered::Late) => Err(format!(
            "the clipboard hadn't answered in {} s",
            within.as_secs()
        )),
        Err(Unanswered::Unrun(why)) => Err(format!("{name} couldn't be run: {why}")),
    }
}

/// Reads the clipboard through `reader`, a new one made for each
/// ask of it, each given `within` to answer: the kinds it holds,
/// then the picture among them of the kind pi prefers, else its
/// words.
///
/// # Errors
///
/// Why nothing can be said of it, in words for the line: the reader
/// couldn't be run or didn't answer, the picture is of a kind pi's
/// paste doesn't take or opens as no picture of the kind the
/// clipboard said, or what is copied is past [`MOST`].
pub fn read(reader: impl Fn() -> Command, within: Duration) -> Result<Held, String> {
    let Some(listed) = asked(reader(), &["--list-types"], within)? else {
        return Ok(Held::Nothing);
    };
    let listed = String::from_utf8_lossy(&listed).into_owned();
    let kinds: Vec<&str> = listed.lines().map(str::trim).collect();
    let said = |wanted: &str| kinds.iter().find(|kind| base(kind) == wanted).copied();
    let picture = KINDS
        .iter()
        .find_map(|(kind, ends, mark)| Some((said(kind)?, *ends, *mark)));
    if let Some((kind, ends, mark)) = picture {
        let Some(bytes) = asked(reader(), &["--type", kind, "--no-newline"], within)? else {
            return Ok(Held::Nothing);
        };
        if bytes.is_empty() {
            return Ok(Held::Nothing);
        }
        if !opens_as(&bytes, mark) {
            return Err(format!(
                "what is copied says it is a {ends} and opens as none"
            ));
        }
        return Ok(Held::Picture { ends, bytes });
    }
    if let Some(other) = kinds.iter().find(|kind| base(kind).starts_with("image/")) {
        return Err(format!(
            "the picture copied is {}, and only a png, jpg, webp or gif is pasted",
            base(other)
        ));
    }
    if !WORDS.iter().any(|kind| said(kind).is_some()) {
        return Ok(Held::Nothing);
    }
    let words = asked(reader(), &["--no-newline"], within)?.unwrap_or_default();
    let words = String::from_utf8_lossy(&words).into_owned();
    Ok(if words.is_empty() {
        Held::Nothing
    } else {
        Held::Words(words)
    })
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc::channel;

    use test_pace::Timed;

    use super::*;

    /// A shell standing in for the clipboard's reader: it lists
    /// `kinds`, one a line, and writes `holds` for any other ask,
    /// spelt as `printf` takes it.
    fn holding(kinds: &'static str, holds: &'static str) -> impl Fn() -> Command {
        move || {
            let mut shell = Command::new("sh");
            let script = "if test \"$1\" = --list-types; then printf \"$KINDS\"; \
                          else printf \"$HOLDS\"; fi";
            shell.args(["-c", script, "sh"]);
            shell.env("KINDS", kinds).env("HOLDS", holds);
            shell
        }
    }

    const SOON: Duration = Duration::from_secs(20);

    /// A png's first bytes, as `printf` takes them, and as they are.
    const PNG: &str = "\\211PNG\\r\\n\\032\\nrest";
    const PNG_BYTES: &[u8] = b"\x89PNG\r\n\x1a\nrest";

    #[test]
    fn a_wayland_desktop_has_a_clipboard_to_read_and_ssh_or_no_display_has_none() {
        let with = |set: &[(&str, &str)]| {
            here(|name| {
                let held = set.iter().find(|(held, _)| *held == name);
                held.map(|(_, value)| (*value).to_owned())
            })
        };
        let desk = [("WAYLAND_DISPLAY", "wayland-1")];
        assert_eq!(with(&desk), Ok("wl-paste"), "a Wayland desktop");
        let none = Err(Unread::Desk);
        assert_eq!(with(&[("DISPLAY", ":0")]), none, "a display of X's");
        assert_eq!(with(&[]), none, "no display");
        assert_eq!(with(&[("WAYLAND_DISPLAY", "")]), none, "one set to nothing");
        // Through ssh the clipboard is a machine's he isn't at.
        let far = [("WAYLAND_DISPLAY", "wayland-1"), ("SSH_TTY", "/dev/pts/3")];
        assert_eq!(with(&far), Err(Unread::Ssh), "a tty of ssh's");
        let far = [
            ("WAYLAND_DISPLAY", "wayland-1"),
            ("SSH_CONNECTION", "10.0.0.2 1 10.0.0.3 22"),
        ];
        assert_eq!(with(&far), Err(Unread::Ssh), "a connection of ssh's");
    }

    #[test]
    fn a_picture_is_read_before_words_by_the_kind_pi_prefers_and_held_to_its_mark() {
        // A screenshot is listed as a png among other kinds, words too.
        let kinds = "text/plain;charset=utf-8\\nimage/bmp\\nIMAGE/PNG\\n";
        let png = Held::Picture {
            ends: "png",
            bytes: PNG_BYTES.to_vec(),
        };
        assert_eq!(read(holding(kinds, PNG), SOON), Ok(png));
        // Each kind pi takes is held to what a file of it opens with.
        for (kind, ends, holds) in [
            ("image/jpeg\\n", "jpg", "\\377\\330\\377rest"),
            ("image/webp\\n", "webp", "RIFF1234WEBPrest"),
            ("image/gif\\n", "gif", "GIF89arest"),
            ("image/gif\\n", "gif", "GIF87arest"),
        ] {
            let held = read(holding(kind, holds), SOON).expect("a picture");
            assert!(
                matches!(held, Held::Picture { ends: named, .. } if named == ends),
                "{kind} gave {held:?}"
            );
        }
        for (kind, holds) in [
            ("image/png\\n", "#!/bin/sh\\nrm -rf"),
            ("image/webp\\n", "RIFF1234WAVErest"),
            ("image/gif\\n", "GIF8"),
        ] {
            let why = read(holding(kind, holds), SOON).expect_err("no picture");
            assert!(why.ends_with("and opens as none"), "{kind}: {why}");
        }
        // A kind pi's paste doesn't take is said, and no words in its place.
        let other = read(holding("image/bmp\\ntext/plain\\n", "BM"), SOON);
        assert_eq!(
            other,
            Err(
                "the picture copied is image/bmp, and only a png, jpg, webp or gif is pasted"
                    .into()
            )
        );
    }

    #[test]
    fn words_are_read_where_no_picture_is_and_nothing_where_neither_is() {
        let words = read(holding("TEXT\\ntext/plain\\n", "one\\ntwo"), SOON);
        assert_eq!(words, Ok(Held::Words("one\ntwo".to_owned())));
        assert_eq!(read(holding("text/plain\\n", ""), SOON), Ok(Held::Nothing));
        assert_eq!(read(holding("image/png\\n", ""), SOON), Ok(Held::Nothing));
        let files = "text/uri-list\\n";
        assert_eq!(read(holding(files, "x"), SOON), Ok(Held::Nothing));
        // An empty clipboard is how the reader ends badly.
        let empty = || {
            let mut shell = Command::new("sh");
            shell.args(["-c", "echo Nothing is copied >&2; exit 1"]);
            shell
        };
        assert_eq!(read(empty, SOON), Ok(Held::Nothing));
    }

    #[test]
    fn what_is_past_the_most_is_refused_whole_and_never_cut() {
        let past = Err("what is copied is past 16 MiB, the most that is pasted".to_owned());
        // A reader that writes `long` bytes of words, or of a
        // picture that opens as a png does.
        let writing = |kind: &'static str, long: &'static str| {
            move || {
                let mut shell = Command::new("sh");
                let script = "if test \"$1\" = --list-types; then echo \"$KIND\"; \
                              else printf '\\211PNG\\r\\n\\032\\n'; \
                              head -c \"$LONG\" /dev/zero; fi";
                shell.args(["-c", script, "sh"]);
                shell.env("KIND", kind).env("LONG", long);
                shell
            }
        };
        // The most to the byte is pasted, a png's eight and the rest.
        let whole = read(writing("image/png", "16777208"), SOON);
        let Ok(Held::Picture { bytes, .. }) = whole else {
            panic!("a picture of the most to the byte wasn't read: {whole:?}");
        };
        assert_eq!(bytes.len(), MOST, "the most to the byte was cut");
        // A byte more is refused, a picture and words alike.
        assert_eq!(read(writing("image/png", "16777209"), SOON), past);
        assert_eq!(read(writing("text/plain", "16777209"), SOON), past);
    }

    #[test]
    fn a_clipboard_that_never_ends_is_read_a_byte_past_the_most_and_let_go() {
        // One that writes for ever: read whole it would be waited on
        // to its time and take all the memory it was given. It is
        // refused as past the most, well inside its time.
        let endless = || {
            let mut shell = Command::new("sh");
            let script = "if test \"$1\" = --list-types; then echo text/plain; \
                          else exec yes; fi";
            shell.args(["-c", script, "sh"]);
            shell
        };
        let never = Duration::from_secs(60);
        let started = Timed::start().short_of(never);
        assert_eq!(
            read(endless, never),
            Err("what is copied is past 16 MiB, the most that is pasted".to_owned())
        );
        let soon = Duration::from_secs(20);
        assert!(
            started.within(soon),
            "a clipboard that never ends was waited on: it {}",
            started.said(soon)
        );
    }

    #[test]
    fn a_reader_that_isn_t_there_or_never_answers_is_said() {
        let absent = || Command::new("no-such-program-as-this");
        let why = read(absent, SOON).expect_err("a program that isn't there ran");
        assert!(
            why.starts_with("no-such-program-as-this couldn't be run: "),
            "{why}"
        );
        let slow = || {
            let mut shell = Command::new("sh");
            shell.args(["-c", "sleep 30"]);
            shell
        };
        assert_eq!(
            read(slow, Duration::from_millis(50)),
            Err("the clipboard hadn't answered in 0 s".to_owned())
        );
    }

    #[test]
    fn words_are_held_as_often_as_a_count_asks_and_no_further_than_the_most() {
        let words = || Held::Words("ab".to_owned());
        assert_eq!(over(words(), 1), Ok(words()), "once changed them");
        let thrice = Held::Words("ababab".to_owned());
        assert_eq!(over(words(), 3), Ok(thrice), "three times over");
        // A count of none is once, as no count is.
        assert_eq!(over(words(), 0), Ok(words()), "no times put nothing");
        // To the most and no byte past it, however great the count.
        let half = || Held::Words("a".repeat(MOST / 2));
        let whole = over(half(), 2).expect("the most to the byte is held");
        assert_eq!(whole, Held::Words("a".repeat(MOST)), "the most was cut");
        let why = "what is copied 3 times over is past 16 MiB, the most that is pasted";
        assert_eq!(over(half(), 3), Err(why.to_owned()), "a byte past the most");
        let why = over(words(), u32::MAX).expect_err("a count past any size was held");
        assert!(
            why.starts_with("what is copied 4294967295 times over"),
            "{why}"
        );
        // A picture and nothing are put once whatever the count.
        let picture = || Held::Picture {
            ends: "png",
            bytes: vec![1, 2],
        };
        assert_eq!(over(picture(), 3), Ok(picture()), "a picture was changed");
        assert_eq!(
            over(Held::Nothing, 3),
            Ok(Held::Nothing),
            "nothing became something"
        );
    }

    #[test]
    fn a_read_asked_some_times_over_says_its_words_that_often() {
        let (says, said) = channel();
        let heard = move |read| {
            // The test has gone where nothing reads it.
            let _ = says.send(read);
        };
        let reads = reading_by(|_| holding("text/plain\\n", "ab")(), heard);
        for times in [1, 3] {
            let sent = reads.send(Ask {
                with: "read-by-the-test",
                address: "GATE01".to_owned(),
                times,
            });
            assert!(sent.is_ok(), "the thread had gone");
        }
        drop(reads);
        let held: Vec<Result<Held, String>> = said.iter().map(|read| read.held).collect();
        let words = |words: &str| Ok(Held::Words(words.to_owned()));
        assert_eq!(held, [words("ab"), words("ababab")], "what each read held");
    }

    #[test]
    fn each_read_asked_is_answered_in_turn_for_its_own_cell() {
        let (says, said) = channel();
        let reads = reading(move |read| {
            // The test has gone where nothing reads it.
            let _ = says.send(read);
        });
        for address in ["GATE01", "ROOMS1"] {
            let sent = reads.send(Ask {
                with: "no-such-program-as-this",
                address: address.to_owned(),
                times: 1,
            });
            assert!(sent.is_ok(), "the thread had gone");
        }
        drop(reads);
        let heard: Vec<Read> = said.iter().collect();
        let cells: Vec<&str> = heard.iter().map(|read| read.address.as_str()).collect();
        assert_eq!(cells, ["GATE01", "ROOMS1"]);
        assert!(heard.iter().all(|read| read.held.is_err()), "{heard:?}");
    }
}
