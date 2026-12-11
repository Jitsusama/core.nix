//! The band under the window's last row. Joel's kitty keeps its text the
//! theme's inset from the window's frame on every side, and what a
//! window's height holds over whole rows it leaves under the last of
//! them (modules/kitty/home.nix), so a window's last row stands over a
//! band between one row deep and two. While the portal's line was the
//! window's last row that band read as one blank line under it. Since the
//! row under the line came (Joel, 2026-12-11: "I also want the Ex line to
//! be below the status line like normal neovim"), empty but while he
//! types on it or a note stands there, it read as two (Joel, the same
//! day: "I do not like how the portal now has 2 blank lines at the
//! bottom").
//!
//! So for as long as a window is open, the kitty it runs in is asked to
//! pad that one window a row less at the bottom: the window gains a row,
//! the portal's line stands where it stood as the last row, and the row
//! under it sits in what was band. The padding is asked back as the
//! window ends. It is asked of kitty's own socket, the one its
//! `listen_on` opens and names to every program in it as
//! `KITTY_LISTEN_ON`, for the window kitty numbers `KITTY_WINDOW_ID`, in
//! the words `kitten @ set-spacing` sends; no program is run. A terminal
//! that names no such socket, or one that isn't listening, is asked
//! nothing and keeps its bottom as it was.
//!
//! A portal killed outright asks nothing back, and the terminal it ran
//! in keeps the smaller padding until its window closes.

use std::io::{self, Read, Write};
use std::os::unix::net::UnixStream;
use std::time::Duration;

use serde_json::json;

/// The bottom padding asked for, in points, as kitty measures it. Joel's
/// kitty pads the bottom by the theme's inset less his face's descent,
/// 15.375 points, and a row of that face at his size is 13.125: this is
/// what is left once a row is taken. Another face or size leaves the
/// window a row more or the same rows, and nothing else wrong.
const PADDING: f64 = 2.25;

/// How long kitty is waited on, to take what is asked and to answer:
/// a kitty too busy for that is left, and the window opens as it is.
const PATIENCE: Duration = Duration::from_millis(300);

/// The most of an answer that is read, which is far more than kitty's
/// few words that it did as asked.
const ANSWER: usize = 4096;

/// The window of a kitty that listens: where, as `KITTY_LISTEN_ON`
/// says it after `unix:`, and the window's number there.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Kitty {
    listens: String,
    window: String,
}

impl Kitty {
    /// The kitty the login's own variables name, each read by `var`, or
    /// none: one listening anywhere but on a socket of this machine
    /// names none, and neither does a window's number that isn't
    /// figures alone.
    fn of<Value: AsRef<str>>(var: impl Fn(&str) -> Option<Value>) -> Option<Self> {
        let listens = var("KITTY_LISTEN_ON")?;
        let listens = listens.as_ref().strip_prefix("unix:")?;
        let window = var("KITTY_WINDOW_ID")?;
        let window = window.as_ref();
        let figures = !window.is_empty() && window.chars().all(|figure| figure.is_ascii_digit());
        (figures && !listens.is_empty()).then(|| Self {
            listens: listens.to_owned(),
            window: window.to_owned(),
        })
    }

    /// What kitty is sent to pad the window's bottom by `padding` points,
    /// or by its own configured padding where none is given, and whether
    /// it is to answer. The version is older than any kitty that knows
    /// the command, since a kitty refuses one newer than itself.
    fn says(&self, padding: Option<f64>, answers: bool) -> String {
        let asked = json!({
            "cmd": "set-spacing",
            "version": [0, 19, 0],
            "no_response": !answers,
            "payload": {
                "match_window": format!("id:{}", self.window),
                "settings": {"padding-bottom": padding},
            },
        });
        format!("\u{1b}P@kitty-cmd{asked}\u{1b}\\")
    }

    /// Asks kitty for the padding, and where it `answers` waits for its
    /// answer, which it gives once the window is laid out again: the
    /// size read after it is the one the window comes to. An answer
    /// that doesn't come in time is left, and what it says isn't read
    /// for more than its end.
    fn asked(&self, padding: Option<f64>, answers: bool) -> io::Result<()> {
        let mut kitty = reached(&self.listens)?;
        kitty.set_write_timeout(Some(PATIENCE))?;
        kitty.set_read_timeout(Some(PATIENCE))?;
        kitty.write_all(self.says(padding, answers).as_bytes())?;
        let mut answer = Vec::new();
        let mut part = [0; 256];
        while answers && answer.len() < ANSWER && !answer.ends_with(b"\x1b\\") {
            match kitty.read(&mut part) {
                Ok(read) if read > 0 => answer.extend_from_slice(&part[..read]),
                _ => break,
            }
        }
        Ok(())
    }
}

