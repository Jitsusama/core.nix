//! local-sites --config FILE [prove]
//!
//! Joel's local sites, served on loopback alone, and each live page fed
//! by the daemon that holds its data. The config (config.rs), written by
//! the module, names where it listens and by which names, the folder of
//! documents sessions write, the folders Nix built that it serves at their
//! own paths, and each feed: a daemon's socket, the kinds and fields a
//! page may read of it, and the acts a page may ask of it.
//!
//! A page reads a feed at `/feed/<name>`, a WebSocket over which it speaks
//! the daemon interface every daemon here speaks (docs/daemons.md), so a
//! page asks what the launcher asks and is told what it's told. The server
//! is no relay: it holds one watch on the daemon for each kind any page
//! reads and tells every page from it (upstream.rs, by how the watch
//! stands in state.rs, its tries timed on the one clock of clock.rs), it
//! lets every page read (gate.rs), and it admits only its own pages, by
//! the name a request reaches it by and the page a feed's handshake came
//! from (door.rs). Files are found by files.rs; one connection is http.rs.
//!
//! A page may act only where the server served it under its acting name,
//! on which it serves what Nix built and never a document a session
//! wrote, and only by an act its feed names: the gate passes the act's
//! name, the session's address and a talk's words, and the server writes
//! the steer itself, from Joel (act.rs); an act on the house it writes
//! as net's own ask from a few plain words (house.rs). That stops a
//! document, and a
//! page elsewhere, from acting through his browser. A process on this
//! machine that reaches the port can say any origin, so where the config
//! names a folder for a word, only a page in a browser proven by that
//! word may act (proof.rs): `local-sites --config FILE prove`, which the
//! desktop runs when a page follows the proving link, lays a ticket
//! there and opens it in his browser. Where it names none, an act is as
//! open as the port is.

mod act;
mod clock;
mod config;
mod door;
mod files;
mod gate;
mod house;
mod http;
mod page;
mod proof;
mod state;
mod turn;
mod upstream;

use std::net::TcpListener;
use std::path::PathBuf;
use std::process::{Command, ExitCode};
use std::sync::Arc;
use std::thread;

use terminal_kit::failure::{Exit, Failure};
use terminal_kit::flags;
use terminal_kit::help::Help;

use crate::config::Config;
use crate::door::Door;
use crate::http::{Proving, Server};
use crate::proof::Proof;
use crate::upstream::Upstreams;

fn help() -> Help {
    Help::new(
        "local-sites",
        "Serves Joel's local sites, fed live by their daemons",
    )
    .example(
        "local-sites --config ~/.config/local-sites/local-sites.json",
        "serves what that config names",
    )
    .example(
        "local-sites --config FILE prove",
        "proves this browser as his, by a ticket it opens there",
    )
    .option(
        "--config FILE",
        "where it listens, what it serves and the feeds",
    )
    .exit(Exit::Failed, "it couldn't listen, or start its clock")
    .exit(Exit::Config, "the config couldn't be read")
}

fn main() -> ExitCode {
    terminal_kit::main(&help(), env!("CARGO_PKG_VERSION"), |context| {
        let (file, proving) = asked(&context.args)?;
        if proving { prove(&file) } else { serve(&file) }
    })
}

/// What `args` ask: the config they name, and whether to prove a browser
/// with it rather than serve. The desktop follows `prove` with the link
/// it was opened for, which says nothing the prover reads.
fn asked(args: &[String]) -> Result<(PathBuf, bool), Failure> {
    let (file, rest) = config_file(args)?;
    match rest {
        [] => Ok((file, false)),
        [word] | [word, _] if word == "prove" => Ok((file, true)),
        [stray, ..] => Err(Failure::new(
            Exit::Usage,
            format!("local-sites takes prove after its config, or nothing, not {stray}"),
        )
        .try_this("local-sites --config FILE")),
    }
}

/// The config file `args` name, as `--config FILE` or `--config=FILE`,
/// and the words after it.
fn config_file(args: &[String]) -> Result<(PathBuf, &[String]), Failure> {
    let (file, rest) = match args {
        [] => {
            return Err(Failure::new(Exit::Usage, "local-sites needs its config")
                .try_this("local-sites --config FILE"));
        }
        [flag, rest @ ..] if flag == "--config" => match rest {
            [file, rest @ ..] if !file.starts_with("--") => (file.as_str(), rest),
            _ => return Err(missing()),
        },
        [joined, rest @ ..] if joined.starts_with("--config=") => {
            (&joined["--config=".len()..], rest)
        }
        [word, ..] => return Err(flags::unknown("flag", word, &["--config"])),
    };
    if file.is_empty() || file.starts_with("--") {
        return Err(missing());
    }
    Ok((PathBuf::from(file), rest))
}

/// What `--config` without a file says.
fn missing() -> Failure {
    Failure::new(Exit::Usage, "--config names a file").try_this("local-sites --config FILE")
}

/// The config `file` holds.
fn config(file: &PathBuf) -> Result<Config, Failure> {
    let unreadable = |why: String| {
        Failure::new(
            Exit::Config,
            format!("local-sites can't read {}", file.display()),
        )
        .because(why)
    };
    let text = std::fs::read_to_string(file).map_err(|why| unreadable(why.to_string()))?;
    let runtime = std::env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from);
    Config::from_json(&text, runtime.as_deref()).map_err(unreadable)
}

