//! Runs of the script another machine runs for a stop or its resume,
//! under the shell the cases are run with, against a fake mycelium.

use std::fs;
use std::path::{Path, PathBuf};

use pineapple::pause;
use serde_json::Value;

use super::FORKS;

/// When each run the cases make is sent, by its sender's clock, in
/// seconds.
pub(super) const SENT: u64 = 1_000_000;

/// Names the shell the script's cases run under, where set: a program
/// on the path or a path to one. The path's sh otherwise.
pub(super) const SHELL: &str = "PINEAPPLE_SCRIPT_SHELL";

/// The shell the script's cases run under.
pub(super) fn shell() -> String {
    std::env::var(SHELL).unwrap_or_else(|_| "sh".to_owned())
}

/// Runs the script a machine runs for `act` of `said`, with a fake
/// mycelium on its path that writes down what it's asked and says starts
/// are already refused when `refused` is set, and answers what it asked.
pub(super) fn script_run(home: &Path, said: &Value, act: &str, refused: bool) -> String {
    let (asked, ended) = script_ends(home, said, act, refused, 0);
    assert_eq!(ended, Some(0), "the script runs");
    asked
}

/// As [`script_run`], with the fake mycelium's refusing or letting go of
/// starts ending as `starts_end` says, answering what it asked and how
/// the script ended.
pub(super) fn script_ends(
    home: &Path,
    said: &Value,
    act: &str,
    refused: bool,
    starts_end: u8,
) -> (String, Option<i32>) {
    let ran = script_in(home, said, act, None, refused, starts_end);
    (ran.asked, ran.ended)
}

/// What a run of the script asked of the fake mycelium, how it ended,
/// what it said on its error output, and its sh's run as a timed step,
/// begun once its turn among the cases came.
pub(super) struct Ran {
    pub(super) asked: String,
    pub(super) ended: Option<i32>,
    pub(super) said: String,
    pub(super) began: test_pace::Timed,
}

impl Ran {
    /// What Joel is told of a run that failed: the first line it said on
    /// its error output after the one saying it began, since a failure
    /// there is told by its first line and no later one.
    pub(super) fn told(&self) -> Option<&str> {
        self.said
            .lines()
            .find(|line| *line != "pineapple: begun there")
    }
}

