//! What `mycelium watch` takes and prints: the messages of groups,
//! as the node says them, or what answers the lines a program said
//! under its label, as the worker socket says it to a process of
//! the account the machine's declaration gives that label.

use std::io::{self, BufRead as _, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::path::Path;

use mycelium::client::Client;
use mycelium::group::Pattern;
use mycelium::wire::{Request, Saying, Watch};
use serde_json::{Value, json};

use super::{asked_wrongly_by, print_line};

/// How many of the latest messages of groups come first where none
/// is said.
const RECENT: usize = 20;

/// What a watch of a program's answers is told where no socket is
/// named: the node's own socket, which a watch asks unnamed, keeps
/// no such watch, and would answer the line as a watch of no group.
const NAME_THE_SOCKET: &str = "a program's answers are watched at its machine's worker socket, \
                               and none is named: name it with --socket, as the unit that says \
                               the program's lines does";

/// What a watch of a program's answers fails with where what
/// answers its ask is no line a worker socket says.
const NO_ANSWER: &str = "the worker socket answered neither that it watches nor why not";

/// What a worker socket answers the ask of a watch first.
#[derive(serde::Deserialize)]
struct Answered {
    /// That it watches, in a word this command prints as it came.
    #[serde(rename = "Ok")]
    watches: Option<serde::de::IgnoredAny>,
    /// Why it doesn't.
    #[serde(rename = "Err")]
    why: Option<String>,
}

/// What `mycelium watch` watches, as its flags say it.
#[derive(clap::Args)]
pub(super) struct WatchAsked {
    /// Which groups' messages, such as `quest.*`, or as the mesh
    /// writes them: `@4UHC5Q`, `#quest/*`.
    #[arg(default_value = ">", value_parser = Pattern::said)]
    pub(super) groups: Pattern,
    /// How many of the latest come first. Where none is said: 20
    /// of groups' messages, and of a program's answers none, or
    /// with `--since` up to a thousand after it.
    #[arg(long)]
    recent: Option<usize>,
    /// The program whose answers are watched in place of groups,
    /// by its label: each message that answers (`--re`) a line
    /// this machine's node said under it. It is asked of the
    /// worker socket `--socket` names, by a process of the account
    /// this machine's declaration gives the label.
    #[arg(long, value_name = "LABEL", value_parser = label, conflicts_with = "groups")]
    program: Option<String>,
    /// The id of the message after which a program's answers
    /// begin.
    #[arg(long, value_name = "ID", requires = "program")]
    since: Option<String>,
}

/// `said` as a program's label, or why it is none.
fn label(said: &str) -> Result<String, String> {
    Saying::label(said).map(str::to_owned)
}

impl WatchAsked {
    /// Prints what is watched as it is said, a JSON line each,
    /// until what answers at `socket` goes: of a program's answers
    /// only where the socket was `named`.
    pub(super) fn watched(self, socket: &Path, named: bool) -> io::Result<()> {
        let Some(ask) = self.asks() else {
            return of_groups(socket, self.groups, self.recent.unwrap_or(RECENT));
        };
        if !named {
            return Err(asked_wrongly_by(NAME_THE_SOCKET));
        }
        of_a_program(socket, &ask, &mut io::stdout().lock())
    }

    /// The line that asks a worker socket for a watch of a
    /// program's answers, where a program is named: its label, and
    /// the marker and the count where each is said.
    fn asks(&self) -> Option<Value> {
        let mut watch = json!({"program": self.program.as_deref()?});
        if let Some(since) = &self.since {
            watch["since"] = json!(since);
        }
        if let Some(recent) = self.recent {
            watch["recent"] = json!(recent);
        }
        Some(json!({ "Watch": watch }))
    }
}

/// Prints what the node says of `groups` as it says it, after the
/// `recent` it already holds, until the node goes.
fn of_groups(socket: &Path, groups: Pattern, recent: usize) -> io::Result<()> {
    let mut client = Client::connect(socket)?;
    let watch = Watch::of(Some(groups), recent);
    print_line(&client.ask(&Request::Watch(watch))?)?;
    while let Some(event) = client.next_event()? {
        print_line(&event)?;
    }
    Ok(())
}

/// Asks `ask` of the worker socket at `socket` and writes to `out`
/// each line it says, as it says it, until it hangs up: that it
/// watches, then the answers it holds and each as it comes.
///
/// # Errors
///
/// Where nothing answers at `socket`, and where what does refuses
/// the watch, in its own words, or says neither that it watches nor
/// why not; nothing is written then.
fn of_a_program(socket: &Path, ask: &Value, out: &mut impl Write) -> io::Result<()> {
    let mut stream = UnixStream::connect(socket).map_err(|error| {
        let nowhere = format!("no node answers at {}: {error}", socket.display());
        io::Error::new(error.kind(), nowhere)
    })?;
    stream.write_all(format!("{ask}\n").as_bytes())?;
    let mut lines = BufReader::new(stream).lines();
    let first = lines.next().transpose()?.unwrap_or_default();
    let neither = || io::Error::other(NO_ANSWER);
    let answered: Answered = serde_json::from_str(&first).map_err(|_| neither())?;
    match (answered.why, answered.watches) {
        (Some(why), _) => return Err(io::Error::other(why)),
        (None, None) => return Err(neither()),
        (None, Some(_)) => writeln!(out, "{first}")?,
    }
    for line in lines {
        writeln!(out, "{}", line?)?;
        // A reader of a pipe takes each answer as it comes, and not
        // when a buffer of them fills.
        out.flush()?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::os::unix::net::UnixListener;

    use clap::Parser as _;
    use clap::error::ErrorKind;

    use super::super::{Action, Command, is_asked_wrongly};
    use super::*;

    /// What `words`, typed after `mycelium watch`, ask to watch.
    fn typed(words: &[&str]) -> Result<WatchAsked, ErrorKind> {
        let line = [["mycelium", "watch"].as_slice(), words].concat();
        let parsed = Command::try_parse_from(line).map_err(|refused| refused.kind())?;
        let Some(Action::Watch { asked, .. }) = parsed.action else {
            panic!("{words:?} asks no watch");
        };
        Ok(asked)
    }

    /// A socket in `dir` whose one client is read a line and then
    /// said each of `says`, and what that client asked.
    fn answering(dir: &Path, says: Vec<String>) -> std::thread::JoinHandle<String> {
        let listener = UnixListener::bind(dir.join("worker.sock")).expect("a socket is bound");
        std::thread::spawn(move || {
            let (stream, _) = listener.accept().expect("a client connects");
            let mut asked = String::new();
            let mut reading = BufReader::new(&stream);
            reading.read_line(&mut asked).expect("the client asks");
            for line in says {
                writeln!(&stream, "{line}").expect("the client is answered");
            }
            asked
        })
    }

    // A program that is no session reads what answers its lines by
    // a watch of its label at the worker socket, which until this
    // flag only a program that wrote that socket's line itself
    // could ask. The flags say the label, the marker its answers
    // begin after and how many of the latest come first, and the
    // line asks no more than was said: a count unsaid is left to
    // the socket, which then sends each answer after the marker.
    #[test]
    fn a_watch_of_a_program_asks_its_label_and_what_else_was_said() {
        let whole = typed(&[
            "--program",
            "run-placer",
            "--since",
            "1-OAR001-7-aa",
            "--recent",
            "5",
        ])
        .expect("the flags are taken");
        assert_eq!(
            whole.asks(),
            Some(json!({"Watch": {
                "program": "run-placer", "since": "1-OAR001-7-aa", "recent": 5,
            }}))
        );
        let bare = typed(&["--program", "run-placer"]).expect("a label alone is taken");
        assert_eq!(
            bare.asks(),
            Some(json!({"Watch": {"program": "run-placer"}}))
        );
        let groups = typed(&["quest.*"]).expect("groups are taken as before");
        assert_eq!(groups.asks(), None, "a watch of groups asks the node");
        assert_eq!(
            groups.recent, None,
            "which is sent the latest twenty unsaid"
        );

        let conflict: &[&str] = &["quest.*", "--program", "run-placer"];
        let no_program: &[&str] = &["--since", "1-OAR001-7-aa"];
        let no_label: &[&str] = &["--program", "Run Placer"];
        for (refused, why) in [
            (conflict, ErrorKind::ArgumentConflict),
            (no_program, ErrorKind::MissingRequiredArgument),
            (no_label, ErrorKind::ValueValidation),
        ] {
            assert_eq!(typed(refused).err(), Some(why), "typed {refused:?}");
        }
    }

    // The worker socket says that it watches, then the answers it
    // holds and each as it comes, a line each, and the command
    // prints each as it was said, so a unit reads them from a pipe.
    // A refusal is the command's failure in the socket's own words,
    // with nothing printed, so a unit never reads one as an answer.
    #[test]
    fn a_watch_of_a_program_prints_each_line_the_worker_socket_says() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let says = [
            r#"{"Ok":"Watching"}"#,
            r#"{"MessagesChanged":{"messages":[]}}"#,
            r#"{"Message":{"message":{"id":"2-TERN01-7-bb","re":"1-OAR001-7-aa"}}}"#,
        ];
        let served = answering(dir.path(), says.map(str::to_owned).to_vec());
        let ask = json!({"Watch": {"program": "run-placer"}});
        let mut printed = Vec::new();

        of_a_program(&dir.path().join("worker.sock"), &ask, &mut printed).expect("it is watched");

        assert_eq!(
            String::from_utf8(printed).expect("lines of text"),
            says.map(|line| format!("{line}\n")).concat()
        );
        let asked = served.join().expect("the socket's thread ends");
        assert_eq!(asked, format!("{ask}\n"), "one line, as the page writes it");
    }

    #[test]
    fn a_watch_of_a_program_fails_in_the_worker_sockets_words_and_prints_nothing() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let why = "skiff says and watches nothing as backup for account 1003";
        let served = answering(dir.path(), vec![json!({ "Err": why }).to_string()]);
        let ask = json!({"Watch": {"program": "backup"}});
        let mut printed = Vec::new();

        let failed = of_a_program(&dir.path().join("worker.sock"), &ask, &mut printed)
            .expect_err("a refusal is no watch");

        assert_eq!(failed.to_string(), why);
        assert_eq!(printed, b"", "a refusal is no answer to read");
        served.join().expect("the socket's thread ends");
    }

    // Unnamed, a watch asks the node's own socket, which keeps no
    // watch of a label and would take the line as a watch of no
    // group: silence, read as no answers yet. So a watch of a
    // program asks only a socket that was named.
    #[test]
    fn a_watch_of_a_program_asks_no_socket_that_was_not_named() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let nowhere = dir.path().join("node.sock");
        let watch = typed(&["--program", "run-placer"]).expect("the flags are taken");

        let refused = watch
            .watched(&nowhere, false)
            .expect_err("no socket is named");

        assert!(is_asked_wrongly(&refused), "asked wrongly: {refused}");
        assert_eq!(refused.to_string(), NAME_THE_SOCKET);
    }
}
