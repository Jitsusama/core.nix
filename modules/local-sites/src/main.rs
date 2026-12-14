//! local-sites --config FILE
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
//! the steer itself, from Joel (act.rs). That stops a document, and a
//! page elsewhere, from acting through his browser. It doesn't stop a
//! process on this machine: whatever reaches the port can say any origin,
//! so an act is as open as the port is.

mod act;
mod clock;
mod config;
mod door;
mod files;
mod gate;
mod http;
mod page;
mod state;
mod upstream;

use std::net::TcpListener;
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::Arc;
use std::thread;

use terminal_kit::failure::{Exit, Failure};
use terminal_kit::flags;
use terminal_kit::help::Help;

use crate::config::Config;
use crate::door::Door;
use crate::http::Server;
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
    .option(
        "--config FILE",
        "where it listens, what it serves and the feeds",
    )
    .exit(Exit::Failed, "it couldn't listen, or start its clock")
    .exit(Exit::Config, "the config couldn't be read")
}

fn main() -> ExitCode {
    terminal_kit::main(&help(), env!("CARGO_PKG_VERSION"), |context| {
        serve(&config_file(&context.args)?)
    })
}

/// The config file `args` name, as `--config FILE` or `--config=FILE`.
fn config_file(args: &[String]) -> Result<PathBuf, Failure> {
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
    if let [stray, ..] = rest {
        return Err(Failure::new(
            Exit::Usage,
            format!("local-sites takes nothing after its config, not {stray}"),
        )
        .try_this("local-sites --config FILE"));
    }
    Ok(PathBuf::from(file))
}

/// What `--config` without a file says.
fn missing() -> Failure {
    Failure::new(Exit::Usage, "--config names a file").try_this("local-sites --config FILE")
}

fn serve(file: &PathBuf) -> Result<(), Failure> {
    let unreadable = |why: String| {
        Failure::new(
            Exit::Config,
            format!("local-sites can't read {}", file.display()),
        )
        .because(why)
    };
    let text = std::fs::read_to_string(file).map_err(|why| unreadable(why.to_string()))?;
    let runtime = std::env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from);
    let config = Config::from_json(&text, runtime.as_deref()).map_err(unreadable)?;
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

    /// What `config_file` makes of `words`: the file, or the exit code.
    fn read(words: &[&str]) -> Result<PathBuf, u8> {
        let args: Vec<String> = words.iter().map(|word| (*word).to_owned()).collect();
        config_file(&args).map_err(|failure| failure.code())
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
        let said = config_file(&args)
            .map(|_| ())
            .map_err(|failure| failure.json(false).to_string());
        let said = said.expect_err("a stray word is refused");
        assert!(
            said.contains("not stray"),
            "the refusal names the stray word: {said}"
        );
    }
}
