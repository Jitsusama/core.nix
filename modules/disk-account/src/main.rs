//! disk-account: each disk's account held ready on a socket, as
//! `disk-guard account --json` says it, so a page watches where a disk's
//! bytes are rather than running the command.
//!
//! It counts nothing and walks nothing. What it holds is what the command
//! reads: the disk's size and room as they are now, and what the two disk
//! guards kept (the classes as last counted, each day's writes, swap's
//! most, what keeps the store), read by the guard's own code
//! (../disk-guard, `cli::account_answer_beside`). Neither guard serves it, so
//! root answers no page and a guard that is busy clearing holds up none.
//! A record tells no path and no folder's name, which the command still
//! says to whoever runs it (serve/told.rs).
//!
//! ```text
//! disk-account                                  this help
//! disk-account serve --socket SOCKET [MOUNT ...]
//!                                each mount's disk held ready (serve.rs)
//! ```
//!
//! It takes the shape every command of ours does (docs/commands.md),
//! through the terminal kit.

mod serve;

use std::io;
use std::process::ExitCode;

use terminal_kit::{Context, Exit, Failure, Help};

fn main() -> ExitCode {
    terminal_kit::main(&help(), env!("CARGO_PKG_VERSION"), run)
}

fn help() -> Help {
    Help::new(
        "disk-account",
        "each disk's account held ready on a socket, as disk-guard account says it",
    )
    // It's always told where to listen, by its unit or by hand, so help
    // lists it as an option, where the commands check reads what a unit
    // may pass. It takes none as meant: started by hand beside its unit,
    // it would put a socket of its own in the place of systemd's.
    .option(
        "--socket SOCKET",
        "with serve, where the accounts are held ready: it must be named",
    )
    .example(
        "disk-account serve --socket SOCKET",
        "the disk / is on, held ready for whoever watches",
    )
    .example(
        "disk-account serve --socket SOCKET / /srv",
        "each of those disks",
    )
    .exit(Exit::Usage, "the words are unknown")
    .exit(Exit::Failed, "the socket can't be listened on")
}

fn run(context: &Context) -> Result<(), Failure> {
    match context.args.as_slice() {
        [serve, rest @ ..] if serve == "serve" => serve::run(rest),
        // A bare command only says what it takes; a word names what it
        // does.
        [] => {
            let mut text = help().text(&context.out, context.room);
            if !text.ends_with('\n') {
                text.push('\n');
            }
            context.say(&text).or_else(|error| match error.kind() {
                // A reader that stopped early, as `head` does, ends it.
                io::ErrorKind::BrokenPipe => Ok(()),
                _ => Err(
                    Failure::new(Exit::Failed, "disk-account couldn't write its help")
                        .because(error.to_string()),
                ),
            })
        }
        _ => Err(
            Failure::new(Exit::Usage, "disk-account doesn't know those words")
                .try_this("disk-account --help"),
        ),
    }
}

#[cfg(not(target_os = "linux"))]
compile_error!(
    "disk-account builds for Linux alone: it asks which mount a path reaches of the guard's \
     Linux code, which a guard for another system isn't built with"
);

#[cfg(test)]
mod tests {
    use terminal_kit::{Environment, Exit};

    use super::help;

    // The lines it's started with: its unit's, which names the socket
    // systemd holds, and one typed by hand, with its disks. Its help
    // declares no `serve`, and lists `--socket` without reading it, so
    // the kit has to leave both to its body, or the daemon never starts.
    #[test]
    fn the_lines_it_is_started_with_reach_its_body() {
        let plain = Environment::of([false; 3], &[]);
        for line in [
            "serve --socket /run/user/1000/daemons/disk-account.sock",
            "serve --socket /tmp/x.sock / /srv",
        ] {
            let typed: Vec<String> = line.split(' ').map(str::to_owned).collect();
            let mut body = None;
            let handed = |context: &terminal_kit::Context| {
                body = Some(context.args.clone());
                Ok(())
            };
            let ending = terminal_kit::run(&help(), "0", &plain, typed.clone(), handed);
            assert_eq!(
                (ending.exit, body, ending.stderr.as_str()),
                (Exit::Done, Some(typed), ""),
                "{line:?} didn't reach the body as typed"
            );
        }
    }
}
