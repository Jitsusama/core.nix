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
//! How much padding leaves a row is the terminal's to say, since it is
//! what it pads by less a row of its face at its size, and nothing here
//! knows either: his kitty's own files say it, in `portal-band` beside
//! kitty.conf, in points as kitty measures padding
//! (modules/kitty/home.nix). It is a file, read as each window opens,
//! and not a variable kitty gives its programs, since a kitty that was
//! running before its files said one would give it to none of them. A
//! kitty whose files say none is asked nothing.
//!
//! A portal killed outright asks nothing back, and the terminal it ran
//! in keeps the smaller padding until its window closes.
//!
//! What came of asking is kept in words for the journal, beside the size
//! the window opened at: whether the row under the line sits in the band
//! on his own desktop could be read by nobody but him, and a bottom that
//! stayed as it was said nothing of why.

use std::fs;
use std::io::{self, Read, Write};
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::time::Duration;

use serde_json::{Number, json};

/// How long kitty is waited on, to take what is asked and to answer:
/// a kitty too busy for that is left, and the window opens as it is.
const PATIENCE: Duration = Duration::from_millis(300);

/// The most of an answer that is read, which is far more than kitty's
/// few words that it did as asked.
const ANSWER: usize = 4096;

/// The window of a kitty that listens: where, as `KITTY_LISTEN_ON`
/// says it after `unix:`, the window's number there, and the bottom
/// padding that leaves it a row more, in points as its files say it.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Kitty {
    listens: String,
    window: String,
    padding: Number,
}

/// What a kitty that was asked did, by its answer.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Answer {
    /// It said it did as asked.
    Did,
    /// It said it didn't, and why in its own words.
    Refused(String),
    /// It said nothing whole in the time it was waited on.
    Nothing,
}

impl Answer {
    /// What kitty's answer says, read from all that came of it: one
    /// that isn't whole, or isn't kitty's form, says nothing.
    fn of(answer: &[u8]) -> Self {
        let said = answer
            .strip_prefix(b"\x1bP@kitty-cmd")
            .and_then(|answer| answer.strip_suffix(b"\x1b\\"))
            .and_then(|said| serde_json::from_slice::<serde_json::Value>(said).ok());
        match said {
            Some(said) if said["ok"] == true => Self::Did,
            Some(said) => {
                let why = said["error"].as_str().unwrap_or("it didn't say why");
                Self::Refused(why.to_owned())
            }
            None => Self::Nothing,
        }
    }
}

impl Kitty {
    /// The kitty the login's own variables name, each read by `var`,
    /// padding by what its files say, or none: one listening anywhere
    /// but on a socket of this machine names none, and neither does a
    /// window's number that isn't figures alone, nor a padding that
    /// isn't figures about at most one point, which is all a padding of
    /// nothing or more is.
    fn of<Value: AsRef<str>>(var: impl Fn(&str) -> Option<Value>, padding: &str) -> Option<Self> {
        let listens = var("KITTY_LISTEN_ON")?;
        let listens = listens.as_ref().strip_prefix("unix:")?;
        let window = var("KITTY_WINDOW_ID")?;
        let window = window.as_ref();
        let figures = |text: &str| text.chars().all(|figure| figure.is_ascii_digit());
        let (whole, part) = padding.split_once('.').unwrap_or((padding, "0"));
        let measured = [whole, part, window]
            .iter()
            .all(|text| !text.is_empty() && figures(text));
        let padding = format!("{whole}.{part}").parse().ok()?;
        (measured && !listens.is_empty()).then(|| Self {
            listens: listens.to_owned(),
            window: window.to_owned(),
            padding,
        })
    }

    /// What kitty is sent to pad the window's bottom by the padding
    /// that leaves it a row more, or `back` to its own configured
    /// padding, and whether it is to answer. The version is older than
    /// any kitty that knows the command, since a kitty refuses one
    /// newer than itself.
    fn says(&self, back: bool, answers: bool) -> String {
        let asked = json!({
            "cmd": "set-spacing",
            "version": [0, 19, 0],
            "no_response": !answers,
            "payload": {
                "match_window": format!("id:{}", self.window),
                "settings": {"padding-bottom": (!back).then_some(&self.padding)},
            },
        });
        format!("\u{1b}P@kitty-cmd{asked}\u{1b}\\")
    }

