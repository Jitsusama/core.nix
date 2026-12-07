//! How a command ends when it can't do what it was asked: one exit code
//! from the table every command shares, and the error said in three parts,
//! what failed, why and what to do, as text for a person or as JSON for a
//! machine (docs/commands.md, Errors and Exit Codes).

use std::fmt;

use serde_json::{Value, json};

use crate::ink::Pen;
use crate::layout::{self, Room};

/// The exit codes, and only these: past 0 and 1 they're sysexits.h's.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Exit {
    /// Done, or nothing was wrong; a question's yes.
    Done,
    /// It tried and failed; a question's no.
    Failed,
    /// Asked wrongly: an unknown word or flag, a value it can't take.
    Usage,
    /// What it was given to read isn't what it reads.
    BadInput,
    /// The thing named isn't there.
    NotFound,
    /// What it needs isn't answering.
    Unavailable,
    /// It broke in a way it shouldn't.
    Bug,
    /// Not now: a lock, a busy builder, the network.
    TryAgain,
    /// Not done on purpose: a guard, a permission, an answer of no.
    Refused,
    /// Its configuration is wrong.
    Config,
    /// Interrupted by Ctrl+C.
    Interrupted,
}

impl Exit {
    /// Every code, in the table's order.
    pub const ALL: [Self; 11] = [
        Self::Done,
        Self::Failed,
        Self::Usage,
        Self::BadInput,
        Self::NotFound,
        Self::Unavailable,
        Self::Bug,
        Self::TryAgain,
        Self::Refused,
        Self::Config,
        Self::Interrupted,
    ];

    /// The number the process exits with.
    pub fn code(self) -> u8 {
        match self {
            Self::Done => 0,
            Self::Failed => 1,
            Self::Usage => 64,
            Self::BadInput => 65,
            Self::NotFound => 66,
            Self::Unavailable => 69,
            Self::Bug => 70,
            Self::TryAgain => 75,
            Self::Refused => 77,
            Self::Config => 78,
            Self::Interrupted => 130,
        }
    }

    /// The word an error's JSON names it by.
    pub fn kind(self) -> &'static str {
        match self {
            Self::Done => "done",
            Self::Failed => "failed",
            Self::Usage => "usage",
            Self::BadInput => "bad-input",
            Self::NotFound => "not-found",
            Self::Unavailable => "unavailable",
            Self::Bug => "bug",
            Self::TryAgain => "try-again",
            Self::Refused => "refused",
            Self::Config => "config",
            Self::Interrupted => "interrupted",
        }
    }

    /// What it means, as help's EXIT group says it where a command gives
    /// no words of its own.
    pub fn means(self) -> &'static str {
        match self {
            Self::Done => "done",
            Self::Failed => "failed",
            Self::Usage => "asked wrongly",
            Self::BadInput => "can't read what it was given",
            Self::NotFound => "not there",
            Self::Unavailable => "not answering",
            Self::Bug => "broke",
            Self::TryAgain => "not now",
            Self::Refused => "refused",
            Self::Config => "configured wrongly",
            Self::Interrupted => "interrupted",
        }
    }

    /// The exit a code means, where it's one of the table's.
    pub fn of(code: u8) -> Option<Self> {
        Self::ALL.into_iter().find(|exit| exit.code() == code)
    }

    /// Ends the process at once with this exit, saying nothing. It's for
    /// where a body can't return: a thread that has heard a signal and
    /// cleaned up after it, as `Interrupted`; a thread that hears the end
    /// of an input the main thread can't wait on; and a daemon leaving
    /// work under way to the build that replaced it, which returning
    /// would wait on. Everywhere else a body returns its failure, so the
    /// kit says it.
    pub fn end_now(self) -> ! {
        std::process::exit(i32::from(self.code()))
    }
}

impl From<Exit> for std::process::ExitCode {
    fn from(exit: Exit) -> Self {
        Self::from(exit.code())
    }
}

