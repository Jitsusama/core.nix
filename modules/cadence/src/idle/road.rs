//! The road a tick's lines go by. On the person's machine cadence lays
//! each line in the mesh's messages folder, as a session's harness does.
//! On a machine a node made, that folder is the node's to write and a
//! program's line goes through the node (PUR3W9 d2a61110: «writing into
//! mesh-workflow/messages by hand is not a road on a worker»), so there
//! the tick hands each line to `mycelium send`, its words on standard
//! input, where no process listing reads them. The node takes that ask
//! from its own account alone, so that account runs the tick there
//! (see alone.rs).

use std::io::{self, Write};
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use super::tell::sayable;
use crate::mesh::Mesh;
use crate::watch::down;

/// How a tick's lines reach the sessions they are for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Road {
    /// Laid in the mesh's messages folder, by cadence itself.
    Folder,
    /// Handed to the node of this realm, which says them.
    Node { realm: String },
}

impl Road {
    /// Sends `text` to the session going by `to`, as `intent`.
    ///
    /// # Errors
    ///
    /// When the line can't be written to the folder; or, by the node,
    /// when `to` reads as no address, or `mycelium` can't be run, fails,
    /// or is still running after the time every ask of a node keeps.
    pub fn send(&self, mesh: &Mesh, to: &str, intent: &str, text: &str) -> io::Result<()> {
        match self {
            Self::Folder => mesh.send(&crate::message(to, intent, text.to_owned())),
            Self::Node { realm } => {
                let asked = asked(realm, to, intent)?;
                handed("mycelium", &asked, text, down::ASK_WITHIN)
            }
        }
    }
}

/// The words `mycelium` is run with to say a line to `to` in `realm`,
/// from cadence's own name, its text read from standard input. An
/// address that isn't letters, digits and hyphens is refused: a presence
/// gave it, and it is put in a command.
fn asked(realm: &str, to: &str, intent: &str) -> io::Result<Vec<String>> {
    if !sayable(to) {
        return Err(io::Error::other(
            "the session's address isn't letters, digits and hyphens, so no line is handed \
             to the node for it",
        ));
    }
    let words = [
        "--realm",
        realm,
        "send",
        "--from",
        crate::FROM,
        "--intent",
        intent,
        "--text",
        "-",
    ];
    let mut asked: Vec<String> = words.map(str::to_owned).into();
    asked.push(format!("@{to}"));
    Ok(asked)
}

/// Runs `program` with `args`, handing it `text` on standard input, and
/// waits for it to end, at most `within`: an error when it can't be
/// run, exits other than well, or is still running then, when it is
/// stopped. What it prints is dropped, a node answering with the line's
/// own words again; its complaints go to cadence's journal.
fn handed(program: &str, args: &[String], text: &str, within: Duration) -> io::Result<()> {
    let mut child = Command::new(program)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .spawn()?;
    // A line is a few hundred bytes, well inside a pipe's buffer, so it
    // is written whole before the program reads any of it.
    let written = child
        .stdin
        .take()
        .map_or(Ok(()), |mut input| input.write_all(text.as_bytes()));
    let deadline = Instant::now() + within;
    let status = loop {
        match child.try_wait()? {
            Some(status) => break status,
            // A node says a line in tens of milliseconds, so it is
            // looked at again that soon.
            None if Instant::now() < deadline => thread::sleep(Duration::from_millis(50)),
            None => {
                child.kill()?;
                child.wait()?;
                let asked = args.join(" ");
                let why = format!("{program} {asked} was still running after {within:?}");
                return Err(io::Error::new(io::ErrorKind::TimedOut, why));
            }
        }
    };
    // Its own failure first: one that ended without reading its input
    // leaves a write that failed too, which says less of why.
    if !status.success() {
        return Err(io::Error::other(format!(
            "{program} {} failed: {status}",
            args.join(" ")
        )));
    }
    written
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_for_the_node_names_cadence_the_realm_and_one_address() {
        assert_eq!(
            asked("work", "K6AXLX", "question")
                .expect("an address")
                .join(" "),
            "--realm work send --from CADENCE --intent question --text - @K6AXLX",
            "the node isn't asked to say the line from cadence, its words on standard input"
        );
        for to in [
            "",
            "--from",
            "K6AXLX @ALL",
            "K6AXLX\n@ALL",
            "#repo/core-nix",
        ] {
            assert!(
                asked("work", to, "question").is_err(),
                "`{to}`, which reads as no address, was put in a command"
            );
        }
    }

    #[test]
    fn a_line_is_handed_whole_on_standard_input_and_a_failure_is_said() {
        let folder = tempfile::tempdir().expect("a folder");
        let kept = folder.path().join("said");
        let keep = |words: &str| -> Vec<String> {
            vec![
                "-c".to_owned(),
                words.to_owned(),
                kept.display().to_string(),
            ]
        };
        let within = Duration::from_secs(30);
        let text = "K6AXLX: this session has sat idle 0 h 20 min.\nIts \"step\" isn't $HOME.";
        handed("sh", &keep("cat > \"$0\""), text, within).expect("a line handed");
        assert_eq!(
            std::fs::read_to_string(&kept).expect("what it was handed"),
            text,
            "the program wasn't handed the line's words whole on standard input"
        );
        let failed = handed("sh", &keep("cat > /dev/null; exit 3"), text, within);
        assert!(
            failed
                .as_ref()
                .is_err_and(|err| err.to_string().contains("failed")),
            "a program that exits badly wasn't said to have failed: {failed:?}"
        );
        let absent = handed("no-such-program-of-cadences", &[], text, within);
        assert!(
            absent.is_err(),
            "a program that isn't there was said to have run"
        );
    }

    #[test]
    fn a_program_still_running_at_its_deadline_is_stopped_and_said() {
        // Its deadline is the moment it starts, so no time is waited.
        let slow = ["-c".to_owned(), "exec sleep 30".to_owned()];
        let stopped = handed("sh", &slow, "a line", Duration::ZERO);
        assert!(
            stopped
                .as_ref()
                .is_err_and(|err| err.kind() == io::ErrorKind::TimedOut
                    && err.to_string() == "sh -c exec sleep 30 was still running after 0ns"),
            "a program past its deadline wasn't stopped and said to be still running: \
             {stopped:?}"
        );
    }
}
