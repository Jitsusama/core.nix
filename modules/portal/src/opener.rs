//! What opens a page where Joel is: the desktop's own opener, run
//! with the page's address as its one word, as the launcher runs it
//! for a look he opens there. It's run on a thread of its own, so a
//! key never waits on a browser, and how it went is said back.
//!
//! Only a portal on a desktop has one. Through ssh the portal runs on
//! a machine he isn't at, where a page opened would open for nobody,
//! and with no display there's nothing to open it in: the window then
//! says the address, which his terminal opens under the mouse.
//!
//! A file on another machine is copied out of its quest's folder
//! here first (looks/whole.rs), on the same thread, and the copy is
//! what the opener is handed: a copy that can't be made opens
//! nothing and says why, unless its look carried its words
//! whole, which then open in its place with why said beside.

use std::os::unix::process::CommandExt;
use std::process::{Command, Stdio};
use std::sync::mpsc::{self, Sender};
use std::thread;

#[cfg(test)]
use crate::looks::whole::{Carried, Kept};
use crate::looks::whole::{Made, Short, Whole, fetched};

/// The most letters of an address handed to the opener: one longer
/// is said and not opened.
pub const MOST: usize = 2_000;

/// The program that opens an address on the desktop the portal runs
/// on, or none where it runs on none; `set` says what the environment
/// names a variable.
pub fn here(set: impl Fn(&str) -> Option<String>) -> Option<&'static str> {
    let named = |name: &str| set(name).is_some_and(|value| !value.is_empty());
    if named("SSH_CONNECTION") || named("SSH_TTY") {
        return None;
    }
    if cfg!(target_os = "macos") {
        return Some("open");
    }
    (named("WAYLAND_DISPLAY") || named("DISPLAY")).then_some("xdg-open")
}

/// One address to open, and the program that opens it; or the
/// whole file `target` names on another machine, which is copied
/// out here and the copy opened.
#[derive(Debug, PartialEq, Eq)]
pub struct Open {
    pub with: &'static str,
    pub target: String,
    pub whole: Option<Whole>,
}

/// How opening an address went: why not, where it didn't, and
/// how the copier of its whole file ended, where that is why.
#[derive(Debug, PartialEq, Eq)]
pub struct Opened {
    pub target: String,
    pub went: Result<(), String>,
    pub code: Option<i32>,
    /// Why no copy of a look's file was made, where the words
    /// the look carried were handed over in a copy's place.
    pub uncopied: Option<String>,
}

/// Starts the thread that opens each address sent it, in the order
/// sent, and says how each went.
pub fn opening(heard: impl Fn(Opened) + Send + 'static) -> Sender<Open> {
    opening_by(fetched, heard)
}

/// The thread `opening` starts, a whole file copied here by `copy`,
/// which gives where the copy is or why there is none.
fn opening_by(
    copy: fn(&Whole) -> Result<Made, Short>,
    heard: impl Fn(Opened) + Send + 'static,
) -> Sender<Open> {
    let (said, all) = mpsc::channel::<Open>();
    thread::spawn(move || {
        for Open {
            with,
            target,
            whole,
        } in all
        {
            let handed = whole.map_or_else(|| Ok(target.clone().into()), |whole| copy(&whole));
            let (went, code, uncopied) = match handed {
                Ok(Made { at, uncopied }) => (run(Command::new(with), &at), None, uncopied),
                Err(Short { why, ended }) => (Err(why), ended, None),
            };
            heard(Opened {
                target,
                went,
                code,
                uncopied,
            });
        }
    });
    said
}