    /// Asks kitty for the padding, or `back` for its own, and where it
    /// `answers` waits for its answer, which it gives once the window
    /// is laid out again: the size read after it is the one the window
    /// comes to. An answer that doesn't come in time is left, and is
    /// said to be nothing.
    fn asked(&self, back: bool, answers: bool) -> io::Result<Answer> {
        let mut kitty = reached(&self.listens)?;
        kitty.set_write_timeout(Some(PATIENCE))?;
        kitty.set_read_timeout(Some(PATIENCE))?;
        kitty.write_all(self.says(back, answers).as_bytes())?;
        let mut answer = Vec::new();
        let mut part = [0; 256];
        while answers && answer.len() < ANSWER && !answer.ends_with(b"\x1b\\") {
            match kitty.read(&mut part) {
                Ok(read) if read > 0 => answer.extend_from_slice(&part[..read]),
                _ => break,
            }
        }
        Ok(Answer::of(&answer))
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

/// What kitty's files say of the padding, which is the first line of
/// `portal-band` in kitty's folder of the account's configuration:
/// under `XDG_CONFIG_HOME`, or `~/.config` where that names nothing.
fn said<Value: AsRef<str>>(var: impl Fn(&str) -> Option<Value>) -> Option<String> {
    let named = |name: &str| var(name).filter(|value| !value.as_ref().is_empty());
    let config = named("XDG_CONFIG_HOME")
        .map(|config| PathBuf::from(config.as_ref()))
        .or_else(|| named("HOME").map(|home| PathBuf::from(home.as_ref()).join(".config")))?;
    // A file that isn't there, or can't be read, is a kitty whose files
    // say no padding, as every terminal set up by other hands is: it is
    // asked nothing and keeps its bottom, which is no fault to tell.
    let said = fs::read_to_string(config.join("kitty/portal-band")).ok()?;
    said.lines().next().map(str::to_owned)
}

/// The band, taken for as long as this is held, and given back when it
/// is dropped, however the window ends.
#[derive(Debug)]
pub struct Band {
    /// The kitty to ask for its own padding back.
    kitty: Option<Kitty>,
    /// What came of asking, as the journal is told it.
    came: String,
}

impl Band {
    /// Asks the kitty the login's variables name, each read by `var`,
    /// for the smaller padding its files say, and waits for it to say
    /// the window is laid out again. A kitty that couldn't be asked is
    /// asked nothing back.
    pub fn take<Named: AsRef<str>>(var: impl Fn(&str) -> Option<Named>) -> Self {
        let unasked = |why: &str| Self {
            kitty: None,
            came: format!("kitty was asked nothing: {why}"),
        };
        // Read with a padding that is one, so what's missing is told
        // apart: the kitty to ask, or what to ask it for.
        if Kitty::of(&var, "0").is_none() {
            return unasked("none listening on a socket here is named");
        }
        let Some(padding) = said(&var) else {
            return unasked("its files say no padding that leaves a row");
        };
        let Some(kitty) = Kitty::of(var, &padding) else {
            return unasked("its files say a padding that isn't figures");
        };
        let points = &kitty.padding;
        let came = match kitty.asked(false, true) {
            Ok(Answer::Did) => format!("kitty pads its bottom {points} points"),
            Ok(Answer::Refused(why)) => format!("kitty refused {points} points: {why}"),
            Ok(Answer::Nothing) => {
                let waited = PATIENCE.as_millis();
                format!("kitty said nothing in {waited} ms of {points} points")
            }
            Err(why) => {
                return Self {
                    kitty: None,
                    came: format!("kitty couldn't be asked for {points} points: {why}"),
                };
            }
        };
        Self {
            kitty: Some(kitty),
            came,
        }
    }

    /// What came of asking for the band, in words for the journal:
    /// that kitty pads the window's bottom by so much, which is the row
    /// under the line sitting in the band, or why it doesn't.
    #[must_use]
    pub fn came(&self) -> &str {
        &self.came
    }
}

impl Drop for Band {
    fn drop(&mut self) {
        if let Some(kitty) = self.kitty.take() {
            // Nothing can be said of a kitty that has gone, and its
            // window went with it.
            let _ = kitty.asked(true, false);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::io::{Read, Write};
    use std::os::unix::net::UnixListener;
    use std::path::PathBuf;
    use std::sync::LazyLock;
    use std::sync::mpsc::{self, Receiver};
    use std::thread;
    use std::time::{Duration, Instant};

    use super::{Answer, Band, Kitty, PATIENCE, said};

    /// An account's configuration whose kitty's files say 2.25 points of
    /// padding leave a window a row more, written once for every case.
    static CONFIG: LazyLock<PathBuf> = LazyLock::new(|| {
        let config = std::env::temp_dir().join(format!("band-{}-config", std::process::id()));
        fs::create_dir_all(config.join("kitty")).expect("a folder for kitty's files");
        fs::write(config.join("kitty/portal-band"), "2.25").expect("the padding, written");
        config
    });

    /// The variables of a login whose kitty, listening at `listens`,
    /// numbers its window 7.
    fn names(listens: &str) -> impl Fn(&str) -> Option<String> {
        let listens = listens.to_owned();
        move |name| match name {
            "KITTY_LISTEN_ON" => Some(listens.clone()),
            "KITTY_WINDOW_ID" => Some("7".to_owned()),
            "XDG_CONFIG_HOME" => Some(CONFIG.display().to_string()),
            _ => None,
        }
    }

    /// The kitty listening at `listens`, padding as `CONFIG` says.
    fn kitty(listens: &str) -> Option<Kitty> {
        Kitty::of(names(listens), "2.25")
    }

    /// What kitty answers once it has done as asked.
    const DID: &str = "\u{1b}P@kitty-cmd{\"ok\":true}\u{1b}\\";

    /// A kitty standing in at a socket in a folder of its own: it gives
    /// each thing it is sent, whole, and answers each as kitty does
    /// where `answers`.
    fn listening(named: &str, answers: bool) -> (PathBuf, Receiver<String>) {
        answering(named, answers.then_some(DID))
    }

    /// The same, answering each thing that wants an answer with
    /// `answer`, or with nothing for longer than it is waited on.
    fn answering(named: &str, answer: Option<&'static str>) -> (PathBuf, Receiver<String>) {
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
                if let (Some(answer), true) = (answer, wants) {
                    let _ = asking.write_all(answer.as_bytes());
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
        let own = kitty("unix:@kitty-4242").expect("his own kitty's socket");
        assert_eq!(own.listens, "@kitty-4242", "the name after unix:");
        assert_eq!(own.window, "7", "the window's number");
        let at = kitty("unix:/run/user/1000/pi-sessions/kitty.sock");
        assert_eq!(
            at.map(|kitty| kitty.listens).as_deref(),
            Some("/run/user/1000/pi-sessions/kitty.sock"),
            "the sessions' kitty's path"
        );
        for elsewhere in ["tcp:localhost:5000", "fd:3", "unix:", ""] {
            assert_eq!(kitty(elsewhere), None, "{elsewhere:?} is no socket here");
        }
        let unnumbered = |name: &str| (name == "KITTY_LISTEN_ON").then_some("unix:@kitty-1");
        assert_eq!(
            Kitty::of(unnumbered, "2.25"),
            None,
            "a window with no number"
        );
        let worded = |name: &str| match name {
            "KITTY_LISTEN_ON" => Some("unix:@kitty-1"),
            _ => Some("7 or title:pi"),
        };
        assert_eq!(
            Kitty::of(worded, "2.25"),
            None,
            "a number that is more than figures"
        );
        assert_eq!(
            Kitty::of(|_| None::<String>, "2.25"),
            None,
            "a terminal that isn't kitty"
        );
    }

    #[test]
    fn the_padding_asked_is_figures_about_at_most_one_point() {
        let said = |padding: &str| {
            Kitty::of(names("unix:@kitty-4242"), padding).map(|kitty| kitty.says(false, true))
        };
        for (padding, sent) in [
            ("2.25", "2.25"),
            ("3", "3.0"),
            ("0", "0.0"),
            ("0.75", "0.75"),
        ] {
            let said = said(padding).expect("a padding of figures");
            assert!(
                said.contains(&format!("\"padding-bottom\":{sent}}}")),
                "{padding} is asked as {sent}: {said}"
            );
        }
        for padding in [
            "", "-2.25", "2.25pt", "1e3", ".5", "2.", "1.2.3", "NaN", " 2",
        ] {
            assert_eq!(said(padding), None, "{padding:?} is no padding to ask for");
        }
    }

    #[test]
    fn the_padding_is_the_one_kitty_s_files_say_and_none_is_asked_where_they_say_none() {
        let config = CONFIG.display().to_string();
        let under = |name: &str| (name == "XDG_CONFIG_HOME").then(|| config.clone());
        assert_eq!(said(under).as_deref(), Some("2.25"), "what the file says");
        let home = std::env::temp_dir().join(format!("band-{}-home", std::process::id()));
        fs::create_dir_all(home.join(".config/kitty")).expect("a folder for kitty's files");
        fs::write(home.join(".config/kitty/portal-band"), "3\nand more\n").expect("written");
        let at = |name: &str| match name {
            "HOME" => Some(home.display().to_string()),
            "XDG_CONFIG_HOME" => Some(String::new()),
            _ => None,
        };
        assert_eq!(said(at).as_deref(), Some("3"), "its first line, under ~");
        let bare = |name: &str| (name == "HOME").then_some("/nowhere/at/all");
        assert_eq!(said(bare), None, "files that say no padding");
        assert_eq!(said(|_| None::<String>), None, "a login with no folder");
        let (socket, told) = listening("unsaid", true);
        let listens = format!("unix:{}", socket.display());
        let band = Band::take(|name: &str| match name {
            "KITTY_LISTEN_ON" => Some(listens.as_str()),
            "KITTY_WINDOW_ID" => Some("7"),
            "HOME" => Some("/nowhere/at/all"),
            _ => None,
        });
        assert_eq!(
            band.kitty, None,
            "nothing is held of a kitty that says none"
        );
        drop(band);
        assert!(
            told.recv_timeout(Duration::from_millis(100)).is_err(),
            "and it is asked for nothing"
        );
    }

    #[test]
    fn kitty_is_sent_set_spacing_for_the_one_window_in_its_own_words() {
        let kitty = kitty("unix:@kitty-4242").expect("a kitty");
        assert_eq!(
            kitty.says(false, true),
            "\u{1b}P@kitty-cmd{\"cmd\":\"set-spacing\",\"no_response\":false,\"payload\":\
             {\"match_window\":\"id:7\",\"settings\":{\"padding-bottom\":2.25}},\
             \"version\":[0,19,0]}\u{1b}\\",
            "the smaller padding, answered"
        );
        assert_eq!(
            kitty.says(true, false),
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
    fn what_came_of_asking_is_kept_in_words_for_the_journal() {
        let at = |socket: &PathBuf| Band::take(names(&format!("unix:{}", socket.display())));
        let (socket, _told) = listening("came-did", true);
        assert_eq!(
            at(&socket).came(),
            "kitty pads its bottom 2.25 points",
            "a kitty that did as asked"
        );
        let refuses = "\u{1b}P@kitty-cmd{\"ok\":false,\"error\":\"No matching windows\"}\u{1b}\\";
        let (socket, told) = answering("came-refused", Some(refuses));
        let band = at(&socket);
        assert_eq!(
            band.came(),
            "kitty refused 2.25 points: No matching windows",
            "a kitty that said it didn't"
        );
        // Its window is asked for kitty's own padding all the same:
        // what a kitty that refused did meanwhile isn't known here.
        let _ = told.recv_timeout(PATIENCE * 10);
        drop(band);
        assert!(
            told.recv_timeout(PATIENCE * 10).is_ok(),
            "a kitty that refused wasn't asked back"
        );
        let (socket, _told) = listening("came-nothing", false);
        assert_eq!(
            at(&socket).came(),
            "kitty said nothing in 300 ms of 2.25 points",
            "a kitty that never answered"
        );
        let folder = std::env::temp_dir().join(format!("band-{}-deaf", std::process::id()));
        let came = at(&folder.join("kitty")).came().to_owned();
        assert!(
            came.starts_with("kitty couldn't be asked for 2.25 points: "),
            "a socket nobody listens on: {came}"
        );
        assert_eq!(
            Band::take(|_| None::<String>).came(),
            "kitty was asked nothing: none listening on a socket here is named",
            "a terminal that isn't kitty"
        );
        let files = |home: &'static str| {
            move |name: &str| match name {
                "KITTY_LISTEN_ON" => Some("unix:@kitty-1".to_owned()),
                "KITTY_WINDOW_ID" => Some("7".to_owned()),
                "HOME" => Some(home.to_owned()),
                _ => None,
            }
        };
        assert_eq!(
            Band::take(files("/nowhere/at/all")).came(),
            "kitty was asked nothing: its files say no padding that leaves a row",
            "a kitty whose files say none"
        );
        let home = std::env::temp_dir().join(format!("band-{}-worded", std::process::id()));
        fs::create_dir_all(home.join(".config/kitty")).expect("a folder for kitty's files");
        fs::write(home.join(".config/kitty/portal-band"), "2.25pt").expect("written");
        let home = home.display().to_string();
        let worded = move |name: &str| match name {
            "HOME" => Some(home.clone()),
            name => files("")(name),
        };
        assert_eq!(
            Band::take(worded).came(),
            "kitty was asked nothing: its files say a padding that isn't figures",
            "a padding with a word in it"
        );
    }

    #[test]
    fn an_answer_is_read_only_where_it_is_whole_and_kitty_s() {
        assert_eq!(Answer::of(DID.as_bytes()), Answer::Did, "done as asked");
        let unsaid = b"\x1bP@kitty-cmd{\"ok\":false}\x1b\\";
        assert_eq!(
            Answer::of(unsaid),
            Answer::Refused("it didn't say why".to_owned()),
            "refused with no word of why"
        );
        for unread in [
            &b""[..],
            b"\x1bP@kitty-cmd{\"ok\":tr",
            b"\x1bP@kitty-cmd{\"ok\":true}",
            b"{\"ok\":true}\x1b\\",
            b"\x1bP@kitty-cmdyes\x1b\\",
        ] {
            assert_eq!(
                Answer::of(unread),
                Answer::Nothing,
                "{unread:?} says nothing"
            );
        }
    }

    #[test]
    fn a_kitty_that_is_not_listening_is_asked_nothing_back() {
        let folder = std::env::temp_dir().join(format!("band-{}-nobody", std::process::id()));
        let band = Band::take(names(&format!("unix:{}", folder.join("kitty").display())));
        assert_eq!(
            band.kitty, None,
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