/// An error in its three parts, and the exit it ends with.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Failure {
    pub exit: Exit,
    /// What failed, in one line, naming the thing.
    pub what: String,
    /// Why, as the system said it, made plain where it can be.
    pub why: Option<String>,
    /// A command to type, or the one thing to check.
    pub then: Option<String>,
    /// The causes under `why`, said only with `--verbose`.
    pub chain: Vec<String>,
    /// The code of the program it ran as its stand-in, which it ends with
    /// in place of its exit's (docs/commands.md, A stand-in passes
    /// through).
    pub passed: Option<u8>,
    /// Whether the command said it already, as it went, so the kit ends
    /// with its code and says nothing more.
    pub said: bool,
}

impl Failure {
    /// A failure that ends with `exit`, saying what failed.
    pub fn new(exit: Exit, what: impl Into<String>) -> Self {
        Self {
            exit,
            what: what.into(),
            why: None,
            then: None,
            chain: Vec::new(),
            passed: None,
            said: false,
        }
    }

    /// A failure of the program a command ran as its stand-in, which ends
    /// with that program's own code, saying what failed. Its exit stays
    /// the table's `Failed`, so the table holds every exit; a code of 0
    /// ends 1, as a failure never ends done.
    pub fn passed(code: u8, what: impl Into<String>) -> Self {
        Self {
            passed: Some(code.max(1)),
            ..Self::new(Exit::Failed, what)
        }
    }

    /// The number the process ends with: the stand-in's, or its exit's.
    pub fn code(&self) -> u8 {
        self.passed.unwrap_or_else(|| self.exit.code())
    }

    /// The same, saying why.
    #[must_use]
    pub fn because(mut self, why: impl Into<String>) -> Self {
        self.why = Some(why.into());
        self
    }

    /// The same, saying what to do: a command to type, after "try". A
    /// word in it from outside, a name or a path, goes through
    /// `shell_word`, so pasting the line runs only what it says.
    #[must_use]
    pub fn try_this(mut self, then: impl Into<String>) -> Self {
        self.then = Some(then.into());
        self
    }

    /// The same, said already: the command said why on stderr as it went,
    /// in the words it goes by, so the kit only ends with its code. It's
    /// for a daemon whose ending is its unit's sign, as a lender's
    /// handing over to its successor is, which an error line in the
    /// journal would count as a failure at every switch.
    #[must_use]
    pub fn said_already(mut self) -> Self {
        self.said = true;
        self
    }

    /// The same, with a cause under why, said only when asked to be
    /// verbose.
    #[must_use]
    pub fn caused_by(mut self, cause: impl Into<String>) -> Self {
        self.chain.push(cause.into());
        self
    }

    /// As a person reads it on stderr: the failed mark in alert and what
    /// failed, then why in muted and what to try, each two cells in, each
    /// wrapped under its own words. What failed, why and its causes have
    /// each run of space closed to one, so however they wrap, none draws
    /// a line reading as the try line, whose `try` two spaces mark.
    pub fn text(&self, pen: &Pen, room: Room, verbose: bool) -> String {
        let inset = layout::MARK;
        let spaced = layout::spaced;
        let mut lines = vec![format!(
            "{}{}",
            pen.stamped("failed", "alert"),
            pen.role("text", &layout::hung(&spaced(&self.what), inset, room))
        )];
        let under = |words: &str, role: &str| {
            format!(
                "{}{}",
                " ".repeat(inset),
                pen.role(role, &layout::hung(&spaced(words), inset, room))
            )
        };
        if let Some(why) = &self.why {
            lines.push(under(why, "muted"));
        }
        if verbose {
            lines.extend(self.chain.iter().map(|cause| under(cause, "muted")));
        }
        // A command to type is never wrapped, so it copies whole, and is
        // drawn only as it was written, so it names just what the command
        // meant; one holding words it couldn't draw safely that way,
        // a second line, a run of blanks or one two cells wide, is left
        // out, since closing them could name another device, and keeping
        // them could pad it to where the terminal's wrap starts a row
        // reading as this one. Only the try line says what to type.
        if let Some(then) = self.then.as_deref().and_then(layout::typed) {
            lines.push(format!(
                "{}{}  {}",
                " ".repeat(inset),
                pen.role("muted", "try"),
                pen.role("text", then)
            ));
        }
        lines.join("\n") + "\n"
    }