/// Reaches the socket a kitty listens on: a path, or after `@` a name
/// that is no file, which is how Joel's kitty names its own.
#[cfg(target_os = "linux")]
fn reached(listens: &str) -> io::Result<UnixStream> {
    use std::os::linux::net::SocketAddrExt;
    use std::os::unix::net::SocketAddr;

    match listens.strip_prefix('@') {
        Some(name) => UnixStream::connect_addr(&SocketAddr::from_abstract_name(name)?),
        None => UnixStream::connect(listens),
    }
}

/// Reaches the socket a kitty listens on, which is a path wherever a
/// name that is no file can't be one.
#[cfg(not(target_os = "linux"))]
fn reached(listens: &str) -> io::Result<UnixStream> {
    UnixStream::connect(listens)
}

/// The band, taken for as long as this is held, and given back when it
/// is dropped, however the window ends.
#[derive(Debug)]
pub struct Band(Option<Kitty>);

impl Band {
    /// Asks the kitty the login's variables name, each read by `var`,
    /// for the smaller padding, and waits for it to say the window is
    /// laid out again. A kitty that couldn't be asked is asked nothing
    /// back.
    pub fn take<Value: AsRef<str>>(var: impl Fn(&str) -> Option<Value>) -> Self {
        Self(Kitty::of(var).filter(|kitty| kitty.asked(Some(PADDING), true).is_ok()))
    }
}