/// Proves his browser: lays a ticket where the server keeps its word
/// and opens it there, on the acting name. Run by the desktop, outside
/// any fence; a command in one finds the folder sealed and lays none.
fn prove(file: &PathBuf) -> Result<(), Failure> {
    let config = config(file)?;
    let unproven = |why: String| {
        Failure::new(Exit::Failed, "local-sites can't prove this browser").because(why)
    };
    let unnamed = |what: &str| unproven(format!("its config names no {what}"));
    let folder = config.proof.as_deref();
    let folder = folder.ok_or_else(|| unnamed("folder for its word"))?;
    let program = config.opener.as_deref();
    let program = program.ok_or_else(|| unnamed("program to open an address with"))?;
    let acting = config.acting.as_deref();
    let acting = acting.ok_or_else(|| unnamed("name for the pages that may act"))?;
    let ticket = proof::ticket(folder).map_err(unproven)?;
    let address = format!(
        "http://{acting}:{}/proven?ticket={ticket}",
        config.listen.port()
    );
    let opened = Command::new(program).arg(address).status();
    match opened {
        Ok(ended) if ended.success() => Ok(()),
        Ok(ended) => Err(unproven(format!("{} {ended}", program.display()))),
        Err(why) => Err(unproven(format!(
            "{} didn't start: {why}",
            program.display()
        ))),
    }
}

fn serve(file: &PathBuf) -> Result<(), Failure> {
    let config = config(file)?;
    // The word a browser is proven by is read, or made, before anything
    // is served. A folder that can't be trusted with one stops no page
    // being read: it stops every act, and the journal says why.
    let proving = match config.proof.as_deref().map(Proof::held) {
        None => Proving::Unasked,
        Some(Ok(proof)) => Proving::Held(proof),
        Some(Err(why)) => {
            eprintln!("local-sites: no page may act, since no browser can be proven: {why}");
            Proving::Broken
        }
    };
    // The one thread its watches' tries are timed on is made here, before
    // it listens, so a machine that can give none is said so and nothing
    // is served, where a try would else find none later and say nothing.
    let upstreams = Upstreams::start().map_err(|why| {
        Failure::new(
            Exit::Failed,
            "local-sites can't start the clock its watches are timed by",
        )
        .because(why.to_string())
    })?;
    let listener = TcpListener::bind(config.listen).map_err(|why| {
        Failure::new(
            Exit::Failed,
            format!("local-sites can't listen on {}", config.listen),
        )
        .because(why.to_string())
    })?;
    let server = Arc::new(Server {
        door: Door::new(&config.names, config.listen.port()).acting(config.acting.as_deref()),
        config,
        upstreams: Arc::new(upstreams),
        proving,
    });
    for stream in listener.incoming().flatten() {
        let serving = Arc::clone(&server);
        // A second hold on the connection: the first goes with the thread
        // asked for it, and is let go with that where the machine gives
        // none, while the connection is still owed an answer.
        let spare = stream.try_clone();
        let answering = thread::Builder::new().spawn(move || http::answer(&serving, stream));
        if let (Err(_), Ok(spare)) = (answering, spare) {
            http::unthreaded(&server, spare);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What `asked` makes of `words`: the file, or the exit code.
    fn read(words: &[&str]) -> Result<PathBuf, u8> {
        proving(words).map(|(file, _)| file)
    }

    /// What `asked` makes of `words`: the file and whether a browser is
    /// to be proven, or the exit code.
    fn proving(words: &[&str]) -> Result<(PathBuf, bool), u8> {
        let args: Vec<String> = words.iter().map(|word| (*word).to_owned()).collect();
        asked(&args).map_err(|failure| failure.code())
    }

    #[test]
    fn prove_after_the_config_proves_with_or_without_the_link_it_was_opened_for() {
        let file = PathBuf::from("a.json");
        assert_eq!(proving(&["--config", "a.json"]), Ok((file.clone(), false)));
        assert_eq!(
            proving(&["--config", "a.json", "prove"]),
            Ok((file.clone(), true))
        );
        assert_eq!(
            proving(&["--config=a.json", "prove", "sites-prove:"]),
            Ok((file, true))
        );
        assert_eq!(
            proving(&["--config", "a.json", "prove", "sites-prove:", "more"]),
            Err(64),
            "a word after the link should be refused as asked wrongly"
        );
    }

    #[test]
    fn the_config_is_named_apart_or_joined() {
        assert_eq!(read(&["--config", "a.json"]), Ok(PathBuf::from("a.json")));
        assert_eq!(read(&["--config=a.json"]), Ok(PathBuf::from("a.json")));
    }

    #[test]
    fn a_config_named_wrongly_is_asked_wrongly() {
        for words in [
            &[][..],
            &["--config"],
            &["--config="],
            &["--config", "--verbose"],
            &["--config=--verbose"],
            &["--config", "a.json", "stray"],
            &["--confg", "a.json"],
        ] {
            assert_eq!(
                read(words),
                Err(64),
                "{words:?} should be refused as asked wrongly"
            );
        }
    }

    #[test]
    fn a_stray_word_is_named_as_one() {
        let args = ["--config", "a.json", "stray"].map(str::to_owned);
        let said = asked(&args)
            .map(|_| ())
            .map_err(|failure| failure.json(false).to_string());
        let said = said.expect_err("a stray word is refused");
        assert!(
            said.contains("not stray"),
            "the refusal names the stray word: {said}"
        );
    }
}