/// Runs `opener` with `target` as its last word, through no shell,
/// and waits for it to end: an opener hands the address to a browser
/// and ends. It reads and writes nothing of the portal's terminal,
/// and stands in a group of its own, so a browser it starts isn't
/// ended with the window.
fn run(mut opener: Command, target: &str) -> Result<(), String> {
    let name = opener.get_program().to_string_lossy().into_owned();
    opener
        .arg(target)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .process_group(0);
    match opener.status() {
        Ok(ended) if ended.success() => Ok(()),
        Ok(ended) => {
            let how = ended.code().map_or_else(
                || "ended by a signal".to_owned(),
                |code| format!("ended with {code}"),
            );
            Err(format!("{name} {how}"))
        }
        Err(error) => Err(format!("{name} couldn't be run: {error}")),
    }
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc::channel;

    use super::*;

    /// What a desktop's opener is called on the machine the tests
    /// run on.
    const DESK: &str = if cfg!(target_os = "macos") {
        "open"
    } else {
        "xdg-open"
    };

    #[test]
    fn a_desktop_has_an_opener_and_ssh_or_no_display_has_none() {
        let with = |set: &[(&str, &str)]| {
            here(|name| {
                let held = set.iter().find(|(held, _)| *held == name);
                held.map(|(_, value)| (*value).to_owned())
            })
        };
        assert_eq!(with(&[("WAYLAND_DISPLAY", "wayland-1")]), Some(DESK));
        assert_eq!(with(&[("DISPLAY", ":0")]), Some(DESK));
        // Through ssh a page would open on a machine he isn't at,
        // whatever display that machine says it has.
        let far = [("WAYLAND_DISPLAY", "wayland-1"), ("SSH_TTY", "/dev/pts/3")];
        assert_eq!(with(&far), None, "a tty of ssh's");
        let far = [
            ("DISPLAY", ":0"),
            ("SSH_CONNECTION", "10.0.0.2 1 10.0.0.3 22"),
        ];
        assert_eq!(with(&far), None, "a connection of ssh's");
        // A variable set to nothing names nothing.
        let unset = [("WAYLAND_DISPLAY", "wayland-1"), ("SSH_TTY", "")];
        assert_eq!(with(&unset), Some(DESK), "ssh's tty set to nothing");
        let bare = cfg!(target_os = "macos").then_some(DESK);
        assert_eq!(with(&[]), bare, "no display");
        assert_eq!(with(&[("DISPLAY", "")]), bare, "a display set to nothing");
    }

    /// A shell that ends well only where its one word is `wanted`,
    /// standing in for an opener.
    fn shell(wanted: &str) -> Command {
        let mut shell = Command::new("sh");
        shell.args(["-c", "test \"$#\" = 1 && test \"$1\" = \"$WANTED\"", "sh"]);
        shell.env("WANTED", wanted);
        shell
    }

    #[test]
    fn an_address_is_the_opener_s_one_word_whatever_it_holds() {
        let target = "https://tern.example/plan?a=1;b=$(c)&d=`e`#f g";
        assert_eq!(run(shell(target), target), Ok(()));
        assert_eq!(
            run(shell("https://tern.example/"), target),
            Err("sh ended with 1".to_owned())
        );
        let absent = run(Command::new("no-such-program-as-this"), target);
        let why = absent.expect_err("a program that isn't there ran");
        assert!(
            why.starts_with("no-such-program-as-this couldn't be run: "),
            "{why}"
        );
    }

    #[test]
    fn each_address_sent_is_opened_in_turn_and_how_it_went_said() {
        let (says, said) = channel();
        let opens = opening(move |opened| {
            // The test has gone where nothing reads it.
            let _ = says.send(opened);
        });
        for target in ["one", "two"] {
            let sent = opens.send(Open {
                with: "true",
                target: target.to_owned(),
                whole: None,
            });
            assert!(sent.is_ok(), "the thread had gone");
        }
        let sent = opens.send(Open {
            with: "false",
            target: "three".to_owned(),
            whole: None,
        });
        assert!(sent.is_ok(), "the thread had gone");
        drop(opens);
        let heard: Vec<Opened> = said.iter().collect();
        let went: Vec<_> = heard
            .iter()
            .map(|one| (one.target.as_str(), one.went.is_ok()))
            .collect();
        assert_eq!(went, [("one", true), ("two", true), ("three", false)]);
        assert_eq!(heard[2].went, Err("false ended with 1".to_owned()));
    }

    #[test]
    fn a_whole_file_is_opened_by_its_copy_and_not_at_all_where_none_was_made() {
        // A copier standing in: a file of one quest is copied to a
        // place of this machine's, one of another can't be, and
        // one whose look carried its words has those in its place.
        fn copy(whole: &Whole) -> Result<Made, Short> {
            let why = || "it isn't here yet".to_owned();
            let made = matches!(whole, Whole::Copy(kept) if kept.quest == "U30BT9");
            let copied = made.then(|| Made::from("a-copy-here".to_owned()));
            let words = matches!(whole, Whole::Either(..)).then(|| Made {
                at: "its-words-here".to_owned(),
                uncopied: Some(why()),
            });
            copied.or(words).ok_or_else(|| Short {
                why: why(),
                ended: Some(66),
            })
        }
        let (says, said) = channel();
        let opens = opening_by(copy, move |opened| {
            // The test has gone where nothing reads it.
            let _ = says.send(opened);
        });
        // `test` ends well given a word and badly given none, so it
        // tells the copy's place from the look's own target, which
        // is nothing here.
        for quest in ["U30BT9", "ELSE00"] {
            let whole = Some(Whole::Copy(Kept {
                quest: quest.to_owned(),
                path: "plan.md".to_owned(),
                sum: "0".repeat(64),
            }));
            let sent = opens.send(Open {
                with: "test",
                target: String::new(),
                whole,
            });
            assert!(sent.is_ok(), "the thread had gone");
        }
        let kept = Kept {
            quest: "ELSE00".to_owned(),
            path: "plan.md".to_owned(),
            sum: "0".repeat(64),
        };
        let carried = Carried {
            ending: "md".to_owned(),
            words: "hello".to_owned(),
        };
        let sent = opens.send(Open {
            with: "test",
            target: String::new(),
            whole: Some(Whole::Either(kept, carried)),
        });
        assert!(sent.is_ok(), "the thread had gone");
        drop(opens);
        let went = said.iter().map(|one| (one.went, one.code, one.uncopied));
        let went: Vec<_> = went.collect();
        let why = || "it isn't here yet".to_owned();
        let (copied, unmade) = ((Ok(()), None, None), (Err(why()), Some(66), None));
        // Words in a copy's place open, and why none was made is
        // said back with how that went.
        let stood_in = (Ok(()), None, Some(why()));
        assert_eq!(went, [copied, unmade, stood_in], "how each went");
    }
}