/// mycelium's answer to a stop or a resume of starts that took, as its
/// node answers each act with how the starts now stand.
pub(super) fn starts_stand(stopped: bool) -> String {
    format!(r#"{{"Ok":{{"Starts":{{"stopped":{stopped},"newest":[]}}}}}}"#)
}

/// As [`script_ends`], for the stop's `realm`, answering what it said on
/// its error output too.
pub(super) fn script_in(
    home: &Path,
    said: &Value,
    act: &str,
    realm: Option<&str>,
    refused: bool,
    starts_end: u8,
) -> Ran {
    let answer = starts_stand(act == "stop");
    script_answered(home, said, act, realm, refused, &answer, starts_end)
}

/// As [`script_in`], with the fake mycelium printing `answer` to a stop
/// or a resume of starts, then ending with its code.
pub(super) fn script_answered(
    home: &Path,
    said: &Value,
    act: &str,
    realm: Option<&str>,
    refused: bool,
    answer: &str,
    starts_end: u8,
) -> Ran {
    let list = format!(r#"{{"Ok":{{"Starts":{{"stopped":{refused}}}}}}}"#);
    script_against(
        home,
        said,
        act,
        realm,
        &answering(&list, answer, starts_end),
    )
}

/// What a fake mycelium prints to each act on starts, and the status it
/// ends each with: to a list, each of `lists` in turn and the last to
/// every list after, and `answer` to a stop or a resume.
pub(super) struct Fake {
    pub(super) lists: Vec<(String, u8)>,
    pub(super) answer: (String, u8),
}

/// A fake mycelium that prints `list` to a list of starts and ends well,
/// and `answer` to a stop or a resume of them, ending with `starts_end`.
pub(super) fn answering(list: &str, answer: &str, starts_end: u8) -> Fake {
    listing(&[(list, 0)], answer, starts_end)
}

/// As [`answering`], with each of `lists` printed in turn to a list of
/// starts, ending as it says.
pub(super) fn listing(lists: &[(&str, u8)], answer: &str, starts_end: u8) -> Fake {
    Fake {
        lists: lists
            .iter()
            .map(|(list, ends)| ((*list).to_owned(), *ends))
            .collect(),
        answer: (answer.to_owned(), starts_end),
    }
}

/// The fake mycelium's own script: it writes down what it's asked, then
/// prints the file that holds its answer and ends with the status kept
/// beside it, so no answer's own quotes are read as the script's. One
/// that ends badly says so on its error output first, as mycelium's
/// client does.
pub(super) const FAKE: &str = "#!/bin/sh\necho \"$@\" >> \"$HOME/asked\"\n\
    f=\"$HOME/says/act\"\n\
    if [ \"$1 $2\" = 'starts list' ]; then\n\
    f=\"$HOME/says/list.$(grep -c '^starts list' \"$HOME/asked\")\"\n\
    [ -e \"$f\" ] || f=\"$HOME/says/list\"\n\
    fi\n\
    cat \"$f\"\n\
    e=$(cat \"$f.ends\")\n\
    [ \"$e\" = 0 ] || echo 'mycelium: its node is gone' >&2\n\
    exit \"$e\"\n";

/// Runs the script a machine runs for `act` of `said` in `realm`, with
/// `fake` as the mycelium on its path, answering what it asked of it, how
/// it ended and what it said on its error output. A sync that does
/// nothing stands first on that path, so no case syncs the disks of the
/// machine it runs on.
pub(super) fn script_against(
    home: &Path,
    said: &Value,
    act: &str,
    realm: Option<&str>,
    fake: &Fake,
) -> Ran {
    let _held = FORKS
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let bin = home.join("bin");
    fs::create_dir_all(&bin).expect("a bin folder");
    let says = home.join("says");
    let _ = fs::remove_dir_all(&says);
    fs::create_dir_all(&says).expect("a folder of answers");
    let nth = (1..).map(|nth| format!("list.{nth}"));
    let last = fake.lists.last().map(|list| ("list".to_owned(), list));
    let lists = nth.zip(&fake.lists).chain(last);
    for (name, (text, ends)) in lists.chain([("act".to_owned(), &fake.answer)]) {
        fs::write(says.join(&name), format!("{text}\n")).expect("an answer");
        fs::write(says.join(format!("{name}.ends")), ends.to_string()).expect("its end");
    }
    let mycelium = bin.join("mycelium");
    crate::shell_written::program(&mycelium, FAKE);
    // Written once: a sync the last run left behind it may be starting
    // this one still, and a file being started can't be written.
    if !bin.join("sync").exists() {
        crate::shell_written::program(&bin.join("sync"), "#!/bin/sh\n");
    }
    let began = test_pace::Timed::start();
    let ran = std::process::Command::new(shell())
        .arg("-c")
        .arg(pause::script(said, act, realm, SENT))
        .env("HOME", home)
        .env_remove("XDG_STATE_HOME")
        .env(
            "PATH",
            format!(
                "{}:{}",
                bin.to_string_lossy(),
                std::env::var("PATH").unwrap_or_default()
            ),
        )
        .output()
        .expect("sh runs");
    let asked = fs::read_to_string(home.join("asked")).unwrap_or_default();
    let _ = fs::remove_file(home.join("asked"));
    Ran {
        asked,
        ended: ran.status.code(),
        said: String::from_utf8_lossy(&ran.stderr).into_owned(),
        began,
    }
}

/// Runs the script for `act` of `said` on a machine whose path holds
/// only the few programs it needs, and a login whose profile doesn't
/// exist, so the real mycelium is never found: with none anywhere it
/// looks, or with `mycelium` as one on that path, written with nothing
/// but what sh itself does.
pub(super) fn script_bare(home: &Path, said: &Value, act: &str, mycelium: Option<&str>) -> Ran {
    let made: Vec<(&str, &str)> = mycelium
        .map(|fake| ("mycelium", fake))
        .into_iter()
        .collect();
    script_bare_with(home, said, act, None, &made)
}

/// Where `program` is on the path the cases themselves run with.
pub(super) fn on_path(program: &str) -> PathBuf {
    std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default())
        .map(|dir| dir.join(program))
        .find(|path| path.exists())
        .expect("the program on the path")
}

/// As [`script_bare`], for the stop's `realm`, with each of `made` a
/// program on that path by its name and script, in place of the real
/// one where it names one the script needs, and one made with no script
/// left off that path. What a made mycelium writes
/// to `asked` in its home is answered as what was asked of it.
pub(super) fn script_bare_with(
    home: &Path,
    said: &Value,
    act: &str,
    realm: Option<&str>,
    made: &[(&str, &str)],
) -> Ran {
    let _held = FORKS
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let bin = home.join("bare");
    fs::create_dir_all(&bin).expect("a bare bin folder");
    let id = [("id", "#!/bin/sh\necho nobody-here\n")];
    let needed = ["sh", "mkdir", "mv", "tr", "rm"];
    let real = needed
        .iter()
        .filter(|program| made.iter().all(|(name, _)| name != *program));
    for &program in real {
        // The shell the cases run under stands as that path's sh.
        let named = if program == "sh" {
            shell()
        } else {
            program.to_owned()
        };
        let _ = std::os::unix::fs::symlink(on_path(&named), bin.join(program));
    }
    for (name, script) in id.iter().chain(made) {
        if script.is_empty() {
            let _ = fs::remove_file(bin.join(name));
        } else {
            crate::shell_written::program(&bin.join(name), script);
        }
    }
    let began = test_pace::Timed::start();
    let ran = std::process::Command::new(bin.join("sh"))
        .arg("-c")
        .arg(pause::script(said, act, realm, SENT))
        .env("HOME", home)
        .env_remove("XDG_STATE_HOME")
        .env("PATH", &bin)
        .output()
        .expect("sh runs");
    let asked = fs::read_to_string(home.join("asked")).unwrap_or_default();
    let _ = fs::remove_file(home.join("asked"));
    Ran {
        asked,
        ended: ran.status.code(),
        said: String::from_utf8_lossy(&ran.stderr).into_owned(),
        began,
    }
}