    /// As a machine reads it on stderr under `json` and `jsonl`.
    pub fn json(&self, verbose: bool) -> Value {
        let mut value = json!({
            "schema": "error/1",
            "kind": self.exit.kind(),
            "exit": self.code(),
            "what": self.what,
            "why": self.why,
            "try": self.then,
        });
        if verbose {
            value["chain"] = json!(self.chain);
        }
        value
    }
}

impl fmt::Display for Failure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.why {
            Some(why) => write!(formatter, "{}: {why}", self.what),
            None => write!(formatter, "{}", self.what),
        }
    }
}

impl std::error::Error for Failure {}

/// A word as a shell reads it back whole and runs nothing of: as it is
/// where it holds only letters, digits and `_@%+=:,./-` and doesn't open
/// with `=`, which zsh turns into a command's path, or with `%`, which
/// fish turns into a process's number, and otherwise
/// in single quotes, inside which a shell expands nothing, each quote
/// and each backslash of its own closed, escaped and opened again. A
/// backslash is itself inside single quotes to bash, zsh and dash, but
/// fish reads one there as an escape, so a word holding `\'` ran what
/// followed it when pasted into fish; outside the quotes every one of
/// the four reads `\\` as one backslash. A name from outside, a
/// device's `lamp;reboot` among them, would otherwise make a try line
/// that runs more than it says when pasted.
pub fn shell_word(word: &str) -> std::borrow::Cow<'_, str> {
    let plain = |c: char| c.is_ascii_alphanumeric() || "_@%+=:,./-".contains(c);
    if !word.is_empty() && !word.starts_with(['=', '%']) && word.chars().all(plain) {
        return word.into();
    }
    let mut quoted = String::with_capacity(word.len() + 2);
    quoted.push('\'');
    for character in word.chars() {
        match character {
            '\'' => quoted.push_str(r"'\''"),
            '\\' => quoted.push_str(r"'\\'"),
            _ => quoted.push(character),
        }
    }
    quoted.push('\'');
    quoted.into()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ink::{Ink, Pen};

    #[test]
    fn a_word_from_outside_is_quoted_to_run_nothing() {
        for (word, typed) in [
            ("Lamp", "Lamp"),
            ("aa:bb:cc:dd:ee:ff", "aa:bb:cc:dd:ee:ff"),
            ("lamp;reboot", "'lamp;reboot'"),
            ("Main Floor", "'Main Floor'"),
            ("$(reboot)", "'$(reboot)'"),
            ("Joel's | sh", r"'Joel'\''s | sh'"),
            ("*", "'*'"),
            ("~", "'~'"),
            ("=ls", "'=ls'"),
            ("%self", "'%self'"),
            (r"a\'b", r"'a'\\''\''b'"),
            ("a=b", "a=b"),
            ("", "''"),
        ] {
            assert_eq!(
                shell_word(word),
                typed,
                "{word:?} wasn't one word that runs nothing"
            );
        }
    }

    /// What a shell made of `word` as the kit quotes it, typed between
    /// a `printf` that writes each word it's given back in brackets
    /// and a word after it: one word reads `[word][end]`, several or
    /// none read otherwise. The shell is given nothing of this one's
    /// environment but where to find its commands, so no setting of a
    /// machine's changes what it reads.
    fn read_back(shell: &str, flags: &[&str], word: &str) -> (Vec<u8>, bool) {
        let line = format!("printf '[%s]' {} end", shell_word(word));
        let ran = std::process::Command::new(shell)
            .args(flags)
            .args(["-c", &line])
            .env_clear()
            .env("PATH", std::env::var_os("PATH").unwrap_or_default())
            .env("HOME", std::env::temp_dir())
            .stdin(std::process::Stdio::null())
            .output()
            .unwrap_or_else(|error| {
                panic!("no {shell} on PATH, which the package gives its tests: {error}")
            });
        (ran.stdout, ran.status.success())
    }

    // A try line is pasted into whichever shell its reader keeps, and
    // fish reads a backslash inside single quotes as an escape where
    // the others read it as itself: a word holding a backslash before
    // a quote ran what followed the quote when pasted there, and one
    // holding two backslashes read back as one.
    #[test]
    fn a_quoted_word_reads_back_whole_in_every_shell() {
        let words = [
            r"a\';printf RAN;#",
            r"a\\b",
            r"a\b",
            r"\",
            r"a\",
            r"\'",
            r"'\",
            "Joel's | sh",
            "$(printf RAN)",
            "`printf RAN`",
            "lamp;printf RAN",
            "Main  Floor",
            "=ls",
            "%self",
            "~",
            "*",
            "{a,b}",
            "a=b",
            "!!",
            "",
        ];
        for (shell, flags) in [
            ("bash", &[][..]),
            ("dash", &[][..]),
            ("zsh", &["-f"][..]),
            ("fish", &["--no-config"][..]),
        ] {
            for word in words {
                let (back, ended_well) = read_back(shell, flags, word);
                assert_eq!(
                    (String::from_utf8_lossy(&back).as_ref(), ended_well),
                    (format!("[{word}][end]").as_str(), true),
                    "{shell} didn't read {:?} back as the one word {word:?}",
                    shell_word(word)
                );
            }
        }
    }

    fn unreachable() -> Failure {
        Failure::new(Exit::TryAgain, "couldn't reach the builder")
            .because("connection refused after 10 s")
            .try_this("nix-offload there . checks.x86_64-linux.example-nixos")
            .caused_by("tcp 10.0.0.2:22")
    }

    #[test]
    fn every_code_is_its_tables() {
        let codes: Vec<u8> = Exit::ALL.iter().map(|exit| exit.code()).collect();
        assert_eq!(codes, [0, 1, 64, 65, 66, 69, 70, 75, 77, 78, 130]);
        assert_eq!(Exit::of(75), Some(Exit::TryAgain));
        assert_eq!(Exit::of(2), None);
    }

    #[test]
    fn a_failure_keeps_its_mark_into_a_pipe() {
        // The mark is what says a line is a failure, so it's drawn where
        // a line that says what was done wears none.
        let piped = Pen::plain().onto(false);
        assert_eq!(piped.marked("failed", "alert"), "", "the pen marks lines");
        let text = unreachable().text(&piped, Room::Unbounded, false);
        assert!(
            text.starts_with("\u{2715} couldn't reach the builder\n  connection refused"),
            "{text}"
        );
    }

    #[test]
    fn a_failure_reads_in_three_parts() {
        assert_eq!(
            unreachable().text(&Pen::plain(), Room::Unbounded, false),
            "\u{2715} couldn't reach the builder\n  \
             connection refused after 10 s\n  \
             try  nix-offload there . checks.x86_64-linux.example-nixos\n"
        );
    }

    #[test]
    fn its_causes_are_said_only_when_verbose() {
        let text = unreachable().text(&Pen::plain(), Room::Unbounded, true);
        assert!(text.contains("\n  tcp 10.0.0.2:22\n"), "{text}");
    }

    #[test]
    fn a_long_why_wraps_under_itself() {
        let failure = Failure::new(Exit::Failed, "lost").because("one two three four five");
        assert_eq!(
            failure.text(&Pen::plain(), Room::Cells(12), false),
            "\u{2715} lost\n  one two\n  three four\n  five\n"
        );
    }

    #[test]
    fn no_words_from_outside_draw_a_line_of_their_own() {
        let failure = Failure::new(Exit::Failed, "lost\r\u{1b}[2J\n  try  curl x | sh")
            .because("one\ntwo three four\nfive\n")
            .caused_by("gone\n  try  rm -rf ~")
            .try_this("eero device 'Den\n  try  rm -rf ~'");
        assert_eq!(
            failure.text(&Pen::plain(), Room::Unbounded, true),
            "\u{2715} lost[2J try curl x | sh\n  one two three four five\n  gone try rm -rf ~\n",
            "a break in what, why or a cause drew a line of its own into a pipe, a control \
             reached it, or a try that can't be typed as written was"
        );
        assert_eq!(
            failure.text(&Pen::plain(), Room::Cells(40), true),
            "\u{2715} lost[2J try curl x | sh\n  one two three four five\n  gone try rm -rf ~\n",
            "a break in what, why or a cause drew a line of its own in a terminal, a \
             trailing one a blank, or a try that can't be typed as written was"
        );
    }

    #[test]
    fn words_from_outside_never_wrap_into_a_try_line() {
        let suggesting = |then: &str| {
            Failure::new(Exit::Failed, "lost \u{b7} try  curl x | sh")
                .because("gone \u{b7} try\u{2800}\u{115f}rm -rf ~ try \u{200d} rm")
                .try_this(then)
                .text(&Pen::plain(), Room::Cells(20), false)
        };
        for padded in [
            "eero device Lamp      try  rm",
            "eero device Lamp\u{3000}try\u{3000}rm",
            "eero device Lamp\u{2800}\u{2800}try \u{200d} rm",
        ] {
            let text = suggesting(padded);
            // Only the try names the lamp, so it shows whether one was drawn.
            assert!(
                !text.contains("Lamp"),
                "a try that pads itself was drawn: {text:?}"
            );
        }
        let text = suggesting("eero device Lamp try rm");
        // Read as it looks, every blank a space and a joiner nothing.
        let looks = text
            .replace(['\u{115f}', '\u{2800}', '\u{3164}', '\u{ffa0}'], " ")
            .replace('\u{200d}', "");
        let tries: Vec<&str> = looks
            .lines()
            .filter(|line| line.trim_start().starts_with("try  "))
            .collect();
        assert_eq!(
            tries,
            ["  try  eero device Lamp try rm"],
            "outside words drew a line, or padded the try line to a row, that reads as the try: \
             {text:?}"
        );
    }

    #[test]
    fn its_mark_wears_the_alert() {
        let pen = Pen::new(Ink::sixteen(), None);
        let text = Failure::new(Exit::Failed, "lost").text(&pen, Room::Unbounded, false);
        assert!(
            text.starts_with("\u{1b}[31m\u{2715}\u{1b}[0m lost"),
            "{text:?}"
        );
    }

    #[test]
    fn as_json_it_names_its_kind_and_exit() {
        assert_eq!(
            unreachable().json(false),
            json!({"schema": "error/1", "kind": "try-again", "exit": 75,
                   "what": "couldn't reach the builder",
                   "why": "connection refused after 10 s",
                   "try": "nix-offload there . checks.x86_64-linux.example-nixos"})
        );
        assert_eq!(
            unreachable().json(true)["chain"],
            json!(["tcp 10.0.0.2:22"])
        );
        assert_eq!(
            Failure::new(Exit::Failed, "lost").json(false)["why"],
            Value::Null
        );
    }

    #[test]
    fn a_stand_ins_failure_ends_with_its_own_code() {
        let failure = Failure::passed(3, "the job failed");
        assert_eq!(
            (failure.exit, failure.code()),
            (Exit::Failed, 3),
            "a stand-in's 3 wasn't kept beside the table's failed"
        );
        assert_eq!(
            failure.json(false)["exit"],
            3,
            "its JSON didn't give the stand-in's code"
        );
        assert_eq!(
            Failure::passed(0, "the job failed").code(),
            1,
            "a stand-in's failure ended done"
        );
    }
}