impl Drop for Band {
    fn drop(&mut self) {
        if let Some(kitty) = self.0.take() {
            // Nothing can be said of a kitty that has gone, and its
            // window went with it.
            let _ = kitty.asked(None, false);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::io::{Read, Write};
    use std::os::unix::net::UnixListener;
    use std::path::PathBuf;
    use std::sync::mpsc::{self, Receiver};
    use std::thread;
    use std::time::{Duration, Instant};

    use super::{Band, Kitty, PATIENCE};

    /// The variables a kitty listening at `listens` gives its window 7.
    fn names(listens: &str) -> impl Fn(&str) -> Option<String> {
        let listens = listens.to_owned();
        move |name| match name {
            "KITTY_LISTEN_ON" => Some(listens.clone()),
            "KITTY_WINDOW_ID" => Some("7".to_owned()),
            _ => None,
        }
    }

    /// A kitty standing in at a socket in a folder of its own: it gives
    /// each thing it is sent, whole, and answers each as kitty does
    /// where `answers`.
    fn listening(named: &str, answers: bool) -> (PathBuf, Receiver<String>) {
        let folder = std::env::temp_dir().join(format!("band-{}-{named}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).expect("a folder for the socket");
        let socket = folder.join("kitty");
        let listener = UnixListener::bind(&socket).expect("a socket to listen on");
        let (tell, told) = mpsc::channel();
        thread::spawn(move || {
            for asking in listener.incoming() {
                let Ok(mut asking) = asking else { return };
                let mut sent = Vec::new();
                let mut part = [0; 256];
                while !sent.ends_with(b"\x1b\\") {
                    match asking.read(&mut part) {
                        Ok(read) if read > 0 => sent.extend_from_slice(&part[..read]),
                        _ => break,
                    }
                }
                let sent = String::from_utf8_lossy(&sent).into_owned();
                let wants = sent.contains("\"no_response\":false");
                if tell.send(sent).is_err() {
                    return;
                }
                if answers && wants {
                    let _ = asking.write_all(b"\x1bP@kitty-cmd{\"ok\":true}\x1b\\");
                } else if wants {
                    // Held open and unanswered for longer than it is waited on.
                    thread::sleep(PATIENCE * 3);
                }
            }
        });
        (socket, told)
    }

    #[test]
    fn only_a_kitty_listening_on_a_socket_for_a_numbered_window_is_asked() {
        let kitty = Kitty::of(names("unix:@kitty-4242")).expect("his own kitty's socket");
        assert_eq!(kitty.listens, "@kitty-4242", "the name after unix:");
        assert_eq!(kitty.window, "7", "the window's number");
        let at = Kitty::of(names("unix:/run/user/1000/pi-sessions/kitty.sock"));
        assert_eq!(
            at.map(|kitty| kitty.listens).as_deref(),
            Some("/run/user/1000/pi-sessions/kitty.sock"),
            "the sessions' kitty's path"
        );
        for elsewhere in ["tcp:localhost:5000", "fd:3", "unix:", ""] {
            assert_eq!(
                Kitty::of(names(elsewhere)),
                None,
                "{elsewhere:?} is no socket here"
            );
        }
        let unnumbered = |name: &str| (name == "KITTY_LISTEN_ON").then_some("unix:@kitty-1");
        assert_eq!(Kitty::of(unnumbered), None, "a window with no number");
        let worded = |name: &str| match name {
            "KITTY_LISTEN_ON" => Some("unix:@kitty-1"),
            _ => Some("7 or title:pi"),
        };
        assert_eq!(
            Kitty::of(worded),
            None,
            "a number that is more than figures"
        );
        assert_eq!(
            Kitty::of(|_| None::<String>),
            None,
            "a terminal that isn't kitty"
        );
    }

    #[test]
    fn kitty_is_sent_set_spacing_for_the_one_window_in_its_own_words() {
        let kitty = Kitty::of(names("unix:@kitty-4242")).expect("a kitty");
        assert_eq!(
            kitty.says(Some(2.25), true),
            "\u{1b}P@kitty-cmd{\"cmd\":\"set-spacing\",\"no_response\":false,\"payload\":\
             {\"match_window\":\"id:7\",\"settings\":{\"padding-bottom\":2.25}},\
             \"version\":[0,19,0]}\u{1b}\\",
            "the smaller padding, answered"
        );
        assert_eq!(
            kitty.says(None, false),
            "\u{1b}P@kitty-cmd{\"cmd\":\"set-spacing\",\"no_response\":true,\"payload\":\
             {\"match_window\":\"id:7\",\"settings\":{\"padding-bottom\":null}},\
             \"version\":[0,19,0]}\u{1b}\\",
            "its own padding back, unanswered"
        );
    }

    #[test]
    fn the_band_is_asked_for_as_a_window_opens_and_given_back_as_it_ends() {
        let (socket, told) = listening("taken", true);
        let band = Band::take(names(&format!("unix:{}", socket.display())));
        let asked = told.recv_timeout(PATIENCE * 10).expect("kitty was asked");
        assert!(
            asked.contains("\"padding-bottom\":2.25"),
            "the smaller padding: {asked}"
        );
        assert!(
            asked.contains("\"match_window\":\"id:7\""),
            "of its own window: {asked}"
        );
        assert!(
            told.recv_timeout(PATIENCE).is_err(),
            "nothing more was asked while the window stood"
        );
        drop(band);
        let back = told
            .recv_timeout(PATIENCE * 10)
            .expect("kitty was asked again");
        assert!(
            back.contains("\"padding-bottom\":null"),
            "its own padding back: {back}"
        );
        assert!(
            back.contains("\"match_window\":\"id:7\""),
            "of the same window: {back}"
        );
    }

    #[test]
    fn a_kitty_that_never_answers_holds_a_window_no_longer_than_it_is_waited_on() {
        let (socket, told) = listening("unanswered", false);
        let began = Instant::now();
        let band = Band::take(names(&format!("unix:{}", socket.display())));
        let took = began.elapsed();
        assert!(
            took < PATIENCE * 2,
            "the window waited {took:?} on a kitty saying nothing"
        );
        assert!(
            told.recv_timeout(PATIENCE * 10).is_ok(),
            "kitty was asked all the same"
        );
        drop(band);
        let back = told
            .recv_timeout(PATIENCE * 20)
            .expect("kitty was asked again");
        assert!(
            back.contains("\"padding-bottom\":null"),
            "its own padding back: {back}"
        );
    }

    #[test]
    fn a_kitty_that_is_not_listening_is_asked_nothing_back() {
        let folder = std::env::temp_dir().join(format!("band-{}-nobody", std::process::id()));
        let band = Band::take(names(&format!("unix:{}", folder.join("kitty").display())));
        assert_eq!(
            band.0, None,
            "nothing is held of a socket nobody listens on"
        );
        let (socket, told) = listening("later", true);
        drop(band);
        assert!(
            told.recv_timeout(Duration::from_millis(100)).is_err(),
            "a kitty listening by the window's end was asked for nothing: {}",
            socket.display()
        );
    }
}
